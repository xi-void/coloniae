//! Terrain is cached by camera. Only presentation
//! receives a frame phase. Rendering never receives mutable simulation state.
mod ambient;
mod background;
mod camera;
mod coverage;
pub use coverage::Coverage;
mod resolution;
pub use resolution::Resolution;
use resolution::Surface;
mod interface;
pub use interface::{
    Aid, AudioSettings, CozyMenu, CozySave, FileAction, FileDialog, FileEntry, FileMode,
    HostRequest, Interface, Interval, StartAction, StartScreen, Startup, UiScale, AUTO_SLOT,
    ENTRY_COUNT, SLOT_COUNT,
};
mod lava;
mod occupancy;
mod overlay;
#[cfg(test)]
pub(crate) mod probe;
mod projectiles;
mod raster;
mod roads;
mod settlement;
mod shoreline;
mod sprites;
mod terrain_cache;
use crate::{assets::Workers, sim::replay::Replay};

use crate::assets::{Face, FlagSprites, Graphics, MissionArt, Shape, Span};
use crate::roads::Network;
use crate::world::{Direction::*, Layer, Node, Remains, World};
use camera::{project, HEIGHT_SCALE, STEP_X, STEP_Y};
pub use camera::{Camera, Zoom};
use raster::{triangle, Clip, Vertex};

pub const WIDTH: usize = 1024;
pub const HEIGHT: usize = 768;

// Gold's LightAt revisits the center on its walk around the node.
// Both views use the stored light until leveling affects this stencil.
fn terrain_light(world: &World, grades: &std::collections::BTreeMap<Node, u8>, n: Node) -> u8 {
    if !grades.is_empty() {
        let n = world.wrap(n);
        let west = world.neighbour(n, West);
        let ww = world.neighbour(west, West);
        let sw = world.neighbour(west, SouthWest);
        let ne = world.neighbour(n, NorthEast);
        if [n, west, ww, sw, ne].iter().any(|p| grades.contains_key(p)) {
            let height = |p| {
                i32::from(
                    grades
                        .get(&p)
                        .copied()
                        .unwrap_or_else(|| world.elevation(p)),
                )
            };
            let slope = 2 * height(west) + height(ww) + 3 * (height(sw) - height(ne) - height(n));
            return (64 - 3 * slope).clamp(0, 128) as u8;
        }
    }
    world.get(Layer::Light, n)
}

// The destination may be across a seam. Form the displacement in the
// local unwrapped hex and sample the two elevations through wrapped queries.
fn step_offset(
    net: &Network,
    n: Node,
    d: crate::world::Direction,
    left: u8,
    speed: u8,
    substep: u8,
) -> (i32, i32) {
    let from = n.adjacent(d.opposite());
    let dx = (2 * (from.x - n.x) + (from.y & 1) - (n.y & 1)) * STEP_X / 2;
    let dy = (from.y - n.y) * STEP_Y;
    let q = net.queries();
    let rise = i32::from(q.elevation(n)) - i32::from(q.elevation(net.base.world.wrap(from)));
    settlement::walk_offset((dx, dy), rise, left, speed, substep)
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct PlayFrame {
    camera: Camera,
    tick: u64,
    overlays: interface::MapOverlays,
    substep: u8,
}

#[derive(PartialEq, Eq)]
struct VisibleTile {
    node: Node,
    corners: [Vertex; 4],
    seen: [bool; 4],
}

/// A complete logical frame, including the hand. Expansion is deferred
/// until a CPU consumer actually needs RGB (including same-frame fallback).
pub struct IndexedFrame<'a> {
    pub indices: &'a [u8],
    pub palette: [u32; 256],
    artist: &'a [u32],
    pixels: &'a mut [u32],
}

impl<'a> IndexedFrame<'a> {
    pub fn presentation(&self) -> coloniae_gl_present::Pixels<'_> {
        if self.artist.is_empty() {
            coloniae_gl_present::Pixels::Indexed(self.indices, &self.palette)
        } else {
            coloniae_gl_present::Pixels::Layered(self.indices, &self.palette, self.artist)
        }
    }
    pub fn into_rgb(self) -> &'a [u32] {
        if !self.artist.is_empty() {
            for ((out, &id), &extra) in self.pixels.iter_mut().zip(self.indices).zip(self.artist) {
                *out = crate::assets::visual::over(extra, self.palette[id as usize]) & 0xffffff;
            }
            return self.pixels;
        }
        for (out, &id) in self.pixels.iter_mut().zip(self.indices) {
            *out = self.palette[usize::from(id)];
        }
        self.pixels
    }
}

