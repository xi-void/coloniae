use super::{blit, FlagSprites, Graphics, Vertex, Workers, HEIGHT_SCALE, STEP_X, STEP_Y};
use crate::logistics::{Building, Duty, Job, Logistics, Material, Stage, Task, Worker};
use crate::roads::Network;

pub(super) enum Defense {
    Garrison { inside: usize, band: u8 },
    Catapult(crate::assets::PoseStep),
}

pub(super) struct Painter<'a> {
    pub color: u8,
    pub dst: &'a mut super::Surface,
    pub node: crate::world::Node,
    pub cues: &'a mut Vec<(crate::world::Node, u8, u8)>,
    pub gfx: &'a Graphics,
    pub flags: &'a FlagSprites,
    pub phase: u8,
}

pub(super) fn border(
    dst: &mut super::Surface,
    gfx: &Graphics,
    corners: [Vertex; 4],
    bits: u8,
    marker: &super::Shape,
    color: u8,
) {
    let a = corners[0];
    for (i, b) in corners[1..].iter().enumerate() {
        if bits & (16 << i) == 0 {
            continue;
        }
        for step in 0..=2 {
            super::blit_color(
                dst,
                marker,
                a.x + (b.x - a.x) * step / 2,
                a.y + (b.y - a.y) * step / 2,
                &gfx.shadow,
                color,
            );
        }
    }
}

