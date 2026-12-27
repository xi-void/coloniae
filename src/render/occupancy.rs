//! A negative filter for sparse overlays. All lookups use wrapped nodes.
//! Collisions only send more nodes through the ordinary ordered queries.
use super::Node;

pub(super) const ROAD: u8 = 1;
pub(super) const EDGE: u8 = 2;
pub(super) const OBJECT: u8 = 4;
pub(super) const SITE: u8 = 8;
pub(super) const WORKER: u8 = 16;

#[derive(Default)]
pub(super) struct Candidates {
    cells: Vec<u8>,
    pitch: usize,
    budget: usize,
    always: u8,
}

impl Candidates {
    pub fn reset(&mut self, width: i32, views: usize) {
        self.pitch = width as usize;
        self.budget = views;
        self.always = 0;
        self.cells
            .resize((views * 2).next_power_of_two().min(65536), 0);
        self.cells.fill(0);
    }

    fn index(&self, n: Node) -> usize {
        (n.y as usize * self.pitch + n.x as usize) & (self.cells.len() - 1)
    }

    // Don't scan an entire empire to answer a close-up query. On overflow
    // use the ordinary path for every node of the affected class.
    pub fn mark(&mut self, bits: u8, nodes: impl IntoIterator<Item = Node>) {
        let nodes = nodes.into_iter();
        if nodes.size_hint().0 > self.budget {
            self.always |= bits;
            return;
        }
        for n in nodes {
            if self.budget == 0 {
                self.always |= bits;
                return;
            }
            self.budget -= 1;
            let i = self.index(n);
            self.cells[i] |= bits;
        }
    }

    pub fn at(&self, n: Node) -> u8 {
        self.always | self.cells[self.index(n)]
    }

    #[cfg(test)]
    pub fn capacity(&self) -> usize {
        self.cells.capacity()
    }
}

#[test]
fn collisions_and_exhaustion_cannot_hide_a_query() {
    let a = Node::default();
    let b = Node { x: 0, y: 1 };
    let c = Node { x: 1, y: 1 };
    let mut m = Candidates::default();
    m.reset(16, 2);
    m.mark(SITE, [a]);
    m.mark(ROAD, [b]);
    assert_eq!(m.at(b), SITE | ROAD);
    assert_eq!(m.at(c), 0);
    m.mark(OBJECT, [a, b, c]);
    assert_eq!(m.at(c), OBJECT);
    m.reset(16, 2);
    assert_eq!(m.at(b), 0);
}
