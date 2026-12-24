//! Compile the Roman work scripts and builder poses needed by the timber chain.
//! Calls, returns, sounds and changes to a tree do not consume display steps.
use super::{invalid, read, Reader, Result};
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct PoseStep {
    pub figure: bool,
    pub picture: u16,
    pub dx: i8,
    pub dy: i8,
    pub phase: u8,
    pub fell: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Scripts {
    pub build: [Vec<PoseStep>; 3],
    pub chop: Vec<PoseStep>,
    pub level: Vec<PoseStep>,
    pub mill: Vec<PoseStep>,
}

impl Scripts {
    pub(super) fn load(root: &Path) -> Result<Self> {
        let bytes = read(&root.join("DATA/ANIMDAT/ROM_ANIM.DAT"))?;
        let mut r = Reader(&bytes);
        r.tag(21111)?;
        let count = usize::from(r.word()?);
        if count * 6 != r.0.len() {
            return Err(invalid("invalid Roman script length"));
        }
        let chop = compile(r.0, 89)?;
        let level = compile(r.0, 3110)?;
        let mill = compile(r.0, 147)?;
        if !chop.iter().filter_map(|s| s.fell).eq(0..4) {
            return Err(invalid("invalid felling stages"));
        }
        let build = [
            compile(r.0, 3424)?,
            compile(r.0, 3386)?,
            compile(r.0, 3402)?,
        ];
        Ok(Self {
            chop,
            level,
            mill,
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
            mill: poses,
        }
    }
}
fn compile(data: &[u8], start: usize) -> Result<Vec<PoseStep>> {
    // COUNTERS::New stores the entry counter. Step preincrements it.
    let mut pc = start + 1;
    let mut ret = None;
    let mut out = Vec::new();
    let mut fell = None;
    for _ in 0..4096 {
        let Some(&[fig, lo, hi, x, y, op]) = data.get(pc * 6..pc * 6 + 6) else {
            return Err(invalid("script jumps outside table"));
        };
        let arg = u16::from_le_bytes([lo, hi]);
        let phase = (pc & 7) as u8;
        pc += 1;
        match op {
            0 if ret.is_none() => {
                ret = Some(pc);
                pc = usize::from(arg);
            }
            1 if !out.is_empty() && fell == if start == 89 { Some(4) } else { None } => {
                return Ok(out)
            }
            2 => {
                pc = ret
                    .take()
                    .ok_or_else(|| invalid("script stack underflow"))?
            }
            3 if start == 89 && (1..=5).contains(&arg) && fell.is_none() => {
                fell = Some(arg as u8 - 1)
            }
            4 => {} // Sound has no simulation effect.
            255 if fig <= 1 => out.push(PoseStep {
                figure: fig != 0,
                picture: arg,
                dx: x as i8,
                dy: y as i8,
                phase,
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
