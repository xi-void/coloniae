//! Gold's Landkarte samples the rectangular node sheet, independently of
//! the stagger and elevation used to paint the landscape.
use super::settings::{Part, Window};
use super::*;
use crate::assets::Graphics;
use crate::world::{Layer, World};
use std::cell::RefCell;

const UNSEEN: u8 = 160;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Control {
    Ownership,
    Buildings,
    Roads,
    Zoom,
}

pub(super) enum Action {
    Toggle,
    Jump(Point),
}

#[derive(Default)]
pub(super) struct Minimap {
    normal: Point,
    pub region: Option<Rect>,
    zoomed: bool,
    resized: bool,
    hide_owners: bool,
    hide_buildings: bool,
    hide_roads: bool,
    pub action: Option<Action>,
    cache: RefCell<Picture>,
}

#[derive(Default)]
struct Picture {
    pixels: Vec<u8>,
    tick: u64,
    row: i32,
    remaining: i32,
}

impl Interface {
    pub(super) fn toggle_map(&mut self, run: &Replay) {
        if !self
            .desktop
            .stack
            .iter()
            .any(|pane| pane.settings().is_some_and(|win| win.view == View::Map))
        {
            self.desktop.minimap = Minimap::new(run.world());
        }
        self.desktop.toggle(View::Map, &self.art);
    }
}

impl Minimap {
    fn new(world: &World) -> Self {
        let (w, h) = if world.width() < 144 {
            (144, 144)
        } else {
            (world.width(), world.height())
        };
        Self {
            normal: (w + 38, h + 88),
            ..Self::default()
        }
    }

    pub fn size(&self) -> Point {
        if self.zoomed {
            (262, 312)
        } else {
            self.normal
        }
    }

    pub fn area(&self, win: &Window) -> Rect {
        // EV_SIZE uses 87 rather than the constructor's 88. This also
        // applies after returning to the original size.
        win.rect(
            19,
            29,
            win.area.2 - 38,
            win.height - 88 + i32::from(self.resized),
        )
    }

    pub fn buttons(win: &Window, mut add: impl FnMut(Part, Rect, u8, usize)) {
        use Control::*;
        for (control, x, icon) in [
            (Ownership, 19, 67),
            (Buildings, 55, 68),
            (Roads, 91, 69),
            (Zoom, win.area.2 - 55, 90),
        ] {
            add(
                Part::MapButton(control),
                win.rect(x, win.height - 52, 36, 36),
                icon,
                0,
            );
        }
    }

    pub(super) fn selected(&self, control: Control) -> bool {
        match control {
            Control::Ownership => self.hide_owners,
            Control::Buildings => self.hide_buildings,
            Control::Roads => self.hide_roads,
            Control::Zoom => self.zoomed,
        }
    }

    pub fn press(&mut self, control: Control, win: &mut Window, size: Resolution) {
        use Control::*;
        match control {
            Ownership => self.hide_owners ^= true,
            Buildings => self.hide_buildings ^= true,
            Roads => self.hide_roads ^= true,
            Zoom => {
                self.zoomed ^= true;
                self.resized = true;
                let (w, h) = self.size();
                win.area = Rect(win.area.0.min(size.w - w), win.area.1.min(size.h - h), w, h);
                win.height = h;
            }
        }
        self.invalidate();
    }

    pub fn roll(&mut self) {
        self.resized = true;
        self.invalidate();
    }

    pub fn invalidate(&self) {
        self.cache.borrow_mut().pixels.clear();
    }

    pub fn node(world: &World, area: Rect, (x, y): Point) -> Node {
        Node {
            x: (x - area.0) * world.width() / area.2,
            y: (y - area.1) * world.height() / area.3,
        }
    }

    pub fn marker(world: &World, area: Rect, center: Node) -> Point {
        let n = world.wrap(center);
        (
            area.0 + n.x * area.2 / world.width(),
            area.1 + n.y * area.3 / world.height(),
        )
    }

    // Scale each axis independently, like the underlying rectangular node
    // sheet. A full-period axis has no seam in the middle of the picture.
    fn footprint(world: &World, area: Rect, center: Node, camera: Camera) -> Rect {
        use crate::render::camera::{STEP_X, STEP_Y};
        let (cx, cy) = Self::marker(world, area, center);
        let axis = |start: i32, pixels: i32, pos: i32, screen: i32, period: i32| {
            let period = camera.zoom().scale(period);
            let len = ((pixels * screen + period / 2) / period).clamp(1, pixels);
            (if len == pixels { start } else { pos - len / 2 }, len)
        };
        let (x, w) = axis(area.0, area.2, cx, camera.size.w, world.width() * STEP_X);
        let (y, h) = axis(area.1, area.3, cy, camera.size.h, world.height() * STEP_Y);
        Rect(x, y, w, h)
    }

