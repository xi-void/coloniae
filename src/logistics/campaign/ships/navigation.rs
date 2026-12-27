//! Immutable Gold sea components and marked landing sites, shared by all
//! vessels of a settlement. No polling of the map while a route is in use.
use super::*;
use std::sync::OnceLock;

#[derive(Clone, Default, Debug)]
pub(super) struct Chart(OnceLock<Arc<Seas>>);

// This cache depends only on the fixed map and its terrain definitions.
// Warming it by opening the register must not change replay comparisons.
impl PartialEq for Chart {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Chart {}

#[derive(Debug)]
struct Seas {
    components: Vec<usize>,
    ports: BTreeMap<Node, Vec<Node>>,
}

fn index(w: &World, n: Node) -> usize {
    (n.y * w.width() + n.x) as usize
}

impl Seas {
    fn new(net: &Network) -> Self {
        let w = net.base.world;
        let mut components = vec![0; w.plane(Layer::Lower).len()];
        let mut ports = BTreeMap::new();
        let mut queue = VecDeque::new();
        for y in 0..w.height() {
            for x in 0..w.width() {
                let n = Node { x, y };
                if w.harbor(n) {
                    // HARBORS::New looks for the open sea touching each
                    // neighbor. Keep the actual water endpoint on ring two.
                    let docks = fields::nearby(w, n, 2)
                        .skip(6)
                        .filter(|&p| water(net, p))
                        .collect();
                    ports.insert(n, docks);
                }
                let i = index(w, n);
                if components[i] != 0 || !water(net, n) {
                    continue;
                }
                let sea = i + 1;
                components[i] = sea;
                queue.push_back(n);
                while let Some(at) = queue.pop_front() {
                    for d in Direction::ALL {
                        let p = w.neighbour(at, d);
                        let j = index(w, p);
                        if components[j] == 0 && water(net, p) {
                            components[j] = sea;
                            queue.push_back(p);
                        }
                    }
                }
            }
        }
        Self { components, ports }
    }

    fn docks(&self, port: Node) -> impl Iterator<Item = Node> + '_ {
        self.ports.get(&port).into_iter().flatten().copied()
    }
}

// Gold numbers *sides* of a hexagon by the direction of traversal.
// Each side includes its first corner. Prefer the last hit on the first
// matching side, without moving the search origin during a coast probe.
// ScanCoast checks CURSOR::Off before accepting a marker. A shorter
// wrapped journey does not create an arrow on the opposite side of the
// chart. Only the water path below uses wrapping.
fn sector(origin: Node, marker: Node) -> (i32, usize, i32) {
    let r = marker.y - origin.y;
    let q = marker.x - origin.x - marker.y.div_euclid(2) + origin.y.div_euclid(2);
    let radius = q.abs().max(r.abs()).max((q + r).abs());
    let (side, step) = if r == -radius && q < radius {
        (0, q)
    } else if q == radius && r < 0 {
        (1, r + radius)
    } else if q + r == radius && q > 0 {
        (2, r)
    } else if r == radius && q > -radius {
        (3, -q)
    } else if q == -radius && r > 0 {
        (4, radius - r)
    } else {
        (5, -r)
    };
    (radius, side, -step)
}

impl Fleet {
    fn seas(&self, net: &Network) -> &Seas {
        self.chart.0.get_or_init(|| Arc::new(Seas::new(net)))
    }

    /// A pair of adjacent calls may share different basins. One physical
    /// hull must be able to make the entire cycle, including the return.
    pub(super) fn common_dock(
        &self,
        net: &Network,
        mut ports: impl Iterator<Item = Node> + Clone,
    ) -> Option<Node> {
        self.seas(net)
            .docks(ports.next()?)
            .find(|&p| ports.clone().all(|to| self.can_dock(net, p, to)))
    }
    pub(super) fn same_sea(&self, net: &Network, a: Node, b: Node) -> bool {
        self.seas(net).docks(a).any(|p| self.can_dock(net, p, b))
    }
    pub(super) fn can_dock(&self, net: &Network, from: Node, port: Node) -> bool {
        let w = net.base.world;
        let chart = self.seas(net);
        let sea = chart.components[index(w, from)];
        sea != 0
            && chart
                .docks(port)
                .any(|p| chart.components[index(w, p)] == sea)
    }
    pub(super) fn sea_route(
        &self,
        net: &Network,
        from: Node,
        port: Node,
    ) -> Option<VecDeque<Node>> {
        #[cfg(test)]
        let _timing = crate::profile::time("sea_route");
        #[cfg(test)]
        let mut audit = crate::profile::search("sea", (from, port));
        let w = net.base.world;
        let chart = self.seas(net);
        let sea = chart.components[index(w, from)];
        let destinations: Vec<_> = chart
            .docks(port)
            .filter(|&p| sea != 0 && chart.components[index(w, p)] == sea)
            .collect();
        if destinations.is_empty() {
            return None;
        }
        let mut queue = VecDeque::from([from]);
        let mut parent = vec![None; chart.components.len()];
        parent[index(w, from)] = Some(from);
        while let Some(mut n) = queue.pop_front() {
            #[cfg(test)]
            if let Some(a) = &mut audit {
                a.nodes += 1;
            }
            if destinations.contains(&n) {
                let mut route = VecDeque::new();
                while n != from {
                    route.push_front(n);
                    n = parent[index(w, n)]?;
                }
                #[cfg(test)]
                if let Some(a) = &mut audit {
                    a.hit = true;
                }
                return Some(route);
            }
            for d in Direction::ALL {
                let p = w.neighbour(n, d);
                let j = index(w, p);
                if parent[j].is_none() && chart.components[j] == sea {
                    parent[j] = Some(n);
                    queue.push_back(p);
                }
            }
        }
        None
    }

    pub(super) fn courses(&self, net: &Network, from: Node) -> [Option<Node>; 6] {
        let mut options = [None; 6];
        let q = net.queries();
        for &marker in self.seas(net).ports.keys() {
            let (ring, d, offset) = sector(from, marker);
            if !(3..130).contains(&ring)
                || q.owner(marker).is_some()
                || !q.site(marker).allows(crate::world::Size::Large)
                || !self.can_dock(net, from, marker)
            {
                continue;
            }
            let choice = (ring, offset, marker);
            if options[d].is_none_or(|old| choice < old) {
                options[d] = Some(choice);
            }
        }
        options.map(|entry| entry.map(|(_, _, n)| n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_sides_include_starting_corners() {
        for from in [Node { x: 32, y: 22 }, Node { x: 32, y: 23 }] {
            let mut n = from;
            for _ in 0..5 {
                n = n.adjacent(Direction::NorthWest);
            }
            for (i, d) in Direction::ALL.into_iter().enumerate() {
                for k in 0..5 {
                    assert_eq!(sector(from, n), (5, i, -k));
                    n = n.adjacent(d);
                }
            }
        }
    }
}
