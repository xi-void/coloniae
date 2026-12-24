use std::{
    io::Read,
    path::{Path, PathBuf},
};

pub(super) struct Entry {
    pub path: PathBuf,
    pub name: Vec<u8>,
    pub title: Vec<u8>,
    pub author: Vec<u8>,
    pub width: u16,
    pub height: u16,
    pub players: u8,
}

impl Entry {
    fn open(root: &Path, path: PathBuf) -> Option<Self> {
        let mut h = [0; 56];
        std::fs::File::open(root.join(&path))
            .ok()?
            .read_exact(&mut h)
            .ok()?;
        if &h[..10] != b"WORLD_V1.0" || h[34] > 2 || !(1..=7).contains(&h[35]) {
            return None;
        }
        let field = |raw: &[u8]| raw.split(|&v| v == 0).next().unwrap().to_vec();
        let name = path
            .file_stem()?
            .to_str()?
            .to_ascii_lowercase()
            .into_bytes();
        let width = u16::from_le_bytes([h[30], h[31]]);
        let height = u16::from_le_bytes([h[32], h[33]]);
        Some(Self {
            path,
            name,
            title: field(&h[10..30]),
            author: field(&h[36..]),
            width,
            height,
            players: h[35],
        })
    }
}

// Read only the header here. The regular WLD reader validates all layers
// and placement on Start. Directory order must never select the initial map.
pub(super) fn catalogue(root: &Path, dir: &str, ext: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    let folder = root.join(dir);
    if !folder.canonicalize().is_ok_and(|p| p.starts_with(root)) {
        return entries;
    }
    if let Ok(files) = folder.read_dir() {
        for file in files.flatten() {
            let relative = Path::new(dir).join(file.file_name());
            if !file.file_type().is_ok_and(|t| t.is_file())
                || !relative
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case(ext))
            {
                continue;
            }
            if let Some(item) = Entry::open(root, relative) {
                entries.push(item);
            }
        }
    }
    entries.sort_by(|a, b| (&a.name, &a.path).cmp(&(&b.name, &b.path)));
    entries
}
