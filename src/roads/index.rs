//! Compact, derived adjacency for routing. Never index by a persistent ID:
//! IDs grow after every rebuild and can be sparse in a restored game.
use super::{routing::Water, FlagId, Kind, Load, RoadId, Segment, Topology};
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Default, Debug)]
pub(super) struct Index(OnceLock<Graph>);

// Clones (including checkpoints and speculative AI views) start cold.
impl Clone for Index {
    fn clone(&self) -> Self {
        Self::default()
    }
}
impl PartialEq for Index {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Index {}

#[derive(Clone, Copy, Debug)]
pub(super) struct Edge {
    pub road: RoadId,
    pub next: usize,
    pub steps: u32,
    pub kind: Kind,
}

#[derive(Debug)]
pub(super) struct Vertex {
    pub flag: FlagId,
    pub exits: [Option<Edge>; 6],
}

#[derive(Default, Debug)]
pub(super) struct Graph {
    pub slots: BTreeMap<FlagId, usize>,
    pub nodes: Vec<Vertex>,
    vacant: Vec<usize>,
    components: [OnceLock<Vec<usize>>; 3],
}

impl Topology {
    pub(super) fn graph(&self) -> &Graph {
        self.index.0.get_or_init(|| {
            let mut graph = Graph::default();
            for &id in self.flags.keys() {
                graph.add(id);
            }
            for (&id, road) in &self.roads {
                graph.connect(id, road);
            }
            graph
        })
    }
}

impl Index {
    pub(super) fn active(&mut self) -> Option<&mut Graph> {
        self.0.get_mut()
    }
}

impl Graph {
    pub(super) fn add(&mut self, flag: FlagId) {
        let i = self.vacant.pop().unwrap_or(self.nodes.len());
        self.slots.insert(flag, i);
        let node = Vertex {
            flag,
            exits: [None; 6],
        };
        if i == self.nodes.len() {
            self.nodes.push(node);
        } else {
            self.nodes[i] = node;
        }
        for labels in &mut self.components {
            if let Some(labels) = labels.get_mut() {
                if i == labels.len() {
                    labels.push(i);
                } else {
                    labels[i] = i;
                }
            }
        }
    }

    pub(super) fn remove(&mut self, flag: FlagId) {
        let i = self.slots.remove(&flag).unwrap();
        debug_assert!(self.nodes[i].exits.iter().all(Option::is_none));
        self.vacant.push(i);
    }

    pub(super) fn connect(&mut self, id: RoadId, road: &Segment) {
        for (f, d) in road.ends() {
            let i = self.slots[&f];
            let next = self.slots[&road.other(f).unwrap()];
            self.nodes[i].exits[d as usize] = Some(Edge {
                road: id,
                next,
                steps: road.steps.len() as u32,
                kind: road.kind,
            });
        }
        self.invalidate(road.kind);
    }

    pub(super) fn disconnect(&mut self, road: &Segment) {
        for (f, d) in road.ends() {
            self.nodes[self.slots[&f]].exits[d as usize] = None;
        }
        self.invalidate(road.kind);
    }

    fn invalidate(&mut self, kind: Kind) {
        if kind == Kind::Land {
            self.components[Water::Exclude as usize].take();
        }
        self.components[Water::Planned as usize].take();
        self.service_changed();
    }

    pub(super) fn service_changed(&mut self) {
        self.components[Water::Staffed as usize].take();
    }

    // A cut can separate far-away endpoints. Rebuild only the affected
    // mode on demand. Only the economy view changes on boat deployment.
    pub(super) fn component(&self, flag: FlagId, water: Water, load: &Load) -> usize {
        let labels = self.components[water as usize].get_or_init(|| {
            let mut labels = vec![usize::MAX; self.nodes.len()];
            let mut stack = Vec::new();
            for root in 0..self.nodes.len() {
                if labels[root] != usize::MAX {
                    continue;
                }
                labels[root] = root;
                stack.push(root);
                while let Some(i) = stack.pop() {
                    for edge in self.nodes[i].exits.iter().flatten() {
                        if (edge.kind == Kind::Land || water.permits(edge.road, load))
                            && labels[edge.next] == usize::MAX
                        {
                            labels[edge.next] = root;
                            stack.push(edge.next);
                        }
                    }
                }
            }
            labels
        });
        labels[self.slots[&flag]]
    }
}
