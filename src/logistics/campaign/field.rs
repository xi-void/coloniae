use super::*;
// Return physical nodes, excluding the starting node. Direction order is
// the same at seams. Each destination is visited at most once.
pub(super) fn path(
    net: &Network,
    from: Node,
    to: Node,
    limit: usize,
    sea: bool,
) -> Option<VecDeque<Node>> {
    let w = net.base.world;
    if w.wrap(to) != to || w.wrap(from) != from {
        return None;
    }
    let mut visit = VecDeque::from([(from, 0)]);
    let mut parent = BTreeMap::from([(from, from)]);
    let q = net.queries();
    while let Some((n, len)) = visit.pop_front() {
        if n == to {
            let mut steps = VecDeque::new();
            let mut at = n;
            while at != from {
                steps.push_front(at);
                at = parent[&at]
            }
            return Some(steps);
        }
        if len >= limit {
            continue;
        }
        for d in Direction::ALL {
            let p = w.neighbour(n, d);
            if parent.contains_key(&p) {
                continue;
            }
            if sea {
                if !q.terrain(n).edge(d).swim || !water(net, p) {
                    continue;
                }
            } else if !q.terrain(n).edge(d).walk
                || (p != to && matches!(q.object(p) & 0xfc00, 0x4000 | 0xc400 | 0xcc00))
            {
                continue;
            }
            parent.insert(p, n);
            visit.push_back((p, len + 1));
        }
    }
    None
}
pub(super) fn water(net: &Network, n: Node) -> bool {
    let t = net.queries().terrain(n);
    Direction::ALL.iter().all(|&d| t.edge(d).swim)
}
pub(super) fn road_path(net: &Network, from: FlagId, to: FlagId) -> Option<VecDeque<Node>> {
    let r = net.route(from, to, Mode::Walk).ok()?.route?;
    let mut steps = VecDeque::new();
    for (&f, id) in r.flags.iter().zip(r.roads) {
        let s = net.road(id)?;
        if s.kind != Kind::Land {
            return None;
        }
        if s.from == f {
            steps.extend(s.nodes.iter().skip(1))
        } else {
            steps.extend(s.nodes.iter().rev().skip(1))
        }
    }
    Some(steps)
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Journey {
    pub at: Node,
    pub route: VecDeque<Node>,
    pub facing: Direction,
    pub wait: u8,
}
impl Journey {
    pub fn new(at: Node, route: VecDeque<Node>) -> Self {
        Self {
            at,
            route,
            facing: Direction::SouthEast,
            wait: 0,
        }
    }
    pub fn walk(&mut self, w: &World, pace: u8) -> bool {
        if self.wait != 0 {
            self.wait -= 1;
            return false;
        }
        let Some(n) = self.route.pop_front() else {
            return true;
        };
        if let Some(d) = Direction::ALL
            .into_iter()
            .find(|&d| w.neighbour(self.at, d) == n)
        {
            self.facing = d
        }
        self.at = n;
        self.wait = pace.saturating_sub(1);
        false
    }
    pub fn valid(&self, w: &World) -> bool {
        let mut at = self.at;
        w.wrap(at) == at
            && self.route.len() <= w.width() as usize * w.height() as usize
            && self.route.iter().all(|&n| {
                let ok = Direction::ALL.iter().any(|&d| w.neighbour(at, d) == n);
                at = n;
                ok
            })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Party {
    pub trip: Journey,
    home: FlagId,
    flag: Node,
    count: u8,
    back: bool,
    surveying: bool,
}
impl Party {
    pub fn valid(&self, w: &World, l: &Logistics) -> bool {
        (self.home == l.depot.flag || l.stores.contains_key(&self.home))
            && self.trip.valid(w)
            && self.flag == w.wrap(self.flag)
            && self.count <= 15
    }
}
impl Campaign {
    pub fn surveyors(&self) -> impl Iterator<Item = (Node, Direction)> + '_ {
        self.parties.iter().map(|p| (p.trip.at, p.trip.facing))
    }
    pub(super) fn survey(
        &mut self,
        net: &Network,
        l: &mut Logistics,
        n: Node,
    ) -> Result<(), &'static str> {
        let id = net.flag_at(n).ok_or("Select a connected flag")?;
        let source = l
            .hiring(net, id, Job::Geologist)
            .map_err(|_| "No available geologist")?;
        let mut route = road_path(net, source, id).ok_or("No land route")?;
        route.push_front(net.flag(source).unwrap().position);
        let d = l.store_mut(source);
        if d.stock.workers[21] > 0 {
            d.stock.workers[21] -= 1
        } else {
            if d.stock.wares[Material::Hammer as usize] == 0 || d.stock.helpers() == 0 {
                return Err("Missing hammer or helper");
            }
            d.stock.wares[Material::Hammer as usize] -= 1;
            d.stock.workers[0] -= 1;
        }
        self.parties.push(Party {
            trip: Journey::new(d.position, route),
            home: source,
            flag: n,
            count: 0,
            back: false,
            surveying: false,
        });
        Ok(())
    }
    pub(super) fn move_parties(&mut self, net: &mut Network, l: &mut Logistics) {
        let w = net.base.world;
        self.parties.retain_mut(|p| {
            if !p.trip.walk(w, 16) {
                return true;
            }
            let at = p.trip.at;
            let home = l.store(p.home);
            if p.back && at == home.position {
                l.store_mut(p.home).stock.workers[21] += 1;
                return false;
            }
            if p.surveying {
                let resource = net.queries().resource(at);
                let deposit = resource & 0xf8;
                if net.queries().object(at) == 0 {
                    let sign = match (deposit, resource & 7) {
                        (_, 0) => 5,
                        (0x48, _) => 0,
                        (0x50, _) => 1,
                        (0x40, _) => 2,
                        (0x58, _) => 3,
                        (0x20, _) => 4,
                        _ => 5,
                    };
                    if sign < 5 && self.found.insert(deposit) {
                        self.signals += 1
                    }
                    self.domain.signs.insert(at, sign);
                }
                p.surveying = false;
                p.count += 1;
            }
            if p.count < 15 && !p.back {
                let mut options: Vec<_> = fields::nearby(w, p.flag, 12)
                    .filter(|&n| {
                        !self.domain.signs.contains_key(&n)
                            && net.queries().object(n) == 0
                            && net.queries().terrain(n).any_walk()
                            && !net.queries().has_road(n)
                    })
                    .take(20)
                    .collect();
                options.sort_by_key(|&n| territory::distance(w, at, n));
                if let Some(steps) = options
                    .into_iter()
                    .find_map(|n| path(net, at, n, 24, false))
                {
                    p.trip.route = steps;
                    p.trip.wait = 16;
                    p.surveying = true;
                    return true;
                }
            }
            p.back = true;
            if at == p.flag {
                if let Some(mut r) = net.flag_at(at).and_then(|id| road_path(net, id, p.home)) {
                    r.push_back(home.position);
                    p.trip.route = r;
                    return true;
                }
            }
            if let Some(route) = path(net, at, p.flag, 24, false) {
                p.trip.route = route
            }
            p.trip.wait = 32;
            true
        });
    }
}
