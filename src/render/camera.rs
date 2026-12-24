use crate::roads::Network;
use crate::world::{Node, World};

pub(super) const STEP_X: i32 = 56;
pub(super) const STEP_Y: i32 = 28;
pub(super) const HEIGHT_SCALE: i32 = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Camera {
    pub(crate) size: super::Resolution,
    pub(super) x: i32,
    pub(super) y: i32,
}

impl Camera {
    pub fn at(world: &World, node: Node) -> Self {
        let (x, y) = project(world, world.wrap(node));
        let mut c = Self {
            x,
            y,
            size: Default::default(),
        };
        c.pan(world, 0, 0);
        c
    }

    pub fn with_resolution(mut self, size: super::Resolution) -> Self {
        self.size = size;
        self
    }
    pub fn resolution(self) -> super::Resolution {
        self.size
    }
    pub fn at_site(world: &World, net: &Network, node: Node) -> Self {
        let mut c = Self::at(world, node);
        let dy = i32::from(world.elevation(node)) - i32::from(net.queries().elevation(node));
        c.pan(world, 0, dy * HEIGHT_SCALE);
        c
    }
    pub fn pan(&mut self, world: &World, dx: i32, dy: i32) {
        let w = world.width() * STEP_X;
        let h = world.height() * STEP_Y;
        self.x = (self.x + dx % w).rem_euclid(w);
        self.y = (self.y + dy % h).rem_euclid(h);
    }

    /// Signed screen translation of the old view, taking the shorter wrap.
    pub(super) fn scroll_from(self, old: Self, w: &World) -> (i32, i32) {
        let delta = |d: i32, n: i32| (d + n / 2).rem_euclid(n) - n / 2;
        (
            delta(old.x - self.x, w.width() * STEP_X),
            delta(old.y - self.y, w.height() * STEP_Y),
        )
    }

    /// The original MAPPOS::NearestNode scans 20 rows by three columns.
    pub fn center_node(self, world: &World) -> Node {
        self.nearest(world, |n| world.elevation(n))
    }
    pub fn selected(self, world: &World, net: &Network) -> Node {
        self.nearest(world, |n| net.queries().elevation(n))
    }
    /// Same height-aware search as the keyboard selector, translated to the pointer.
    pub fn pick(self, world: &World, net: &Network, (x, y): (i32, i32)) -> Node {
        let mut view = self;
        view.pan(world, x - self.size.w / 2, y - self.size.h / 2);
        view.selected(world, net)
    }

    pub fn screen(self, world: &World, net: &Network, n: Node) -> (i32, i32) {
        let (dx, dy) = self.scroll_from(Self::at_site(world, net, n), world);
        (dx + self.size.w / 2, dy + self.size.h / 2)
    }

    pub(super) fn nearest(self, world: &World, height: impl Fn(Node) -> u8) -> Node {
        let col = (self.x - STEP_X / 2).div_euclid(STEP_X);
        let row = (self.y - STEP_Y / 2).div_euclid(STEP_Y);
        let mut best = Node::default();
        let mut distance = i32::MAX;
        for y in row..row + 20 {
            for x in col..col + 3 {
                let n = Node { x, y };
                let (px, _) = project(world, n);
                let py = n.y * STEP_Y - i32::from(height(n)) * HEIGHT_SCALE;
                let dx = wrapped_distance(self.x - px, world.width() * STEP_X);
                let dy = wrapped_distance(self.y - py, world.height() * STEP_Y);
                let d = dx * dx + dy * dy;
                if d < distance {
                    best = n;
                    distance = d;
                }
            }
        }
        world.wrap(best)
    }
}

fn wrapped_distance(d: i32, period: i32) -> i32 {
    let v = d.rem_euclid(period);
    v.min(period - v)
}

pub(super) fn project(world: &World, node: Node) -> (i32, i32) {
    (
        node.x * STEP_X + (1 + (node.y & 1)) * (STEP_X / 2),
        node.y * STEP_Y - i32::from(world.elevation(node)) * HEIGHT_SCALE,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Layer;
    #[test]
    fn projection_staggers_rows_and_subtracts_masked_height() {
        let mut w = World::new(32, 32).unwrap();
        assert_eq!(project(&w, Node { x: 0, y: 0 }), (28, 0));
        assert_eq!(project(&w, Node { x: 1, y: 1 }), (112, 28));
        w.plane_mut(Layer::Height)[0] = 0x82;
        assert_eq!(project(&w, Node::default()), (28, -10));
        assert_eq!(
            Camera::at(&w, Node::default()).center_node(&w),
            Node::default()
        );
    }

    #[test]
    fn pan_across_seams_keeps_node_and_pixel_periods() {
        let w = World::new(32, 64).unwrap();
        let corner = Node { x: 31, y: 63 };
        let mut c = Camera::at(&w, corner);
        assert_eq!(c.center_node(&w), corner);
        c.pan(&w, -32 * 56, 64 * 28);
        assert_eq!(c, Camera::at(&w, corner));
        c.pan(&w, 28, 28);
        assert_eq!(c.center_node(&w), Node::default());
    }
}
