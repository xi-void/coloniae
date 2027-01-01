//! External, data-only campaign books. All names, coordinates and references
//! are resolved before starting the deterministic simulation.
use super::{free, invalid, locale, mission::Start, read, Map, Mission, Result};
use crate::{
    logistics::{BuildingKind, GoldStart, Inventory, Job, Material, Stock},
    world::{Node, World},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Key {
    pub campaign: String,
    pub mission: String,
}

fn identifier(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

impl Key {
    pub(crate) fn valid(&self) -> bool {
        identifier(&self.campaign) && identifier(&self.mission)
    }

    pub fn book(&self) -> Result<Book> {
        if !self.valid() {
            return Err(invalid("invalid native campaign or mission ID"));
        }
        Book::open(&directory()?, &self.campaign)
    }

    pub fn load(&self, gold: &Path) -> Result<Mission> {
        self.book()?.load(gold, &self.mission)
    }

    pub fn map_path(&self, name: &str) -> Result<PathBuf> {
        if !self.valid() {
            return Err(invalid("invalid native campaign or mission ID"));
        }
        map_file(&folder(&directory()?, &self.campaign)?, name)
    }
}

fn directory() -> Result<PathBuf> {
    #[cfg(windows)]
    let base = crate::storage::local_data();
    #[cfg(unix)]
    let base = {
        let absolute = |k| {
            std::env::var_os(k)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
        };
        absolute("XDG_DATA_HOME")
            .or_else(|| absolute("HOME").map(|p| p.join(".local/share")))
            .map(|p| p.join(env!("CARGO_PKG_NAME")))
    };
    base.map(|p| p.join("campaigns"))
        .ok_or_else(|| invalid("missing campaign data directory"))
}

fn folder(base: &Path, id: &str) -> Result<PathBuf> {
    let dir = base.join(id);
    if !identifier(id) || !fs::symlink_metadata(&dir)?.is_dir() {
        return Err(invalid(format!(
            "invalid campaign directory {}",
            dir.display()
        )));
    }
    Ok(dir)
}

fn regular(path: &Path) -> Result<()> {
    if !fs::symlink_metadata(path)
        .map_err(|e| invalid(format!("{}: {e}", path.display())))?
        .is_file()
    {
        return Err(invalid(format!("expected regular file {}", path.display())));
    }
    Ok(())
}

fn map_file(dir: &Path, name: &str) -> Result<PathBuf> {
    let file = Path::new(name);
    if name.len() > 255
        || name
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'))
        || !file
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("wld") || s.eq_ignore_ascii_case("swd"))
    {
        return Err(invalid(format!(
            "expected a local WLD/SWD filename, got {name:?}"
        )));
    }
    let path = dir.join(file);
    regular(&path)?;
    Ok(path)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format_version: u32,
    id: String,
    title: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    language: String,
    missions: Vec<Declaration>,
}

// Keep a placeholder explicit. An incomplete playable chapter must
// report its missing fields, never silently turn into a locked row.
#[derive(Deserialize)]
struct Declaration {
    id: String,
    title: String,
    #[serde(default)]
    placeholder: bool,
    #[serde(flatten)]
    content: toml::Table,
}

impl Declaration {
    fn chapter(self) -> Result<Option<Chapter>> {
        if self.placeholder {
            if !self.content.is_empty() {
                return Err(invalid(
                    "a placeholder accepts only id, title and placeholder = true",
                ));
            }
            return Ok(None);
        }
        self.content
            .try_into()
            .map(Some)
            .map_err(|e| invalid(e.to_string()))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Chapter {
    map: String,
    exploration: String,
    locked_teams: bool,
    shared_vision: bool,
    goal: String,
    victory_message: String,
    players: Vec<Player>,
    events: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Player {
    slot: u8,
    #[serde(default)]
    name: String,
    nation: String,
    controller: String,
    team: u8,
    position: Option<[i32; 2]>,
    stock: String,
    #[serde(default)]
    wares: Counts,
    #[serde(default)]
    people: Counts,
}

type Counts = BTreeMap<String, u16>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: String,
    lane: Lane,
    when: When,
    title: String,
    body: String,
    reward: Option<Counts>,
    receipt: Option<String>,
    #[serde(default)]
    victory: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Lane {
    Diary,
    Side,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum When {
    MissionStarted,
    TileOccupied { x: i32, y: i32 },
    TileSeen { x: i32, y: i32 },
    BuildingCompleted { building: String, count: u32 },
    EnemyTerritorySeen,
    FirstEnemyHqLost,
    EnemiesWithout { buildings: Vec<String> },
    ElapsedTicks { ticks: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Condition {
    Started,
    Occupied(Node),
    Seen(Node),
    Completed(BuildingKind, u32),
    Contact,
    HqLost,
    Without {
        headquarters: bool,
        buildings: Vec<BuildingKind>,
    },
    Elapsed(u64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Event {
    pub lane: Lane,
    pub when: Condition,
    pub victory: bool,
    pub reward: Option<[u16; 31]>,
    pub receipt: Option<Vec<u8>>,
    pub title: Vec<u8>,
    pub pages: Vec<Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Story {
    pub key: Key,
    pub goal: Vec<u8>,
    pub victory_message: Vec<u8>,
    pub events: Vec<Event>,
    pub names: Vec<Vec<u8>>,
}

struct Slot {
    id: String,
    label: Vec<u8>,
    chapter: Option<Chapter>,
}

pub struct Book {
    dir: PathBuf,
    id: String,
    title: Vec<u8>,
    missions: Vec<Slot>,
    fingerprint: u32,
}

#[derive(Clone, Debug)]
pub struct Listing {
    pub title: Vec<u8>,
    pub missions: Vec<Choice>,
}

#[derive(Clone, Debug)]
pub struct Choice {
    pub key: Key,
    pub label: Vec<u8>,
    pub implemented: bool,
    pub unlocked: bool,
}

// Gold stores the numeral and separator in the chapter caption itself.
// A v1 book has 1..=255 chapters. Number the full list before paging.
pub(crate) fn chapter_label(mut number: usize, title: &[u8]) -> Vec<u8> {
    let mut label = Vec::with_capacity(title.len() + 14);
    for (value, digits) in [
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while number >= value {
            label.extend_from_slice(digits.as_bytes());
            number -= value;
        }
    }
    label.extend_from_slice(b" - ");
    label.extend_from_slice(title);
    label
}

pub fn discover() -> Vec<Book> {
    fn scan() -> Result<Vec<Book>> {
        let base = directory()?;
        let mut books = Vec::new();
        for entry in fs::read_dir(&base)? {
            let Ok(entry) = entry else { continue };
            if !entry.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let id = entry.file_name();
            let id = id.to_string_lossy();
            match Book::open(&base, &id) {
                Ok(book) => books.push(book),
                Err(e) => eprintln!("Campaign {}: {e}", entry.path().display()),
            }
        }
        books.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(books)
    }
    scan().unwrap_or_else(|e| {
        if e.kind() != io::ErrorKind::NotFound {
            eprintln!("Campaign discovery: {e}");
        }
        Vec::new()
    })
}

impl Book {
    pub fn open(base: &Path, id: &str) -> Result<Self> {
        let dir = folder(base, id)?;
        let named = dir.join(format!("{id}.toml"));
        let canonical = dir.join("campaign.toml");
        let file = if named != canonical && named.try_exists()? {
            if canonical.try_exists()? {
                return Err(invalid("ambiguous campaign manifests"));
            }
            named
        } else {
            canonical
        };
        regular(&file)?;
        let data = read(&file)?;
        let manifest: Manifest = toml::from_str(
            std::str::from_utf8(&data).map_err(|_| invalid("expected UTF-8 campaign TOML"))?,
        )
        .map_err(|e| invalid(format!("{}: {e}", file.display())))?;
        if manifest.format_version != 1 {
            return Err(invalid(format!(
                "unsupported format_version {}, expected 1",
                manifest.format_version
            )));
        }
        if manifest.id != id || !(1..=255).contains(&manifest.missions.len()) {
            return Err(invalid(format!("expected id = {id:?} and 1..255 missions")));
        }
        let title = label(&manifest.title, 40)?;
        if manifest.author.len() > 256 || manifest.language.len() > 32 {
            return Err(invalid("oversized author or language"));
        }
        let mut ids = BTreeSet::new();
        let mut missions = Vec::with_capacity(manifest.missions.len());
        for (i, m) in manifest.missions.into_iter().enumerate() {
            if !identifier(&m.id) || !ids.insert(m.id.clone()) {
                return Err(invalid(format!(
                    "invalid or duplicate mission ID {:?}",
                    m.id
                )));
            }
            let id = m.id.clone();
            let context = |e| invalid(format!("mission {id}: {e}"));
            let label = chapter_label(i + 1, &label(&m.title, 40).map_err(context)?);
            let chapter = m.chapter().map_err(context)?;
            if let Some(script) = &chapter {
                map_file(&dir, &script.map).map_err(context)?;
            }
            missions.push(Slot { id, label, chapter });
        }
        Ok(Self {
            dir,
            id: manifest.id,
            title,
            missions,
            fingerprint: crc32fast::hash(&data),
        })
    }

    pub fn listing(&self, completed: impl Fn(&Key) -> bool) -> Listing {
        Listing {
            title: self.title.clone(),
            missions: self.choices(completed),
        }
    }

    pub fn choices(&self, completed: impl Fn(&Key) -> bool) -> Vec<Choice> {
        let mut successor = false;
        self.missions
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let key = Key {
                    campaign: self.id.clone(),
                    mission: m.id.clone(),
                };
                let won = completed(&key);
                let implemented = m.chapter.is_some();
                let unlocked = implemented && (i == 0 || won || successor);
                // A disabled placeholder neither consumes a victory nor grants one.
                if implemented || won {
                    successor = won;
                }
                Choice {
                    key,
                    label: m.label.clone(),
                    implemented,
                    unlocked,
                }
            })
            .collect()
    }

    pub fn load(&self, gold: &Path, id: &str) -> Result<Mission> {
        let (i, slot) = self
            .missions
            .iter()
            .enumerate()
            .find(|(_, m)| m.id == id)
            .ok_or_else(|| invalid(format!("unknown mission {id:?}")))?;
        let result = (|| {
            let chapter = slot
                .chapter
                .as_ref()
                .ok_or_else(|| invalid("mission is a placeholder"))?;
            let bytes = read(&map_file(&self.dir, &chapter.map)?)?;
            let map = Map::decode(&bytes)?;
            let mut crc = crc32fast::Hasher::new_with_initial(self.fingerprint);
            crc.update(&bytes);
            let key = Key {
                campaign: self.id.clone(),
                mission: id.into(),
            };
            let story = chapter.compile(key, &map.world)?;
            let actors = chapter.roster(gold, &map.world, &bytes, &mut crc)?;
            Ok(Mission {
                native: Some(story),
                actors,
                chapter: (i + 1) as u8,
                world_map: chapter.map.clone(),
                enabled: u32::MAX,
                fingerprint: crc.finalize(),
                ..Mission::default()
            })
        })();
        result.map_err(|e: io::Error| invalid(format!("campaign {}, mission {id}: {e}", self.id)))
    }
}

fn glyphs(s: &str) -> Result<Vec<u8>> {
    if s.trim().is_empty() || s.len() > 16384 || s.contains("@@") {
        return Err(invalid(
            "expected non-empty text up to 16384 bytes without @@",
        ));
    }
    s.replace('\n', "@@")
        .chars()
        .map(|c| {
            locale::code(c).ok_or_else(|| invalid(format!("unsupported Gold character {c:?}")))
        })
        .collect()
}

fn paper_text(s: &str, field: &str, columns: usize, rows: usize) -> Result<Vec<u8>> {
    let text = glyphs(s)?;
    if super::mission::diary_lines(&text, b"", columns).len() > rows {
        return Err(invalid(format!(
            "{field} exceeds {rows} lines of {columns} cells"
        )));
    }
    Ok(text)
}

fn label(s: &str, max: usize) -> Result<Vec<u8>> {
    if s.contains('\n') || s.chars().count() > max {
        return Err(invalid(format!(
            "expected a single line of at most {max} characters"
        )));
    }
    glyphs(s)
}

// Resolve only the engine's declared inventory and building variants. No
// numeric archive IDs or serde changes to the existing bincode enums.
fn named<T: Copy + std::fmt::Debug>(values: &[T], name: &str, category: &str) -> Result<T> {
    values
        .iter()
        .copied()
        .find(|v| {
            let mut key = String::new();
            for c in format!("{v:?}").chars() {
                if c.is_ascii_uppercase() && !key.is_empty() {
                    key.push('_');
                }
                key.push(c.to_ascii_lowercase());
            }
            key == name
        })
        .ok_or_else(|| invalid(format!("unknown {category} {name:?}")))
}

fn fill<const N: usize, T: Copy + std::fmt::Debug>(
    counts: &Counts,
    keys: &[T; N],
    category: &str,
    index: impl Fn(T) -> usize,
) -> Result<[u16; N]> {
    let mut result = [0; N];
    for (name, &count) in counts {
        result[index(named(keys, name, category)?)] = count;
    }
    Ok(result)
}

fn wares(counts: &Counts) -> Result<[u16; 31]> {
    fill(counts, &Material::ALL, "ware", |v| v as usize)
}

fn position(world: &World, x: i32, y: i32) -> Result<Node> {
    let n = Node { x, y };
    if x < 0 || y < 0 || x >= world.width() || y >= world.height() {
        return Err(invalid(format!(
            "position ({x},{y}) outside {}x{} map",
            world.width(),
            world.height()
        )));
    }
    Ok(n)
}

impl Chapter {
    fn roster(
        &self,
        gold: &Path,
        world: &World,
        bytes: &[u8],
        crc: &mut crc32fast::Hasher,
    ) -> Result<Vec<Start>> {
        let exe = super::records(gold)?;
        // Include the same external leader and policy records as Free Play.
        free::fingerprint_roster(&exe, crc)?;
        let mut positions = BTreeSet::new();
        let mut presets = BTreeMap::new();
        let mut next = [0; 4];
        let mut leaders: [Vec<_>; 4] = Default::default();
        for cast in 0..12 {
            let (nation, policy, _) = free::cast_record(&exe, cast)?;
            leaders[nation as usize].push((cast, policy));
        }
        let mut actors = Vec::new();
        for (i, p) in self.players.iter().enumerate() {
            let mut player = || -> Result<Start> {
                let hq = match p.position {
                    Some([x, y]) => position(world, x, y)?,
                    None => {
                        let n = Mission::map_start(bytes, i)?
                            .ok_or_else(|| invalid("missing map HQ, supply position"))?;
                        position(world, n.x, n.y)?
                    }
                };
                if !positions.insert(hq) {
                    return Err(invalid(format!("duplicate HQ at {hq:?}")));
                }
                let nation = match p.nation.as_str() {
                    "romans" => 0,
                    "vikings" => 1,
                    "japanese" => 2,
                    "nubians" => 3,
                    _ => return Err(invalid(format!("unknown nation {:?}", p.nation))),
                };
                let group = &leaders[nation];
                if group.is_empty() {
                    return Err(invalid("missing national cast"));
                }
                let (cast, policy) = group[next[nation] % group.len()];
                next[nation] += 1;
                let stock = match p.stock.as_str() {
                    "explicit" => Inventory {
                        wares: wares(&p.wares)?,
                        workers: fill(&p.people, &Job::ALL, "job", |j| j as usize)?,
                    },
                    name => {
                        if !p.wares.is_empty() || !p.people.is_empty() {
                            return Err(invalid("wares and people require stock = \"explicit\""));
                        }
                        let level = match name {
                            "low" => Stock::Low,
                            "normal" => Stock::Normal,
                            "high" => Stock::High,
                            _ => return Err(invalid(format!("unknown stock {name:?}"))),
                        };
                        if !presets.contains_key(name) {
                            presets.insert(name, GoldStart::load(gold, level)?.inventory);
                        }
                        presets[name].clone()
                    }
                };
                for n in stock.wares.iter().chain(&stock.workers) {
                    crc.update(&n.to_le_bytes());
                }
                let mut allies = 0;
                for ally in &self.players {
                    if p.team != 0 && p.team == ally.team && p.slot != ally.slot {
                        allies |= 1 << ally.slot;
                    }
                }
                Ok(Start {
                    hq: Some(hq),
                    stock,
                    cast,
                    allies,
                    computer: if i == 0 {
                        None
                    } else {
                        Some(free::policy(&exe, policy)?)
                    },
                    ..Start::default()
                })
            };
            actors.push(player().map_err(|e| invalid(format!("player {i}: {e}")))?);
        }
        Ok(actors)
    }

    fn compile(&self, key: Key, world: &World) -> Result<Story> {
        if self.exploration != "classic" || !self.locked_teams || self.shared_vision {
            return Err(invalid(
                "v1 requires classic exploration, locked_teams = true and shared_vision = false",
            ));
        }
        if !(1..=7).contains(&self.players.len()) {
            return Err(invalid("expected 1..7 players"));
        }
        let mut names = Vec::new();
        for (i, p) in self.players.iter().enumerate() {
            if usize::from(p.slot) != i || p.controller != if i == 0 { "human" } else { "ai" } {
                return Err(invalid(format!(
                    "expected consecutive slots from 0, human first then AI (slot {i})"
                )));
            }
            names.push(if p.name.is_empty() {
                Vec::new()
            } else {
                label(&p.name, 40)?
            });
        }
        let team = self.players[0].team;
        let enemies = self
            .players
            .iter()
            .skip(1)
            .any(|p| team == 0 || p.team != team);
        if !(1..=256).contains(&self.events.len()) {
            return Err(invalid("expected 1..256 events"));
        }
        let mut ids = BTreeSet::new();
        let mut events = Vec::new();
        let mut won = false;
        for e in &self.events {
            if !identifier(&e.id) || !ids.insert(&e.id) {
                return Err(invalid(format!("invalid or duplicate event ID {:?}", e.id)));
            }
            if (won && e.lane == Lane::Diary) || (e.victory && e.lane != Lane::Diary) {
                return Err(invalid(format!(
                    "event {}: only the last diary entry can declare victory",
                    e.id
                )));
            }
            won |= e.victory;
            events.push(
                e.compile(world, enemies)
                    .map_err(|err| invalid(format!("event {}: {err}", e.id)))?,
            );
        }
        if !won {
            return Err(invalid("missing victory = true on final diary event"));
        }
        Ok(Story {
            key,
            events,
            names,
            goal: paper_text(&self.goal, "goal", 53, 16)?,
            victory_message: paper_text(&self.victory_message, "victory_message", 26, 9)?,
        })
    }
}

impl Entry {
    fn compile(&self, world: &World, enemies: bool) -> Result<Event> {
        let building = |name| named(&BuildingKind::ALL, name, "building");
        let when = match &self.when {
            When::MissionStarted => Condition::Started,
            When::ElapsedTicks { ticks } => Condition::Elapsed(*ticks),
            When::TileOccupied { x, y } => Condition::Occupied(position(world, *x, *y)?),
            When::TileSeen { x, y } => Condition::Seen(position(world, *x, *y)?),
            When::BuildingCompleted {
                building: name,
                count,
            } => {
                if *count == 0 {
                    return Err(invalid("completion count must be positive"));
                }
                Condition::Completed(building(name)?, *count)
            }
            _ if !enemies => return Err(invalid("enemy trigger requires at least one opponent")),
            When::EnemyTerritorySeen => Condition::Contact,
            When::FirstEnemyHqLost => Condition::HqLost,
            When::EnemiesWithout { buildings } => {
                if buildings.is_empty()
                    || buildings.iter().collect::<BTreeSet<_>>().len() != buildings.len()
                {
                    return Err(invalid(
                        "enemies_without requires distinct nonempty buildings",
                    ));
                }
                Condition::Without {
                    headquarters: buildings.iter().any(|b| b == "headquarters"),
                    buildings: buildings
                        .iter()
                        .filter(|b| *b != "headquarters")
                        .map(|b| building(b))
                        .collect::<Result<_>>()?,
                }
            }
        };
        if self
            .reward
            .as_ref()
            .is_some_and(|r| r.is_empty() || r.values().any(|&v| v == 0))
            || self.receipt.is_some() && self.reward.is_none()
        {
            return Err(invalid(
                "a reward must contain positive wares and a receipt requires a reward",
            ));
        }
        let body = glyphs(&self.body)?;
        // Fixed character cells. Page count cannot depend on the host font or resolution.
        let pages = super::mission::diary_lines(&body, b"", 48)
            .chunks(25)
            .map(|lines| lines.join(&b"@@"[..]))
            .collect();
        Ok(Event {
            lane: self.lane,
            when,
            victory: self.victory,
            reward: self.reward.as_ref().map(wares).transpose()?,
            receipt: self
                .receipt
                .as_deref()
                .map(|s| paper_text(s, "receipt", 26, 9))
                .transpose()?,
            title: label(&self.title, 64)?,
            pages,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const CHAPTER: &str = r#"
id = "south"
title = "Southern islands"
map = "south.WLD"
exploration = "classic"
locked_teams = true
shared_vision = false
goal = "Take the crossing."
victory_message = "Safe passage!"
[[players]]
slot = 0
controller = "human"
nation = "japanese"
team = 0
position = [14, 14]
stock = "explicit"
wares = { rolling_pin = 1 }
[[events]]
id = "crossing"
when = {kind = "tile_occupied", x = 20, y = 16}
lane = "diary"
title = "Water"
body = "We reached the crossing."
reward = { board = 5 }
victory = true
"#;

    #[test]
    fn native_campaign_author_errors_and_bounded_paths() {
        let w = World::new(32, 32).unwrap();
        let compile = |s: &str| {
            let m: Declaration = toml::from_str(s).map_err(|e| invalid(e.to_string()))?;
            let id = m.id.clone();
            m.chapter()?.unwrap().compile(
                Key {
                    campaign: "isles".into(),
                    mission: id,
                },
                &w,
            )
        };
        let story = compile(CHAPTER).unwrap();
        assert_eq!(
            story.events[0].when,
            Condition::Occupied(Node { x: 20, y: 16 })
        );
        for (from, to, reason) in [
            ("tile_occupied", "tile_missing", "unknown variant"),
            ("x = 20", "x = 32", "outside"),
            ("board = 5", "bogus = 5", "unknown ware"),
            ("board = 5", "board = 0", "positive"),
            ("victory = true", "victory = false", "missing victory"),
            ("slot = 0", "slot = 1", "consecutive slots"),
            (
                "shared_vision = false",
                "shared_vision = true",
                "shared_vision",
            ),
            ("reward =", "typo =", "unknown field"),
        ] {
            let msg = compile(&CHAPTER.replace(from, to)).unwrap_err().to_string();
            assert!(msg.contains(reason), "{msg}");
        }
        let duplicate = format!(
            "{CHAPTER}\n[[events]]{}",
            CHAPTER.split_once("[[events]]").unwrap().1
        );
        assert!(compile(&duplicate)
            .unwrap_err()
            .to_string()
            .contains("duplicate event"));
        for bad in ["../elsewhere", "", ".", "a/b", "x\\y"] {
            assert!(!identifier(bad));
        }
        for bad in ["../a.wld", "/a.wld", "child/a.swd", "a.lua"] {
            assert!(map_file(Path::new("."), bad)
                .unwrap_err()
                .to_string()
                .contains("filename"));
        }
    }

    #[test]
    fn native_campaign_directory_order_and_version() {
        let dir = std::env::temp_dir().join(format!("coloniae-native-book-{}", std::process::id()));
        let folder = dir.join("north");
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("north.toml");
        let chapter = CHAPTER
            .replace("[[players]]", "[[missions.players]]")
            .replace("[[events]]", "[[missions.events]]");
        let book = format!("format_version = 1\nid = 'north'\ntitle = 'North'\n[[missions]]{chapter}\n[[missions]]{}",
            chapter.replace("id = \"south\"","id = \"return\""));
        fs::write(&file, &book).unwrap();
        fs::write(folder.join("south.WLD"), []).unwrap();
        let input = Book::open(&dir, "north").unwrap();
        let rows = input.choices(|_| false);
        assert!(rows[0].unlocked && !rows[1].unlocked);
        assert!(input.choices(|k| k.mission == "south")[1].unlocked);
        fs::write(&file, book.replacen("version = 1", "version = 2", 1)).unwrap();
        assert!(Book::open(&dir, "north")
            .err()
            .unwrap()
            .to_string()
            .contains("format_version"));
        fs::remove_dir_all(dir).unwrap();
    }
}
