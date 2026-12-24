//! Indexed terrain is cached for the current camera. Only presentation
//! receives a frame phase. Rendering never receives mutable simulation state.
mod camera;
mod interface;
pub use interface::{
    Aid, FileAction, FileDialog, FileEntry, FileMode, Interface, Interval, AUTO_SLOT, ENTRY_COUNT,
    SLOT_COUNT,
};
mod overlay;
mod raster;
mod roads;
mod settlement;
use crate::{assets::Workers, logistics::Logistics, sim::replay::Replay};

use crate::assets::{Face, FlagSprites, Graphics, Shape, Span};
use crate::roads::Network;
use crate::world::{Direction::*, Layer, Node, World};
pub use camera::Camera;
use camera::{project, HEIGHT_SCALE, STEP_X, STEP_Y};
use raster::{triangle, Clip, Vertex};

pub const WIDTH: usize = 1024;
pub const HEIGHT: usize = 768;

pub struct Renderer<'a> {
    world: &'a World,
    gfx: &'a Graphics,
    last_view: Option<Camera>,
    terrain: Vec<u8>,
    indexed: Vec<u8>,
    pixels: Vec<u32>,
    visible: Vec<(Node, [Vertex; 4])>,
    max_lift: i32,
    grades: std::collections::BTreeMap<Node, u8>,
}

impl<'a> Renderer<'a> {
    pub fn new(world: &'a World, gfx: &'a Graphics) -> Self {
        let highest = world
            .plane(Layer::Height)
            .iter()
            .map(|h| h & 127)
            .max()
            .unwrap_or(0);
        Self {
            grades: Default::default(),
            world,
            gfx,
            last_view: None,
            terrain: vec![0; WIDTH * HEIGHT],
            indexed: vec![0; WIDTH * HEIGHT],
            pixels: vec![0; WIDTH * HEIGHT],
            visible: Vec::new(),
            max_lift: i32::from(highest) * HEIGHT_SCALE,
        }
    }

    pub fn draw(&mut self, camera: Camera, phase: u8, palette_step: usize) -> &[u32] {
        self.compose(camera, phase, palette_step, None, None, None)
    }

    pub fn draw_roads(
        &mut self,
        camera: Camera,
        phase: u8,
        palette_step: usize,
        net: &Network<'_>,
        sprites: &FlagSprites,
    ) -> &[u32] {
        self.compose(
            camera,
            phase,
            palette_step,
            Some((net, sprites)),
            None,
            None,
        )
    }

    pub fn draw_settlement(
        &mut self,
        camera: Camera,
        palette_step: usize,
        run: &Replay<'_>,
        flags: &FlagSprites,
        workers: &Workers,
    ) -> &[u32] {
        self.compose(
            camera,
            run.simulation().animation(),
            palette_step,
            Some((run.network(), flags)),
            run.logistics().map(|l| (l, workers)),
            None,
        )
    }

    pub fn draw_play(
        &mut self,
        camera: Camera,
        palette_step: usize,
        run: &Replay<'_>,
        flags: &FlagSprites,
        workers: &Workers,
        ui: &Interface,
    ) -> &[u32] {
        self.compose(
            camera,
            run.simulation().animation(),
            palette_step,
            Some((run.network(), flags)),
            run.logistics().map(|l| (l, workers)),
            Some(ui),
        )
    }