impl Painter<'_> {
    pub fn headquarters(&mut self, x: i32, y: i32, l: &Logistics, art: &Workers) {
        #[cfg(test)]
        let _profile = super::probe::time("headquarters");
        let open = l.depot().door_open();
        for slot in [251, 250, 254] {
            if slot != 254 || open {
                if let Some(shape) = self.flags.shape(slot) {
                    blit(self.dst, shape, x, y, &self.gfx.shadow);
                }
            }
        }
        // A standard HQ always flies four, regardless of stores and reserves.
        self.pennants((x, y), art.sites[self.flags.nation][24].pennant, 0, 4);
    }

    // Gold DrawMapBuilding uses the building record number for Phase. Native
    // workplaces use their entrance ID, as for the other building cycles.
    pub(super) fn pennants(
        &mut self,
        (x, y): (i32, i32),
        (dx, dy): (i32, i32),
        offset: u8,
        inside: usize,
    ) {
        for i in 0..inside.min(4) {
            let frame = (usize::from(self.phase) + usize::from(offset) + 3 * i) & 7;
            if let Some(flag) = self.gfx.shape(3162 + frame) {
                super::blit_color(
                    self.dst,
                    flag,
                    x + dx,
                    y + dy - 2 + 3 * i as i32,
                    &self.gfx.shadow,
                    self.color,
                );
            }
        }
    }
    fn pair(&mut self, slot: usize, x: i32, y: i32, pct: usize) {
        for i in [slot + 1, slot] {
            if let Some(s) = self.flags.map_shape(i) {
                super::blit_part(self.dst, s, x, y, &self.gfx.shadow, pct)
            }
        }
    }

    fn production_effects(
        &mut self,
        kind: crate::logistics::BuildingKind,
        smoke: Option<(i32, i32)>,
        producing: bool,
        offset: usize,
        (x, y): (i32, i32),
    ) {
        let phase = usize::from(self.phase);
        let cycle = (phase + offset) & 7;
        if let Some((dx, dy)) = smoke.filter(|_| producing) {
            if let Some(smoke) = self.gfx.shape(700 + (offset & 3) * 8 + cycle) {
                blit(self.dst, smoke, x + dx, y + dy, &self.gfx.smoke);
            }
        }
        if kind == crate::logistics::BuildingKind::Mill {
            self.pair(460 + if producing { 5 * cycle } else { 0 }, x, y, 100);
        }
    }
    // Gold uses the low two game-time bits here, not the garrison pennant phase.
    pub(super) fn territorial_flag(
        &mut self,
        (dx, dy): (i32, i32),
        (x, y): (i32, i32),
        band: u8,
        tick: u64,
    ) {
        let slot = 3150 + 4 * usize::from(band) + (tick as usize & 3);
        if let Some(flag) = self.gfx.shape(slot) {
            super::blit_color(self.dst, flag, x + dx, y + dy, &self.gfx.shadow, self.color);
        }
    }

    pub fn site(
        &mut self,
        l: &Logistics,
        b: &Building,
        art: &Workers,
        (x, y): (i32, i32),
        defense: Option<Defense>,
        crossing: bool,
    ) {
        #[cfg(test)]
        let _profile = super::probe::time("site");
        let number = l.picture(b.kind);
        let base = 250 + 5 * number;
        let anchors = &art.sites[self.flags.nation][b.kind as usize];
        match b.stage {
            Stage::Leveling => self.pair(450, x, y, 100),
            Stage::Construction => {
                self.pair(455, x, y, 100);
                let progress = b.progress() as usize;
                self.pair(base + 2, x, y, (progress * 2).min(100));
                if progress > 50 {
                    self.pair(base, x, y, (progress - 50) * 2);
                }
                for i in 0..2 {
                    for j in 0..b.stock[i + 1] {
                        blit(
                            self.dst,
                            self.gfx.shape(2223 + i).unwrap(),
                            x + anchors.door.0 + i as i32 * 8,
                            y + anchors.door.1 - 4 * i32::from(j),
                            &self.gfx.shadow,
                        );
                    }
                }
                if b.builder_since != 0 {
                    self.builder(l, b, art, x, y);
                }
            }
            Stage::Ready => {
                self.pair(base, x, y, 100);
                use crate::logistics::BuildingKind::*;
                let producing = b.staffed() && b.started.is_some();
                let offset = usize::from(b.flag.phase());
                self.production_effects(b.kind, anchors.smoke, producing, offset, (x, y));
                let shadow = &self.gfx.shadow;
                let color = self.color;
                let draw = |dst: &mut super::Surface,
                            shape: Option<&crate::assets::Shape>,
                            (dx, dy): (i32, i32)| {
                    if let Some(s) = shape {
                        super::blit_color(dst, s, x + dx, y + dy, shadow, color);
                    }
                };
                match b.kind {
                    Catapult if defense.is_none() => draw(
                        self.dst,
                        art.work.get(1776).and_then(Option::as_ref),
                        (-7, -18),
                    ),
                    DonkeyBreeder => {
                        for i in 0..usize::from(b.productivity / 26) {
                            let frame = art.stable_frames[((l.tick() as usize + 15 * i) / 2) % 40];
                            draw(
                                self.dst,
                                self.gfx.shape(2180 + usize::from(frame)),
                                art.stable[i],
                            );
                        }
                    }
                    _ => {}
                }
                let open = match b.kind {
                    Harbor | Storehouse => l.depot_at(b.position).is_some_and(|d| d.door_open()),
                    Catapult => false,
                    _ => {
                        crossing
                            || !b.staffed()
                            || (producing
                                && matches!(b.kind, PigFarm | DonkeyBreeder | Mill | Bakery))
                    }
                };
                if open {
                    draw(self.dst, self.flags.shape(base + 4), (0, 0));
                }
                if b.kind == Harbor {
                    // DrawMapBuilding draws two independent layers in phase.
                    // The shared flame uses BLDINFO, the optional national
                    // lighthouse picture already has a building-relative hotspot.
                    let frame = (usize::from(self.phase) + offset) & 7;
                    if let Some((dx, dy)) = anchors.animation {
                        if let Some(flame) = self.gfx.shape(740 + frame) {
                            blit(self.dst, flame, x + dx, y + dy, shadow);
                        }
                    }
                    if let Some(light) = self.flags.shape(500 + 5 * frame) {
                        blit(self.dst, light, x, y, shadow);
                    }
                }
                if let Some(Defense::Garrison { inside, band }) = defense {
                    self.pennants((x, y), anchors.pennant, b.flag.phase(), inside);
                    self.territorial_flag(anchors.threat, (x, y), band, l.tick());
                }
                // Gold uses the same stopped state for ordinary production
                // and garrison coin orders. Read the actual economic switch.
                if !l.management().ordering(b.flag) {
                    let sign = if b.kind == Academy {
                        art.academy_sign.as_ref()
                    } else {
                        self.gfx.shape(46)
                    };
                    draw(self.dst, sign, anchors.sign);
                }
                let pose = match defense {
                    Some(Defense::Catapult(step)) => Some(step),
                    _ => l.production_pose(b),
                };
                if let Some(step) = pose {
                    self.script(art, step, x, y)
                }
            }
        }
    }

    // Traverse the installed builder anchors. This animation is cosmetic.
    // Bounce at the ends without consuming the gameplay generator.
    fn builder(&mut self, l: &Logistics, b: &Building, art: &Workers, x: i32, y: i32) {
        let a = &art.sites[self.flags.nation][b.kind as usize];
        let mut t = (l.tick() - b.builder_since) as i32;
        let (mut px, mut py) = (28, 28);
        let mut spot = a.start;
        let mut left = true;
        // The two six-point paths close after ten legs. Fast-forward cycles.
        let mut period = 0;
        for leg in 0..=21 {
            let (tx, ty) = a.spots[spot];
            let (dx, dy) = (tx - px, ty - py);
            let steps = dx.abs().max(dy.abs()).max(1);
            if t < steps {
                let d = match (dx > 0, dy.signum()) {
                    (true, 0) => 0,
                    (true, 1) => 1,
                    (false, 1) => 2,
                    (false, 0) => 3,
                    (false, _) => 4,
                    _ => 5,
                };
                self.figure(
                    art,
                    Job::Builder,
                    None,
                    false,
                    (d, self.phase as usize),
                    (x + px + dx * t / steps, y + py + dy * t / steps),
                );
                return;
            }
            px = tx;
            py = ty;
            t -= steps;
            let anim = &l.works.scripts.build[spot / 2];
            let len = if b.step > 0 { 2 * anim.len() as i32 } else { 0 };
            if t < len {
                self.script(art, anim[t as usize / 2], x + px, y + py);
                return;
            }
            t -= len;
            if spot == 0 {
                left = false
            } else if spot == 5 {
                left = true
            }
            spot = if left { spot - 1 } else { spot + 1 };
            if leg > 0 {
                period += steps + len;
            }
            if leg == 10 {
                t %= period;
            }
        }
    }
    pub(super) fn script(&mut self, art: &Workers, step: crate::assets::PoseStep, x: i32, y: i32) {
        if step.sound != 0 && self.dst.size.contains(self.dst.grid.pixel((x, y))) {
            self.cues.push((self.node, step.sound, step.phase));
        }
        let at = (x + i32::from(step.dx), y + i32::from(step.dy));
        if step.figure {
            let dir = usize::from(step.picture >> 8);
            if dir < 6 {
                let (job, load) = match step.picture as u8 {
                    0 => (Job::Helper, None),
                    3 => (Job::Forester, None),
                    5 => (Job::Stonemason, None),
                    6 => (Job::Hunter, None),
                    12 => (Job::Brewer, None),
                    14 => (Job::DonkeyBreeder, None),
                    16 => (Job::Minter, None),
                    18 => (Job::Armorer, None),
                    8 => (Job::Miller, None),
                    9 => (Job::Baker, None),
                    13 => (Job::PigBreeder, None),
                    71 => (Job::Helper, Some(Material::Water)),
                    rank @ 22..=26 => (Job::RANKS[usize::from(rank - 22)], None),
                    _ => (Job::Woodcutter, None),
                };
                self.figure(art, job, load, false, (dir, usize::from(step.phase)), at)
            }
        } else if let Some(Some(s)) = art.work.get(usize::from(step.picture)) {
            super::blit_color(self.dst, s, at.0, at.1, &self.gfx.shadow, self.color);
        } else {
            self.dst.missing(super::Coverage::Workers, at);
        }
    }
    pub(super) fn figure(
        &mut self,
        art: &Workers,
        job: Job,
        material: Option<Material>,
        fat: bool,
        (dir, frame): (usize, usize),
        at: (i32, i32),
    ) {
        if job == Job::Donkey {
            for slot in [2048 + dir % 3, 2000 + dir * 8 + frame] {
                if let Some(shape) = self.gfx.shape(slot) {
                    blit(self.dst, shape, at.0, at.1, &self.gfx.shadow);
                }
            }
            if let Some(ware) = material {
                let (dx, dy) = art.pack_offsets[dir * 8 + frame];
                // Gold draws SHP_CARGO over the same walking body. SHP_WARES
                // has a different size and hotspot for goods waiting at flags.
                if let Some(load) = self.gfx.shape(2350 + self.gfx.carry[ware as usize]) {
                    blit(self.dst, load, at.0 + dx, at.1 + dy, &self.gfx.shadow);
                }
            }
            return;
        }
        let pose = art.pose(self.flags.nation, job, material, fat, dir, frame);
        for shape in [
            self.gfx.shape(900 + dir * 8 + frame).unwrap(),
            &pose.back,
            &pose.body,
        ] {
            super::blit_color(self.dst, shape, at.0, at.1, &self.gfx.shadow, self.color)
        }
    }
    pub fn ware(&mut self, x: i32, y: i32, slot: usize, material: Material) {
        let distance = 2 + 3 * (slot / 2) as i32;
        let dx = if slot.is_multiple_of(2) {
            distance
        } else {
            -distance
        };
        let dy = if slot >= 6 { 0 } else { 5 - (slot / 2) as i32 };
        blit(
            self.dst,
            self.gfx
                .shape(2200 + self.gfx.carry[material as usize])
                .unwrap(),
            x + dx,
            y + dy,
            &self.gfx.shadow,
        );
    }

    pub(super) fn step_position(
        &self,
        net: &Network,
        l: &Logistics,
        art: &Workers,
        m: crate::logistics::Motion,
        (mut x, mut y): (i32, i32),
        substep: u8,
    ) -> (i32, i32) {
        let door = |n| {
            if l.has_headquarters() && n == l.depot().position {
                Some(art.sites[self.flags.nation][24].door)
            } else {
                l.building_at(n)
                    .map(|b| art.sites[self.flags.nation][b.kind as usize].door)
            }
        };
        let world = net.queries();

        // Interpolate backwards from the projected destination. Shift
        // grade separately, preserving signed rounding on descending steps.
        let prev = self.node.adjacent(m.direction.opposite());
        let mut dx = (2 * (prev.x - self.node.x) + (prev.y & 1) - (self.node.y & 1)) * STEP_X / 2;
        let mut dy = (prev.y - self.node.y) * STEP_Y;
        if let Some((u, v)) = door(m.from) {
            dx += u;
            dy += v;
        }
        if let Some((u, v)) = door(self.node) {
            x += u;
            y += v;
            dx -= u;
            dy -= v;
        }
        let delta = i32::from(world.elevation(self.node)) - i32::from(world.elevation(m.from));
        let (u, v) = walk_offset((dx, dy), delta, m.remaining, m.speed, substep);
        (x + u, y + v)
    }
    pub fn worker(
        &mut self,
        net: &Network,
        l: &Logistics,
        w: &Worker,
        art: &Workers,
        (mut x, mut y): (i32, i32),
        substep: u8,
    ) {
        #[cfg(test)]
        let _profile = super::probe::time("worker");
        if matches!(w.duty, Duty::Workplace(_, Task::Inside | Task::Builder)) {
            return;
        }
        if let Some(pose) = l.field_pose(w.id).or_else(|| l.work_pose(w)) {
            // DrawMapFigure uses the standing shadow under the hull script.
            if matches!(w.duty, Duty::Workplace(_, Task::Shipwright { .. })) {
                blit(
                    self.dst,
                    self.gfx.shape(900).unwrap(),
                    x,
                    y,
                    &self.gfx.shadow,
                );
            }
            self.script(art, pose, x, y);
            return;
        }
        let dir = w.facing as usize;
        let frame = if let Some(m) = w.motion {
            (x, y) = self.step_position(net, l, art, m, (x, y), substep);
            usize::from(self.phase & 7)
        } else {
            // DrawMapFigure hides the whole animal once it reaches the
            // building. The load stays assigned until the next service tick.
            if w.job == Job::Donkey && net.queries().object(w.node) & 0xc000 == 0x4000 {
                return;
            }
            6
        };
        let cargo = w.cargo.and_then(|id| l.ware(id)).map(|ware| ware.material);
        let equipped = w.boatman(net);
        if equipped && matches!(w.duty, Duty::Serve(_) | Duty::RecoverBoat { rowing: true }) {
            if w.motion.is_none() && net.queries().object(w.node) & 0xc000 == 0x4000 {
                return;
            }
            let stroke = if w.motion.is_some() { frame } else { 0 };
            super::blit_color(
                self.dst,
                &art.rowing[dir * 8 + stroke],
                x,
                y,
                &self.gfx.shadow,
                self.color,
            );
            if stroke == 1 && self.dst.size.contains(self.dst.grid.pixel((x, y))) {
                self.cues.push((self.node, 34, 1));
            }
            if let Some(ware) = cargo {
                let (dx, dy) = art.boat_offsets[dir];
                let lift = i32::from((1..=3).contains(&stroke));
                if let Some(load) = self.gfx.shape(2350 + self.gfx.carry[ware as usize]) {
                    blit(self.dst, load, x + dx, y + dy - lift, &self.gfx.shadow);
                }
            }
            return;
        }
        self.figure(
            art,
            w.job,
            cargo.or(equipped.then_some(Material::Boat)),
            !equipped && w.fat(),
            (dir, frame),
            (x, y),
        );
    }
}

