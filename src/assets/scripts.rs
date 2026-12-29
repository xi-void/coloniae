//! Compile the Roman work scripts and builder poses for supported workplaces.
//! Calls, returns, sounds and changes to a tree do not consume display steps.
use super::{invalid, read, Reader, Result};
use crate::logistics::{BuildingKind, Outdoor};
use std::{collections::BTreeMap, path::Path};

#[derive(serde::Serialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct PoseStep {
    pub figure: bool,
    pub picture: u16,
    pub dx: i8,
    pub dy: i8,
    pub phase: u8,
    // Cosmetic OP_SOUND belongs to presentation only, outside the rules CRC.
    #[serde(skip)]
    pub sound: u8,
    pub fell: Option<u8>,
}

#[derive(serde::Serialize, Default, Clone, Debug, PartialEq, Eq)]
pub(crate) struct Scripts {
    pub build: [Vec<PoseStep>; 3],
    pub chop: Vec<PoseStep>,
    pub level: Vec<PoseStep>,
    // M012 fixes the pose counts separately. Keep art and cues out of legacy
    // save fingerprints, even for an expedition-free M009 campaign.
    #[serde(skip)]
    pub(crate) geology: [Vec<PoseStep>; 2],
    #[serde(skip)]
    pub(crate) shipwright: Vec<PoseStep>,
    pub indoor: BTreeMap<BuildingKind, Vec<PoseStep>>,
    pub pictures: [usize; 32],
    plant: Vec<PoseStep>,
    quarry: Vec<PoseStep>,
    shoot: Vec<Vec<PoseStep>>,
    carcass: Vec<PoseStep>,
    pub(crate) plantable: Vec<u16>,
    pub(crate) species: [u8; 8],
    huntable: [bool; 9],
    #[serde(skip)]
    pub(crate) animal_gait: [(u8, u8); 9],
    sow: Vec<PoseStep>,
    harvest: Vec<PoseStep>,
    fish: Vec<Vec<PoseStep>>,
}

impl Scripts {
    pub(crate) fn huntable(&self, kind: u8) -> bool {
        self.huntable
            .get(usize::from(kind))
            .copied()
            .unwrap_or(false)
    }

    pub(crate) fn outside(&self, work: Outdoor) -> &[PoseStep] {
        match work {
            Outdoor::Plant => &self.plant,
            Outdoor::Quarry => &self.quarry,
            Outdoor::Shoot(dir) => &self.shoot[dir as usize],
            Outdoor::Dress => &self.carcass,
            Outdoor::Sow => &self.sow,
            Outdoor::Harvest => &self.harvest,
            Outdoor::Fish(dir) => &self.fish[dir as usize],
        }
    }

