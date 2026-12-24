//! Indexed terrain is cached for the current camera. Only presentation
//! receives a frame phase. Rendering never receives mutable simulation state.
mod camera;
mod resolution;
pub use resolution::Resolution;
use resolution::Surface;
mod interface;
pub use interface::{
    Aid, AudioSettings, FileAction, FileDialog, FileEntry, FileMode, HostRequest, Interface,
    Interval, StartAction, StartScreen, Startup, AUTO_SLOT, ENTRY_COUNT, SLOT_COUNT,
};
mod overlay;
mod raster;
mod roads;
mod settlement;
use crate::{assets::Workers, logistics::Job, sim::replay::Replay};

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
    sight: Option<usize>,
    terrain: Surface,
    indexed: Surface,
    pixels: Vec<u32>,
    visible: Vec<(Node, [Vertex; 4])>,
    cues: Vec<(Node, u8, u8)>,
    max_lift: i32,
    grades: std::collections::BTreeMap<Node, u8>,
}

impl<'a> Renderer<'a> {
    pub fn new(world: &'a World, gfx: &'a Graphics) -> Self {
        Self::with_resolution(world, gfx, Resolution::default())
    }

    pub fn with_resolution(world: &'a World, gfx: &'a Graphics, size: Resolution) -> Self {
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
            sight: None,
            terrain: Surface::new(size, 0),
            indexed: Surface::new(size, 0),
            pixels: vec![0; (size.w * size.h) as usize],
            visible: Vec::new(),
            cues: Vec::new(),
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
            run.logistics().map(|_| (run, workers)),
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
            run.logistics().map(|_| (run, workers)),
            Some(ui),
        )
    }

    /// Animation cues on the most recent visible frame. Reading this list
    /// does not advance either the game or an audio clock.
    pub fn cues(&self) -> &[(Node, u8, u8)] {
        &self.cues
    }

    fn compose(
        &mut self,
        camera: Camera,
        phase: u8,
        palette_step: usize,
        construction: Option<(&Network<'_>, &FlagSprites)>,
        session: Option<(&Replay, &Workers)>,
        ui: Option<&Interface>,
    ) -> &[u32] {
        let camera = camera.with_resolution(self.indexed.size);
        self.cues.clear();
        let economy = session.and_then(|(r, a)| r.logistics().map(|l| (l, a)));
        let campaign = session.and_then(|(r, _)| r.campaign());
        let rivals: Vec<_> = campaign.into_iter().flat_map(|c| c.rival_views()).collect();
        let grades = construction.map(|(net, _)| net.grades());
        if grades.map_or(!self.grades.is_empty(), |new| new != &self.grades) {
            self.grades = grades.cloned().unwrap_or_default();
            self.last_view = None;
        }
        // Sight grows monotonically within a run. Loading starts a clean renderer.
        let sight = campaign.map(|c| c.explored_count());
        if self.sight != sight {
            self.last_view = None;
            self.sight = sight
        }
        if self.last_view != Some(camera) {
            self.paint_terrain(camera, campaign);
            self.last_view = Some(camera);
        }
        self.indexed.copy_from_slice(&self.terrain);
        if let Some((net, _)) = construction {
            let preview = ui
                .map_or_else(|| net.draft(), |ui| ui.visible_draft(net))
                .is_some();
            for &(n, corners) in &self.visible {
                if campaign.is_some_and(|c| !c.seen(n)) {
                    continue;
                }
                let mut byte = if preview {
                    net.preview_byte(n)
                } else {
                    net.road_byte(n)
                };
                if byte == 0 && campaign.is_some_and(|c| c.visible(n)) {
                    for (top, _) in &rivals {
                        byte = top.road_byte_inner(n, 0);
                        if byte != 0 {
                            break;
                        }
                    }
                }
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
        let mut visitors = std::collections::BTreeMap::new();
        for &(_, side) in &rivals {
            for w in side.workers() {
                visitors
                    .entry(w.node)
                    .or_insert_with(Vec::new)
                    .push((side, w))
            }
        }
        let mut patrols = std::collections::BTreeMap::new();
        if let Some((l, _)) = economy {
            for (n, r, d) in l.local_posts.arrivals() {
                patrols.insert(n, (Job::RANKS[usize::from(r)], d));
            }
        }
        if let Some(c) = campaign {
            for (at, d, _) in c.shipwrights() {
                patrols.insert(at, (Job::Shipwright, d));
            }
            for (at, r, d) in c.reinforcements() {
                patrols.insert(at, (Job::RANKS[r as usize], d));
            }
            for b in c.armies() {
                patrols.insert(b.position(), (Job::RANKS[b.rank as usize], b.facing()));
            }
        }
        for &(n, corners) in &self.visible {
            if campaign.is_some_and(|c| !c.seen(n)) {
                continue;
            }
            let Vertex { x, y, .. } = corners[0];
            let live = campaign.is_none_or(|c| c.visible(n));
            let rivals = if live { rivals.as_slice() } else { &[] };
            let object = if let Some((net, sprites)) = construction {
                if let Some((l, workers)) = economy {
                    let mut paint = settlement::Painter {
                        node: n,
                        cues: &mut self.cues,
                        dst: &mut self.indexed,
                        gfx: self.gfx,
                        flags: sprites,
                        phase,
                    };
                    paint.border(corners, net.queries().border_edges(n));
                    if n == l.depot().position {
                        if let Some((file, [pic, shade, door])) =
                            campaign.and_then(|c| c.tent().map(|t| (c.bobs(), t)))
                        {
                            for slot in [shade, pic, door] {
                                if slot == door && (slot == 0 || !l.depot().door_open()) {
                                    continue;
                                }
                                if let Some(shape) = self.gfx.mission_shape(file, slot) {
                                    blit(paint.dst, shape, x, y, &self.gfx.shadow)
                                }
                            }
                        } else {
                            paint.headquarters(x, y, l.depot().door_open());
                        }
                    } else if let Some(site) = l.building_at(n) {
                        paint.site(l, site, workers, x, y);
                    }
                    for &(top, side) in rivals {
                        if n == side.depot().position {
                            paint.headquarters(x, y, side.depot().door_open())
                        } else if let Some(b) = side.building_at(n) {
                            paint.site(side, b, workers, x, y)
                        }
                        if let Some(flag) = top.flag(n) {
                            for s in sprites.frames(flag.landing, phase) {
                                blit_color(paint.dst, s, x, y, &self.gfx.shadow, flag.owner)
                            }
                        }
                    }
                }
                if let Some(id) = net.flag_at(n) {
                    let landing = net.flag(id).unwrap().flag.landing;
                    for shape in sprites.frames(landing, phase.wrapping_add(id.phase())) {
                        blit(&mut self.indexed, shape, x, y, &self.gfx.shadow);
                    }
                    if let Some((l, _)) = economy {
                        let mut paint = settlement::Painter {
                            node: n,
                            cues: &mut self.cues,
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
                rivals
                    .iter()
                    .find_map(|(top, _)| top.objects.get(&n).copied())
                    .unwrap_or_else(|| net.queries().object(n))
            } else {
                self.world.object(n)
            };
            if let Some((shadow, image)) = self.gfx.scenery(object, phase) {
                for shape in [shadow, image].into_iter().flatten() {
                    blit(&mut self.indexed, shape, x, y, &self.gfx.shadow);
                }
            }
            if let Some((l, art)) = economy {
                if let Some((kind, size)) = l.signs_at(n) {
                    for slot in [699, 680 + 3 * usize::from(kind) + usize::from(size)] {
                        if let Some(s) = self.gfx.shape(slot) {
                            blit(&mut self.indexed, s, x, y, &self.gfx.shadow)
                        }
                    }
                }
                if let Some(kind) = l.animal(n).filter(|_| live) {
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
            if let (Some(c), Some((net, flags)), Some((_, art))) =
                (campaign.filter(|_| live), construction, economy)
            {
                let mut paint = settlement::Painter {
                    node: n,
                    cues: &mut self.cues,
                    dst: &mut self.indexed,
                    gfx: self.gfx,
                    flags,
                    phase,
                };
                if let Some(here) = visitors.get(&n) {
                    for &(side, w) in here {
                        paint.worker(net, side, w, art, x, y)
                    }
                }
                for (_, count) in c.hulls().filter(|&(at, _)| at == n) {
                    let stage = usize::from(count - 1) / 4;
                    let image = 24 + stage * 2;
                    let progress = (usize::from(count - 1) % 4 + 1) * 25;
                    for (slot, portion) in [
                        (image + 1, 100),
                        (image - 2, if stage > 0 { 100 } else { 0 }),
                        (image, progress),
                    ] {
                        if portion > 0 {
                            if let Some(shape) = &self.gfx.boats[slot] {
                                blit_part(paint.dst, shape, x, y, &self.gfx.shadow, portion)
                            }
                        }
                    }
                }
                for v in c.ships().iter().filter(|v| v.position() == n) {
                    let dir = v.facing() as usize;
                    let image = dir * 2 + if v.sailing() { 12 } else { 0 };
                    for slot in [image + 1, image] {
                        if let Some(s) = &self.gfx.boats[slot] {
                            blit(paint.dst, s, x, y, &self.gfx.shadow)
                        }
                    }
                    let (dx, dy) =
                        [(-1, -70), (5, -63), (5, -63), (3, -70), (0, -64), (3, -64)][dir];
                    for i in 0..=usize::from(v.expedition) {
                        if let Some(s) = &self.gfx.boats[40 + (phase as usize + 2 * i) % 6] {
                            blit_color(
                                paint.dst,
                                s,
                                x + dx,
                                y + dy + 4 * i as i32,
                                &self.gfx.shadow,
                                7 * i as u8,
                            )
                        }
                    }
                }
            }
            if let (Some((_, flags)), Some((_, art))) = (construction, economy) {
                if let Some(&(job, d)) = patrols.get(&n).filter(|_| live) {
                    let mut paint = settlement::Painter {
                        node: n,
                        cues: &mut self.cues,
                        dst: &mut self.indexed,
                        gfx: self.gfx,
                        flags,
                        phase,
                    };
                    paint.figure(
                        art,
                        job,
                        None,
                        false,
                        (d as usize, phase as usize % 8),
                        (x, y),
                    )
                }
            }
            if let (Some((_, flags)), Some((l, workers)), Some(here)) =
                (construction, economy, actors.get(&n))
            {
                let mut paint = settlement::Painter {
                    node: n,
                    cues: &mut self.cues,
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
        if let (Some(ui), Some((_, flags)), Some((run, _))) = (ui, construction, session) {
            ui.draw(&mut self.indexed, self.gfx, camera, run, flags);
        }
        let mut colors = self.gfx.palette;
        colors[240..248].rotate_left(palette_step % 8);
        colors[248..252].rotate_left(palette_step % 4);
        for (out, &id) in self.pixels.iter_mut().zip(self.indexed.iter()) {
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
        overlay::draw(&mut self.pixels, self.indexed.size, node, tick, fps);
        overlay::status(&mut self.pixels, self.indexed.size, status);
        &self.pixels
    }

    fn paint_terrain(
        &mut self,
        camera: Camera,
        campaign: Option<&crate::logistics::campaign::Campaign>,
    ) {
        let delta = self
            .last_view
            .map(|old| camera.scroll_from(old, self.world));
        let exposed = scroll_terrain(&mut self.terrain, delta);
        self.visible.clear();
        let size = self.terrain.size;
        let origin_x = camera.x - size.w / 2;
        let origin_y = camera.y - size.h / 2;
        // Project unwrapped nodes so seam-crossing faces stay local.
        let left = origin_x.div_euclid(STEP_X) - 3;
        let right = (origin_x + size.w).div_euclid(STEP_X) + 2;
        let top = origin_y.div_euclid(STEP_Y) - 3;
        let bottom = (origin_y + size.h + self.max_lift + 128).div_euclid(STEP_Y);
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
                    // Gold draws a partial fringe at one quarter of normal illumination.
                    let [a_seen, b_seen, c_seen, d_seen] =
                        [n, e, se, sw].map(|p| campaign.is_none_or(|s| s.seen(world.wrap(p))));
                    let lower_seen = u8::from(a_seen) + u8::from(c_seen) + u8::from(d_seen);
                    let right_seen = u8::from(a_seen) + u8::from(b_seen) + u8::from(c_seen);
                    let mut draw = |mut points: [Vertex; 3],
                                    mut mat: crate::assets::Material,
                                    transparent,
                                    seen: u8| {
                        if seen == 0 {
                            return;
                        }
                        if seen < 3 {
                            for p in &mut points {
                                p.light = if mat.flat { 16 } else { p.light >> 2 }
                            }
                            mat.flat = false;
                        }
                        triangle(dst, gfx, points, mat, transparent, clip)
                    };
                    draw(lower_face, gfx.material(lo, Face::Lower), false, lower_seen);
                    draw(right_face, gfx.material(rt, Face::Right), false, right_seen);
                    let mut blend = |v: [Vertex; 3], center, ground, neighbors: [u8; 3], seen| {
                        for (i, other) in neighbors.into_iter().enumerate() {
                            if let Some(mat) = gfx.blend(ground, other) {
                                draw([v[i], v[(i + 1) % 3], center], mat, true, seen)
                            }
                        }
                    };
                    blend(
                        lower_face,
                        centroid(a, c, d),
                        lo,
                        [rt, right_tex(sw), right_tex(n.adjacent(West))],
                        lower_seen,
                    );
                    blend(
                        right_face,
                        centroid(a, b, c),
                        rt,
                        [lower(n.adjacent(NorthEast)), lower(e), lo],
                        right_seen,
                    );
                }
            }
        }
    }
}

// Shift only indexed ground. Sprites and HUD are always composited separately.
// Copy rows from the bottom first when scrolling down to avoid overlap.
fn scroll_terrain(terrain: &mut Surface, delta: Option<(i32, i32)>) -> [Clip; 2] {
    let full = Clip::full(terrain.size);
    let stride = terrain.stride();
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
        let dst = y as usize * stride + left as usize;
        let src = (y - dy) as usize * stride + (left - dx) as usize;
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
            let row = y as usize * stride;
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

fn blit(dst: &mut Surface, shape: &Shape, x: i32, y: i32, shadow: &[u8; 256]) {
    blit_part(dst, shape, x, y, shadow, 100);
}
fn blit_color(dst: &mut Surface, shape: &Shape, x: i32, y: i32, shadow: &[u8; 256], owner: u8) {
    let size = dst.size;
    let stride = dst.stride();
    blit(dst, shape, x, y, shadow);
    if owner == 0 {
        return;
    }
    for span in &shape.spans {
        let row = y + span.y;
        if !(0..size.h).contains(&row) {
            continue;
        }
        for (i, &v) in span.pixels.iter().enumerate() {
            let col = x + span.x + i as i32;
            if (128..132).contains(&v) && (0..size.w).contains(&col) {
                dst[row as usize * stride + col as usize] = v + owner * 4
            }
        }
    }
}
fn blit_part(dst: &mut Surface, shape: &Shape, x: i32, y: i32, shadow: &[u8; 256], percent: usize) {
    let size = dst.size;
    let stride = dst.stride();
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
        let end = (left + *len as i32).min(size.w);
        if !(0..size.h).contains(&row) || end <= start {
            continue;
        }
        let offset = row as usize * stride;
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