    pub fn outline(dst: &mut Surface, area: Rect, run: &Replay, camera: Camera, color: u8) {
        let center = camera.selected(run.world(), run.network());
        let Rect(x, y, w, h) = Self::footprint(run.world(), area, center, camera);
        let stride = dst.stride();
        let mut dot = |x: i32, y: i32| {
            let px = area.0 + (x - area.0).rem_euclid(area.2);
            let py = area.1 + (y - area.1).rem_euclid(area.3);
            let i = py as usize * stride + px as usize;
            dst.cover_solid(i, 1);
            dst[i] = color;
        };
        for u in x..x + w {
            dot(u, y);
            dot(u, y + h - 1);
        }
        for v in y..y + h {
            dot(x, v);
            dot(x + w - 1, v);
        }
    }

    /// Cache only indexed map pixels. The camera, cursor and palette can
    /// change without resampling terrain or touching the simulation.
    pub fn draw(&self, dst: &mut Surface, area: Rect, run: &Replay, gfx: &Graphics) {
        let mut picture = self.cache.borrow_mut();
        let Rect(x, y, w, h) = area;
        let tick = run.simulation().ticks();
        let rows = picture.refresh(w, h, tick);
        if !rows.is_empty() {
            let net = run.network();
            let world = run.world();
            let q = net.queries();
            let campaign = run.campaign();
            let rivals: Vec<_> = campaign
                .into_iter()
                .flat_map(|c| c.rival_views())
                .map(|(top, _)| top)
                .collect();
            for sy in rows {
                for sx in 0..w {
                    let n = if let Some(Rect(x0, y0, cols, rows)) = self.region {
                        world.wrap(Node {
                            x: x0 + sx * cols / w,
                            y: y0 + sy * rows / h,
                        })
                    } else {
                        Self::node(world, area, (x + sx, y + sy))
                    };
                    let pixel = &mut picture.pixels[(sy * w + sx) as usize];
                    // No display switch bypasses exploration. Gold keeps
                    // discovered nodes visible after the observer moves on.
                    if campaign.is_some_and(|c| !c.seen(n)) {
                        *pixel = UNSEEN;
                        continue;
                    }
                    let local = q.object(n);
                    let object = rivals
                        .iter()
                        .find_map(|top| top.objects.get(&n).copied())
                        .unwrap_or(local);
                    if !self.hide_buildings && object & 0xc000 == 0x4000 {
                        *pixel = 255;
                    } else if !self.hide_roads
                        && (q.has_road(n) || rivals.iter().any(|top| top.has_road(n)))
                    {
                        *pixel = 37;
                    } else if let Some(owner) = q
                        .owner(n)
                        .filter(|_| !self.hide_owners && (sx + sy) & 1 != 0)
                    {
                        *pixel = 128 + 4 * campaign.map_or(owner, |c| c.color_slot(owner));
                    } else {
                        *pixel = gfx.map_color(
                            world.get(Layer::Right, n) & 63,
                            crate::render::terrain_light(world, net.grades(), n),
                            object,
                        );
                    }
                }
            }
        }
        let stride = dst.stride();
        for (row, src) in picture.pixels.chunks_exact(w as usize).enumerate() {
            let offset = (y as usize + row) * stride + x as usize;
            dst.cover(offset, src.len());
            dst[offset..offset + src.len()].copy_from_slice(src);
            if let Some(t) = &dst.trace {
                dst.tag(t.ui(), offset, src.len(), false);
            }
        }
    }
}

impl Picture {
    // MINIMAP::Step refreshes four rows per desktop idle pass. Finish a
    // pending sweep on pause, then reuse it until another simulation step.
    fn refresh(&mut self, w: i32, h: i32, tick: u64) -> std::ops::Range<i32> {
        let len = (w * h) as usize;
        let previous = std::mem::replace(&mut self.tick, tick);
        if self.pixels.len() != len || tick < previous {
            self.pixels.resize(len, UNSEEN);
            self.row = 0;
            self.remaining = 0;
            return 0..h;
        }
        if tick != previous {
            self.remaining = h;
        }
        let start = self.row;
        let count = self.remaining.min(4).min(h - start);
        self.remaining -= count;
        self.row = (start + count) % h;
        start..start + count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::Map,
        logistics::{campaign::FreeConfig, GoldStart, Stock},
    };
    use std::path::PathBuf;