pub struct Renderer<'a> {
    #[cfg(test)]
    helper_percent: Option<u32>,
    catalog: Option<std::rc::Rc<coverage::Catalog>>,
    probe_mouse: Option<(i32, i32)>,
    world: &'a World,
    gfx: &'a Graphics,
    last_view: Option<Camera>,
    sight: Option<usize>,
    terrain: Surface,
    recent: terrain_cache::TerrainCache,
    candidates: occupancy::Candidates,
    ground: Surface,
    tiles: Vec<roads::Tile>,
    styles: [Option<(usize, u8, u8)>; 7],
    indexed: Surface,
    desktop: Surface,
    live: Option<PlayFrame>,
    interpolating: bool,
    object_tiles: Vec<usize>,
    pixels: Vec<u32>,
    projected: Vec<(Vertex, bool)>,
    visible: Vec<VisibleTile>,
    previous_tiles: Vec<VisibleTile>,
    cues: Vec<(Node, u8, u8)>,
    motion_substep: u8,
    shore: Option<std::rc::Rc<shoreline::Field>>,
    ambient: u32,
    last_ambient: u32,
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
            #[cfg(test)]
            helper_percent: None,
            catalog: None,
            probe_mouse: None,
            grades: Default::default(),
            world,
            gfx,
            last_view: None,
            sight: None,
            terrain: Surface::world(size, gfx.pack.as_ref().map(|p| p.shadow)),
            recent: Default::default(),
            candidates: Default::default(),
            ground: Surface::world(size, gfx.pack.as_ref().map(|p| p.shadow)),
            tiles: Vec::new(),
            styles: [None; 7],
            indexed: Surface::world(size, gfx.pack.as_ref().map(|p| p.shadow)),
            desktop: Surface::world(size, gfx.pack.as_ref().map(|p| p.shadow)),
            live: None,
            interpolating: false,
            object_tiles: Vec::new(),
            pixels: vec![0; (size.w * size.h) as usize],
            projected: Vec::new(),
            visible: Vec::new(),
            previous_tiles: Vec::new(),
            cues: Vec::new(),
            motion_substep: 0,
            shore: None,
            ambient: 0,
            last_ambient: 0,
            max_lift: i32::from(highest) * HEIGHT_SCALE,
        }
    }

    #[cfg(test)]
    pub(crate) fn counters(&self) -> [usize; 5] {
        let bytes = |cap: usize, item: usize| cap * item;
        let buffers = (self.terrain.len() + self.terrain.ink.len() * size_of::<u32>()) * 4
            + self.pixels.len() * size_of::<u32>();
        let caches = self.recent.bytes()
            + size_of_val(self.terrain.surf.as_slice())
            + self.shore.as_deref().map_or(0, shoreline::Field::bytes)
            + self.candidates.capacity()
            + bytes(
                self.visible.capacity() + self.previous_tiles.capacity(),
                size_of::<VisibleTile>(),
            )
            + bytes(self.tiles.capacity(), size_of::<roads::Tile>())
            + bytes(self.object_tiles.capacity(), size_of::<usize>())
            + bytes(self.projected.capacity(), size_of::<(Vertex, bool)>());
        let clip = Clip::full(self.indexed.size).native(self.terrain.grid);
        let tiles = self
            .visible
            .iter()
            .filter(|t| t.seen.iter().any(|&v| v) && clip.intersects(t.corners))
            .count();
        [
            tiles,
            self.indexed.sprites + self.ground.sprites,
            buffers,
            caches,
            sprites::CACHE_BYTES.get(),
        ]
    }

    pub fn invalidate_language(&mut self) {
        self.live = None;
    }
    pub fn draw(&mut self, camera: Camera, phase: u8, palette_step: usize) -> &[u32] {
        self.paint_world(camera, phase, None, None, None, false);
        self.frame(palette_step, false).into_rgb()
    }

    pub fn draw_roads(
        &mut self,
        camera: Camera,
        phase: u8,
        palette_step: usize,
        net: &Network<'_>,
        sprites: &FlagSprites,
    ) -> &[u32] {
        self.paint_world(camera, phase, Some((net, sprites)), None, None, false);
        self.frame(palette_step, false).into_rgb()
    }

    pub fn draw_settlement(
        &mut self,
        camera: Camera,
        palette_step: usize,
        run: &Replay<'_>,
        flags: &FlagSprites,
        workers: &Workers,
    ) -> &[u32] {
        self.paint_world(
            camera,
            run.simulation().animation(),
            Some((run.network(), flags)),
            run.logistics().map(|_| (run, workers)),
            None,
            false,
        );
        self.frame(palette_step, false).into_rgb()
    }

    /// Sample only the current physical step. Zero is the simulation
    /// boundary. No previous frame or actor identity survives a reload.
    pub fn motion_substep(&mut self, fraction: u8) {
        self.motion_substep = fraction.min(15);
    }
    /// Absolute presentation time, independent of the simulation and its speed.
    /// Headless callers default to a reproducible still at zero.
    pub fn ambient_time(&mut self, time: std::time::Duration) {
        self.ambient = (time.as_nanos() * 30 / 1_000_000_000) as u32;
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
        self.live = None;
        // Independent campaigns can have equally many explored fields in
        // different places. Force the usual terrain and zoom invalidation.
        if run.campaign().is_some() {
            self.sight = None;
        }
        ui.invalidate_minimap();
        self.draw_live(camera, palette_step, run, (flags, workers), ui, || None)
    }

    /// The host keeps one renderer per live replay and replaces it on load.
    /// Only a step can change that replay's world. Independent snapshots
    /// should use draw_play, which always repaints the object layer.
    pub fn draw_live(
        &mut self,
        camera: Camera,
        palette_step: usize,
        run: &Replay<'_>,
        sprites: (&FlagSprites, &Workers),
        ui: &Interface,
        sample: impl FnOnce() -> Option<(i32, i32)>,
    ) -> &[u32] {
        self.draw_live_indexed(camera, palette_step, run, sprites, ui, sample)
            .into_rgb()
    }

    /// Same live replay contract as draw_live. Sampling and UI happen once.
    pub fn draw_live_indexed(
        &mut self,
        camera: Camera,
        palette_step: usize,
        run: &Replay<'_>,
        (flags, workers): (&FlagSprites, &Workers),
        ui: &Interface,
        sample: impl FnOnce() -> Option<(i32, i32)>,
    ) -> IndexedFrame<'_> {
        let camera = camera.with_resolution(self.indexed.size);
        let frame = PlayFrame {
            camera,
            tick: run.simulation().ticks(),
            overlays: ui.map_overlays(run.network(), camera),
            substep: self.motion_substep,
        };
        let wind = self.gfx.pack.as_ref().is_some_and(|p| p.animated_trees());
        let same_scene = (self.terrain.surf.is_empty() || self.ambient == self.last_ambient)
            && self.live.is_some_and(|last| {
                PlayFrame {
                    substep: frame.substep,
                    ..last
                } == frame
            });
        // While scrolling, the next frame will need different roads and
        // overlay positions. Compose once, without two full RGBA copies.
        let stream = self.streaming(camera);
        let leaves = wind && self.ambient / 8 != self.last_ambient / 8;
        if !same_scene || leaves || (self.interpolating && self.live != Some(frame)) {
            self.paint_world(
                camera,
                run.simulation().animation(),
                Some((run.network(), flags)),
                run.logistics().map(|_| (run, workers)),
                Some((ui, frame.overlays)),
                same_scene,
            );
            self.live = (!stream).then_some(frame);
        }
        // Keep the world and its cues intact. Repaint all interactive elements
        // including selection markers, the hand and hover state on every frame.
        #[cfg(test)]
        let _compose = probe::time("compose");
        let dst = if stream {
            self.indexed.grid = Default::default();
            &mut self.indexed
        } else {
            self.desktop.restore(&self.indexed);
            &mut self.desktop
        };
        #[cfg(test)]
        drop(_compose);
        if run.logistics().is_some() {
            #[cfg(test)]
            let _interface = probe::time("interface");
            self.probe_mouse = ui.world_mouse;
            dst.watch =
                (wind || !self.terrain.surf.is_empty()).then(|| (self.shore.clone(), self.ambient));
            ui.draw(dst, self.gfx, camera, run, (flags, Some(workers)), || {
                let p = sample();
                self.probe_mouse = p.or(self.probe_mouse);
                p
            });
            dst.watch = None;
        }
        self.frame(palette_step, !stream)
    }

    /// Animation cues on the most recent visible frame. Reading this list
    /// does not advance either the game or an audio clock.
    pub fn cues(&self) -> &[(Node, u8, u8)] {
        &self.cues
    }

    fn streaming(&self, camera: Camera) -> bool {
        self.gfx.pack.is_some() && self.last_view.is_some_and(|last| last != camera)
    }

    fn paint_world(
        &mut self,
        camera: Camera,
        phase: u8,
        construction: Option<(&Network<'_>, &FlagSprites)>,
        session: Option<(&Replay, &Workers)>,
        desktop: Option<(&Interface, interface::MapOverlays)>,
        resample: bool,
    ) {
        self.live = None;
        self.interpolating = false;
        #[cfg(test)]
        {
            self.indexed.sprites = 0;
        }
        let camera = camera.with_resolution(self.indexed.size);
        let grid = camera.viewport().1;
        let ui = desktop.map(|(ui, _)| ui);
        let stream = self.streaming(camera) && ui.is_some();
        use occupancy::{EDGE, OBJECT, ROAD, SITE, WORKER};
        self.ground.grid = grid;
        self.indexed.grid = grid;
        self.cues.clear();
        let economy = session.and_then(|(r, a)| r.logistics().map(|l| (l, a)));
        let campaign = session.and_then(|(r, _)| r.campaign());
        let mission_art = campaign.map_or(MissionArt::Catalogue, |c| {
            // StartWorld has no mission archive. StartUnlimited selects
            // MIS1 only on Wasteland. Roman chapters use GLOBAL_SET_BOBS.
            let active = if c.world_mode() {
                None
            } else if c.is_free() {
                (self.gfx.set == 1).then_some(1)
            } else {
                Some(c.bobs())
            };
            MissionArt::Active(active)
        });
        let installed = construction;
        let construction = installed.map(|(net, roman)| {
            let home = match (campaign, economy) {
                (Some(c), Some((_, art))) => art.national(roman, c.cast(0)),
                _ => roman,
            };
            (net, home)
        });
        let rivals: Vec<_> = campaign.into_iter().flat_map(|c| c.rival_views()).collect();
        let mut flag_bands = campaign
            .zip(economy)
            .map(|(c, (l, _))| c.flag_bands(self.world, l));
        // A new fraction cannot change the ground or the set of occupied
        // projected tiles. Restore the ground, then repaint the objects in
        // row order so later scenery can still occlude moving figures.
        if resample {
            self.indexed.restore(&self.ground);
        } else {
            self.object_tiles.clear();
            let colors = ambient::Colors::from_pack(self.gfx.pack.as_deref());
            let moving = colors.active() && self.last_ambient != self.ambient;

            let grades = construction.map(|(net, _)| net.grades());
            let graded = grades.map_or(!self.grades.is_empty(), |new| new != &self.grades);
            if graded {
                if colors.lava.is_some()
                    && lava::gradient::affected(self.world, &self.grades, grades)
                {
                    self.last_view = None;
                }
                self.grades = grades.cloned().unwrap_or_default();
            }
            // Sight grows monotonically within a run. Loading starts a clean renderer.
            let sight = campaign.map(|c| c.explored_count());
            let changed = graded || self.sight != sight;
            if colors.coast.is_some()
                && self
                    .shore
                    .as_ref()
                    .is_none_or(|f| changed && f.changed(self.world, &self.grades, campaign))
            {
                self.shore = Some(std::rc::Rc::new(shoreline::Field::new(
                    self.world,
                    &self.grades,
                    campaign,
                )));
                // Depth can change beyond the footprint of a revealed or graded face.
                self.last_view = None;
            }
            if colors.active() {
                self.terrain
                    .surf
                    .resize(self.terrain.pixels.len(), Default::default());
            }
            if changed {
                self.recent.clear();
            }
            if self.last_view != Some(camera) || changed {
                let mut restored = false;
                if let Some(old) = self.last_view.filter(|c| c.zoom() != camera.zoom()) {
                    self.last_view = None;
                    if !changed {
                        #[cfg(test)]
                        let _switch = probe::time("switch");
                        restored = self.recent.switch(old, camera, &mut self.terrain);
                        #[cfg(test)]
                        probe::count(if restored { "hit" } else { "miss" });
                    }
                }
                self.terrain.grid = grid;
                if restored {
                    self.project_tiles(camera, campaign);
                } else {
                    self.paint_terrain(camera, campaign, changed);
                }
                self.sight = sight;
                self.tiles.clear();
                self.last_view = Some(camera);
            }
            self.candidates
                .reset(self.world.width(), self.visible.len());
            if let Some((net, home)) = construction {
                // DrawTile takes slot zero from the territorial owner's list.
                // Free-game colors can differ from the compact owner IDs.
                let mut borders = [None; 7];
                if let Some((_, workers)) = economy {
                    borders[0] = Some((home, 0));
                    if let Some(c) = campaign {
                        let roman = installed.unwrap().1;
                        for side in c.opponents() {
                            let owner = side.depot().owner;
                            let flags = workers.national(roman, c.cast(owner));
                            borders[usize::from(owner)] = Some((flags, c.color_slot(owner)));
                        }
                    }
                }
                let q = net.queries();
                let preview = ui
                    .map_or_else(|| net.draft(), |ui| ui.visible_draft(net))
                    .is_some();
                // Compare actual visible inputs. A road upgrade, a pending draft
                // and a transfer can all change pixels without moving the camera.
                let styles =
                    borders.map(|entry| entry.map(|(art, color)| (art.nation, art.set, color)));
                let mut dirty =
                    moving || self.tiles.len() != self.visible.len() || styles != self.styles;
                self.styles = styles;
                #[cfg(test)]
                let _road_inputs = probe::time("road_inputs");
                // Sparse inputs are rebuilt from this frame, including a
                // cleared object or former HQ. No revision or tick shortcut.
                let map = &mut self.candidates;
                map.mark(EDGE, net.state.edges.keys().copied());
                map.mark(OBJECT, net.state.cleared_nodes());
                map.mark(OBJECT, net.state.foreign.buildings.iter().copied());
                for top in std::iter::once(&net.state).chain(rivals.iter().map(|&(t, _)| t)) {
                    map.mark(ROAD, top.road_nodes());
                    map.mark(ROAD | OBJECT, top.objects.keys().copied());
                }
                self.tiles
                    .resize(self.visible.len(), roads::Tile::default());
                for (view, tile) in self.visible.iter().zip(&mut self.tiles) {
                    let n = view.node;
                    if !view.seen[0] {
                        dirty |= *tile != roads::Tile::default();
                        *tile = roads::Tile::default();
                        continue;
                    }
                    let bits = map.at(n);
                    let mut byte = if preview {
                        net.preview_byte(n)
                    } else if bits & ROAD == 0 {
                        self.world.get(Layer::Roads, n)
                    } else {
                        net.road_byte(n)
                    };
                    if byte == 0 && bits & ROAD != 0 {
                        for (top, _) in &rivals {
                            byte = top.road_byte_inner(n, 0);
                            if byte != 0 {
                                break;
                            }
                        }
                    }
                    let mountain =
                        byte != 0 && (self.world.mountain_road(n) || net.mountain_surface(n));
                    let edges = if economy.is_none() {
                        0
                    } else if bits & EDGE == 0 {
                        self.world.get(Layer::Territory, n) & 0x70
                    } else {
                        q.border_edges(n)
                    };
                    let owner = if edges != 0 { q.owner(n) } else { None };
                    let next = roads::Tile {
                        byte,
                        mountain,
                        edges,
                        owner,
                    };
                    dirty |= *tile != next;
                    *tile = next;
                }
                #[cfg(test)]
                drop(_road_inputs);
                if dirty {
                    #[cfg(test)]
                    {
                        self.ground.sprites = 0;
                    }
                    #[cfg(test)]
                    let _roads = probe::time("roads");
                    self.ground.restore(&self.terrain);
                    if colors.active() {
                        ambient::animate(&mut self.ground, &self.terrain, colors, self.ambient);
                    }
                    for (view, tile) in self.visible.iter().zip(&self.tiles) {
                        let corners = view.corners;
                        if tile.byte != 0 {
                            roads::paint(
                                &mut self.ground,
                                self.gfx,
                                corners,
                                tile.byte,
                                tile.mountain,
                            );
                        }
                        if let Some((art, color)) = tile.owner.and_then(|p| borders[usize::from(p)])
                        {
                            if let Some(stone) = art.shape(0) {
                                settlement::border(
                                    &mut self.ground,
                                    self.gfx,
                                    corners,
                                    tile.edges,
                                    stone,
                                    color,
                                );
                            }
                        }
                    }
                }
                if stream {
                    debug_assert!(dirty);
                    std::mem::swap(&mut self.indexed, &mut self.ground);
                    // A subsequent stationary draw will rebuild a clean cache.
                    self.tiles.clear();
                    #[cfg(test)]
                    {
                        self.ground.sprites = 0;
                    }
                } else {
                    self.indexed.restore(&self.ground);
                }
            } else {
                self.indexed.restore(&self.terrain);
                if colors.active() {
                    ambient::animate(&mut self.indexed, &self.terrain, colors, self.ambient);
                }
            }
        }
        self.last_ambient = self.ambient;
        #[cfg(test)]
        let _collect = probe::time("collect");
        let mut fauna = std::collections::BTreeMap::new();
        if let Some((l, _)) = economy {
            for (id, a) in l.wildlife() {
                fauna.entry(a.node).or_insert_with(Vec::new).push((id, a));
            }
        }
        // A door crossing belongs to the building under the figure, even
        // while the attacker and the building still have different owners.
        let mut crossing = std::collections::BTreeSet::new();
        let mut note_door = |at, motion: crate::logistics::Motion| {
            if motion.speed != 0 {
                match motion.direction {
                    NorthWest => {
                        crossing.insert(at);
                    }
                    SouthEast => {
                        crossing.insert(motion.from);
                    }
                    _ => {}
                }
            }
        };
        let mut actors = std::collections::BTreeMap::new();
        if let Some((l, _)) = economy {
            for worker in l.workers() {
                if let Some(m) = worker.motion {
                    note_door(worker.node, m);
                }
                actors
                    .entry(worker.node)
                    .or_insert_with(Vec::new)
                    .push(worker);
            }
        }
        let mut visitors = std::collections::BTreeMap::new();
        for &(_, side) in &rivals {
            for w in side.workers() {
                if let Some(m) = w.motion {
                    note_door(w.node, m);
                }
                visitors
                    .entry(w.node)
                    .or_insert_with(Vec::new)
                    .push((side, w))
            }
        }
        // A shared destination is a draw bucket, not a figure identity.
        // Keep stable dispatch order and a separate offset for each soldier.
        let mut arrivals = std::collections::BTreeMap::new();
        if let Some((l, _)) = economy {
            let posts = campaign.map_or(&l.local_posts, |c| c.posts());
            for (at, owner, job, motion) in posts.arrivals(self.world) {
                arrivals
                    .entry(at)
                    .or_insert_with(Vec::new)
                    .push((owner, job, motion));
            }
        }
        let mut fighting = std::collections::BTreeMap::new();
        if let Some(c) = campaign {
            c.military_scene(
                self.world,
                |n, owner, job, m| {
                    arrivals.entry(n).or_default().push((owner, job, m));
                },
                |n, actor| fighting.entry(n).or_insert_with(Vec::new).push(actor),
            );
        }
        for (&at, column) in &arrivals {
            for &(_, _, motion) in column {
                note_door(at, motion);
            }
        }
        // Interpolation changes offsets only. Bucket membership and
        // topology remain the same for every fraction of this scene.
        if !resample {
            self.candidates.mark(WORKER, actors.keys().copied());
            for side in economy
                .map(|(l, _)| l)
                .into_iter()
                .chain(rivals.iter().map(|&(_, l)| l))
            {
                self.candidates.mark(
                    SITE,
                    std::iter::once(side.depot().position)
                        .chain(side.buildings().map(|b| b.position)),
                );
            }
        }
        #[cfg(test)]
        drop(_collect);
        #[cfg(test)]
        let _objects = probe::time("objects");
        let level = grid.zoom.level();
        let helpers = construction
            .zip(desktop.filter(|(ui, _)| ui.aid_visible()))
            .map(|((net, _), (ui, overlays))| (net, ui.construction(), overlays.omit_helper));
        let count = if resample {
            self.object_tiles.len()
        } else {
            self.visible.len()
        };
        for i in 0..count {
            let view = &self.visible[if resample { self.object_tiles[i] } else { i }];
            let mut occupied = false;
            let n = view.node;
            let corners = view.corners;
            if !view.seen[0] {
                continue;
            }
            let Vertex { x, y, .. } = corners[0];
            let bits = self.candidates.at(n);
            let rivals = rivals.as_slice();
            let object = if let Some((net, sprites)) = construction {
                if let Some((l, workers)) = economy.filter(|_| bits & (SITE | ROAD) != 0) {
                    let mut paint = settlement::Painter {
                        color: 0,
                        node: n,
                        cues: &mut self.cues,
                        dst: &mut self.indexed,
                        gfx: self.gfx,
                        flags: sprites,
                        phase,
                    };
                    let mut defense =
                        |side: &crate::logistics::Logistics, b: &crate::logistics::Building| {
                            if b.kind == crate::logistics::BuildingKind::Catapult {
                                let (dir, pose) = campaign?.catapult_pose(
                                    side.depot().owner,
                                    b.flag,
                                    l.tick(),
                                )?;
                                return workers.catapult[dir as usize]
                                    .get(pose)
                                    .copied()
                                    .map(settlement::Defense::Catapult);
                            }
                            (b.kind.garrison() != 0 && b.staffed()).then(|| {
                                settlement::Defense::Garrison {
                                    inside: side.garrison_inside(b, campaign),
                                    band: flag_bands.as_mut().map_or(0, |classify| classify(n)),
                                }
                            })
                        };
                    if l.has_headquarters() && n == l.depot().position {
                        occupied = true;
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
                            paint.headquarters(x, y, l, workers);
                        }
                    } else if let Some(site) = l.building_at(n) {
                        #[cfg(test)]
                        let initial = paint.dst.sprites;
                        occupied = true;
                        if let Some(c) = campaign {
                            paint.flags =
                                workers.national(installed.unwrap().1, c.cast(c.builder(n, 0)));
                        }
                        paint.site(
                            l,
                            site,
                            workers,
                            (x, y),
                            defense(l, site),
                            crossing.contains(&n),
                        );
                        #[cfg(test)]
                        if paint.dst.sprites > initial {
                            probe::site(site.flag);
                        }
                        if let Some((loads, builder)) =
                            campaign.and_then(|c| c.preparation(site.flag))
                        {
                            use crate::logistics::{Job, Material};
                            let positions = &workers.harbor[3 * paint.flags.nation..];
                            for (i, m) in [Material::Board, Material::Stone].into_iter().enumerate()
                            {
                                let (dx, dy) = positions[i];
                                if let Some(s) = self.gfx.shape(2200 + self.gfx.carry[m as usize]) {
                                    for j in 0..loads[i] {
                                        blit(
                                            paint.dst,
                                            s,
                                            x + dx,
                                            y + dy - 4 * i32::from(j),
                                            &self.gfx.shadow,
                                        );
                                    }
                                }
                            }
                            if builder {
                                let (dx, dy) = positions[2];
                                paint.figure(
                                    workers,
                                    Job::Builder,
                                    None,
                                    false,
                                    (2, 0),
                                    (x + dx, y + dy),
                                );
                            }
                        }
                    }
                    for &(top, side) in rivals {
                        let cast = campaign.unwrap().cast(side.depot().owner);
                        paint.flags = workers.national(installed.unwrap().1, cast);
                        paint.color = campaign.unwrap().color_slot(side.depot().owner);
                        if side.has_headquarters() && n == side.depot().position {
                            occupied = true;
                            paint.headquarters(x, y, side, workers)
                        } else if let Some(b) = side.building_at(n) {
                            occupied = true;
                            let c = campaign.unwrap();
                            paint.flags = workers.national(
                                installed.unwrap().1,
                                c.cast(c.builder(n, side.depot().owner)),
                            );
                            paint.site(
                                side,
                                b,
                                workers,
                                (x, y),
                                defense(side, b),
                                crossing.contains(&n),
                            )
                        }
                        if let Some(flag) = top.flag(n) {
                            occupied = true;
                            for s in paint
                                .flags
                                .frames(flag.landing, top.improved_flag(n), phase)
                            {
                                blit_color(paint.dst, s, x, y, &self.gfx.shadow, paint.color)
                            }
                        }
                    }
                }
                if let Some(id) = (bits & ROAD != 0).then(|| net.flag_at(n)).flatten() {
                    occupied = true;
                    #[cfg(test)]
                    let _flags = probe::time("flags");
                    let landing = net.flag(id).unwrap().flag.landing;
                    for shape in sprites.frames(
                        landing,
                        net.state.improved_flag(n),
                        phase.wrapping_add(id.phase()),
                    ) {
                        blit(&mut self.indexed, shape, x, y, &self.gfx.shadow);
                    }
                    if let Some((l, _)) = economy {
                        let mut paint = settlement::Painter {
                            color: 0,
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
                let local = if bits & OBJECT == 0 {
                    self.world.object(n)
                } else {
                    net.queries().object(n)
                };
                if bits & OBJECT == 0 || crate::world::bones(local) {
                    local
                } else {
                    rivals
                        .iter()
                        .find_map(|(top, _)| top.objects.get(&n).copied())
                        .unwrap_or(local)
                }
            } else {
                self.world.object(n)
            };
            if let Some(count) = crate::logistics::campaign::hull_boards(object) {
                occupied = true;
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
                            blit_part(&mut self.indexed, shape, x, y, &self.gfx.shadow, portion)
                        }
                    }
                }
            } else if let Some(remains) = Remains::read(object) {
                occupied = true;
                if draw_remains(&mut self.indexed, self.gfx, n, remains, phase, (x, y)) {
                    self.cues.push((n, 46, 0));
                }
            } else if let Some((shadow, image)) = self.gfx.scenery_in(object, phase, mission_art) {
                occupied = true;
                let art = self
                    .gfx
                    .pack
                    .as_ref()
                    .and_then(|p| p.sprite(object, (self.ambient / 8) as u8, n, level));
                if let Some(mask) = shadow.filter(|_| !art.is_some_and(|(_, own)| own)) {
                    blit(&mut self.indexed, mask, x, y, &self.gfx.shadow);
                }
                if let Some((art, _)) = art {
                    let owner = if art.mask.is_empty() {
                        None
                    } else {
                        installed
                            .map_or_else(|| self.world.owner(n), |(net, _)| net.queries().owner(n))
                            .map(|p| campaign.map_or(p, |c| c.color_slot(p)))
                    };
                    let dye = owner
                        .filter(|&slot| slot < 7)
                        .map(|p| self.gfx.palette[130 + 4 * usize::from(p)]);
                    blit_art(&mut self.indexed, art, grid.pixel((x, y)), dye);
                } else if let Some(shape) = image {
                    blit(&mut self.indexed, shape, x, y, &self.gfx.shadow);
                } else {
                    let category = match object & 0xfc00 {
                        0xc400 | 0xd000 => Coverage::Vegetation,
                        0xcc00 => Coverage::Granite,
                        _ => Coverage::Scenery,
                    };
                    self.indexed.missing(category, (x, y));
                }
            }
            if let Some((l, art)) = economy {
                if let Some((kind, size)) = l.signs_at(n) {
                    occupied = true;
                    for slot in [699, 680 + 3 * usize::from(kind) + usize::from(size)] {
                        if let Some(s) = self.gfx.shape(slot) {
                            blit(&mut self.indexed, s, x, y, &self.gfx.shadow)
                        }
                    }
                }
                for &(id, animal) in fauna.get(&n).into_iter().flatten() {
                    occupied = true;
                    let a = &art.animals[animal.kind as usize];
                    let dir = animal.facing as usize;
                    let pic = if l.carcass(n, id) {
                        a.dead
                    } else {
                        a.walk + dir * a.frames + usize::from(animal.frame) % a.frames
                    };
                    let (mut ax, mut ay) = (x, y);
                    if let (Some(m), Some((net, _))) = (animal.motion, construction) {
                        self.interpolating = true;
                        let (dx, dy) = step_offset(
                            net,
                            n,
                            m.direction,
                            m.remaining,
                            m.speed,
                            self.motion_substep,
                        );
                        ax += dx;
                        ay += dy;
                    }
                    for slot in [a.shadow + a.shadows[dir], pic] {
                        if let Some(sprite) = self.gfx.shape(1600 + slot) {
                            blit(&mut self.indexed, sprite, ax, ay, &self.gfx.shadow);
                        }
                    }
                }
            }
            if let Some((net, kit, _)) = helpers.filter(|&(_, _, omit)| omit != Some(n)) {
                if let Some(aid) = Aid::at(net, n) {
                    if let Some(marker) = kit.and_then(|k| k.marker(aid.slot(), grid.zoom)) {
                        occupied = true;
                        let percent = if aid == Aid::Flag {
                            FLAG_HELPER_PERCENT
                        } else {
                            BUILDING_HELPER_PERCENT
                        };
                        #[cfg(test)]
                        let percent = self.helper_percent.unwrap_or(percent);
                        blit_marker(
                            &mut self.indexed,
                            marker,
                            grid.pixel((x, y)),
                            helper_opacity(percent),
                        );
                    } else if let Some(marker) = self.gfx.shape(aid.slot()) {
                        occupied = true;
                        blit(&mut self.indexed, marker, x, y, &self.gfx.shadow);
                    }
                }
            }
            // MAPPOS::DrawObjects draws at the projected node after the
            // building helper and before its figures, including wrapped copies.
            if let (Some(ui), Some((run, _))) = (ui, session) {
                ui.building_labels(&mut self.indexed, self.gfx, run, n, grid.pixel((x, y)));
            }
            if let (Some(c), Some((net, flags)), Some((l, art))) = (campaign, construction, economy)
            {
                let mut paint = settlement::Painter {
                    color: 0,
                    node: n,
                    cues: &mut self.cues,
                    dst: &mut self.indexed,
                    gfx: self.gfx,
                    flags,
                    phase,
                };
                if let Some(here) = visitors.get(&n) {
                    occupied = true;
                    for &(side, w) in here {
                        paint.flags =
                            art.national(installed.unwrap().1, c.cast(side.depot().owner));
                        paint.color = c.color_slot(side.depot().owner);
                        self.interpolating |= w.motion.is_some();
                        paint.worker(net, side, w, art, (x, y), self.motion_substep);
                    }
                }
                for (id, v) in c
                    .ships()
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| v.position() == n)
                {
                    let mut remaining = v.remaining();
                    occupied = true;
                    if remaining != 0 {
                        self.interpolating = true;
                        remaining += 15 - self.motion_substep;
                    }
                    let (sx, sy) = step_offset(net, n, v.facing(), remaining, 0, 0);
                    let (x, y) = (x + sx, y + sy);
                    let dir = v.facing() as usize;
                    let image = dir * 2 + if v.sailing() { 12 } else { 0 };
                    for slot in [image + 1, image] {
                        if let Some(s) = &self.gfx.boats[slot] {
                            blit(paint.dst, s, x, y, &self.gfx.shadow)
                        }
                    }
                    if v.expedition {
                        if let Some(s) = &self.gfx.boats[30 + dir] {
                            blit(paint.dst, s, x, y, &self.gfx.shadow)
                        }
                    }
                    let (dx, dy) =
                        [(-1, -70), (5, -63), (5, -63), (3, -70), (0, -64), (3, -64)][dir];
                    for i in 0..=usize::from(v.expedition) {
                        if let Some(s) =
                            &self.gfx.boats[40 + ((l.tick() % 6) as usize + id + 2 * i) % 6]
                        {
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
            if let (Some((net, flags)), Some((l, art))) = (construction, economy) {
                for &(owner, job, mut motion) in arrivals.get(&n).into_iter().flatten() {
                    occupied = true;
                    let (side, national) = if owner == l.depot().owner {
                        (l, flags)
                    } else if let Some(&(_, side)) =
                        rivals.iter().find(|(_, s)| s.depot().owner == owner)
                    {
                        (
                            side,
                            art.national(installed.unwrap().1, campaign.unwrap().cast(owner)),
                        )
                    } else {
                        continue;
                    };
                    let mut paint = settlement::Painter {
                        color: campaign.map_or(owner, |c| c.color_slot(owner)),
                        node: n,
                        cues: &mut self.cues,
                        dst: &mut self.indexed,
                        gfx: self.gfx,
                        flags: national,
                        phase,
                    };
                    if motion.speed != 0 {
                        self.interpolating = true;
                        motion.remaining =
                            motion.remaining.saturating_add(15 - self.motion_substep);
                    }
                    let door = if motion.direction == NorthWest {
                        n
                    } else {
                        motion.from
                    };
                    let ground = std::iter::once(l)
                        .chain(rivals.iter().map(|&(_, s)| s))
                        .find(|s| {
                            s.building_at(door).is_some()
                                || (s.has_headquarters() && s.depot().position == door)
                        })
                        .unwrap_or(side);
                    if let Some(c) = campaign {
                        let builder = c.builder(door, ground.depot().owner);
                        paint.flags = art.national(installed.unwrap().1, c.cast(builder));
                    }
                    let at = paint.step_position(net, ground, art, motion, (x, y), 0);
                    paint.flags = national;
                    paint.figure(
                        art,
                        job,
                        None,
                        false,
                        (
                            motion.direction as usize,
                            if motion.speed == 0 {
                                6 // DrawMapFigure's standing frame
                            } else {
                                usize::from((255 - motion.remaining) / 32)
                            },
                        ),
                        at,
                    );
                }
                for &f in fighting.get(&n).into_iter().flatten() {
                    occupied = true;
                    let c = campaign.unwrap();
                    let cast = c.cast(f.owner);
                    if let Some(step) = art.fight(cast, f) {
                        let mut paint = settlement::Painter {
                            color: c.color_slot(f.owner),
                            node: n,
                            cues: &mut self.cues,
                            dst: &mut self.indexed,
                            gfx: self.gfx,
                            // The shared ready scripts draw walkers. Resolve
                            // their uniforms from the same fighter as the
                            // script, even when the home nation isn't Roman.
                            flags: art.national(installed.unwrap().1, cast),
                            phase,
                        };
                        paint.script(art, step, x, y);
                    }
                }
            }
            if let (Some((_, flags)), Some((l, workers)), Some(here)) = (
                construction,
                economy,
                (bits & WORKER != 0).then(|| actors.get(&n)).flatten(),
            ) {
                let mut paint = settlement::Painter {
                    color: 0,
                    node: n,
                    cues: &mut self.cues,
                    dst: &mut self.indexed,
                    gfx: self.gfx,
                    flags,
                    phase,
                };
                for worker in here {
                    #[cfg(test)]
                    let initial = paint.dst.sprites;
                    occupied = true;
                    self.interpolating |= worker.motion.is_some();
                    paint.worker(
                        construction.unwrap().0,
                        l,
                        worker,
                        workers,
                        (x, y),
                        self.motion_substep,
                    );
                    #[cfg(test)]
                    if paint.dst.sprites > initial {
                        probe::worker(worker.id);
                    }
                }
            }
            if !resample && occupied {
                self.object_tiles.push(i);
            }
        }
        // MAPVIEW::DrawOverlay draws stones after all map objects and
        // before any cursor, selection or desktop layers.
        if let (Some(c), Some((l, art)), Some((net, _))) = (campaign, economy, construction) {
            for shot in c.projectiles(l.tick()) {
                self.draw_projectile(camera, net, art, shot);
            }
        }
    }

    fn frame(&mut self, palette_step: usize, with_desktop: bool) -> IndexedFrame<'_> {
        let indexed = if with_desktop {
            &mut self.desktop
        } else {
            &mut self.indexed
        };
        if let Some(t) = &indexed.trace {
            t.hud(&mut indexed.ink, indexed.size, self.probe_mouse);
        }
        #[cfg(test)]
        let _palette = probe::time("palette");
        let mut colors = self.gfx.palette;
        colors[240..248].rotate_left(palette_step % 8);
        colors[248..252].rotate_left(palette_step % 4);
        IndexedFrame {
            indices: indexed,
            artist: &indexed.ink,
            palette: colors,
            pixels: &mut self.pixels,
        }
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
        overlay::draw(
            &mut self.pixels,
            self.indexed.size,
            node,
            tick,
            fps,
            self.indexed.trace.is_some(),
        );
        overlay::status(&mut self.pixels, self.indexed.size, status);
        &self.pixels
    }

    fn project_tiles(
        &mut self,
        camera: Camera,
        campaign: Option<&crate::logistics::campaign::Campaign>,
    ) {
        #[cfg(test)]
        let _project = probe::time("project");
        self.visible.clear();
        let size = self.terrain.size;
        let ((origin_x, origin_y), grid) = camera.viewport();
        #[cfg(test)]
        let _bounds = probe::time("bounds");
        let (width, height) = grid.extent(size);
        // Project unwrapped nodes so seam-crossing faces stay local.
        let left = origin_x.div_euclid(STEP_X) - 3;
        let right = (origin_x + width).div_euclid(STEP_X) + 2;
        let top = origin_y.div_euclid(STEP_Y) - 3;
        // The Roman harbor flame reaches 115 + 26 pixels above its node.
        const MAX_SPRITE_RISE: i32 = 141;
        let bottom = (origin_y + height + self.max_lift + MAX_SPRITE_RISE).div_euclid(STEP_Y);
        #[cfg(test)]
        drop(_bounds);
        let world = self.world;
        let grades = &self.grades;
        let vertex = |n| {
            let (x, mut y) = project(world, n);
            if let Some(&height) = grades.get(&world.wrap(n)) {
                y += (i32::from(world.elevation(n)) - i32::from(height)) * HEIGHT_SCALE;
            }
            Vertex {
                x: x - origin_x,
                y: y - origin_y,
                light: i32::from(terrain_light(world, grades, n)),
            }
        };
        // A vertex belongs to several faces. Sample height, grading,
        // illumination and sight once, keeping the unwrapped screen position.
        let pitch = (right - left + 3) as usize;
        self.projected.clear();
        for y in top..=bottom + 1 {
            for x in left - 1..=right + 1 {
                let n = Node { x, y };
                #[cfg(test)]
                let _sight = probe::time("sight");
                let seen = campaign.is_none_or(|c| c.seen(world.wrap(n)));
                #[cfg(test)]
                drop(_sight);
                self.projected.push((vertex(n), seen));
            }
        }
        for y in top..=bottom {
            for x in left..=right {
                let i = (y - top) as usize * pitch + (x - left + 1) as usize;
                let se = i + pitch + (y & 1) as usize;
                let points = [i, i + 1, se, se - 1].map(|j| self.projected[j]);
                self.visible.push(VisibleTile {
                    node: world.wrap(Node { x, y }),
                    corners: points.map(|p| p.0),
                    seen: points.map(|p| p.1),
                });
            }
        }
    }

    fn paint_terrain(
        &mut self,
        camera: Camera,
        campaign: Option<&crate::logistics::campaign::Campaign>,
        terrain_changed: bool,
    ) {
        let world = self.world;
        let size = self.terrain.size;
        #[cfg(test)]
        let _terrain = probe::time("terrain");
        let mut changed = Vec::new();
        if let Some(old) = self.last_view.filter(|_| terrain_changed) {
            // A reveal can wrap around a large area that was already lit.
            // Bound damage independently in disjoint horizontal strips.
            const BAND: i32 = STEP_Y * 2;
            changed.resize(((size.h + BAND - 1) / BAND) as usize, Clip::empty(size));
            let (dx, dy) = camera.scroll_from(old, world);
            // Compare at the same camera before shifting. A grade can move
            // a face and relight its neighbors. Include both footprints.
            std::mem::swap(&mut self.visible, &mut self.previous_tiles);
            self.project_tiles(old, campaign);
            for (before, after) in self.previous_tiles.iter().zip(&self.visible) {
                if before != after {
                    for corners in [before.corners, after.corners] {
                        let mut rect = Clip::empty(size);
                        let grid = old.viewport().1;
                        // Outward bounds include magnified fringe pixels.
                        let pad = if old.zoom() == Zoom::ORIGINAL { 0 } else { 3 };
                        for sign in [-1, 1] {
                            rect.include(
                                corners.map(|v| {
                                    let (x, y) = grid.pixel((v.x, v.y));
                                    Vertex {
                                        x: x + dx + sign * pad,
                                        y: y + dy + sign * pad,
                                        ..v
                                    }
                                }),
                                size,
                            );
                        }
                        for y in rect.top / BAND..(rect.bottom + BAND - 1) / BAND {
                            let strip = &mut changed[y as usize];
                            strip.left = strip.left.min(rect.left);
                            strip.right = strip.right.max(rect.right);
                            strip.top = strip.top.min(rect.top.max(y * BAND));
                            strip.bottom = strip.bottom.max(rect.bottom.min((y + 1) * BAND));
                        }
                    }
                }
            }
        }
        let [horizontal, vertical] = if self.last_view == Some(camera) {
            [Clip::empty(size); 2]
        } else {
            self.project_tiles(camera, campaign);
            let delta = self.last_view.map(|old| camera.scroll_from(old, world));
            scroll_terrain(&mut self.terrain, delta)
        };
        changed.retain(|clip| clip.left < clip.right);
        for clip in &changed {
            clip.clear(&mut self.terrain);
        }
        // Replay all faces intersecting a damaged rectangle in draw order.
        let grid = self.terrain.grid;
        let damage: Vec<_> = [horizontal, vertical]
            .into_iter()
            .chain(changed)
            .filter(|c| c.left < c.right && c.top < c.bottom)
            .map(|c| (c, c.native(grid)))
            .collect();
        #[cfg(test)]
        let _faces = probe::time("faces");
        let pattern = raster::Pattern::new(world, camera);
        let lower = |n| world.get(Layer::Lower, n) & 63;
        let right_tex = |n| world.get(Layer::Right, n) & 63;
        for tile in &self.visible {
            let n = tile.node;
            let [a, b, c, d] = tile.corners;
            for &(clip, native) in &damage {
                if !native.intersects([a, b, c, d]) {
                    continue;
                }
                let lower_face = [a.moved(0, -1), c.moved(1, 1), d.moved(-1, 1)];
                let right_face = [a.moved(-1, -1), b.moved(1, -1), c.moved(0, 1)];
                let (lo, rt) = (lower(n), right_tex(n));
                let gfx = self.gfx;
                let dst = &mut self.terrain;
                // Gold draws a partial fringe at one quarter of normal illumination.
                let [a_seen, b_seen, c_seen, d_seen] = tile.seen;
                let lower_seen = u8::from(a_seen) + u8::from(c_seen) + u8::from(d_seen);
                let right_seen = u8::from(a_seen) + u8::from(b_seen) + u8::from(c_seen);
                let mut draw = |mut points: [Vertex; 3],
                                mut mat: crate::assets::Material,
                                nodes: Option<[Node; 3]>,
                                seen: u8,
                                ground: u8,
                                edge: Option<(usize, bool)>| {
                    if seen == 0 {
                        return;
                    }
                    if seen < 3 {
                        for p in &mut points {
                            p.light = if mat.flat { 16 } else { p.light >> 2 }
                        }
                        mat.flat = false;
                    }
                    // An installed edge wedge lies outside the source face.
                    let texture = gfx.pack.as_ref().and_then(|pack| {
                        if nodes.is_none()
                            && ground == crate::assets::visual::FLOWER_MEADOW
                            && pack.detail(ground).is_none()
                        {
                            None
                        } else {
                            pack.base(ground)
                        }
                    });
                    let mix = texture.and(nodes).map(|points| {
                        raster::Materials::new(
                            world,
                            gfx.pack.as_ref().unwrap(),
                            points,
                            ground,
                            &self.grades,
                        )
                    });
                    if let Some(t) = &mut dst.trace {
                        t.ground(ground, edge.map(|(strip, _)| strip));
                    }
                    if !dst.surf.is_empty() {
                        dst.face = ambient::Sample::face(ground, seen < 3);
                    }
                    raster::paint(
                        dst,
                        gfx,
                        points,
                        mat,
                        nodes.is_none(),
                        clip,
                        texture.map(|t| {
                            (
                                t,
                                raster::Pattern {
                                    fringe: seen < 3,
                                    highlight: dst.trace.as_ref().is_some_and(|t| t.terrain()),
                                    damp_strip: matches!(edge, Some((_, true)))
                                        && matches!(ground, 3 | 4 | 7),
                                    ..pattern
                                },
                                mix.as_ref(),
                            )
                        }),
                    )
                };
                draw(
                    lower_face,
                    gfx.material(lo, Face::Lower),
                    Some([n, n.adjacent(SouthEast), n.adjacent(SouthWest)]),
                    lower_seen,
                    lo,
                    None,
                );
                draw(
                    right_face,
                    gfx.material(rt, Face::Right),
                    Some([n, n.adjacent(East), n.adjacent(SouthEast)]),
                    right_seen,
                    rt,
                    None,
                );
                let mut blend = |v: [Vertex; 3], center, ground, neighbors: [u8; 3], seen| {
                    for (i, other) in neighbors.into_iter().enumerate() {
                        let edge = [v[i], v[(i + 1) % 3], center];
                        if self.shore.is_some()
                            && (shoreline::water(ground) || shoreline::water(other))
                        {
                            continue;
                        }
                        if let Some((mat, strip)) = gfx.blend(ground, other) {
                            if gfx.pack.as_ref().is_some_and(|p| {
                                p.ground(ground).is_some() && p.ground(other).is_some()
                            }) {
                                continue;
                            }
                            draw(
                                edge,
                                mat,
                                None,
                                seen,
                                other,
                                Some((strip, matches!(ground, 5 | 6 | 19))),
                            )
                        }
                    }
                };
                blend(
                    lower_face,
                    centroid(a, c, d),
                    lo,
                    [
                        rt,
                        right_tex(n.adjacent(SouthWest)),
                        right_tex(n.adjacent(West)),
                    ],
                    lower_seen,
                );
                blend(
                    right_face,
                    centroid(a, b, c),
                    rt,
                    [lower(n.adjacent(NorthEast)), lower(n.adjacent(East)), lo],
                    right_seen,
                );
            }
        }
        if !self.terrain.surf.is_empty() {
            let colors = ambient::Colors::from_pack(self.gfx.pack.as_deref());
            for (clip, _) in damage {
                colors.prepare(
                    &mut self.terrain,
                    camera,
                    clip,
                    world,
                    self.shore.as_deref(),
                );
            }
        }
    }
}

// Shift only cached ground. Sprites and HUD are always composited separately.
// Copy rows from the bottom first when scrolling down to avoid overlap.
fn scroll_terrain(terrain: &mut Surface, delta: Option<(i32, i32)>) -> [Clip; 2] {
    let full = Clip::full(terrain.size);
    let stride = terrain.stride();
    let (dx, dy) = delta.unwrap_or((full.right, full.bottom));
    if dx.abs() >= full.right || dy.abs() >= full.bottom {
        terrain.fill(0);
        terrain.ink.fill(0);
        terrain.surf.fill(Default::default());
        if let Some(t) = &mut terrain.trace {
            t.ids.fill(0);
        }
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
        let range = src..src + (right - left) as usize;
        terrain.copy_within(range.clone(), dst);
        if !terrain.ink.is_empty() {
            if let Some(t) = &mut terrain.trace {
                t.ids.copy_within(range.clone(), dst);
            }
            if !terrain.surf.is_empty() {
                terrain.surf.copy_within(range.clone(), dst);
            }
            terrain.ink.copy_within(range, dst);
        }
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
        clip.clear(terrain);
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

/// Draw the remapped smoke mask before its paired fire sprite. The
/// phase-zero sound uses the same visible-pose deduplication as workers.
fn draw_remains(
    dst: &mut Surface,
    gfx: &Graphics,
    n: Node,
    remains: Remains,
    phase: u8,
    (x, y): (i32, i32),
) -> bool {
    let (slot, cue) = match remains {
        Remains::Fire { large, visits } => {
            let frame =
                (usize::from(phase) + usize::from(visits) + 3 * n.x as usize + 2 * n.y as usize)
                    & 7;
            let index = 8 * usize::from(large) + frame;
            if let Some(mask) = gfx.shape(2530 + index) {
                blit(dst, mask, x, y, &gfx.fire_smoke);
            }
            (2500 + index, frame == 0)
        }
        Remains::Ashes { large, .. } => (2524 + usize::from(large), false),
    };
    if let Some(image) = gfx.shape(slot) {
        blit(dst, image, x, y, &gfx.shadow);
    }
    cue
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
    let (x, y) = dst.grid.pixel((x, y));
    for span in shape.at_zoom(dst.grid.zoom) {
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
    #[cfg(test)]
    let _blit = probe::time(
        if shape.spans.first().is_some_and(|s| s.pixels.is_empty()) {
            "shadow"
        } else {
            "blit"
        },
    );
    let id = dst.shape_id(shape);
    let zoom = dst.grid.zoom;
    let (x, y) = dst.grid.pixel((x, y));
    if percent == 100 {
        blit_runs(dst, id, x, y, shadow, shape.at_zoom(zoom).iter());
    } else {
        let (edge, rest) = shape.revealed(zoom, percent);
        blit_runs(dst, id, x, y, shadow, edge.iter().chain(rest));
    }
}

fn blit_art(
    dst: &mut Surface,
    art: &crate::assets::visual::Level,
    (x, y): (i32, i32),
    dye: Option<u32>,
) {
    let id = dst.trace.as_ref().map_or(0, |t| t.sprite(art));
    blit_level(dst, art, (x, y), dye, id, 255, 0);
}

// These are target percentages of the fully covered body, not additional
// attenuation of the already translucent artwork.
const FLAG_HELPER_PERCENT: u32 = 65;
const BUILDING_HELPER_PERCENT: u32 = 75;
const BAKED_HELPER_ALPHA: u32 = 232;

fn helper_opacity(percent: u32) -> u32 {
    let divisor = 100 * BAKED_HELPER_ALPHA;
    ((percent * 255 * 255 + divisor / 2) / divisor).min(255)
}

fn blit_marker(
    dst: &mut Surface,
    marker: &crate::assets::visual::Level,
    at: (i32, i32),
    opacity: u32,
) {
    // Shared controls are available even on fully indexed landscapes.
    if dst.ink.is_empty() {
        dst.ink.resize(dst.len(), 0);
    }
    let id = dst.trace.as_ref().map_or(0, |t| t.sprite(marker));
    blit_level(dst, marker, at, None, id, opacity, 0);
}

fn blit_level(
    dst: &mut Surface,
    art: &crate::assets::visual::Level,
    (x, y): (i32, i32),
    dye: Option<u32>,
    id: u32,
    opacity: u32,
    inset: i32,
) {
    use crate::assets::visual::over;
    let [ax, ay] = art.anchor;
    let (left, top) = (x - ax, y - ay);
    let stride = dst.stride();
    let x0 = left.max(inset);
    let x1 = (left + art.w as i32).min(dst.size.w - inset);
    let y0 = top.max(inset);
    let y1 = (top + (art.pixels.len() / art.w) as i32).min(dst.size.h - inset);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    #[cfg(test)]
    {
        dst.sprites += 1;
    }
    for row in y0..y1 {
        let start = row as usize * stride;
        let src = (row - top) as usize * art.w + (x0 - left) as usize;
        let len = (x1 - x0) as usize;
        let line = &mut dst.ink[start + x0 as usize..start + x1 as usize];
        for (i, (out, &c)) in line.iter_mut().zip(&art.pixels[src..src + len]).enumerate() {
            let c = if opacity == 255 {
                c
            } else {
                crate::assets::visual::scale(c, opacity)
            };
            if c == 0 {
                continue;
            }
            let index = start + x0 as usize + i;
            let provenance = dst
                .trace
                .as_mut()
                .and_then(|trace| trace.mark(id, index, 1));
            let color = if let Some(rgb) = dye {
                // Coverage of the installed team swatch was filtered with
                // the source. Keep unmarked petals and cutouts intact.
                art.tinted(src + i, if provenance.is_some() { 0xff00d8 } else { rgb })
            } else {
                c
            };
            let color = provenance.map_or(color, |o| coverage::highlight(o, color, index));
            *out = if color >> 24 == 255 {
                color
            } else {
                over(color, *out)
            };
        }
    }
}

fn blit_runs<'a>(
    dst: &mut Surface,
    id: u32,
    x: i32,
    y: i32,
    shadow: &[u8; 256],
    spans: impl Iterator<Item = &'a Span>,
) {
    let size = dst.size;
    let stride = dst.stride();
    #[cfg(test)]
    let mut counted = false;
    for Span {
        x: dx,
        y: dy,
        len,
        pixels,
    } in spans
    {
        let row = y + dy;
        let left = x + dx;
        let start = 0.max(left);
        let end = (left + *len as i32).min(size.w);
        if !(0..size.h).contains(&row) || end <= start {
            continue;
        }
        #[cfg(test)]
        if !counted {
            dst.sprites += 1;
            counted = true;
        }
        let offset = row as usize * stride;
        let range = offset + start as usize..offset + end as usize;
        let first = range.start;
        let width = range.len();
        if pixels.is_empty() {
            dst.shade_ink(range.start, range.len());
            for out in &mut dst[range] {
                *out = shadow[usize::from(*out)];
            }
        } else {
            let source = &pixels[(start - left) as usize..(end - left) as usize];
            dst.cover(range.start, range.len());
            dst[range].copy_from_slice(source);
        }
        if id != 0 {
            dst.tag(id, first, width, pixels.is_empty());
        }
    }
}

#[cfg(test)]
mod tests;

#[test]
fn masked_art_respects_coverage_clipping_and_player_slot() {
    use crate::assets::visual::{shadow, Level};
    let mut dst = Surface::world(Resolution { w: 2, h: 1 }, Some(shadow()));
    let art = Level {
        w: 3,
        anchor: [1, 0],
        pixels: vec![0xff0000ff, 0x80640000, 0xff00ff00],
        mask: vec![0x000000ff, 0x80000000, 0x0000ff00],
    };
    blit_art(&mut dst, &art, (0, 0), Some(0x0000ff));
    assert_eq!(dst.ink, [0x80000080, 0xff00ff00]);
    dst.cover(0, 1);
    blit_art(&mut dst, &art, (0, 0), None);
    assert_eq!(dst.ink, [0x80640000, 0xff00ff00]);
}
