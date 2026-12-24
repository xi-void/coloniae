use super::{blit, FlagSprites, Graphics, Vertex, Workers, HEIGHT_SCALE, STEP_X, STEP_Y};
use crate::logistics::{Building, Duty, Job, Logistics, Material, Stage, Task, Worker};
use crate::roads::Network;

pub(super) struct Painter<'a> {
    pub dst: &'a mut [u8],
    pub node: crate::world::Node,
    pub cues: &'a mut Vec<(crate::world::Node, u8, u8)>,
    pub gfx: &'a Graphics,
    pub flags: &'a FlagSprites,
    pub phase: u8,
}
impl Painter<'_> {
    pub fn border(&mut self, corners: [Vertex; 4], bits: u8) {
        if bits & 0x70 == 0 {
            return;
        }
        let a = corners[0];
        let Some(marker) = self.flags.shape(0) else {
            return;
        };
        for (i, b) in corners[1..].iter().enumerate() {
            if bits & (16 << i) == 0 {
                continue;
            }
            for step in 0..=2 {
                blit(
                    self.dst,
                    marker,
                    a.x + (b.x - a.x) * step / 2,
                    a.y + (b.y - a.y) * step / 2,
                    &self.gfx.shadow,
                );
            }
        }
    }

    pub fn headquarters(&mut self, x: i32, y: i32, open: bool) {
        for slot in [251, 250, 254] {
            if slot != 254 || open {
                blit(
                    self.dst,
                    self.flags.shape(slot).unwrap(),
                    x,
                    y,
                    &self.gfx.shadow,
                );
            }
        }
        // Roman BLDINFO anchors the four manned HQ pennants.
        for i in 0..4 {
            let frame = (usize::from(self.phase) + 3 * i) % 8;
            blit(
                self.dst,
                self.gfx.shape(3162 + frame).unwrap(),
                x - 18,
                y - 114 + 3 * i as i32,
                &self.gfx.shadow,
            );
        }
    }
    fn pair(&mut self, slot: usize, x: i32, y: i32, pct: usize) {
        for i in [slot + 1, slot] {
            if let Some(s) = self.flags.shape(i) {
                super::blit_part(self.dst, s, x, y, &self.gfx.shadow, pct)
            }
        }
    }

    pub fn site(&mut self, l: &Logistics, b: &Building, art: &Workers, x: i32, y: i32) {
        let number = l.picture(b.kind);
        let base = 250 + 5 * number;
        let anchors = &art.sites[b.kind as usize];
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
                let phase = usize::from(self.phase);
                let mut draw = |shape: Option<&crate::assets::Shape>, (dx, dy): (i32, i32)| {
                    if let Some(s) = shape {
                        blit(self.dst, s, x + dx, y + dy, &self.gfx.shadow);
                    }
                };
                match b.kind {
                    Harbor => draw(
                        self.flags
                            .shape(500 + 5 * ((phase + usize::from(b.flag.phase())) & 7)),
                        (0, 0),
                    ),
                    Storehouse => {}
                    Catapult => draw(art.work.get(1776).and_then(Option::as_ref), (-7, -18)),
                    DonkeyBreeder => {
                        for i in 0..usize::from(b.productivity / 26) {
                            let frame = art.stable_frames[((l.tick() as usize + 15 * i) / 2) % 40];
                            draw(self.gfx.shape(2180 + usize::from(frame)), art.stable[i]);
                        }
                    }
                    k if k.garrison() > 0 && b.staffed() => {
                        let site = &art.sites[k as usize];
                        draw(
                            self.gfx
                                .shape(3162 + ((phase + usize::from(b.flag.phase())) & 7)),
                            (site.pennant.0, site.pennant.1 - 2),
                        );
                        draw(self.gfx.shape(3150 + (phase & 3)), site.threat);
                    }
                    _ => {}
                }
                if l.depot_at(b.position).is_some_and(|d| d.door_open()) {
                    draw(self.flags.shape(base + 4), (0, 0));
                }
                if let Some(step) = l.production_pose(b) {
                    self.script(art, step, x, y)
                }
            }
        }
    }

    // Traverse the installed builder anchors. This animation is cosmetic.
    // Bounce at the ends without consuming the gameplay generator.
    fn builder(&mut self, l: &Logistics, b: &Building, art: &Workers, x: i32, y: i32) {
        let a = &art.sites[b.kind as usize];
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
    fn script(&mut self, art: &Workers, step: crate::assets::PoseStep, x: i32, y: i32) {
        if step.sound != 0
            && (0..super::WIDTH as i32).contains(&x)
            && (0..super::HEIGHT as i32).contains(&y)
        {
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
                    _ => (Job::Woodcutter, None),
                };
                self.figure(art, job, load, false, (dir, usize::from(step.phase)), at)
            }
        } else if let Some(Some(s)) = art.work.get(usize::from(step.picture)) {
            blit(self.dst, s, at.0, at.1, &self.gfx.shadow);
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
            return;
        }
        let pose = art.pose(job, material, fat, dir, frame);
        for shape in [
            self.gfx.shape(900 + dir * 8 + frame).unwrap(),
            &pose.back,
            &pose.body,
        ] {
            blit(self.dst, shape, at.0, at.1, &self.gfx.shadow)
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

    pub fn worker(
        &mut self,
        net: &Network,
        l: &Logistics,
        w: &Worker,
        art: &Workers,
        mut x: i32,
        mut y: i32,
    ) {
        if matches!(w.duty, Duty::Workplace(_, Task::Inside | Task::Builder)) {
            return;
        }
        if let Some(pose) = l.field_pose(w.id).or_else(|| l.work_pose(w)) {
            self.script(art, pose, x, y);
            return;
        }
        let door = |n| {
            if n == l.depot().position {
                Some((3, 5))
            } else {
                l.building_at(n).map(|b| art.sites[b.kind as usize].door)
            }
        };
        let world = net.queries();
        let dir = w.facing as usize;
        let frame = if let Some(m) = w.motion {
            // Interpolate backwards from the projected destination. Shift
            // grade separately, preserving signed rounding on descending steps.
            let prev = w.node.adjacent(m.direction.opposite());
            let mut dx = (2 * (prev.x - w.node.x) + (prev.y & 1) - (w.node.y & 1)) * STEP_X / 2;
            let mut dy = (prev.y - w.node.y) * STEP_Y;
            if let Some((u, v)) = door(m.from) {
                dx += u;
                dy += v;
            }
            if let Some((u, v)) = door(w.node) {
                x += u;
                y += v;
                dx -= u;
                dy -= v;
            }
            let delta = i32::from(world.elevation(w.node)) - i32::from(world.elevation(m.from));
            let t = i32::from(m.remaining);
            x += (dx * t) >> 8;
            y += ((dy * t) >> 8) + ((delta * HEIGHT_SCALE * t) >> 8);
            usize::from(self.phase & 7)
        } else {
            6
        };
        self.figure(
            art,
            w.job,
            w.cargo.and_then(|id| l.ware(id)).map(|ware| ware.material),
            w.fat(),
            (dir, frame),
            (x, y),
        );
    }
}