    pub(super) fn load(root: &Path, exe: &[u8]) -> Result<Self> {
        let bytes = read(&root.join("DATA/ANIMDAT/ROM_ANIM.DAT"))?;
        let r = animation_data(&bytes)?;
        let chop = compile(r.0, 89)?;
        let level = compile(r.0, 3110)?;
        let shipwright = compile(r.0, 3476)?;
        if shipwright.len() != 56 {
            return Err(invalid("unexpected German Gold hull script length"));
        }
        let geology = [compile(r.0, 3507)?, compile(r.0, 3617)?];
        if geology.each_ref().map(Vec::len) != [93, 19] {
            return Err(invalid("unexpected German Gold survey script length"));
        }
        let mut indoor = BTreeMap::new();
        let mut pictures = [0; 32];
        for k in BuildingKind::ALL
            .into_iter()
            .filter(|&k| k != BuildingKind::Academy)
        {
            let i = k as usize;
            let pic = Reader(&exe[0x1cb60d + 27 * i..]).word()? as usize;
            if pic >= 40 {
                return Err(invalid("invalid building picture"));
            }
            pictures[i] = pic;
            let entry = Reader(&exe[0x1cb380 + 2 * i..]).word()?;
            if entry != u16::MAX {
                indoor.insert(k, compile(r.0, entry as usize)?);
            }
        }
        if !chop.iter().filter_map(|s| s.fell).eq(0..4) {
            return Err(invalid("invalid felling stages"));
        }
        let build = [
            compile(r.0, 3424)?,
            compile(r.0, 3386)?,
            compile(r.0, 3402)?,
        ];
        let plantable: Vec<_> = (0..9u16)
            .filter(|&i| exe[0x1cc26c + usize::from(i) * 4 + 1] == 1)
            .collect();
        if plantable.is_empty() {
            return Err(invalid("missing plantable tree types"));
        }
        // ANIMAL::huntable also controls the population limit in a forest.
        let mut huntable = [false; 9];
        for (i, flag) in huntable.iter_mut().enumerate() {
            let at = 0x1cc6fc + 56 * i;
            *flag = match Reader(
                exe.get(at..)
                    .ok_or_else(|| invalid("missing animal record"))?,
            )
            .word()?
            {
                0 => false,
                1 => true,
                _ => return Err(invalid("invalid animal hunting flag")),
            };
        }
        let mut animal_gait = [(0, 1); 9];
        for (i, pair) in animal_gait.iter_mut().enumerate() {
            let at = 0x1cc6fc + 56 * i;
            let record = exe
                .get(at..at + 8)
                .ok_or_else(|| invalid("missing animal gait"))?;
            let mut habitat = Reader(&record[2..6]);
            if (habitat.word()?, habitat.word()?) != (u16::from(i == 6), u16::from(i == 0)) {
                return Err(invalid("unexpected swimming or snow species"));
            }
            *pair = (record[6], record[7]);
            if pair.0 > 3 || !matches!(pair.1, 1 | 2 | 4) {
                return Err(invalid("invalid animal gait"));
            }
        }
        let mut species = [0; 8];
        let mut table = Reader(
            exe.get(0x1cc6ec..)
                .ok_or_else(|| invalid("missing species table"))?,
        );
        for kind in &mut species {
            let i = table.word()?;
            if huntable.get(usize::from(i)) != Some(&true) {
                return Err(invalid("invalid huntable animal"));
            }
            *kind = i as u8;
        }
        Ok(Self {
            plantable,
            huntable,
            animal_gait,
            species,
            plant: compile(r.0, 211)?,
            quarry: compile(r.0, 178)?,
            carcass: compile(r.0, 2906)?,
            shoot: [2453, 2884, 2895, 2937, 2948, 2959]
                .into_iter()
                .map(|pc| compile(r.0, pc))
                .collect::<Result<_>>()?,
            chop,
            level,
            geology,
            shipwright,
            pictures,
            indoor,
            sow: compile(r.0, 743)?,
            harvest: compile(r.0, 895)?,
            fish: [2701, 2762, 2823, 2518, 2579, 2640]
                .into_iter()
                .map(|i| compile(r.0, i))
                .collect::<Result<_>>()?,
            build,
        })
    }
    #[cfg(test)]
    pub(crate) fn fixture() -> Self {
        let poses = vec![PoseStep::default(); 3];
        Self {
            build: Default::default(),
            chop: poses.clone(),
            level: poses.clone(),
            geology: Default::default(),
            shipwright: vec![PoseStep::default(); 56],
            indoor: Default::default(),
            pictures: [0; 32],
            plantable: vec![0],
            species: [1; 8],
            animal_gait: [(0, 1); 9],
            huntable: std::array::from_fn(|i| matches!(i, 1..=5 | 8)),
            plant: poses.clone(),
            quarry: poses.clone(),
            shoot: vec![poses.clone(); 6],
            carcass: poses.clone(),
            sow: poses.clone(),
            harvest: poses.clone(),
            fish: vec![poses; 6],
        }
    }
}

pub(super) fn animation_data(bytes: &[u8]) -> Result<Reader<'_>> {
    let mut r = Reader(bytes);
    r.tag(21111)?;
    if usize::from(r.word()?) * 6 != r.0.len() {
        return Err(invalid("invalid Roman script length"));
    }
    Ok(r)
}