    fn compose(
        &mut self,
        camera: Camera,
        phase: u8,
        palette_step: usize,
        construction: Option<(&Network<'_>, &FlagSprites)>,
        economy: Option<(&Logistics, &Workers)>,
        ui: Option<&Interface>,
    ) -> &[u32] {
        let grades = construction.map(|(net, _)| net.grades());
        if grades.map_or(!self.grades.is_empty(), |new| new != &self.grades) {
            self.grades = grades.cloned().unwrap_or_default();
            self.last_view = None;
        }
        if self.last_view != Some(camera) {
            self.paint_terrain(camera);
            self.last_view = Some(camera);
        }
        self.indexed.copy_from_slice(&self.terrain);
        if let Some((net, _)) = construction {
            for &(n, corners) in &self.visible {
                let byte = net.preview_byte(n);
                if byte != 0 {
                    let mountain = self.world.mountain_road(n) || net.mountain_surface(n);
                    roads::paint(&mut self.indexed, self.gfx, corners, byte, mountain);
                }
            }
        }
        let mut actors = std::collections::BTreeMap::new();
        if let Some((l, _)) = economy {
            for worker in l.workers() {
                actors
                    .entry(worker.node)
                    .or_insert_with(Vec::new)
                    .push(worker);
            }
        }
        for &(n, corners) in &self.visible {
            let Vertex { x, y, .. } = corners[0];
            let object = if let Some((net, sprites)) = construction {
                if let Some((l, workers)) = economy {
                    let mut paint = settlement::Painter {
                        dst: &mut self.indexed,
                        gfx: self.gfx,
                        flags: sprites,
                        phase,
                    };
                    paint.border(corners, net.queries().border_edges(n));
                    if n == l.depot().position {
                        paint.headquarters(x, y, l.depot().door_open());
                    } else if let Some(site) = l.building_at(n) {
                        paint.site(l, site, workers, x, y);
                    }
                }
                if let Some(id) = net.flag_at(n) {
                    let landing = net.flag(id).unwrap().flag.landing;
                    for shape in sprites.frames(landing, phase.wrapping_add(id.phase())) {
                        blit(&mut self.indexed, shape, x, y, &self.gfx.shadow);
                    }
                    if let Some((l, _)) = economy {
                        let mut paint = settlement::Painter {
                            dst: &mut self.indexed,
                            gfx: self.gfx,
                            flags: sprites,
                            phase,
                        };
                        for (slot, ware) in l.slots(id).iter().enumerate() {
                            if let Some(load) = ware.and_then(|id| l.ware(id)) {
                                paint.ware(x, y, slot, load.material);
                            }
                        }
                    }
                }
                net.queries().object(n)
            } else {
                self.world.object(n)
            };
            if let Some((shadow, image)) = self.gfx.scenery(object, phase) {
                for shape in [shadow, image].into_iter().flatten() {
                    blit(&mut self.indexed, shape, x, y, &self.gfx.shadow);
                }
            }
            if let Some((l, art)) = economy {
                if let Some(kind) = l.animal(n) {
                    let a = &art.animals[kind as usize];
                    let pic = if l.carcass(n) {
                        a.dead
                    } else {
                        a.walk + usize::from(phase) % a.frames
                    };
                    for slot in [a.shadow + a.shadows[0], pic] {
                        if let Some(sprite) = self.gfx.shape(1600 + slot) {
                            blit(&mut self.indexed, sprite, x, y, &self.gfx.shadow);
                        }
                    }
                }
            }
            if let (Some((net, _)), Some(_)) = (construction, ui.filter(|i| i.aid_visible())) {
                if let Some(marker) = Aid::at(net, n).and_then(|a| self.gfx.shape(a.slot())) {
                    blit(&mut self.indexed, marker, x, y, &self.gfx.shadow);
                }
            }
            if let (Some((_, flags)), Some((l, workers)), Some(here)) =
                (construction, economy, actors.get(&n))
            {
                let mut paint = settlement::Painter {
                    dst: &mut self.indexed,
                    gfx: self.gfx,
                    flags,
                    phase,
                };
                for worker in here {
                    paint.worker(construction.unwrap().0, l, worker, workers, x, y);
                }
            }
        }
        if let (Some(ui), Some((net, flags)), Some((l, _))) = (ui, construction, economy) {
            ui.draw(&mut self.indexed, self.gfx, camera, net, l, flags);
        }
        let mut colors = self.gfx.palette;
        colors[240..248].rotate_left(palette_step % 8);
        colors[248..252].rotate_left(palette_step % 4);
        for (out, &id) in self.pixels.iter_mut().zip(&self.indexed) {
            *out = colors[usize::from(id)];
        }
        &self.pixels
    }

    pub fn present(&mut self, camera: Camera, tick: u64, fps: u32) -> &[u32] {
        self.present_status(camera, tick, fps, "")
    }

    pub fn present_status(&mut self, camera: Camera, tick: u64, fps: u32, status: &str) -> &[u32] {
        let node = camera.nearest(self.world, |n| {
            self.grades
                .get(&self.world.wrap(n))
                .copied()
                .unwrap_or_else(|| self.world.elevation(n))
        });
        overlay::draw(&mut self.pixels, node, tick, fps);
        overlay::status(&mut self.pixels, status);
        &self.pixels
    }

    fn paint_terrain(&mut self, camera: Camera) {
        let delta = self
            .last_view
            .map(|old| camera.scroll_from(old, self.world));
        let exposed = scroll_terrain(&mut self.terrain, delta);
        self.visible.clear();
        let origin_x = camera.x - WIDTH as i32 / 2;
        let origin_y = camera.y - HEIGHT as i32 / 2;
        // Project unwrapped nodes so seam-crossing faces stay local.
        let left = origin_x.div_euclid(STEP_X) - 3;
        let right = (origin_x + WIDTH as i32).div_euclid(STEP_X) + 2;
        let top = origin_y.div_euclid(STEP_Y) - 3;
        let bottom = (origin_y + HEIGHT as i32 + self.max_lift + 128).div_euclid(STEP_Y);
        let world = self.world;
        let grades = &self.grades;
        let height = |n| {
            i32::from(
                grades
                    .get(&world.wrap(n))
                    .copied()
                    .unwrap_or_else(|| world.elevation(n)),
            )
        };
        let vertex = |n| {
            let (x, mut y) = project(world, n);
            let mut light = i32::from(world.get(Layer::Light, n));
            if !grades.is_empty() {
                y += (i32::from(world.elevation(n)) - height(n)) * HEIGHT_SCALE;
                let west = world.neighbour(n, West);
                let ww = world.neighbour(west, West);
                let sw = world.neighbour(west, SouthWest);
                let ne = world.neighbour(n, NorthEast);
                if [world.wrap(n), west, ww, sw, ne]
                    .iter()
                    .any(|p| grades.contains_key(p))
                {
                    let slope =
                        2 * height(west) + height(ww) + 3 * (height(sw) - height(ne) - height(n));
                    light = (64 - 3 * slope).clamp(0, 128);
                }
            }
            Vertex {
                x: x - origin_x,
                y: y - origin_y,
                light,
            }
        };
        let lower = |n| world.get(Layer::Lower, n) & 63;
        let right_tex = |n| world.get(Layer::Right, n) & 63;
        for y in top..=bottom {
            for x in left..=right {
                let n = Node { x, y };
                let e = n.adjacent(East);
                let se = n.adjacent(SouthEast);
                let sw = n.adjacent(SouthWest);
                let a = vertex(n);
                let (b, c, d) = (vertex(e), vertex(se), vertex(sw));
                self.visible.push((world.wrap(n), [a, b, c, d]));
                for &clip in &exposed {
                    if !clip.intersects([a, b, c, d]) {
                        continue;
                    }
                    let lower_face = [a.moved(0, -1), c.moved(1, 1), d.moved(-1, 1)];
                    let right_face = [a.moved(-1, -1), b.moved(1, -1), c.moved(0, 1)];
                    let (lo, rt) = (lower(n), right_tex(n));
                    let gfx = self.gfx;
                    let dst = &mut self.terrain;
                    triangle(
                        dst,
                        gfx,
                        lower_face,
                        gfx.material(lo, Face::Lower),
                        false,
                        clip,
                    );
                    triangle(
                        dst,
                        gfx,
                        right_face,
                        gfx.material(rt, Face::Right),
                        false,
                        clip,
                    );
                    let mut blend = |v: [Vertex; 3], center, ground, neighbors: [u8; 3]| {
                        for (i, other) in neighbors.into_iter().enumerate() {
                            if let Some(mat) = gfx.blend(ground, other) {
                                triangle(dst, gfx, [v[i], v[(i + 1) % 3], center], mat, true, clip);
                            }
                        }
                    };
                    blend(
                        lower_face,
                        centroid(a, c, d),
                        lo,
                        [rt, right_tex(sw), right_tex(n.adjacent(West))],
                    );
                    blend(
                        right_face,
                        centroid(a, b, c),
                        rt,
                        [lower(n.adjacent(NorthEast)), lower(e), lo],
                    );
                }
            }
        }
    }
}

// Shift only indexed ground. Sprites and HUD are always composited separately.
// Copy rows from the bottom first when scrolling down to avoid overlap.
fn scroll_terrain(terrain: &mut [u8], delta: Option<(i32, i32)>) -> [Clip; 2] {
    let full = Clip::FULL;
    let (dx, dy) = delta.unwrap_or((full.right, full.bottom));
    if dx.abs() >= full.right || dy.abs() >= full.bottom {
        terrain.fill(0);
        return [full, Clip { right: 0, ..full }];
    }
    let left = dx.max(0);
    let right = full.right + dx.min(0);
    let top = dy.max(0);
    let bottom = full.bottom + dy.min(0);
    for index in 0..bottom - top {
        let y = if dy > 0 {
            bottom - index - 1
        } else {
            top + index
        };
        let dst = y as usize * WIDTH + left as usize;
        let src = (y - dy) as usize * WIDTH + (left - dx) as usize;
        terrain.copy_within(src..src + (right - left) as usize, dst);
    }
    let horizontal = if dy > 0 {
        Clip {
            bottom: top,
            ..full
        }
    } else {
        Clip {
            top: bottom,
            ..full
        }
    };
    let vertical = if dx > 0 {
        Clip {
            left: 0,
            right: left,
            top,
            bottom,
        }
    } else {
        Clip {
            left: right,
            right: full.right,
            top,
            bottom,
        }
    };
    for clip in [horizontal, vertical] {
        for y in clip.top..clip.bottom {
            let row = y as usize * WIDTH;
            terrain[row + clip.left as usize..row + clip.right as usize].fill(0);
        }
    }
    [horizontal, vertical]
}

fn centroid(a: Vertex, b: Vertex, c: Vertex) -> Vertex {
    Vertex {
        x: (a.x + b.x + c.x).div_euclid(3),
        y: (a.y + b.y + c.y).div_euclid(3),
        light: (a.light + b.light + c.light) / 3,
    }
}

fn blit(dst: &mut [u8], shape: &Shape, x: i32, y: i32, shadow: &[u8; 256]) {
    blit_part(dst, shape, x, y, shadow, 100);
}
fn blit_part(dst: &mut [u8], shape: &Shape, x: i32, y: i32, shadow: &[u8; 256], percent: usize) {
    let first = (shape.height - shape.height * percent / 100) as i32 - shape.hot_y;
    for Span {
        x: dx,
        y: dy,
        len,
        pixels,
    } in &shape.spans
    {
        if percent != 100 && *dy < first {
            continue;
        }
        let row = y + dy;
        let left = x + dx;
        let start = 0.max(left);
        let end = (left + *len as i32).min(WIDTH as i32);
        if !(0..HEIGHT as i32).contains(&row) || end <= start {
            continue;
        }
        let offset = row as usize * WIDTH;
        let run = &mut dst[offset + start as usize..offset + end as usize];
        if pixels.is_empty() {
            for out in run {
                *out = shadow[usize::from(*out)];
            }
        } else {
            run.copy_from_slice(&pixels[(start - left) as usize..(end - left) as usize]);
        }
    }
}
