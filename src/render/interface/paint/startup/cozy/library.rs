//! Map catalogue and preview cache for the optional launcher. No Replay,
//! mission initialization, random draws or installed sprite dependencies.
use super::*;
use crate::{
    assets::{Map, Mission},
    world::Layer,
};
use std::{
    collections::{BTreeSet, VecDeque},
    fs,
    io::{Read, Write},
    os::unix::fs::OpenOptionsExt,
};

pub(super) fn decode(raw: &[u8]) -> String {
    raw.iter()
        .take_while(|&&b| b != 0)
        .map(|&b| match b {
            32..=126 => char::from(b),
            225 => 'ß',
            128..=164 => "Çüéâäà çêëèïîìÄ    ôöòûù ÖÜ     áíóúñ"
                .chars()
                .nth((b - 128) as usize)
                .unwrap_or(' '),
            _ => ' ',
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

pub(super) struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub author: String,
    search: String,
    pub dims: (u16, u16),
    pub players: u8,
    pub biome: usize,
    pub starts: Vec<(i32, i32)>,
}
impl Entry {
    fn open(root: &Path, path: PathBuf, translation: Option<&[u8]>) -> Option<Self> {
        let id = path.to_str()?;
        if id.len() > 1024 || id.chars().any(char::is_control) {
            return None;
        }
        let mut h = [0; 2352];
        fs::File::open(root.join(&path))
            .ok()?
            .read_exact(&mut h)
            .ok()?;
        let word = |i: usize| u16::from_le_bytes([h[i], h[i + 1]]);
        let dims = (word(2348), word(2350));
        if &h[..10] != b"WORLD_V1.0"
            || word(2342) != 10001
            || h[34] > 2
            || !(1..=7).contains(&h[35])
            || !(1..=256).contains(&dims.0)
            || !(2..=256).contains(&dims.1)
            || dims.1 % 2 != 0
        {
            return None;
        }
        let mut starts = Vec::new();
        for i in 0..7 {
            if let Some(at) = Mission::map_start(&h, i).ok()? {
                if starts.contains(&(at.x, at.y)) {
                    return None;
                }
                starts.push((at.x, at.y));
            }
        }
        let mut name = decode(translation.unwrap_or(&h[10..30]));
        if name.is_empty() {
            name = path.file_stem()?.to_str()?.into()
        }
        let author = decode(&h[36..56]);
        let search = format!("{name} {} {author} {id}", decode(&h[10..30])).to_lowercase();
        Some(Self {
            path,
            name,
            author,
            search,
            dims,
            players: h[35],
            biome: h[34] as usize,
            starts,
        })
    }
    pub fn valid_starts(&self, n: usize) -> bool {
        self.starts.len() >= n
            && self
                .starts
                .iter()
                .take(n)
                .all(|&(x, y)| x < i32::from(self.dims.0) && y < i32::from(self.dims.1))
    }
    pub fn dimensions(&self) -> String {
        dimensions(self.dims)
    }
}
pub(super) fn dimensions((w, h): (u16, u16)) -> String {
    format!("{w} × {h}")
}

fn discover(root: &Path, official: &[Vec<maps::Entry>]) -> Vec<Entry> {
    let mut list = official
        .iter()
        .flatten()
        .filter_map(|m| Entry::open(root, m.path.clone(), Some(&m.title)))
        .collect::<Vec<_>>();
    let mut folders = vec![PathBuf::from("WORLDS")];
    while let Some(dir) = folders.pop() {
        let folder = root.join(&dir);
        if !fs::symlink_metadata(&folder).is_ok_and(|m| m.is_dir()) {
            continue;
        }
        let Ok(files) = folder.read_dir() else {
            continue;
        };
        for file in files.flatten() {
            let Ok(kind) = file.file_type() else { continue };
            let path = dir.join(file.file_name());
            if kind.is_dir() && path.as_os_str().len() < 1024 {
                folders.push(path)
            } else if kind.is_file()
                && path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("swd") || s.eq_ignore_ascii_case("wld"))
            {
                if let Some(m) = Entry::open(root, path, None) {
                    list.push(m)
                }
            }
        }
    }
    list.sort_by_cached_key(|m| (m.name.to_lowercase(), m.path.clone()));
    list
}

#[derive(Default)]
pub(super) struct Filters {
    pub query: String,
    pub only: bool,
    pub descending: bool,
    pub biome: usize,
    pub players: usize,
    pub size: Option<(u16, u16)>,
}

pub(super) struct Preview {
    pub width: usize,
    pub pixels: Vec<u32>,
    pub description: String,
}

impl Preview {
    fn load(root: &Path, entry: &Entry) -> Option<Self> {
        let path = root.join(&entry.path).canonicalize().ok()?;
        if !path.starts_with(root) || !path.is_file() {
            return None;
        }
        let map = Map::load(&path).ok()?;
        let world = &map.world;
        let (w, h) = (world.width() as usize, world.height() as usize);
        if (w as u16, h as u16) != entry.dims || map.set as usize != entry.biome {
            return None;
        }
        let caption = path.with_extension("txt");
        let description =
            if fs::symlink_metadata(&caption).is_ok_and(|m| m.is_file() && m.len() <= 4096) {
                let mut s = String::new();
                let _ = fs::File::open(caption).and_then(|f| f.take(4096).read_to_string(&mut s));
                s.split_whitespace().collect::<Vec<_>>().join(" ")
            } else {
                String::new()
            };
        // Sample both triangle planes, with wrapped slope, a shallow water
        // fringe and a small canopy at each actual forest node.
        let lower = world.plane(Layer::Lower);
        let right = world.plane(Layer::Right);
        let height = world.plane(Layer::Height);
        let objects = world.plane(Layer::ObjectHigh);
        let step = (768 / w.max(h)).clamp(3, 8);
        let mut pixels = vec![0; step * step * w * h];
        let sea = |m: u8| matches!(m & 63, 5 | 6 | 19);
        let water = |i: usize| sea(lower[i]) && sea(right[i]);
        let land = match map.set {
            1 => [0xc57a49, 0xac603e, 0xda9357, 0x96402b, 0xe89c54],
            2 => [0xc6d8dd, 0xe9f4f3, 0xabc8cb, 0xd3e0e0, 0x84afb4],
            _ => [0xa2bd57, 0x8dbd4a, 0x58a13a, 0x99be46, 0xc3b45b],
        };
        for y in 0..h {
            for x in 0..w {
                let at = |dx: isize, dy: isize| {
                    (y as isize + dy).rem_euclid(h as isize) as usize * w
                        + (x as isize + dx).rem_euclid(w as isize) as usize
                };
                let i = y * w + x;
                let edge = |d| {
                    [at(0, d), at(0, -d), at(d, 0), at(-d, 0)]
                        .iter()
                        .any(|&k| !water(k))
                };
                let slope = i32::from(height[at(1, 1)]) - i32::from(height[at(-1, -1)]);
                let color = |id: u8| match id & 63 {
                    1 | 11..=13 => {
                        if map.set == 2 {
                            0x8997ad
                        } else {
                            0x9a8974
                        }
                    }
                    2 => 0xf2f2e7,
                    3 => 0x64806a,
                    4 | 7 => 0xf1d087,
                    5 | 6 | 19 if edge(1) => 0xb0f2d9,
                    5 | 6 | 19 if edge(3) => 0x38b8b9,
                    5 | 6 | 19 if map.set == 2 => 0x357699,
                    5 | 6 | 19 => 0x156c92,
                    8 => land[1],
                    9 | 15 => land[2],
                    10 => land[3],
                    14 | 18 => land[4],
                    16 | 20..=22 => 0xde4826,
                    17 => 0x1e2334,
                    _ => land[0],
                };
                let canopy = (0xc4..=0xc6).contains(&objects[i]);
                let shore = edge(1);
                let tint = (slope * 6).clamp(-57, 52);
                let (a, b) = (color(lower[i]), color(right[i]));
                for v in 0..step {
                    for u in 0..step {
                        let top = u + v < step;
                        let face = if top { lower[i] } else { right[i] };
                        let mut base: u32 = if top { a } else { b };
                        let mut bias =
                            tint + ((x * 313 + y * 167 + x * y * 31 + u * v * 7) % 11) as i32 - 5;
                        if sea(face) {
                            bias = if shore {
                                (u + v) as i32 - 5
                            } else {
                                ((x * 9 + y * 17 + x * y) % 17) as i32 - 8
                            };
                        } else if matches!(face & 63, 1 | 11..=13) {
                            bias += if top { 9 } else { -9 }
                        }
                        if canopy {
                            let dx = u.abs_diff(step / 2);
                            if dx <= v / 2 && v < step - 1 {
                                base = if map.set == 2 {
                                    0x286864
                                } else if u <= step / 2 {
                                    0x466e25
                                } else {
                                    0x184f32
                                };
                                bias = if v < 2 { 35 } else { -6 };
                            } else if v == step - 1 && dx == 0 {
                                base = 0x5d4029;
                            }
                        }
                        let ch = |shift: u32| {
                            (((base >> shift) & 255) as i32 + bias).clamp(0, 255) as u32
                        };
                        pixels[(y * step + v) * w * step + x * step + u] =
                            0xff000000 | ch(16) << 16 | ch(8) << 8 | ch(0);
                    }
                }
            }
        }
        Some(Self {
            width: step * w,
            pixels,
            description,
        })
    }
}

#[derive(Default)]
pub(super) struct Library {
    pub state: Option<PathBuf>,
    pub entries: Vec<Entry>,
    pub sizes: Vec<(u16, u16)>,
    pub visible: Vec<usize>,
    pub filters: Filters,
    pub favorites: BTreeSet<PathBuf>,
    pub selected: Option<usize>,
    pub top: usize,
    cache: VecDeque<(usize, Option<Preview>)>,
    pub setups: BTreeMap<PathBuf, FreeConfig>,
}
const MAX_FAVORITES: usize = 1024 * 1024;
impl Library {
    pub fn open(&mut self, menu: &Startup) {
        let keep = self.selected.map(|i| self.entries[i].path.clone());
        self.entries = discover(&menu.root, &menu.maps[1..]);
        self.cache.clear();
        self.sizes = self
            .entries
            .iter()
            .map(|m| m.dims)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        if self.filters.size.is_some_and(|d| !self.sizes.contains(&d)) {
            self.filters.size = None
        }
        self.selected = keep.and_then(|path| self.entries.iter().position(|m| m.path == path));
        self.filter(false);
    }
    pub fn filter(&mut self, reset: bool) {
        let f = &self.filters;
        let query = f.query.trim().to_lowercase();
        self.visible = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                (!f.only || self.favorites.contains(&e.path))
                    && (f.biome == 0 || f.biome == 1 + e.biome)
                    && (f.players == 0 || f.players == e.players as usize)
                    && f.size.is_none_or(|d| e.dims == d)
                    && e.search.contains(&query)
            })
            .map(|(i, _)| i)
            .collect();
        if f.descending {
            self.visible.reverse()
        }
        if self.selected.is_none_or(|i| !self.visible.contains(&i)) {
            self.selected = self.visible.first().copied();
            self.top = 0;
        }
        if reset {
            self.reveal()
        }
        self.top = self.top.min(self.visible.len().saturating_sub(5));
    }
    pub fn reveal(&mut self) {
        let pos = self
            .selected
            .and_then(|id| self.visible.iter().position(|&i| i == id))
            .unwrap_or(0);
        self.top = self.top.min(pos).max(pos.saturating_sub(4));
    }
    pub fn cache(&mut self, root: &Path) {
        for i in self
            .visible
            .iter()
            .skip(self.top)
            .take(5)
            .chain(self.selected.iter())
            .copied()
        {
            let item = self
                .cache
                .iter()
                .position(|(id, _)| *id == i)
                .and_then(|p| self.cache.remove(p))
                .unwrap_or_else(|| (i, Preview::load(root, &self.entries[i])));
            self.cache.push_front(item);
            self.cache.truncate(16);
        }
    }
    pub fn preview(&self, i: usize) -> Option<&Preview> {
        self.cache.iter().find(|(id, _)| *id == i)?.1.as_ref()
    }
    pub fn read_favorites(&mut self, dir: Option<PathBuf>) {
        self.state = dir;
        let Some(file) = self.state.as_ref().map(|s| s.join("cozy-favourites.txt")) else {
            return;
        };
        if !fs::symlink_metadata(&file)
            .is_ok_and(|m| m.is_file() && m.len() <= MAX_FAVORITES as u64)
        {
            return;
        }
        let mut text = String::new();
        if fs::File::open(file)
            .and_then(|f| f.take(MAX_FAVORITES as u64).read_to_string(&mut text))
            .is_ok()
        {
            self.favorites = text.lines().map(PathBuf::from).collect()
        }
    }
    pub fn toggle(&mut self, root: &Path, i: usize) -> io::Result<()> {
        let dir = crate::sim::replay::save::state_directory(
            self.state
                .as_ref()
                .ok_or_else(|| io::Error::other("no state directory"))?,
            root,
        )?;
        let mut next = self.favorites.clone();
        let path = &self.entries[i].path;
        if !next.remove(path) {
            next.insert(path.clone());
        }
        let file = dir.join("cozy-favourites.txt");
        let data = next
            .iter()
            .map(|p| format!("{}\n", p.display()))
            .collect::<String>();
        if data.len() > MAX_FAVORITES {
            return Err(io::Error::other("favourites too large"));
        }
        let tmp = dir.join(format!(".favourites-{}.tmp", std::process::id()));
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(&tmp)?;
        let result = f
            .write_all(data.as_bytes())
            .and_then(|_| f.sync_all())
            .and_then(|_| fs::rename(&tmp, file));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result?;
        self.favorites = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovery_filters_and_favourites_use_paths_not_display_names() {
        let dir = std::env::temp_dir().join(format!("cozy-library-{}", std::process::id()));
        let root = dir.join("installation");
        let maps = root.join("WORLDS/community");
        fs::create_dir_all(&maps).unwrap();
        let mut bytes = [0; 2352];
        bytes[..10].copy_from_slice(b"WORLD_V1.0");
        bytes[10..14].copy_from_slice(b"Lake");
        bytes[35] = 4;
        bytes[56..84].fill(255);
        bytes[2342..2344].copy_from_slice(&10001u16.to_le_bytes());
        bytes[2348] = 96;
        bytes[2350] = 80;
        fs::write(maps.join("west.SwD"), bytes).unwrap();
        bytes[34] = 2;
        bytes[35] = 2;
        bytes[2348] = 128;
        fs::write(maps.join("east.WLD"), bytes).unwrap();
        fs::write(maps.join("broken.wld"), b"bad").unwrap();
        std::os::unix::fs::symlink(maps.join("west.SwD"), maps.join("link.swd")).unwrap();
        let mut l = Library {
            entries: discover(&root, &[]),
            ..Default::default()
        };
        assert_eq!(l.entries.len(), 2);
        l.filter(false);
        assert_eq!(l.visible, [0, 1]);
        l.filters.descending = true;
        l.filter(true);
        assert_eq!(l.visible, [1, 0]);
        l.filters.query = "LAke".into();
        l.filters.biome = 3;
        l.filters.players = 2;
        l.filters.size = Some((128, 80));
        l.filter(true);
        assert_eq!(l.visible, [0]);
        l.filters.query = "west".into();
        l.filter(true);
        assert!(l.visible.is_empty());
        l.filters = Filters::default();
        l.filter(true);
        l.cache(&root);
        assert!(l.preview(0).is_none()); // truncated after valid header
        l.read_favorites(Some(dir.join("state")));
        assert!(l.toggle(&root, 0).is_ok());
        l.favorites.clear();
        l.read_favorites(Some(dir.join("state")));
        l.filters.only = true;
        l.filter(true);
        assert_eq!(l.visible, [0]);
        l.toggle(&root, 0).unwrap();
        l.filter(true);
        assert!(l.visible.is_empty());
        l.state = Some(root.clone());
        assert!(l.toggle(&root, 1).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