/// Keep both Gold tick endpoints exact, including the two separate
/// arithmetic shifts on Y. Rounding them independently at *each display
/// sample* can wobble on slopes where the two contributions oppose.
pub(super) fn walk_offset(
    (dx, dy): (i32, i32),
    rise: i32,
    remaining: u8,
    speed: u8,
    substep: u8,
) -> (i32, i32) {
    let at = |t: u8| {
        let t = i32::from(t);
        (
            (dx * t) >> 8,
            ((dy * t) >> 8) + ((rise * HEIGHT_SCALE * t) >> 8),
        )
    };
    let (x, y) = at(remaining);
    if substep == 0 {
        return (x, y);
    }
    // No prediction across a junction, a pickup, or a terminal idle tick.
    let (u, v) = at(remaining.saturating_sub(speed));
    let sample = |a: i32, b: i32| a + (((b - a) * i32::from(substep) + 8) >> 4);
    (sample(x, u), sample(y, v))
}

#[cfg(test)]
mod beacon_tests;
#[cfg(test)]
mod donkey_tests;

#[test]
#[ignore = "requires German Gold game files"]
fn academy_stop_sign_stays_on_the_gateway_at_every_zoom() {
    use crate::{logistics::BuildingKind::Academy, render::Zoom};
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let gfx = Graphics::load(&root, 0).unwrap();
    let flags = FlagSprites::load(&root, 0).unwrap();
    let workers = Workers::load(&root, &gfx, &flags).unwrap();
    let slot = 250 + 5 * crate::assets::academy::PICTURE;
    let sign = workers.academy_sign.as_ref().unwrap();
    for national in std::iter::once(&flags).chain(workers.nations()) {
        let gateway = national.map_shape(slot).unwrap();
        assert_eq!(national.shape(slot).unwrap().height, 80);
        assert_eq!(gateway.height, 100);
        // Every other building, shadow and construction layer keeps its art.
        for i in 250..national.slots.len() {
            if i != slot {
                assert_eq!(
                    national.map_shape(i).map(std::ptr::from_ref),
                    national.shape(i).map(std::ptr::from_ref),
                    "national sprite {i}"
                );
            }
        }
        let (x, y) = workers.sites[national.nation][Academy as usize].sign;
        assert_eq!((x, y), (19, -26));
        for zoom in Zoom::ALL {
            let wall = gateway.at_zoom(zoom);
            let mark = sign.at_zoom(zoom);
            assert!(!mark.is_empty());
            for row in mark {
                let left = zoom.scale(x) + row.x;
                let top = zoom.scale(y) + row.y;
                assert!(
                    wall.iter().any(|s| s.y == top
                        && s.x <= left
                        && left + row.len as i32 <= s.x + s.len as i32),
                    "{zoom:?} at {left},{top}"
                );
            }
        }
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn national_production_phases_shadows_and_transport_art() {
    use super::WIDTH;
    use crate::logistics::BuildingKind::*;
    use std::{collections::BTreeSet, path::PathBuf};
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    for set in 0..3 {
        let gfx = Graphics::load(&root, set).unwrap();
        let roman = FlagSprites::load(&root, set).unwrap();
        let art = Workers::load(&root, &gfx, &roman).unwrap();
        assert!((30..36).all(|s| gfx.boats[s].is_some()));
        assert_eq!(art.rowing.len(), 48);
        for sequence in art.rowing.as_chunks::<8>().0 {
            assert!(sequence.iter().all(|s| !s.spans.is_empty()));
        }
        assert!(gfx
            .carry
            .iter()
            .all(|&index| gfx.shape(2350 + index).is_some()));
        assert!((2000..2051).all(|s| gfx.shape(s).is_some()));
        assert!((700..732).all(|s| gfx
            .shape(s)
            .is_some_and(|p| !p.spans.is_empty() && p.spans.iter().all(|r| r.pixels.is_empty()))));
        let mut nations = BTreeSet::new();
        let mut canvas = super::Surface::new(Default::default(), 0);
        let mut cues = vec![];
        for cast in 0..12 {
            let flags = art.national(&roman, cast);
            if !nations.insert(flags.nation) {
                continue;
            }
            let sites = &art.sites[flags.nation];
            for i in 0..8 {
                assert!(
                    flags.shape(460 + 5 * i).is_some() && flags.shape(461 + 5 * i).is_some(),
                    "set {set} nation {} sail {i}",
                    flags.nation
                );
            }
            if flags.nation == 0 {
                assert_eq!(sites[Bakery as usize].smoke, Some((-15, -25)));
                assert_eq!(sites[Armory as usize].smoke, Some((-36, -32)));
                assert_eq!(sites[Metalworks as usize].smoke, None);
            }
            let mut draw = |kind, enabled, phase| {
                canvas.fill(64);
                let mut paint = Painter {
                    color: 0,
                    node: crate::world::Node { x: 0, y: 0 },
                    dst: &mut canvas,
                    cues: &mut cues,
                    gfx: &gfx,
                    flags,
                    phase,
                };
                paint.production_effects(kind, sites[kind as usize].smoke, enabled, 3, (200, 220));
                canvas
                    .as_chunks::<WIDTH>()
                    .0
                    .iter()
                    .skip(30)
                    .take(280)
                    .flat_map(|row| row[60..340].iter().copied())
                    .collect::<Vec<_>>()
            };
            for kind in [Mill, Bakery, Armory] {
                let still = draw(kind, false, 0);
                assert_eq!(still.iter().any(|&v| v != 64), kind == Mill);
                if kind != Mill && sites[kind as usize].smoke.is_none() {
                    continue;
                }
                let mut phases = BTreeSet::new();
                for phase in 0..8 {
                    assert!(still == draw(kind, false, phase));
                    let moving = draw(kind, true, phase);
                    assert!(moving == draw(kind, true, phase + 8));
                    if kind == Mill && phase == 5 {
                        assert!(moving == still);
                    }
                    phases.insert(moving);
                }
                assert_eq!(
                    phases.len(),
                    8,
                    "{kind:?} set {set} nation {}",
                    flags.nation
                );
            }
        }
        assert_eq!(nations.len(), 4);
    }
}

#[test]
fn substeps_preserve_signed_grade_endpoints_and_never_overshoot() {
    // Includes both door-shifted and ordinary projected steps.
    for delta in [
        (-56, 0),
        (56, 0),
        (-28, -28),
        (28, -28),
        (-28, 28),
        (28, 28),
        (17, 36),
        (-17, -36),
    ] {
        for rise in -5..=5 {
            let at = |t: i32| {
                (
                    (delta.0 * t) >> 8,
                    ((delta.1 * t) >> 8) + ((rise * HEIGHT_SCALE * t) >> 8),
                )
            };
            for speed in [8, 14, 16, 20] {
                for left in [0u8, 1, 7, 14, 31, 128, 236, 242] {
                    let from = at(i32::from(left));
                    let to = at(i32::from(left.saturating_sub(speed)));
                    let mut prev = from;
                    for phase in 0..=16 {
                        let p = walk_offset(delta, rise, left, speed, phase);
                        if phase == 0 {
                            assert_eq!(p, from);
                        }
                        for (a, b, c) in [(prev.0, p.0, to.0), (prev.1, p.1, to.1)] {
                            assert!((a.min(c)..=a.max(c)).contains(&b));
                        }
                        prev = p;
                    }
                    assert_eq!(prev, to);
                }
            }
        }
    }
}

#[test]
fn display_samples_follow_the_committed_step_without_history_delay() {
    // Sixteen ticks for a level fixture edge. Compare a step function,
    // a one-tick history and the current-edge sample in logical pixels.
    for hz in [30u32, 60, 120] {
        let mut errors = [0u32; 3];
        for i in 0..hz {
            let t = i * 16 / hz;
            let phase = (i * 256 / hz) % 16;
            let left = 240 - t * 16;
            let x = |r, p| 56 + walk_offset((-56, 0), 0, r as u8, 16, p as u8).0;
            let positions = [
                x(left, 0),
                if t == 0 { 0 } else { x(left + 16, phase) },
                x(left, phase),
            ];
            for (e, p) in errors.iter_mut().zip(positions) {
                // Error in hundredths of a pixel, including pixel rounding.
                let ideal = ((t + 1) * hz + i * 16 % hz).min(16 * hz) * 5600 / (16 * hz);
                *e += (p as u32 * 100).abs_diff(ideal);
            }
        }
        println!(
            "hz={hz} mean_error_centipixels={:?}",
            errors.map(|v| v / hz)
        );
        assert!(errors[2] < errors[0] && errors[2] < errors[1]);
    }
}
