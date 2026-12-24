//! Presentation-only adjunct to a v1 slot. Losing this file must never
//! prevent loading the snapshot or enable an unexpected autosave.
use super::{Interval, Save};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Info {
    pub number: u64,
    pub interval: Interval,
    pub fingerprint: u32,
}

impl Info {
    pub fn read(path: &Path, snapshot: &Save) -> Option<Self> {
        let path = path.with_extension("s2rs.info");
        let meta = fs::symlink_metadata(&path).ok()?;
        // Magic, serial, interval in minutes, save CRC and record CRC.
        let mut bytes = [0; 21];
        if !meta.is_file() || meta.len() != bytes.len() as u64 {
            return None;
        }
        File::open(path).ok()?.read_exact(&mut bytes).ok()?;
        if &bytes[..4] != b"S2I1" || bytes[17..] != crc32fast::hash(&bytes[..17]).to_le_bytes() {
            return None;
        }
        let number = u64::from_le_bytes(bytes[4..12].try_into().ok()?);
        let interval = Interval::ALL
            .into_iter()
            .find(|rate| rate.minutes() == bytes[12])?;
        let fingerprint = u32::from_le_bytes(bytes[13..17].try_into().ok()?);
        (number > 0
            && number <= i64::MAX as u64
            && fingerprint == crc32fast::hash(&snapshot.encode().ok()?))
        .then_some(Self {
            number,
            interval,
            fingerprint,
        })
    }

    // Only called for a sibling of a successfully committed, path-checked
    // save. An interrupted update leaves an absent or mismatched record.
    pub fn write(self, snapshot_path: &Path) -> io::Result<()> {
        let mut bytes = Vec::from(*b"S2I1");
        bytes.extend(self.number.to_le_bytes());
        bytes.push(self.interval.minutes());
        bytes.extend(self.fingerprint.to_le_bytes());
        bytes.extend(crc32fast::hash(&bytes).to_le_bytes());
        let target = snapshot_path.with_extension("s2rs.info");
        let tmp = target.with_extension(format!("{}.tmp", std::process::id()));
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&tmp)?;
        let result = file
            .write_all(&bytes)
            .and_then(|_| file.sync_all())
            .and_then(|_| fs::rename(&tmp, &target));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result?;
        File::open(target.parent().unwrap())?.sync_all()
    }
}