    #[test]
    fn rectangular_projection_samples_floor_and_wraps_the_view() {
        for (w, h, size) in [
            (96, 160, (182, 232)),
            (192, 96, (230, 184)),
            (256, 256, (294, 344)),
        ] {
            let world = World::new(w, h).unwrap();
            let map = Minimap::new(&world);
            assert_eq!(map.size(), size);
            for (width, height) in [(size.0 - 38, size.1 - 88), (224, 225)] {
                let area = Rect(43, 61, width, height);
                for (x, y) in [
                    (0, 0),
                    (1, height - 1),
                    (width - 1, 0),
                    (width - 1, height - 1),
                    (55, 79),
                ] {
                    let n = Minimap::node(&world, area, (43 + x, 61 + y));
                    assert_eq!(
                        n,
                        Node {
                            x: x * i32::from(w) / width,
                            y: y * i32::from(h) / height
                        }
                    );
                    assert_eq!(world.wrap(n), n);
                }
                let corner = Node { x: -1, y: -1 };
                let pos = Minimap::marker(&world, area, corner);
                assert!(area.contains(pos));
                assert_eq!(pos, Minimap::marker(&world, area, world.wrap(corner)));
                assert_eq!(
                    Minimap::marker(
                        &world,
                        area,
                        Node {
                            x: w.into(),
                            y: h.into()
                        }
                    ),
                    (43, 61)
                );
            }
        }
    }

    #[test]
    fn viewport_follows_resolution_zoom_seams_and_complete_periods() {
        use crate::render::Zoom;
        let area = Rect(43, 61, 192, 96);
        let w = World::new(192, 96).unwrap();
        for size in Resolution::ALL {
            for z in Zoom::ALL {
                let c = Camera::at(&w, Node::default())
                    .with_resolution(size)
                    .with_zoom(z);
                let r = Minimap::footprint(&w, area, Node::default(), c);
                let span = |n: i32, step: i32, limit| {
                    ((n as f64 * 100. / f64::from(u16::from(z)) / f64::from(step)).round() as i32)
                        .min(limit)
                };
                assert_eq!((r.2, r.3), (span(size.w, 56, 192), span(size.h, 28, 96)));
                assert_eq!(r.0 + r.2 / 2, area.0);
                assert_eq!(r.1, if r.3 == 96 { area.1 } else { area.1 - r.3 / 2 });
                let tiny = World::new(8, 8).unwrap();
                if z == Zoom::ALL[0] {
                    assert!(Minimap::footprint(&tiny, area, Node::default(), c) == area);
                }
            }
        }
    }

