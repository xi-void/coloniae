//! Gold WALKER / ABOB lists use shared row dictionaries.
use super::{invalid, read, shapes::shade_row, FlagSprites, Graphics, Reader, Result, Shape};
use crate::logistics::{Job, Material};
use std::path::Path;

pub struct Workers {
    fights: super::scripts::Fights,
    pub(crate) catapult: [Vec<super::PoseStep>; 6],
    pub(crate) launch_offsets: [(i32, i32); 6],
    pub(crate) sites: Vec<Vec<SiteArt>>,
    pub(crate) academy_sign: Option<Shape>,
    nations: Vec<FlagSprites>,
    cast: [u8; 12],
    pub(crate) stable: [(i32, i32); 3],
    pub(crate) harbor: [(i32, i32); 12],
    pub(crate) stable_frames: [u8; 40],
    pub(crate) rowing: Vec<Shape>,
    pub(crate) boat_offsets: [(i32, i32); 6],
    pub(crate) pack_offsets: [(i32, i32); 48],
    pub(crate) animals: Vec<AnimalArt>,
    professions: [[(usize, bool); 30]; 4],
    output: std::collections::BTreeMap<(usize, usize), (usize, bool)>,
    jobs: std::collections::BTreeMap<usize, Vec<Pose>>,
    loads: Vec<Vec<Pose>>,
    pub(crate) work: Vec<Option<Shape>>,
}
pub(crate) struct AnimalArt {
    pub walk: usize,
    pub frames: usize,
    pub shadow: usize,
    pub dead: usize,
    pub shadows: [usize; 6],
}
pub(crate) struct SiteArt {
    pub smoke: Option<(i32, i32)>,
    pub animation: Option<(i32, i32)>,
    pub pennant: (i32, i32),
    pub threat: (i32, i32),
    pub door: (i32, i32),
    pub sign: (i32, i32),
    pub start: usize,
    pub spots: [(i32, i32); 6],
}
impl SiteArt {
    fn read(data: &[u8], nation: usize, kind: usize) -> Result<Self> {
        let pos = 0x1c8718 + (nation * 32 + kind) * 36;
        let record = data
            .get(pos..pos + 36)
            .ok_or_else(|| invalid("missing national building anchors"))?;
        let mut r = Reader(record);
        let smoke = r.word()? != 0;
        let chimney = (i32::from(r.word()? as i16), i32::from(r.word()? as i16));
        let door = (i32::from(r.word()? as i16), i32::from(r.word()? as i16));
        let pennant = (i32::from(r.word()? as i16), i32::from(r.word()? as i16));
        let animated = r.word()? != 0;
        let animation = (i32::from(r.word()? as i16), i32::from(r.word()? as i16));
        let threat = if (25..=28).contains(&kind) {
            let i = 0x1c9998 + nation * 8 + (kind - 25) * 2;
            (i32::from(data[i] as i8), i32::from(data[i + 1] as i8))
        } else {
            (0, 0)
        };
        let start = usize::from(record[21]);
        if start >= 6 {
            return Err(invalid("invalid builder start"));
        }
        let spots = std::array::from_fn(|i| {
            (
                i32::from(record[22 + i] as i8),
                i32::from(record[28 + i] as i8),
            )
        });
        Ok(Self {
            smoke: smoke.then_some(chimney),
            animation: animated.then_some(animation),
            door,
            sign: (i32::from(record[34] as i8), i32::from(record[35] as i8)),
            start,
            spots,
            pennant,
            threat,
        })
    }
}
pub(crate) struct Pose {
    pub back: Shape,
    pub body: Shape,
}

impl Workers {
    pub(crate) fn artwork(&self, mut visit: impl FnMut(&str, usize, usize, bool, &Shape)) {
        let military: std::collections::BTreeSet<_> = self.fights.pictures().collect();
        for (slot, s) in self.work.iter().enumerate() {
            if let Some(s) = s {
                visit("ROM_BOBS", 0, slot, military.contains(&slot), s);
            }
        }
        let uniforms = |body| {
            self.professions
                .iter()
                .any(|row| Job::RANKS.iter().any(|&job| row[job as usize].0 == body))
        };
        for (name, id, frames, soldier) in self
            .jobs
            .iter()
            .map(|(&id, frames)| ("JOBS", id, frames, uniforms(id)))
            .chain(
                self.loads
                    .iter()
                    .enumerate()
                    .map(|(id, frames)| ("CARRIER", id, frames, false)),
            )
        {
            for (i, p) in frames.iter().enumerate() {
                visit(name, id, 2 * i, soldier, &p.back);
                visit(name, id, 2 * i + 1, soldier, &p.body);
            }
        }
    }