// romanim.hpp numbers the six catapult counters in Direction::ALL order.
// Keep these frames with the display resources, outside save fingerprints.
pub(super) fn catapult(data: &[u8], art: &[Option<super::Shape>]) -> Result<[Vec<PoseStep>; 6]> {
    let mut scripts: [Vec<PoseStep>; 6] = Default::default();
    for (direction, script) in scripts.iter_mut().enumerate() {
        *script = compile(data, 3206 + direction * 30)?;
        if script.len() != 28
            || script
                .iter()
                .any(|s| s.figure || !matches!(art.get(usize::from(s.picture)), Some(Some(_))))
        {
            return Err(invalid("invalid catapult animation"));
        }
    }
    Ok(scripts)
}

fn compile(data: &[u8], start: usize) -> Result<Vec<PoseStep>> {
    // COUNTERS::New stores the entry counter. Step preincrements it.
    let mut pc = start + 1;
    let mut ret = None;
    let mut out = Vec::new();
    let mut fell = None;
    let mut sound = 0;
    for _ in 0..4096 {
        let Some(&[fig, lo, hi, x, y, op]) = data.get(pc * 6..pc * 6 + 6) else {
            return Err(invalid("script jumps outside table"));
        };
        let arg = u16::from_le_bytes([lo, hi]);
        let phase = (pc & 7) as u8;
        pc += 1;
        match op {
            // ANIMS::Step has one return register. A second call replaces
            // it (e.g. the mill calls another sequence before returning).
            0 => {
                ret = Some(pc);
                pc = usize::from(arg);
            }
            1 if !out.is_empty() && fell == if start == 89 { Some(4) } else { None } => {
                return Ok(out)
            }
            2 => pc = ret.ok_or_else(|| invalid("script return without call"))?,
            3 if start == 89 && (1..=5).contains(&arg) && fell.is_none() => {
                fell = Some(arg as u8 - 1)
            }
            4 => sound = u8::try_from(arg).unwrap_or_default(),
            255 if fig <= 1 => out.push(PoseStep {
                figure: fig != 0,
                picture: arg,
                dx: x as i8,
                dy: y as i8,
                phase,
                sound: std::mem::take(&mut sound),
                fell: fell.take(),
            }),
            _ => return Err(invalid("invalid work instruction")),
        }
    }
    Err(invalid("work script exceeded step bound"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires German Gold game files"]
    fn catapult_counters_have_no_direct_or_delegated_sound_instructions() {
        let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let bytes = read(&root.join("DATA/ANIMDAT/ROM_ANIM.DAT")).unwrap();
        let steps = animation_data(&bytes).unwrap().0;
        // A builder sequence in the same archive calls audible subroutines.
        assert!(compile(steps, 3402).unwrap().iter().any(|p| p.sound != 0));
        // ANIMS::Step preincrements the counter. Inspect the raw operations
        // through END, since a sound just before END has no following pose.
        for dir in crate::world::Direction::ALL {
            let first = 3206 + 30 * dir as usize + 1;
            let mut ops = steps
                .as_chunks::<6>()
                .0
                .iter()
                .skip(first)
                .map(|step| step[5]);
            for frame in 0..28 {
                assert_eq!(ops.next(), Some(255), "{dir:?} pose {frame}");
            }
            assert_eq!(ops.next(), Some(1), "{dir:?} end");
        }
    }

    #[test]
    fn a_second_call_replaces_the_return_register() {
        let data = [
            [0; 6],
            [0, 3, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 7], // returning here would be invalid
            [0, 5, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 1],
            [0, 42, 0, 0, 0, 255],
            [0, 0, 0, 0, 0, 2],
        ]
        .concat();
        let steps = compile(&data, 0).unwrap();
        assert_eq!((steps.len(), steps[0].picture), (1, 42));
    }
    #[test]
    fn bounded_interpreter_and_zero_time_instructions() {
        let program = [
            [0, 0, 0, 0, 0, 1],
            [0, 4, 0, 0, 0, 0],
            [0, 2, 0, 0, 0, 4],
            [0, 0, 0, 0, 0, 1],
            [0, 12, 0, 255, 1, 255],
            [0, 0, 0, 0, 0, 2],
        ]
        .concat();
        let p = compile(&program, 0).unwrap();
        assert_eq!((p.len(), p[0].picture, p[0].dx), (1, 12, -1));
        for op in [0, 2, 3, 7] {
            let mut bad = program.clone();
            bad[11] = op;
            bad[7] = 1;
            assert!(compile(&bad, 0).is_err());
        }
        assert!(compile(&program[..26], 0).is_err());
    }
}

#[test]
fn sound_instruction_is_cosmetic_and_takes_no_tick() {
    let mut data = [[0; 6]; 5];
    data[1][1] = 22;
    data[1][5] = 4;
    data[2][5] = 255;
    data[3][5] = 255;
    data[4][5] = 1;
    let mut frames = compile(data.as_flattened(), 0).unwrap();
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[0].sound, 22);
    assert_eq!(frames[1].sound, 0);
    let canonical = bincode::serialize(&frames).unwrap();
    frames[0].sound = 0;
    assert_eq!(canonical, bincode::serialize(&frames).unwrap());
}

/// fightAnims is indexed by nation, rank and side. HITADD is an offset
/// into a reaction script, not a standalone program counter.
pub(super) struct Fights {
    table: [[u16; 7]; 40],
    sequences: BTreeMap<usize, Vec<PoseStep>>,
}

impl Fights {
    pub(super) fn load(data: &[u8], exe: &[u8]) -> Result<Self> {
        let mut r = Reader(
            exe.get(0x1cc290..)
                .ok_or_else(|| invalid("missing fight table"))?,
        );
        let mut table = [[0; 7]; 40];
        for row in &mut table {
            for id in row {
                *id = r.word()?;
            }
        }
        let mut starts = std::collections::BTreeSet::from([805, 5566]);
        for (i, row) in table.iter().enumerate() {
            for k in [0, 2, 3, 4, 6] {
                starts.insert(usize::from(row[k]));
            }
            for rank in 0..5 {
                starts.insert(
                    usize::from(row[5])
                        + usize::from(table[i / 10 * 10 + rank * 2 + (1 - i % 2)][1]),
                );
            }
        }
        let mut sequences = BTreeMap::new();
        for start in starts {
            let steps = compile(data, start)?;
            if steps.iter().any(|s| {
                if s.figure {
                    s.picture >> 8 >= 6 || !(22..=26).contains(&(s.picture as u8))
                } else {
                    s.picture >= 2600
                }
            }) {
                return Err(invalid("invalid soldier frame"));
            }
            sequences.insert(start, steps);
        }
        Ok(Self { table, sequences })
    }
    pub(super) fn pictures(&self) -> impl Iterator<Item = usize> + '_ {
        self.sequences
            .values()
            .flatten()
            .filter(|s| !s.figure)
            .map(|s| usize::from(s.picture))
    }

    pub(super) fn step(
        &self,
        nation: usize,
        f: crate::logistics::campaign::Fighter,
    ) -> Option<PoseStep> {
        use crate::logistics::campaign::Pose;
        let side = usize::from(f.right);
        let row = self.table[nation * 10 + 2 * usize::from(f.rank) + side];
        let start = match f.pose {
            Pose::Ready => usize::from(row[6]),
            Pose::Strike => usize::from(row[0]),
            Pose::Parry => usize::from(row[2]),
            Pose::Miss(alt) => usize::from(row[3 + usize::from(alt)]),
            Pose::Hit => {
                usize::from(row[5])
                    + usize::from(
                        self.table[nation * 10 + 2 * usize::from(f.enemy) + (1 - side)][1],
                    )
            }
            Pose::Fall => [805, 5566][side],
            _ => return None,
        };
        let seq = &self.sequences[&start];
        Some(seq[usize::from(f.frame).min(seq.len() - 1)])
    }
}