    #[test]
    fn updates_are_bounded_and_stop_once_the_last_tick_is_painted() {
        let mut picture = Picture::default();
        for (w, h) in [(256, 256), (224, 225), (144, 145)] {
            assert_eq!(picture.refresh(w, h, 12), 0..h);
            assert!(picture.refresh(w, h, 12).is_empty());
            assert_eq!(picture.refresh(w, h, 13), 0..4);
            let mut rows = vec![0; h as usize];
            for _ in 0..h {
                let next = picture.refresh(w, h, 14);
                assert!(next.len() <= 4);
                for y in next {
                    rows[y as usize] += 1;
                }
            }
            assert!(rows.iter().all(|&count| count == 1));
            assert!(picture.refresh(w, h, 14).is_empty());
            assert_eq!(picture.refresh(w, h, 1), 0..h);
        }
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn minimap_relights_graded_terrain_across_the_seam() {
        use crate::logistics::Logistics;
        use crate::world::{Ground, WorldRules};

        let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let gfx = Graphics::load(&root, 0).unwrap();
        let mut world = World::new(32, 32).unwrap();
        world.plane_mut(Layer::Light).fill(64);
        world.plane_mut(Layer::Right)[0] = 14;
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let stock = GoldStart::load(&root, Stock::Normal).unwrap();
        let (mut net, economy) =
            Logistics::found(&mut world, &rules, Node { x: 16, y: 16 }, stock).unwrap();
        // Raising the west neighbor by four lowers the center's light by 24.
        net.survey(Node { x: 31, y: 0 }, 4);
        let run = Replay::prepared(net, economy, 1234);
        let map = Minimap::new(run.world());
        let mut dst = Surface::world(Resolution::VGA, Some(crate::assets::visual::shadow()));
        dst.ink.fill(0xff123456);
        map.draw(&mut dst, Rect(0, 0, 144, 144), &run, &gfx);
        assert_eq!(dst.ink[143 * dst.stride() + 143], 0);
        assert_eq!(dst.ink[144], 0xff123456);
        let mut scaled = Surface::layer(Resolution::VGA);
        map.draw(&mut scaled, Rect(0, 0, 144, 144), &run, &gfx);
        assert_eq!(scaled.coverage[143 * scaled.stride() + 143], 1);
        assert_eq!(scaled.coverage[144], 0);
        assert_ne!(gfx.map_color(14, 40, 0), gfx.map_color(14, 64, 0));
        assert_eq!(dst[0], gfx.map_color(14, 40, 0));
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn installed_swatches_and_marker_cover_all_terrain_sets() {
        let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        for set in 0..3 {
            let g = Graphics::load(&root, set).unwrap();
            let marker = g.shape(23).unwrap();
            assert_eq!(marker.spans.iter().map(|s| s.len).sum::<usize>(), 76);
            for light in [0u8, 64, 127, 255] {
                assert_eq!(g.map_color(5, light, 0), 61);
                assert_eq!(g.map_color(16, light, 0), 57);
                assert_eq!(
                    g.map_color(14, light, 0),
                    g.shades[usize::from(light) * 256 + 236]
                );
                assert_eq!(g.map_color(5, light, 0xc430), 41);
                for object in [0xc420, 0xc438, 0xc4f0] {
                    assert_eq!(g.map_color(5, light, object), 61);
                }
            }
        }
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn exploration_and_layers_mask_rival_headquarters_and_entrance() {
        let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let file = "DATA/MAPS4/KARTE01.WLD";
        for explore in [true, false] {
            let mut cfg = FreeConfig::default();
            cfg.reset_roster(4);
            cfg.toggle(2); // Preserve player three's color across a vacant slot.
            cfg.explore = explore;
            let mut map = Map::load(&root.join(file)).unwrap();
            let gfx = Graphics::load(&root, map.set).unwrap();
            let run = Replay::mission(
                &mut map.world,
                gfx.rules(),
                cfg.mission(&root, file).unwrap(),
                GoldStart::load(&root, Stock::Normal).unwrap(),
                1234,
            )
            .unwrap();
            let c = run.campaign().unwrap();
            let foe = c.opponents().last().unwrap().depot().position;
            let gate = run.world().neighbour(foe, Direction::SouthEast);
            let mut overview = Minimap::new(run.world());
            let mut dst = Surface::new(Resolution::VGA, 0);
            let w = run.world().width();
            let h = run.world().height();
            let area = Rect(0, 0, w, h);
            let at = |n: Node| (n.y * dst.size.w + n.x) as usize;
            let (house, entrance) = (at(foe), at(gate));
            let home = at(run.logistics().unwrap().depot().position);
            for filters in 0..8 {
                overview.hide_buildings = filters & 1 != 0;
                overview.hide_roads = filters & 2 != 0;
                overview.hide_owners = filters & 4 != 0;
                overview.invalidate();
                overview.draw(&mut dst, area, &run, &gfx);
                if !overview.hide_buildings {
                    assert_eq!(dst[home], 255);
                }
                let mut owner_pixels = 0;
                for y in 0..h {
                    for x in 0..w {
                        let n = Node { x, y };
                        let px = dst[(y * dst.size.w + x) as usize];
                        if !c.seen(n) {
                            assert_eq!(px, UNSEEN, "{n:?} {filters}");
                        } else if (x + y) & 1 == 1
                            && run.network().queries().owner(n) == Some(2)
                            && n != foe
                            && n != gate
                        {
                            if !overview.hide_owners {
                                assert_eq!(px, 140);
                            }
                            owner_pixels += 1;
                        }
                    }
                }
                if explore {
                    assert_eq!((dst[house], dst[entrance]), (UNSEEN, UNSEEN));
                } else {
                    assert!(owner_pixels > 0);
                    if !overview.hide_buildings {
                        assert_eq!(dst[house], 255);
                    } else if !overview.hide_roads {
                        assert_eq!(dst[house], 37);
                    }
                    if !overview.hide_roads {
                        assert_eq!(dst[entrance], 37);
                    }
                }
            }
        }
    }
}