    pub(crate) fn nations(&self) -> &[FlagSprites] {
        &self.nations
    }

    pub(crate) fn fight(
        &self,
        cast: u8,
        f: crate::logistics::campaign::Fighter,
    ) -> Option<super::PoseStep> {
        let nation = *self.cast.get(usize::from(cast))?;
        self.fights.step(usize::from(nation), f)
    }
    pub(crate) fn national<'a>(&'a self, roman: &'a FlagSprites, cast: u8) -> &'a FlagSprites {
        match self
            .cast
            .get(usize::from(cast))
            .copied()
            .unwrap_or_default()
        {
            0 => roman,
            n => &self.nations[usize::from(n) - 1],
        }
    }
    pub fn load(root: &Path, gfx: &Graphics, flags: &FlagSprites) -> Result<Self> {
        if [0, 250, 251, 254].iter().any(|&i| flags.shape(i).is_none())
            || (900..948)
                .chain(3100..3106)
                .chain(3150..3170)
                .chain(2222..=2224)
                .any(|i| gfx.shape(i).is_none())
        {
            return Err(invalid("missing HQ, worker or ware frame"));
        }
        let folder = root.join("DATA/BOBS");
        let jobs = read(&folder.join("JOBS.BOB"))?;
        let loads = read(&folder.join("CARRIER.BOB"))?;
        let exe = super::records(root)?;
        crate::world::WorldRules::parse(&exe)?;
        let row = |i: usize| &exe[0x1cb96c + i * 8..][..8];
        let body = |i: usize| (usize::from(row(i)[1]), row(i)[2] != 0);
        // JOBINFO is nation-major. In particular, the five military ranks
        // walk in distinct uniforms before switching to the fight archive.
        if exe.len() < 0x1cb96c + 4 * 72 * 8 {
            return Err(invalid("truncated national job records"));
        }
        let professions: [[_; 30]; 4] =
            std::array::from_fn(|nation| std::array::from_fn(|i| body(nation * 72 + i)));
        let mut output = std::collections::BTreeMap::new();
        // JOBS.BOB output poses distinguish a miner carrying stone from a
        // quarry worker. The metalworker also needs the shared tool poses.
        for i in 30..72 {
            let r = row(i);
            if r[0] == 1 && r[7] < 31 {
                let job = if Material::TOOLS.iter().any(|&t| t as u8 == r[7]) {
                    Job::Metalworker as usize
                } else {
                    usize::from(r[6])
                };
                output.insert((job, usize::from(r[7])), body(i));
            }
        }
        let bodies: std::collections::BTreeSet<_> = professions
            .iter()
            .flatten()
            .chain(output.values())
            .map(|&(i, _)| i)
            .collect();
        if gfx
            .carry
            .iter()
            .any(|&i| gfx.shape(2200 + i).is_none() || gfx.shape(2350 + i).is_none())
        {
            return Err(invalid("missing flag ware or cargo art"));
        }
        let mut animals = Vec::new();
        for kind in 0..9 {
            let mut r = Reader(&exe[0x1cc6fc + 56 * kind + 8..]);
            let walk = r.length()?;
            let frames = r.length()?;
            // These full-memory records stand on the first frame of the
            // directional walk. A different layout needs its own lookup.
            let stand = r.length()?;
            let stand_frames = r.length()?;
            let dead = r.length()?;
            let shadow = r.length()?;
            let mut shadows = [0; 6];
            for v in &mut shadows {
                *v = r.length()?
            }
            if !(1..=8).contains(&frames)
                || (stand, stand_frames) != (walk, frames)
                || walk + 6 * frames > 500
                || dead >= 500
                || shadow >= 500
                || shadows.iter().any(|&v| v > 5)
            {
                return Err(invalid("invalid animal picture record"));
            }
            animals.push(AnimalArt {
                walk,
                frames,
                shadow,
                dead,
                shadows,
            });
        }
        // BOAT.LST is the six directional rowing sequences, separate
        // from the maritime ship sprites in BOOT_Z.LST.
        let rowing = super::shapes::ships(&read(&folder.join("BOAT.LST"))?)?
            .into_iter()
            .take(48)
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| invalid("missing boatman frame"))?;
        let mut anchors = Reader(
            exe.get(0x1c8634..0x1c864c)
                .ok_or_else(|| invalid("missing boat cargo anchors"))?,
        );
        let mut boat_offsets = [(0, 0); 6];
        for point in &mut boat_offsets {
            point.0 = i32::from(anchors.word()? as i16);
        }
        for point in &mut boat_offsets {
            point.1 = i32::from(anchors.word()? as i16);
        }
        let mut offsets = Reader(
            exe.get(0x1c8658..0x1c8718)
                .ok_or_else(|| invalid("missing pack cargo anchors"))?,
        );
        let mut pack_offsets = [(0, 0); 48];
        for point in &mut pack_offsets {
            point.0 = i32::from(offsets.word()? as i16) - 140;
        }
        for point in &mut pack_offsets {
            point.1 = i32::from(offsets.word()? as i16) - 80;
        }
        let stable = std::array::from_fn(|i| {
            let at = 0x1c9958 + i * 2;
            (i32::from(exe[at] as i8), i32::from(exe[at + 1] as i8))
        });
        let stable_frames = exe[0x1c9970..][..40].try_into().unwrap();
        let cast: [u8; 12] = std::array::from_fn(|i| exe[0x1c81e0 + i * 12]);
        if cast.iter().any(|&v| v >= 4) {
            return Err(invalid("unknown campaign nation"));
        }
        let nations = (1..4)
            .map(|nation| FlagSprites::national(root, flags.set, nation))
            .collect::<Result<Vec<_>>>()?;
        if nations
            .iter()
            .any(|art| [250, 251].iter().any(|&slot| art.shape(slot).is_none()))
        {
            return Err(invalid("missing national headquarters"));
        }
        // StartCatapult reads separate signed X and Y rows, then lifts
        // the stone another six pixels above the directional anchor.
        let mut launch = Reader(
            exe.get(0x1cb180..0x1cb198)
                .ok_or_else(|| invalid("missing catapult launch offsets"))?,
        );
        let mut launch_offsets = [(0, 0); 6];
        for offset in &mut launch_offsets {
            offset.0 = i32::from(launch.word()? as i16);
        }
        for offset in &mut launch_offsets {
            offset.1 = i32::from(launch.word()? as i16) - 6;
        }
        let work = super::shapes::work_art(&read(&root.join("DATA/CBOB/ROM_BOBS.LST"))?)?;
        let bytes = read(&root.join("DATA/ANIMDAT/ROM_ANIM.DAT"))?;
        let data = super::scripts::animation_data(&bytes)?.0;
        Ok(Self {
            fights: super::scripts::Fights::load(data, &exe)?,
            catapult: super::scripts::catapult(data, &work)?,
            launch_offsets,
            cast,
            nations,
            pack_offsets,
            rowing,
            boat_offsets,
            animals,
            stable,
            stable_frames,
            // National cargo and builder anchors directly precede the stable.
            harbor: std::array::from_fn(|i| {
                let at = 0x1c9940 + 2 * i;
                (i32::from(exe[at] as i8), i32::from(exe[at + 1] as i8))
            }),
            academy_sign: gfx.shape(46).map(super::academy::stop_sign),
            sites: (0..4)
                .map(|nation| {
                    let mut sites = (0..32)
                        .map(|k| SiteArt::read(&exe, nation, k))
                        .collect::<Result<Vec<_>>>()?;
                    let mut academy = SiteArt::read(
                        &exe,
                        nation,
                        crate::logistics::BuildingKind::Fortress as usize,
                    )?;
                    academy.door = (0, 0);
                    // The tilted sign fits the stone wall beyond the last arch.
                    academy.sign = (19, -26);
                    academy.smoke = None;
                    academy.animation = None;
                    sites.push(academy);
                    Ok(sites)
                })
                .collect::<Result<_>>()?,
            professions,
            output,
            jobs: bodies
                .into_iter()
                .map(|j| Ok((j, decode(&jobs, j)?)))
                .collect::<Result<_>>()?,
            loads: gfx
                .carry
                .iter()
                .map(|&j| decode(&loads, j))
                .collect::<Result<_>>()?,
            work,
        })
    }
    pub(crate) fn pose(
        &self,
        nation: usize,
        job: Job,
        cargo: Option<Material>,
        fat: bool,
        dir: usize,
        phase: usize,
    ) -> &Pose {
        let i = job as usize;
        let (frames, wide) = if let (Job::Helper, Some(m)) = (job, cargo) {
            (&self.loads[m as usize], fat)
        } else {
            let (body, wide) = cargo
                .and_then(|m| self.output.get(&(i, m as usize)).copied())
                .unwrap_or(self.professions[nation][i]);
            (
                &self.jobs[&body],
                if job == Job::Helper { fat } else { wide },
            )
        };
        &frames[usize::from(wide) * 48 + dir * 8 + phase]
    }
}

