use super::Resolution;
use crate::roads::Network;
use crate::world::{Node, World};
use serde::{Deserialize, Serialize};

pub(super) const STEP_X: i32 = 56;
pub(super) const STEP_Y: i32 = 28;
pub(super) const HEIGHT_SCALE: i32 = 5;

// Sixth-pixels represent every inverse scale exactly, including 4/3 and 2/3.
// Only rasterization snaps to a whole output pixel. Never feed that rounding
// back into a pan, a zoom anchor or the next camera centre.
const UNIT: i32 = 6;
type Point = (i32, i32);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(try_from = "u16", into = "u16")]
pub struct Zoom(u16);

impl Zoom {
    pub const ALL: [Self; 6] = [
        Self(25),
        Self(50),
        Self(75),
        Self(100),
        Self(150),
        Self(200),
    ];
    pub const ORIGINAL: Self = Self(100);

    pub fn step(self, inward: bool) -> Self {
        let i = Self::ALL.iter().position(|&z| z == self).unwrap();
        Self::ALL[if inward {
            (i + 1).min(Self::ALL.len() - 1)
        } else {
            i.saturating_sub(1)
        }]
    }

    pub(crate) fn level(self) -> usize {
        Self::ALL.iter().position(|&z| z == self).unwrap()
    }
    pub(super) fn quarters(self) -> i32 {
        i32::from(self.0) / 25
    }
    fn pitch(self) -> i32 {
        4 * UNIT / self.quarters()
    }
    pub(super) fn scale(self, v: i32) -> i32 {
        (v * self.quarters() + 2).div_euclid(4)
    }
}

impl Default for Zoom {
    fn default() -> Self {
        Self::ORIGINAL
    }
}
impl TryFrom<u16> for Zoom {
    type Error = &'static str;
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        Self::ALL
            .into_iter()
            .find(|z| z.0 == value)
            .ok_or("unsupported camera zoom percentage")
    }
}
impl From<Zoom> for u16 {
    fn from(value: Zoom) -> Self {
        value.0
    }
}

/// Raster coordinates are relative to a native-pixel origin. Keep the
/// sampling lattice attached to the map while scrolling. Map periods are
/// multiples of four, so every wrapped copy has the same sampling phase.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) struct Grid {
    pub zoom: Zoom,
    pub bias: Point,
}

