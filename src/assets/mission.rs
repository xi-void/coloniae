//! Gold campaign records. Parse the two RTX sections as data, never as executable code.
use super::{invalid, read, Result};
use crate::{
    logistics::{BuildingKind, Inventory},
    world::Node,
};
use std::{collections::BTreeMap, path::Path, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ComputerBarrier {
    pub center: Node,
    pub radius: u16,
}

impl ComputerBarrier {
    /// Gold's InBarrier tests floor(sqrt(dx² + dy²)) < radius. Only the
    /// building node is canonicalized. Neither row stagger nor seams enter
    /// CURSOR::Distance. Widen before squaring the unsigned RTX arguments.
    pub(crate) fn contains(self, site: Node) -> bool {
        let dx = i64::from(site.x) - i64::from(self.center.x);
        let dy = i64::from(site.y) - i64::from(self.center.y);
        dx * dx + dy * dy < i64::from(self.radius).pow(2)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Start {
    pub computer: Option<crate::logistics::campaign::ComputerPolicy>,
    pub hq: Option<Node>,
    pub stock: Inventory,
    pub sites: Vec<(Node, BuildingKind)>,
    pub cast: u8,
    pub allies: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Trigger {
    Now,
    Count(u16),
    Land(u16),
    Owned(Node),
    Seen(Node),
    Ware(usize, u16),
    Houses(usize, u16),
    Contact(u8),
    Found(u8),
    Object(Node, u8),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Event {
    pub trigger: Trigger,
    pub counter: u8,
    pub start: Vec<u8>,
    pub enable: u32,
    pub unlock: Option<u16>,
    pub text: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mission {
    pub(crate) native: Option<super::native::Story>,
    pub(crate) free: Option<crate::logistics::campaign::FreeConfig>,
    pub chapter: u8,
    pub map: u16,
    pub(crate) world_map: String,
    pub(crate) successors: u16,
    pub bobs: u8,
    pub(crate) fingerprint: u32,
    pub(crate) actors: Vec<Start>,
    pub(crate) barriers: Arc<[ComputerBarrier]>,
    pub(crate) animals: Vec<(Node, u8)>,
    pub(crate) enabled: u32,
    pub(crate) events: BTreeMap<u8, Event>,
    pub(crate) active: Vec<u8>,
    pub(crate) tent: Option<[usize; 3]>,
    pub(crate) diary: Vec<Vec<u8>>,
}
impl Mission {
    pub fn load(root: &Path, chapter: u8) -> Result<Self> {
        let mut mission = Self::scripted(root, chapter)?;
        mission.apply_map_starts(root)?;
        Ok(mission)
    }

    // MENU::StartCampaign loads the WLD before MAPCOMMANDS. An already
    // claimed HQ cannot be placed again by SET_HOUSE. Roman VII needs
    // the scripted location for the player without a map start.
    pub(crate) fn apply_map_starts(&mut self, root: &Path) -> Result<()> {
        use std::io::Read;
        let mut header = [0; 84];
        std::fs::File::open(root.join(self.path()))?.read_exact(&mut header)?;
        for (index, actor) in self.actors.iter_mut().enumerate() {
            if let Some(hq) = Self::map_start(&header, index)? {
                actor.hq = Some(hq);
            }
        }
        Ok(())
    }

    pub(crate) fn map_start(header: &[u8], player: usize) -> Result<Option<Node>> {
        if player >= 7 || header.len() < 84 {
            return Err(invalid("invalid map start index"));
        }
        let coord = |base: usize| {
            let at = base + 2 * player;
            u16::from_le_bytes([header[at], header[at + 1]])
        };
        let x = coord(56);
        Ok((x != u16::MAX).then(|| Node {
            x: i32::from(x),
            y: i32::from(coord(70)),
        }))
    }

    pub(crate) fn scripted(root: &Path, chapter: u8) -> Result<Self> {
        if !(1..=10).contains(&chapter) {
            return Err(invalid("campaign chapter must be 1..10"));
        }
        let bytes = read(&root.join(format!("DATA/MISSIONS/MIS_{:04}.RTX", chapter - 1)))?;
        let mut m = Self::parse(chapter, &bytes)?;
        let exe = super::records(root)?;
        for actor in m.actors.iter_mut().skip(1) {
            let (_, index, _) = super::free::cast_record(&exe, actor.cast)?;
            actor.computer = Some(super::free::policy(&exe, index)?);
        }
        let text = read(&root.join(format!(
            "DATA/TXT/MISS_{chapter:03}.{}",
            super::Edition::detect(root)?.extension()
        )))?;
        let count = u16::from_le_bytes(
            text.get(2..4)
                .ok_or_else(|| invalid("missing diary header"))?
                .try_into()
                .unwrap(),
        ) as usize;
        if count > 512 {
            return Err(invalid("oversize diary"));
        }
        m.diary = super::interface::texts_from(&text, count)?
            .into_iter()
            .map(Vec::from)
            .collect();
        if m.events
            .values()
            .filter_map(|e| e.text)
            .any(|t| t as usize + 1 >= count)
        {
            return Err(invalid("invalid diary entry"));
        }
        Ok(m)
    }
    pub fn path(&self) -> String {
        if self.free.is_some() || self.native.is_some() {
            return self.world_map.clone();
        }
        if self.is_world() {
            return format!("DATA/MAPS2/{}", self.world_map);
        }
        format!("DATA/MAPS/MISS{:03}.WLD", self.map)
    }
    pub fn is_world(&self) -> bool {
        self.free.is_none() && self.native.is_none() && !self.world_map.is_empty()
    }
    pub(super) fn world_record(exe: &[u8], chapter: u8) -> Result<&[u8]> {
        if !(1..=9).contains(&chapter) {
            return Err(invalid("world mission must be 1..9"));
        }
        let i = 0x1ca1f4 + 63 * (chapter as usize - 1);
        exe.get(i..i + 63)
            .ok_or_else(|| invalid("missing world record"))
    }
    pub fn world(root: &Path, chapter: u8) -> Result<Self> {
        let exe = super::records(root)?;
        let rec = Self::world_record(&exe, chapter)?;
        let mut m = Self {
            chapter,
            enabled: u32::MAX,
            fingerprint: crc32fast::hash(rec),
            ..Self::default()
        };
        for &v in &rec[..3] {
            if v < 9 {
                m.successors |= 1 << v
            } else if v != 255 {
                return Err(invalid("bad world successor"));
            }
        }
        let name = std::str::from_utf8(rec[3..23].split(|&c| c == 0).next().unwrap())
            .map_err(|_| invalid("bad world name"))?;
        if !name.ends_with(".wld")
            || !name[..name.len() - 4]
                .bytes()
                .all(|c| c.is_ascii_alphabetic())
        {
            return Err(invalid("invalid world map"));
        }
        m.world_map = name.to_ascii_uppercase();
        let data = read(&root.join(m.path()))?;
        if data.len() < 92 || !(2..=7).contains(&data[35]) {
            return Err(invalid("invalid world starts"));
        }
        // StartWorld reads the seven MAPHEADER.nations bytes as leader
        // IDs. Resolve their national art through the installed cast table.
        for (p, &cast) in data[85..92].iter().take(usize::from(data[35])).enumerate() {
            let (_, index, _) = super::free::cast_record(&exe, cast)?;
            m.actors.push(Start {
                hq: Some(Self::map_start(&data, p)?.ok_or_else(|| invalid("missing world HQ"))?),
                cast,
                computer: if p == 0 {
                    None
                } else {
                    Some(super::free::policy(&exe, index)?)
                },
                // MENU::StartWorld allies all active computers. Keep the
                // native convention of excluding self from outgoing links.
                allies: if p == 0 {
                    0
                } else {
                    ((1u8 << data[35]) - 1) & !1 & !(1 << p)
                },
                ..Default::default()
            });
        }
        Ok(m)
    }
    pub fn headquarters(&self) -> Node {
        self.actors[0].hq.unwrap()
    }
    pub fn players(&self) -> usize {
        self.actors.len()
    }
    pub fn permitted(&self, k: BuildingKind) -> bool {
        k.enabled(self.enabled)
    }
    fn parse(chapter: u8, data: &[u8]) -> Result<Self> {
        let mut m = Self {
            chapter,
            fingerprint: crc32fast::hash(data),
            actors: vec![Start::default()],
            ..Default::default()
        };
        let mut player = 0;
        let mut barriers = Vec::new();
        for (line, raw) in data.split(|&v| v == 10).enumerate() {
            let raw = raw.split(|&v| matches!(v, b'#' | 26)).next().unwrap();
            let bad = || invalid(format!("invalid Gold mission command at line {}", line + 1));
            if raw.len() > 512 {
                return Err(bad());
            }
            let mut fields = std::str::from_utf8(raw)
                .map_err(|_| bad())?
                .split(|c: char| c.is_ascii_whitespace() || c == ',')
                .filter(|s| !s.is_empty());
            let Some(name) = fields.next() else { continue };
            if matches!(name, "[GLOBAL_MAP_SETTINGS]" | "[MAPCOMMANDS]" | "[ENDE]") {
                continue;
            }
            let args = fields
                .map(|s| s.parse::<i32>().map_err(|_| bad()))
                .collect::<Result<Vec<_>>>()?;
            if args.iter().any(|&v| !(-1..=65535).contains(&v)) {
                return Err(bad());
            }
            let at = |x: i32, y: i32| Node { x, y };
            let mask = |v: &[i32], n: u32| -> Result<u32> {
                v.iter().filter(|&&i| i != 255).try_fold(0, |bits, &i| {
                    if (i as u32) < n {
                        Ok(bits | 1 << i)
                    } else {
                        Err(bad())
                    }
                })
            };
            let ix = |i: i32| u8::try_from(i).map_err(|_| bad());
            let kind = |v: i32| {
                BuildingKind::ALL
                    .into_iter()
                    .find(|&k| k as i32 == v)
                    .ok_or_else(bad)
            };
            let total = m.actors.len();
            let participant = m.actors.get_mut(player).ok_or_else(bad)?;
            match (name, args.as_slice()) {
                ("!GLOBAL_SET_MAP", &[n]) if n == 199 + i32::from(chapter) => m.map = n as u16,
                ("!LOAD_MISSION_TEXTS", &[n]) if n == i32::from(chapter) => {}
                ("!GLOBAL_SET_BOBS", &[n]) => m.bobs = ix(n)?,
                ("!GLOBAL_SET_HQ_BOBS", &[a, b, c]) => {
                    m.tent = Some([ix(a)? as usize, ix(b)? as usize, ix(c)? as usize])
                }
                ("!GLOBAL_SET_PATTERN" | "!GLOBAL_SET_PALETTE" | "!GLOBAL_SET_MAPBOBS", [_]) => {}
                ("!GLOBAL_ADD_COMPUTER_PLAYER", &[p, cast]) if p as usize == total && p < 7 => {
                    m.actors.push(Start {
                        cast: ix(cast)?,
                        ..Default::default()
                    })
                }
                ("!GLOBAL_SET_COMPUTER_ALLIANCE", &[a, b]) => {
                    m.actors.get_mut(a as usize).ok_or_else(bad)?.allies |= mask(&[b], 7)? as u8
                }
                ("!GLOBAL_SET_COMPUTER_BARRIER", &[r, x, y]) => {
                    // LoadMission fills the first vacant slot. Roman VI
                    // declares eleven. This is specific to the Gold reader.
                    const GOLD_BARRIER_SLOTS: usize = 10;
                    let radius = u16::try_from(r).map_err(|_| bad())?;
                    if x < 0 || y < 0 {
                        return Err(bad());
                    }
                    if radius != 0 && barriers.len() < GOLD_BARRIER_SLOTS {
                        barriers.push(ComputerBarrier {
                            center: at(x, y),
                            radius,
                        });
                    }
                }
                ("!SET_ACT_PLAYER", &[p]) if (p as usize) < total => player = p as usize,
                ("!SET_HOUSE", &[24, x, y]) => {
                    if participant.hq.replace(at(x, y)).is_some() {
                        return Err(bad());
                    }
                }
                ("!SET_HOUSE", &[k, x, y]) => participant.sites.push((at(x, y), kind(k)?)),
                ("!ADD_WARE" | "!ADD_PEOPLE", &[k, n]) if n >= 0 => {
                    let stock: &mut [u16] = if name == "!ADD_WARE" {
                        &mut participant.stock.wares
                    } else {
                        &mut participant.stock.workers
                    };
                    let count = stock.get_mut(k as usize).ok_or_else(bad)?;
                    *count = count.checked_add(n as u16).ok_or_else(bad)?;
                }
                ("!ADD_ANIMAL", &[k, n, x, y])
                    if (0..=8).contains(&k)
                        && (0..=255).contains(&n)
                        && m.animals.len() + n as usize <= 4096 =>
                {
                    m.animals
                        .extend(std::iter::repeat_n((at(x, y), k as u8), n as usize));
                }
                ("!ENABLE_HOUSE", &[k]) => m.enabled |= mask(&[k], 32)?,
                ("!DISABLE_HOUSE", &[k]) => m.enabled &= !mask(&[k], 32)?,
                ("!ENABLE_ALL_HOUSES", []) => m.enabled = u32::MAX,
                ("!MET_ADD_AS_ACT_EVENT", &[id]) if m.active.len() < 40 => m.active.push(ix(id)?),
                ("!MET_SET_FINAL_EVENT", [id, targets @ ..]) if targets.len() == 3 => {
                    m.events.get_mut(&ix(*id)?).ok_or_else(bad)?.unlock =
                        Some(mask(targets, 10)? as u16)
                }
                ("!MET_HOUSE_ENABLING", [id, kinds @ ..]) if kinds.len() == 6 => {
                    m.events.get_mut(&ix(*id)?).ok_or_else(bad)?.enable = mask(kinds, 32)?
                }
                (_, [id, second, rest @ ..]) => {
                    use Trigger::*;
                    let mut counter = ix(*second)?;
                    let mut start = Vec::new();
                    let (trigger, t) = match (name, rest) {
                        ("!MET_DIRECT_EVENT", &[t, _]) => (Now, t),
                        ("!MET_HOUSE_AMOUNT", &[k, n, t, _]) if (0..32).contains(&k) => {
                            (Houses(k as usize, n as u16), t)
                        }
                        ("!MET_WARE_AMOUNT", &[k, n, t, _]) if (0..31).contains(&k) => {
                            (Ware(k as usize, n as u16), t)
                        }
                        ("!MET_LAND_SIZE", &[n, t, _]) => (Land(n as u16), t),
                        ("!MET_POSITION_EXPLORED", &[x, y, t, _, _]) => (Seen(at(x, y)), t),
                        ("!MET_POSITION_OCCUPIED", &[x, y, t, _, _]) => (Owned(at(x, y)), t),
                        ("!MET_CONTACT_TO_PLAYER", &[p, t, _]) if (p as usize) < total => {
                            (Contact(ix(p)?), t)
                        }
                        ("!MET_SET_MAP_ELEMENT", &[y, k]) => {
                            counter = 255;
                            (Object(at(*second, y), ix(k)?), -1)
                        }
                        ("!MET_END_EVENT", &[n, a, b, c, d, t, _]) => {
                            for v in [a, b, c, d] {
                                if v != 255 {
                                    start.push(ix(v)?)
                                }
                            }
                            (Count(n as u16), t)
                        }
                        (_, &[t, _]) => (
                            Found(match name {
                                "!MET_FOUND_WATER" => 0x20,
                                "!MET_FOUND_COAL" => 0x40,
                                "!MET_FOUND_IRON" => 0x48,
                                "!MET_FOUND_GOLD" => 0x50,
                                "!MET_FOUND_GRANITE" => 0x58,
                                _ => return Err(bad()),
                            }),
                            t,
                        ),
                        _ => return Err(bad()),
                    };
                    let event = Event {
                        trigger,
                        counter,
                        start,
                        enable: 0,
                        unlock: None,
                        text: if t == -1 { None } else { Some(ix(t)?) },
                    };
                    if *id == 255 || m.events.insert(ix(*id)?, event).is_some() {
                        return Err(bad());
                    }
                }
                _ => return Err(bad()),
            }
        }
        m.barriers = barriers.into();
        if m.map == 0
            || m.actors.iter().any(|p| p.hq.is_none())
            || m.active.iter().any(|id| !m.events.contains_key(id))
            || m.events.values().any(|e| {
                e.start.iter().any(|v| !m.events.contains_key(v))
                    || e.counter != 255
                        && !matches!(
                            m.events.get(&e.counter).map(|d| d.trigger),
                            Some(Trigger::Count(_))
                        )
            })
        {
            return Err(invalid("incomplete campaign graph"));
        }
        Ok(m)
    }
}

// TEXTLIST treats each pair of @ bytes like CRLF and wraps on byte cells.
pub(crate) fn diary_lines<'a>(story: &'a [u8], hint: &'a [u8], columns: usize) -> Vec<&'a [u8]> {
    let mut lines = Vec::new();
    for mut text in [story, hint].into_iter().filter(|s| !s.is_empty()) {
        if !lines.is_empty() {
            // MISSIONWIN adds a separate string with two CRLFs.
            // TEXTLIST appends both empty lines and the empty tail.
            lines.extend([&[][..]; 3]);
        }
        loop {
            let end = text
                .windows(2)
                .position(|p| p == b"@@" || p == b"\r\n")
                .unwrap_or(text.len());
            let mut line = &text[..end];
            while line.len() > columns {
                let split = line[..=columns]
                    .iter()
                    .rposition(|&b| b == b' ')
                    .filter(|&n| n > 0)
                    .unwrap_or(columns);
                lines.push(&line[..split]);
                line = &line[split..];
                while line.first() == Some(&b' ') {
                    line = &line[1..]
                }
            }
            lines.push(line);
            if end == text.len() {
                break;
            }
            text = &text[end + 2..];
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gold_computer_barriers_fill_vacant_slots_in_script_order() {
        let mut script = String::from("!GLOBAL_SET_MAP 200\n!SET_HOUSE 24 4 8\n");
        for x in 0..=11 {
            let radius = if x == 0 { 0 } else { 300 };
            script.push_str(&format!("!GLOBAL_SET_COMPUTER_BARRIER {radius} {x} 7\n"));
        }
        let m = Mission::parse(1, script.as_bytes()).unwrap();
        assert_eq!(m.barriers.len(), 10);
        for (x, b) in (1..=10).zip(m.barriers.iter()) {
            assert_eq!(b.center, Node { x, y: 7 });
            assert_eq!(b.radius, 300);
        }
        assert!(!ComputerBarrier {
            center: Node { x: 65535, y: 65535 },
            radius: 65535
        }
        .contains(Node { x: 0, y: 0 }));
    }

    #[test]
    fn replacement_chapter_uses_gold_events_and_existing_academy_permissions() {
        use BuildingKind::{Academy, Fortress, Mint};
        let script = format!(
            "[GLOBAL_MAP_SETTINGS]\r\n!GLOBAL_SET_MAP 203\r\n[MAPCOMMANDS]\r\n\
             !SET_HOUSE 24 12 16\r\n!ENABLE_HOUSE {}\r\n\
             !MET_POSITION_EXPLORED 1 255 20 18 2 0 0\r\n\
             !MET_FOUND_IRON 2 255 -1 0\r\n\
             !MET_HOUSE_ENABLING 2 {} 255 255 255 255 255\r\n\
             !MET_ADD_AS_ACT_EVENT 1\r\n!MET_ADD_AS_ACT_EVENT 2\r\n[ENDE]\r\n",
            Fortress as u8, Mint as u8
        );
        let mut mission = Mission::parse(4, script.as_bytes()).unwrap();
        assert_eq!(mission.path(), "DATA/MAPS/MISS203.WLD");
        assert_eq!(mission.active, [1, 2]);
        assert_eq!(
            mission.events[&1].trigger,
            Trigger::Seen(Node { x: 20, y: 18 })
        );
        assert_eq!(mission.events[&1].text, Some(2));
        assert_eq!(mission.events[&2].trigger, Trigger::Found(0x48));
        assert!(!mission.permitted(Academy));
        mission.enabled |= mission.events[&2].enable;
        assert!(mission.permitted(Academy));
        assert!(Mission::parse(3, script.as_bytes()).is_err());
    }

    #[test]
    fn bounded_script_accepts_comments_but_rejects_bad_ids_and_broken_edges() {
        let parse = |extra: &str| {
            Mission::parse(
                1,
                format!("!GLOBAL_SET_MAP 200\r\n!SET_HOUSE 24, 4, 8 # HQ\r\n{extra}").as_bytes(),
            )
        };
        assert_eq!(parse("!ENABLE_HOUSE 1").unwrap().enabled, 2);
        for kind in 0..=8 {
            let m = parse(&format!("!ADD_ANIMAL {kind} 2 3 4")).unwrap();
            assert_eq!(m.animals, [(Node { x: 3, y: 4 }, kind); 2]);
        }
        for bad in [
            "!ADD_ANIMAL -1 1 3 4",
            "!ADD_ANIMAL 9 1 3 4",
            "!UNKNOWN 3",
            "!ADD_PEOPLE 30 1",
            "!ADD_WARE 1 65535\n!ADD_WARE 1 1",
            "!ENABLE_HOUSE 32",
            "!MET_ADD_AS_ACT_EVENT 2",
            "!MET_DIRECT_EVENT 1 4 0 0",
            "!SET_ACT_PLAYER 4",
            "!GLOBAL_SET_COMPUTER_BARRIER -1 4 8",
            "!GLOBAL_SET_COMPUTER_BARRIER 10 -1 8",
            "!GLOBAL_SET_COMPUTER_BARRIER 65536 4 8",
            "!MET_DIRECT_EVENT 1 255 0 0\n!MET_DIRECT_EVENT 1 255 1 0",
            "!SET_HOUSE 24 6 6",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
