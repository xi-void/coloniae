//! Gold WALKER / ABOB lists use shared row dictionaries.
use super::{invalid, read, shapes::shade_row, FlagSprites, Graphics, Reader, Result, Shape};
use crate::logistics::{Job, Material};
use std::path::Path;

pub struct Workers {
    pub(crate) sites: [SiteArt; 2],
    jobs: std::collections::BTreeMap<usize, Vec<Pose>>,
    loads: [Vec<Pose>; 3],
    pub(crate) work: Vec<Option<Shape>>,
}
pub(crate) struct SiteArt {
    pub door: (i32, i32),
    pub start: usize,
    pub spots: [(i32, i32); 6],
}
impl SiteArt {
    fn read(data: &[u8], kind: usize) -> Result<Self> {
        let pos = 0x1c8718 + kind * 36;
        let record = data
            .get(pos..pos + 36)
            .ok_or_else(|| invalid("missing Roman building anchors"))?;
        let mut r = Reader(&record[6..]);
        let door = (i32::from(r.word()? as i16), i32::from(r.word()? as i16));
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
        Ok(Self { door, start, spots })
    }
}
pub(crate) struct Pose {
    pub back: Shape,
    pub body: Shape,
}

impl Workers {
    pub fn load(root: &Path, gfx: &Graphics, flags: &FlagSprites) -> Result<Self> {
        if [0, 250, 251, 254].iter().any(|&i| flags.shape(i).is_none())
            || (900..948)
                .chain(3162..3170)
                .chain(2222..=2224)
                .any(|i| gfx.shape(i).is_none())
        {
            return Err(invalid("missing HQ, worker or ware frame"));
        }
        let folder = root.join("DATA/BOBS");
        let jobs = read(&folder.join("JOBS.BOB"))?;
        let loads = read(&folder.join("CARRIER.BOB"))?;
        let exe = read(&root.join("S2.EXE"))?;
        crate::world::WorldRules::parse(&exe)?;
        Ok(Self {
            sites: [SiteArt::read(&exe, 0)?, SiteArt::read(&exe, 5)?],
            jobs: [0, 5, 6, 22, 23, 61, 62]
                .into_iter()
                .map(|j| Ok((j, decode(&jobs, j)?)))
                .collect::<Result<_>>()?,
            loads: [
                decode(&loads, 22)?,
                decode(&loads, 23)?,
                decode(&loads, 24)?,
            ],
            work: super::shapes::work_art(&read(&root.join("DATA/CBOB/ROM_BOBS.LST"))?)?,
        })
    }
    pub(crate) fn pose(
        &self,
        job: Job,
        cargo: Option<Material>,
        fat: bool,
        dir: usize,
        phase: usize,
    ) -> &Pose {
        let frames = match (job, cargo) {
            (Job::Helper, Some(m)) => &self.loads[m as usize],
            _ => {
                &self.jobs[&match job {
                    Job::Helper => 0,
                    Job::Builder => 23,
                    Job::Leveler => 22,
                    Job::Carpenter => {
                        if cargo.is_some() {
                            62
                        } else {
                            6
                        }
                    }
                    Job::Woodcutter => {
                        if cargo.is_some() {
                            61
                        } else {
                            5
                        }
                    }
                }]
            }
        };
        &frames[usize::from(fat && job == Job::Helper) * 48 + dir * 8 + phase]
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
