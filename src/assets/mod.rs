//! Read-only adapters. No installation paths or proprietary game data are compiled into the binary.
pub(crate) mod locale;
pub use locale::Language;
mod edition;
pub(crate) use edition::records;
pub use edition::{effect_metadata, Edition};
pub(crate) mod free;
mod graphics;
pub(crate) mod visual;
pub use visual::{VisualProfile, Visuals};
pub(crate) mod mission;
pub mod native;
pub use mission::Mission;
mod interface;
pub(crate) use interface::theme;
pub(crate) mod startup;
pub(crate) use interface::Glyphs;
pub use interface::InterfaceArt;
pub(crate) mod academy;
mod iff;
mod rules;
mod scripts;
mod shapes;
mod stock;
pub(crate) use scripts::{PoseStep, Scripts};
mod walkers;
pub use walkers::Workers;
mod terrain;

use std::io::{self, Read};
use std::path::Path;

pub use graphics::{Decoration, Graphics};
pub(crate) use graphics::{Face, Material, MissionArt};
pub use shapes::FlagSprites;
pub(crate) use shapes::{Shape, Span};
pub use terrain::Map;

type Result<T> = io::Result<T>;

fn invalid(reason: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason.into())
}

fn read(path: &Path) -> Result<Vec<u8>> {
    const LIMIT: u64 = 4 * 1024 * 1024;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(LIMIT + 1).read_to_end(&mut bytes))
        .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
    if bytes.len() as u64 > LIMIT {
        return Err(invalid(format!(
            "{} exceeds the 4 MiB read limit",
            path.display()
        )));
    }
    Ok(bytes)
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let (head, rest) = self
            .0
            .split_at_checked(len)
            .ok_or_else(|| invalid("truncated record"))?;
        self.0 = rest;
        Ok(head)
    }
    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn word(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn length(&mut self) -> Result<usize> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()) as usize)
    }
    fn tag(&mut self, expected: u16) -> Result<()> {
        let got = self.word()?;
        if got != expected {
            return Err(invalid(format!("expected object {expected}, found {got}")));
        }
        Ok(())
    }
    fn memory(&mut self) -> Result<&'a [u8]> {
        self.tag(1)?;
        let n = self.length()?;
        self.take(n)
    }
}
