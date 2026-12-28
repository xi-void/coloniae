//! A bounded, disposable RGB sidecar. A bad picture cannot invalidate a slot.
//! S2T1 is always 640 x 360, with a snapshot fingerprint and a trailing CRC.
use super::*;
use settlers2_rs::{
    assets::{FlagSprites, Graphics, Workers},
    render::{Camera, CozySave, Renderer, Resolution},
};
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;

const WIDTH: usize = 640;
const HEIGHT: usize = 360;
const LEN: usize = WIDTH * HEIGHT * 3 + 12;

fn encode(rgb: &[u32], (w, h): (usize, usize), fingerprint: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(LEN);
    out.extend(b"S2T1");
    out.extend(fingerprint.to_le_bytes());
    // Center crop the current camera to the frame's aspect ratio.
    let cw = w.min(h * WIDTH / HEIGHT);
    let ch = h.min(w * HEIGHT / WIDTH);
    for y in 0..HEIGHT {
        let sy = (h - ch) / 2 + (2 * y + 1) * ch / (2 * HEIGHT);
        for x in 0..WIDTH {
            let sx = (w - cw) / 2 + (2 * x + 1) * cw / (2 * WIDTH);
            out.extend(&rgb[sy * w + sx].to_be_bytes()[1..]);
        }
    }
    out.extend(crc32fast::hash(&out).to_le_bytes());
    out
}

fn read(slot: &Path, fingerprint: u32) -> Option<Vec<u32>> {
    let path = slot.with_extension("s2rs.preview");
    let meta = fs::symlink_metadata(&path).ok()?;
    if !meta.is_file() || meta.len() != LEN as u64 {
        return None;
    }
    let mut bytes = vec![0; LEN];
    fs::File::open(path).ok()?.read_exact(&mut bytes).ok()?;
    if &bytes[..4] != b"S2T1"
        || bytes[4..8] != fingerprint.to_le_bytes()
        || bytes[LEN - 4..] != crc32fast::hash(&bytes[..LEN - 4]).to_le_bytes()
    {
        return None;
    }
    Some(
        bytes[8..LEN - 4]
            .as_chunks::<3>()
            .0
            .iter()
            .map(|p| u32::from_be_bytes([255, p[0], p[1], p[2]]))
            .collect(),
    )
}

fn write(slot: &Path, bytes: &[u8]) -> io::Result<()> {
    let target = slot.with_extension("s2rs.preview");
    let tmp = target.with_extension(format!("preview.{}.tmp", std::process::id()));
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&tmp)?;
    let result = f
        .write_all(bytes)
        .and_then(|_| f.sync_all())
        .and_then(|_| fs::rename(&tmp, target));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

impl Files {
    // Capture on the committing tick, before any subsequent pump or load.
    // The isolated renderer has no interface, diagnostic or coverage state.
    pub fn capture(
        &mut self,
        run: &Replay<'_>,
        camera: Camera,
        size: Resolution,
        gfx: &Graphics,
        art: (&FlagSprites, &Workers),
        cycle: usize,
    ) {
        let Some((path, fingerprint)) = self.picture.take() else {
            return;
        };
        let mut renderer = Renderer::with_resolution(run.world(), gfx, size);
        let rgb = renderer.draw_settlement(camera, cycle, run, art.0, art.1);
        if let Err(e) = write(&path, &encode(rgb, size.size(), fingerprint)) {
            eprintln!("Snapshot saved without preview: {e}");
        }
    }

    pub fn browse(&self) -> Vec<CozySave> {
        (0..ENTRY_COUNT)
            .filter_map(|slot| {
                let path = self.path(slot).ok()?;
                let meta = fs::symlink_metadata(&path).ok()?;
                let modified = meta.modified().ok();
                let save = Save::read(&path).ok();
                let info = save.as_ref().and_then(|s| Info::read(&path, s));
                let image = info.and_then(|i| read(&path, i.fingerprint));
                // Older slots also need a stable identity while the list is open.
                let fingerprint = info
                    .map(|i| i.fingerprint)
                    .or_else(|| fingerprint(save.as_ref()?).ok());
                let cast = save.as_ref().and_then(|s| s.player_cast(&self.root));
                Some(CozySave {
                    slot,
                    fingerprint,
                    serial: self.numbers[slot],
                    modified,
                    image,
                    cast,
                    map: save.as_ref().map(|s| s.map().to_owned()),
                    title: save.as_ref().map(|s| self.title(s)).unwrap_or_default(),
                    mission: save.as_ref().and_then(Save::mission),
                    tick: save.as_ref().map_or(0, Save::tick),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pictures_are_optional_bounded_and_bound_to_one_save() {
        let folder = env::temp_dir().join(format!("settlers-picture-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let slot = folder.join("slot-1.s2rs");
        fs::write(&slot, b"original").unwrap();
        assert!(read(&slot, 42).is_none());
        let mut b = encode(&vec![0x112233; 854 * 480], (854, 480), 42);
        write(&slot, &b).unwrap();
        assert_eq!(read(&slot, 42).unwrap(), vec![0xff112233; WIDTH * HEIGHT]);
        assert!(read(&slot, 41).is_none());
        b[20] ^= 1;
        write(&slot, &b).unwrap();
        assert!(read(&slot, 42).is_none());
        write(&slot, &b[..10]).unwrap();
        assert!(read(&slot, 42).is_none());
        assert_eq!(fs::read(slot).unwrap(), b"original");
        fs::remove_dir_all(folder).unwrap();
    }
}