impl Grid {
    pub fn pixel(self, (x, y): Point) -> Point {
        (
            self.zoom.scale(x) - self.bias.0,
            self.zoom.scale(y) - self.bias.1,
        )
    }
    pub fn source(self, (x, y): Point) -> Point {
        let q = self.zoom.quarters();
        (
            ((x + self.bias.0) * 4).div_euclid(q),
            ((y + self.bias.1) * 4).div_euclid(q),
        )
    }
    pub fn extent(self, size: Resolution) -> Point {
        self.source((size.w, size.h))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Camera {
    pub(crate) size: Resolution,
    x: i32,
    y: i32,
    zoom: Zoom,
}

impl Camera {
    pub fn at(world: &World, node: Node) -> Self {
        let (x, y) = project(world, world.wrap(node));
        let mut c = Self {
            x: x * UNIT,
            y: y * UNIT,
            size: Default::default(),
            zoom: Zoom::default(),
        };
        c.pan(world, 0, 0);
        c
    }

    pub fn with_resolution(mut self, size: Resolution) -> Self {
        self.size = size;
        self
    }
    pub fn resolution(self) -> Resolution {
        self.size
    }
    pub fn zoom(self) -> Zoom {
        self.zoom
    }
    pub fn with_zoom(mut self, zoom: Zoom) -> Self {
        self.zoom = zoom;
        self
    }
    pub fn zoom_at(&mut self, world: &World, zoom: Zoom, anchor: Point) {
        let (x, y) = self.size.center();
        let delta = self.zoom.pitch() - zoom.pitch();
        self.translate(world, anchor.0 - x, anchor.1 - y, delta);
        self.zoom = zoom;
    }

    pub fn at_site(world: &World, net: &Network, node: Node) -> Self {
        let mut c = Self::at(world, node);
        let dy = i32::from(world.elevation(node)) - i32::from(net.queries().elevation(node));
        c.pan(world, 0, dy * HEIGHT_SCALE);
        c
    }
    /// Pan in native map pixels (e.g. Gold's half-cell goto displacement).
    pub fn pan(&mut self, world: &World, dx: i32, dy: i32) {
        self.translate(world, dx, dy, UNIT);
    }
    pub fn pan_screen(&mut self, world: &World, dx: i32, dy: i32) {
        self.translate(world, dx, dy, self.zoom.pitch());
    }
    fn translate(&mut self, world: &World, dx: i32, dy: i32, pitch: i32) {
        let shift = |v, d, period: i32| {
            (i64::from(v) + i64::from(d) * i64::from(pitch)).rem_euclid(i64::from(period * UNIT))
                as i32
        };
        self.x = shift(self.x, dx, world.width() * STEP_X);
        self.y = shift(self.y, dy, world.height() * STEP_Y);
    }

    fn top_left(self) -> Point {
        let step = self.zoom.pitch();
        let snap = |p| (p + step / 2) / step;
        (
            snap(self.x) - self.size.w / 2,
            snap(self.y) - self.size.h / 2,
        )
    }

    pub(super) fn viewport(self) -> (Point, Grid) {
        let (x, y) = self.top_left();
        if self.zoom == Zoom::ORIGINAL {
            return ((x, y), Grid::default());
        }
        let q = self.zoom.quarters();
        (
            (x.div_euclid(q) * 4, y.div_euclid(q) * 4),
            Grid {
                zoom: self.zoom,
                bias: (x.rem_euclid(q), y.rem_euclid(q)),
            },
        )
    }

    pub(super) fn scroll_from(self, old: Self, w: &World) -> Point {
        debug_assert_eq!(old.zoom, self.zoom);
        let (x, y) = self.top_left();
        let (ox, oy) = old.top_left();
        (
            shortest(ox - x, self.zoom.scale(w.width() * STEP_X)),
            shortest(oy - y, self.zoom.scale(w.height() * STEP_Y)),
        )
    }

    /// The original MAPPOS::NearestNode scans 20 rows by three columns.
    pub fn center_node(self, world: &World) -> Node {
        self.nearest(world, |n| world.elevation(n))
    }
    pub fn selected(self, world: &World, net: &Network) -> Node {
        self.nearest(world, |n| net.queries().elevation(n))
    }
    pub fn pick(self, world: &World, net: &Network, (x, y): Point) -> Node {
        let mut view = self;
        view.pan_screen(world, x - self.size.w / 2, y - self.size.h / 2);
        view.selected(world, net)
    }

    // Closest unscaled copy. Sprite offsets, trajectories and interpolation
    // are applied here, before a single raster transform at the destination.
    pub(super) fn local(self, world: &World, net: &Network, n: Node) -> Point {
        let ((x, y), grid) = self.viewport();
        let (cx, cy) = grid.source(self.size.center());
        let (px, _) = project(world, n);
        let py = n.y * STEP_Y - i32::from(net.queries().elevation(n)) * HEIGHT_SCALE;
        (
            cx + shortest(px - x - cx, world.width() * STEP_X),
            cy + shortest(py - y - cy, world.height() * STEP_Y),
        )
    }
    pub fn screen(self, world: &World, net: &Network, n: Node) -> Point {
        self.viewport().1.pixel(self.local(world, net, n))
    }

    // The nearest copies of two neighbours can be a map apart. Take
    // the midpoint along the actual edge before repeating the marker.
    pub(super) fn road_midpoint(world: &World, (x, y): Point, (u, v): Point) -> Point {
        (
            (2 * x + shortest(u - x, world.width() * STEP_X)) / 2,
            (2 * y + shortest(v - y, world.height() * STEP_Y)) / 2,
        )
    }

    pub(super) fn relative(self, world: &World, (x, y): Point) -> Point {
        (
            shortest(x, self.zoom.scale(world.width() * STEP_X)),
            shortest(y, self.zoom.scale(world.height() * STEP_Y)),
        )
    }

    pub(super) fn nearest(self, world: &World, height: impl Fn(Node) -> u8) -> Node {
        let x0 = (self.x + UNIT / 2) / UNIT;
        let y0 = (self.y + UNIT / 2) / UNIT;
        let col = (x0 - STEP_X / 2).div_euclid(STEP_X);
        let row = (y0 - STEP_Y / 2).div_euclid(STEP_Y);
        let mut best = Node::default();
        let mut distance = i64::MAX;
        for y in row..row + 20 {
            for x in col..col + 3 {
                let n = Node { x, y };
                let (px, _) = project(world, n);
                let py = n.y * STEP_Y - i32::from(height(n)) * HEIGHT_SCALE;
                let dx = i64::from(shortest(self.x - UNIT * px, UNIT * world.width() * STEP_X));
                let dy = i64::from(shortest(self.y - UNIT * py, UNIT * world.height() * STEP_Y));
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

fn shortest(d: i32, period: i32) -> i32 {
    (d + period / 2).rem_euclid(period) - period / 2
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
    fn road_join_follows_the_short_edge_across_opposite_copies() {
        use crate::world::{Ground, WorldRules};
        let w = World::new(64, 64).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let net = Network::new(&w, &rules);
        let camera = Camera::at(&w, Node::default())
            .with_resolution(Resolution::full_hd_fixture())
            .with_zoom(Zoom::ALL[0]);
        let local = |x, y| camera.local(&w, &net, Node { x, y });
        let (x, y) = local(31, 0);
        assert_eq!(Camera::road_midpoint(&w, (x, y), local(32, 0)), (x + 28, y));
        let (x, y) = local(0, 31);
        assert_eq!(
            Camera::road_midpoint(&w, (x, y), local(1, 32)),
            (x + 14, y + 14)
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

#[test]
fn exact_anchors_and_wrapped_raised_nodes_at_every_scale() {
    use crate::world::{Ground, Layer, WorldRules};
    let mut world = World::new(64, 64).unwrap();
    world.plane_mut(Layer::Height)[0] = 4;
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let net = Network::new(&world, &rules);
    let anchor = (107, 89);
    for size in Resolution::ALL {
        let base = Camera::at(&world, Node { x: 63, y: 63 }).with_resolution(size);
        for z in Zoom::ALL {
            let mut c = base.with_zoom(z);
            c.pan_screen(&world, -15, 21);
            for n in [Node::default(), Node { x: 63, y: 63 }, Node { x: 0, y: 63 }] {
                let p = c.screen(&world, &net, n);
                assert_eq!(c.pick(&world, &net, p), n);
                let copy = (p.0 + z.scale(64 * 56), p.1 - z.scale(64 * 28));
                assert_eq!(c.pick(&world, &net, copy), n);
            }
            let start = c;
            let position = |mut view: Camera| {
                let (x, y) = size.center();
                view.pan_screen(&world, anchor.0 - x, anchor.1 - y);
                (view.x, view.y)
            };
            for _ in 0..100 {
                for next in Zoom::ALL {
                    c.zoom_at(&world, next, anchor);
                    assert_eq!(position(c), position(start));
                }
                c.zoom_at(&world, z, anchor);
                assert_eq!(start, c);
            }
        }
    }
}
