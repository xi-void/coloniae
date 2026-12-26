//! Versioned locations in the two retail 1.51 data segments. Do not
//! interpret an unknown executable as a near match.
use super::{invalid, read, Result};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edition {
    German,
    English,
}

impl Edition {
    fn identify(data: &[u8]) -> Result<Self> {
        match (data.len(), crc32fast::hash(data)) {
            (1_939_570, 0x286fa457)
                if data[0x141645..].starts_with(b"15:21:40\0Aug 11 1997")
                    && data[0x140c17..].starts_with(b"Die Siedler II Gold Edition V1.51") =>
            {
                Ok(Self::German)
            }
            (1_934_962, 0x98c4e727)
                if data[0x13fa17..].starts_with(b"Die Siedler II Mission CD V1.51") =>
            {
                Ok(Self::English)
            }
            _ => Err(invalid(
                "unsupported S2.EXE (expected verified German Gold or English GOG 1.51)",
            )),
        }
    }

    pub fn detect(root: &Path) -> Result<Self> {
        Self::identify(&read(&root.join("S2.EXE"))?)
    }
    pub(crate) fn extension(self) -> &'static str {
        match self {
            Self::German => "GER",
            Self::English => "ENG",
        }
    }
}

// Use the existing record readers' address space for the two verified
// blocks only. The intervening code and pointers are never interpreted.
// Copy the later block first because the ranges overlap in scratch memory.
pub(crate) fn records(root: &Path) -> Result<Vec<u8>> {
    let mut data = read(&root.join("S2.EXE"))?;
    if Edition::identify(&data)? == Edition::English {
        for (src, dst, end) in [
            (0x1ccdbc, 0x1ce094, 0x1ce80c),
            (0x1c6f18, 0x1c81e0, 0x1cdba1),
        ] {
            data.copy_within(src..src + (end - dst), dst);
        }
    }
    Ok(data)
}

pub fn effect_metadata(root: &Path) -> Result<Vec<u8>> {
    let data = records(root)?;
    Ok(data[0x1ca0d0..0x1ca1d0].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_unknown_layouts() {
        for n in [0, 1_934_962, 1_939_570] {
            assert!(Edition::identify(&vec![0; n]).is_err());
        }
    }
}