struct Rows<'a> {
    offsets: &'a [u8],
    hot: u8,
}

fn dictionary<'a>(r: &mut Reader<'a>) -> Result<&'a [u8]> {
    r.tag(501)?;
    let len = usize::from(r.word()?);
    r.take(len)
}
fn rows<'a>(r: &mut Reader<'a>) -> Result<Rows<'a>> {
    r.tag(500)?;
    let h = usize::from(r.byte()?);
    if h > 64 {
        return Err(invalid("oversized walker"));
    }
    Ok(Rows {
        offsets: r.take(h * 2)?,
        hot: r.byte()?,
    })
}
fn expand(rows: &Rows, data: &[u8], dy: i32) -> Result<Shape> {
    let mut spans = Vec::new();
    for (y, offset) in rows.offsets.as_chunks::<2>().0.iter().enumerate() {
        let pos = usize::from(u16::from_le_bytes(*offset));
        let mut row = Reader(
            data.get(pos..)
                .ok_or_else(|| invalid("walker row outside dictionary"))?,
        );
        shade_row(
            &mut row,
            32,
            -16,
            dy + y as i32 - i32::from(rows.hot),
            &mut spans,
        )?;
    }
    Ok(Shape {
        scales: Default::default(),
        spans,
        height: rows.offsets.len() / 2,
        hot_y: i32::from(rows.hot),
    })
}
fn decode(bytes: &[u8], body: usize) -> Result<Vec<Pose>> {
    let mut r = Reader(bytes);
    r.tag(502)?;
    let backs = dictionary(&mut r)?;
    let shadow = (0..96).map(|_| rows(&mut r)).collect::<Result<Vec<_>>>()?;
    let dictionaries = (0..6)
        .map(|_| dictionary(&mut r))
        .collect::<Result<Vec<_>>>()?;
    let count = r.word()?;
    let pictures = (0..count)
        .map(|_| rows(&mut r))
        .collect::<Result<Vec<_>>>()?;
    let n = usize::from(r.word()?);
    if n < (body + 1) * 96 || r.0.len() != n * 4 {
        return Err(invalid("invalid walker step table"));
    }
    let mut frames = Vec::with_capacity(96);
    for (i, s) in shadow.iter().enumerate() {
        let (fat, dir, phase) = (i / 48, i / 8 % 6, i % 8);
        let step = body * 96 + phase * 12 + fat * 6 + dir;
        let mut record = Reader(&r.0[step * 4..]);
        let pic = pictures
            .get(usize::from(record.word()?))
            .ok_or_else(|| invalid("missing walker frame"))?;
        let dy = i32::from(record.word()? as i16);
        frames.push(Pose {
            back: expand(s, backs, 0)?,
            body: expand(pic, dictionaries[dir], dy)?,
        });
    }
    Ok(frames)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_shared_rows_and_hotspots() {
        let row = Rows {
            offsets: &[1, 0, 1, 0],
            hot: 4,
        };
        let shape = expand(&row, &[0, 0x82, 1, 30], -1).unwrap();
        assert_eq!(shape.spans.len(), 2);
        assert_eq!(shape.spans[0].pixels, [129, 129]);
        assert_eq!((shape.spans[1].x, shape.spans[1].y), (-16, -4));
        for data in [&[][..], &[0, 0], &[0, 33], &[0, 0x41]] {
            assert!(expand(&row, data, 0).is_err());
        }
        assert!(decode(&[246, 1, 245, 1, 255, 255], 0).is_err());
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_soldier_uniforms_cover_all_nations_ranks_and_steps() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let gfx = Graphics::load(&root, 0).unwrap();
    let flags = FlagSprites::load(&root, 0).unwrap();
    let art = Workers::load(&root, &gfx, &flags).unwrap();
    assert_eq!(art.national(&flags, 9).nation, 3);
    for nation in 0..4 {
        for (rank, job) in Job::RANKS.into_iter().enumerate() {
            let body = 30 + nation * 6 + rank;
            for step in 0..48 {
                let pose = art.pose(nation, job, None, false, step / 8, step % 8);
                assert!(std::ptr::eq(pose, &art.jobs[&body][step]));
            }
        }
    }
}
