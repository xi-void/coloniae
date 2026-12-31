//! Gold production dependencies. Ware and job discriminants address the
//! original inventory. Only explicitly supported industries can be ordered.
use crate::world::Size;

#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord,
)]
#[repr(usize)]
pub enum Material {
    Log,
    Board,
    Stone,
    Pork,
    Grain,
    Flour,
    Fish,
    Ham,
    Bread,
    Water,
    Beer,
    Coal,
    Ore,
    Gold,
    Iron,
    Coin,
    Tongs,
    Axe,
    Saw,
    Pickaxe,
    Hammer,
    Shovel,
    Crucible,
    Rod,
    Scythe,
    Cleaver,
    RollingPin,
    Bow,
    Sword,
    Shield,
    Boat,
}
use Material::*;

impl Material {
    /// Gold inventory order, independent of the current selection page.
    pub const ALL: [Self; 31] = [
        Log, Board, Stone, Pork, Grain, Flour, Fish, Ham, Bread, Water, Beer, Coal, Ore, Gold,
        Iron, Coin, Tongs, Axe, Saw, Pickaxe, Hammer, Shovel, Crucible, Rod, Scythe, Cleaver,
        RollingPin, Bow, Sword, Shield, Boat,
    ];

    pub(super) fn group(self) -> u8 {
        match self {
            Log => 0,
            Board => 1,
            Stone => 2,
            Pork | Grain | Flour | Fish | Ham | Bread => 3,
            Water => 4,
            Beer => 5,
            Coal => 6,
            Ore => 7,
            Gold => 8,
            Iron => 9,
            Coin => 10,
            Sword | Shield => 12,
            Boat => 13,
            _ => 11, // tools
        }
    }

    pub const TOOLS: [Self; 12] = [
        Tongs, Axe, Saw, Pickaxe, Hammer, Shovel, Crucible, Rod, Scythe, Cleaver, RollingPin, Bow,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Log => "Holz",
            Board => "Bretter",
            Stone => "Steine",
            Pork => "Fleisch",
            Grain => "Getreide",
            Flour => "Mehl",
            Fish => "Fisch",
            Ham => "Schinken",
            Bread => "Brot",
            Water => "Wasser",
            Beer => "Bier",
            Coin => "Münze",
            Sword => "Schwert",
            Shield => "Schild",
            Boat => "Boot",
            Coal => "Kohle",
            Ore => "Eisenerz",
            Gold => "Gold",
            Iron => "Eisen",
            Tongs => "Zange",
            Axe => "Axt",
            Saw => "Säge",
            Pickaxe => "Spitzhacke",
            Hammer => "Hammer",
            Shovel => "Schaufel",
            Crucible => "Tiegel",
            Rod => "Angel",
            Scythe => "Sense",
            Cleaver => "Beil",
            RollingPin => "Nudelholz",
            Bow => "Bogen",
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Job {
    Helper,
    Woodcutter,
    Fisher,
    Forester,
    Carpenter,
    Stonemason,
    Hunter,
    Farmer,
    Miller,
    Baker,
    Butcher,
    Miner,
    Brewer,
    PigBreeder,
    DonkeyBreeder,
    Founder,
    Minter,
    Metalworker,
    Armorer,
    Builder,
    Leveler,
    Private = 22,
    PrivateFirstClass,
    Sergeant,
    Officer,
    General,
    Scout,
    Shipwright,
    Donkey,
    Geologist = 21,
}
impl Job {
    pub const ALL: [Job; 30] = [
        Self::Helper,
        Self::Woodcutter,
        Self::Fisher,
        Self::Forester,
        Self::Carpenter,
        Self::Stonemason,
        Self::Hunter,
        Self::Farmer,
        Self::Miller,
        Self::Baker,
        Self::Butcher,
        Self::Miner,
        Self::Brewer,
        Self::PigBreeder,
        Self::DonkeyBreeder,
        Self::Founder,
        Self::Minter,
        Self::Metalworker,
        Self::Armorer,
        Self::Builder,
        Self::Leveler,
        Self::Geologist,
        Self::Private,
        Self::PrivateFirstClass,
        Self::Sergeant,
        Self::Officer,
        Self::General,
        Self::Scout,
        Self::Shipwright,
        Self::Donkey,
    ];
    pub const RANKS: [Job; 5] = [
        Self::Private,
        Self::PrivateFirstClass,
        Self::Sergeant,
        Self::Officer,
        Self::General,
    ];
    pub(crate) fn tool(self) -> Option<Material> {
        Some(match self {
            Self::Builder | Self::Armorer | Self::Shipwright | Self::Geologist => Hammer,
            Self::Leveler | Self::Forester => Shovel,
            Self::Carpenter => Saw,
            Self::Woodcutter => Axe,
            Self::Farmer => Scythe,
            Self::Baker => RollingPin,
            Self::Miner | Self::Stonemason => Pickaxe,
            Self::Fisher => Rod,
            Self::Butcher => Cleaver,
            Self::Founder | Self::Minter => Crucible,
            Self::Metalworker => Tongs,
            Self::Hunter | Self::Scout => Bow,
            _ => return None,
        })
    }
}

#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord,
)]
#[repr(usize)]
pub enum BuildingKind {
    Woodcutter,
    Forester,
    Quarry,
    Fishery,
    Hunter,
    Sawmill,
    Farm,
    PigFarm,
    DonkeyBreeder,
    Slaughterhouse,
    Mill,
    Bakery,
    Smelter,
    Metalworks,
    Armory,
    Mint,
    Shipyard,
    Brewery,
    GoldMine,
    IronMine,
    CoalMine,
    GraniteMine,
    Storehouse,
    Harbor,
    // 24 is the separately founded headquarters.
    Barracks = 25,
    Guardhouse,
    Watchtower,
    Fortress,
    Lookout,
    Well,
    Catapult,
    Academy,
}
use BuildingKind::*;

pub(crate) const FOOD: &[Material] = &[Fish, Bread, Ham];
impl BuildingKind {
    pub const ALL: [Self; 32] = [
        Woodcutter,
        Forester,
        Quarry,
        Fishery,
        Hunter,
        Sawmill,
        Farm,
        PigFarm,
        DonkeyBreeder,
        Slaughterhouse,
        Mill,
        Bakery,
        Smelter,
        Metalworks,
        Armory,
        Mint,
        Shipyard,
        Brewery,
        GoldMine,
        IronMine,
        CoalMine,
        GraniteMine,
        Storehouse,
        Harbor,
        Barracks,
        Guardhouse,
        Watchtower,
        Fortress,
        Lookout,
        Well,
        Catapult,
        Academy,
    ];

    /// Classic scripts have exactly 32 permissions (including HQ). Training
    /// requires both the large military and coin-production unlocks.
    pub(crate) fn enabled(self, mask: u32) -> bool {
        match self {
            Academy => Fortress.enabled(mask) && Mint.enabled(mask),
            _ => mask & (1 << self as usize) != 0,
        }
    }
    pub fn store(self) -> bool {
        matches!(self, Storehouse | Harbor)
    }
    pub fn garrison(self) -> u8 {
        match self {
            Barracks => 2,
            Guardhouse => 3,
            Watchtower => 6,
            Fortress => 9,
            _ => 0,
        }
    }
    pub fn sight(self) -> u8 {
        match self {
            Barracks => 11,
            Guardhouse => 12,
            Watchtower => 13,
            Fortress => 14,
            Lookout => 20,
            Harbor => 6,
            _ => 0,
        }
    }
    pub fn radius(self) -> u8 {
        match self {
            Barracks => 9,
            Guardhouse => 10,
            Watchtower => 11,
            Fortress => 12,
            Harbor => 5,
            _ => 0,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Forester => "Förster",
            Quarry => "Steinbruch",
            Hunter => "Jäger",
            DonkeyBreeder => "Eselzucht",
            Armory => "Waffenschmiede",
            Mint => "Münzprägerei",
            Shipyard => "Werft",
            Brewery => "Brauerei",
            Storehouse => "Lagerhaus",
            Harbor => "Hafen",
            Barracks => "Baracke",
            Guardhouse => "Wachstube",
            Watchtower => "Wachturm",
            Fortress => "Festung",
            Lookout => "Aussichtsturm",
            Catapult => "Katapult",
            Academy => "Militärakademie",
            Woodcutter => "Holzfäller",
            Sawmill => "Sägewerk",
            Fishery => "Fischer",
            Well => "Brunnen",
            Farm => "Bauernhof",
            Mill => "Mühle",
            Bakery => "Bäckerei",
            PigFarm => "Schweinezucht",
            Slaughterhouse => "Schlachterei",
            Smelter => "Eisenschmelze",
            Metalworks => "Schlosserei",
            IronMine => "Eisenbergwerk",
            CoalMine => "Kohlebergwerk",
            GoldMine => "Goldbergwerk",
            GraniteMine => "Granitbergwerk",
        }
    }
    pub fn size(self) -> Size {
        match self {
            Woodcutter | Forester | Quarry | Hunter | Fishery | Well | Barracks | Guardhouse
            | Lookout => Size::Small,
            Farm | PigFarm | DonkeyBreeder | Harbor | Fortress | Academy => Size::Large,
            IronMine | GoldMine | GraniteMine | CoalMine => Size::Mine,
            _ => Size::Medium,
        }
    }
    pub fn cost(self, ware: Material) -> u8 {
        match (self, ware) {
            (Storehouse | Harbor | Fortress | Lookout | Catapult | Academy, Board) => return 4,
            (Watchtower, Board) => return 3,
            (Guardhouse | Shipyard | Storehouse, Stone) => return 3,
            (Watchtower | Academy, Stone) => return 5,
            (Harbor, Stone) => return 6,
            (Fortress, Stone) => return 7,
            _ => {}
        }
        match (self.size(), ware) {
            (Size::Large, Board | Stone) => 3,
            (Size::Mine, Board) => 4,
            (_, Board) | (Size::Medium, Stone) => 2,
            _ => 0,
        }
    }
    pub fn job(self) -> Job {
        match self {
            Forester => Job::Forester,
            Quarry => Job::Stonemason,
            Hunter => Job::Hunter,
            DonkeyBreeder => Job::DonkeyBreeder,
            Armory => Job::Armorer,
            Mint => Job::Minter,
            Shipyard => Job::Shipwright,
            Brewery => Job::Brewer,
            // Stores retain their builder rather than ordering another worker.
            Storehouse | Harbor => Job::Builder,
            Barracks | Guardhouse | Watchtower | Fortress | Academy => Job::Private,
            Lookout => Job::Scout,
            Catapult => Job::Helper,
            Woodcutter => Job::Woodcutter,
            Sawmill => Job::Carpenter,
            Well => Job::Helper,
            Farm => Job::Farmer,
            Fishery => Job::Fisher,
            Mill => Job::Miller,
            Bakery => Job::Baker,
            PigFarm => Job::PigBreeder,
            Slaughterhouse => Job::Butcher,
            Smelter => Job::Founder,
            Metalworks => Job::Metalworker,
            IronMine | GoldMine | GraniteMine | CoalMine => Job::Miner,
        }
    }
    pub fn inputs(self) -> &'static [Material] {
        match self {
            Sawmill => &[Log],
            Mill => &[Grain],
            Bakery => &[Flour, Water],
            PigFarm | DonkeyBreeder | Brewery => &[Grain, Water],
            Armory => &[Iron, Coal],
            Mint => &[Gold, Coal],
            Shipyard => &[Board],
            Catapult => &[Stone],
            Barracks | Guardhouse | Watchtower | Fortress | Academy => &[Coin],
            Slaughterhouse => &[Pork],
            Smelter => &[Ore, Coal],
            Metalworks => &[Iron, Board],
            IronMine | GoldMine | GraniteMine | CoalMine => FOOD,
            _ => &[],
        }
    }
    pub fn capacity(self, m: Material) -> u8 {
        if !self.inputs().contains(&m) {
            0
        } else if self.garrison() > 0 {
            match self {
                Barracks => 1,
                Guardhouse => 2,
                Watchtower => 4,
                _ => 6,
            }
        } else if self == Catapult {
            4
        } else if self.size() == Size::Mine {
            2
        } else {
            6
        }
    }
    pub(crate) fn steps(self) -> u8 {
        match self {
            Farm => 3,
            Fishery => 17,
            Forester => 7,
            DonkeyBreeder => 10,
            Brewery => 6,
            Catapult => 2,
            Armory => 12,
            Storehouse | Harbor | Barracks | Guardhouse | Watchtower | Fortress | Lookout
            | Academy => 0,
            Woodcutter | Quarry | Hunter | Mint | Shipyard | Metalworks => 14,
            Smelter | IronMine | GoldMine | GraniteMine | CoalMine => 12,
            _ => 5,
        }
    }
    pub fn output(self) -> Option<Material> {
        Some(match self {
            Woodcutter => Log,
            Sawmill => Board,
            Well => Water,
            Farm => Grain,
            Fishery => Fish,
            Mill => Flour,
            Bakery => Bread,
            PigFarm => Pork,
            Slaughterhouse => Ham,
            IronMine => Ore,
            GoldMine => Gold,
            GraniteMine => Stone,
            CoalMine => Coal,
            Smelter => Iron,
            Quarry => Stone,
            Hunter => Ham,
            Mint => Coin,
            Brewery => Beer,
            Shipyard => Boat,
            Metalworks | Forester | DonkeyBreeder | Armory | Storehouse | Harbor | Barracks
            | Guardhouse | Watchtower | Fortress | Lookout | Catapult | Academy => return None,
        })
    }
}

#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord,
)]
pub enum Priority {
    SiteBoards,
    Input(BuildingKind, Material),
    Tool(Material),
    /// M007 command encoding. Resolve it to the typed input before applying.
    OtherInput(u8, Material),
}
use Priority::*;
/// Scope of a Gold defaults command. Each setting belongs to exactly one group.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriorityGroup {
    Food,
    Grain,
    Iron,
    Coal,
    Boards,
    Water,
    Tools,
}
impl PriorityGroup {
    pub const GOODS: [Self; 6] = [
        Self::Food,
        Self::Grain,
        Self::Iron,
        Self::Coal,
        Self::Boards,
        Self::Water,
    ];
    pub fn rows(self) -> &'static [Priority] {
        match self {
            // The three foods share a single value at each mine.
            Self::Food => &[
                Input(GraniteMine, Fish),
                Input(CoalMine, Fish),
                Input(IronMine, Fish),
                Input(GoldMine, Fish),
            ],
            Self::Grain => &[
                Input(Mill, Grain),
                Input(PigFarm, Grain),
                Input(DonkeyBreeder, Grain),
                Input(Brewery, Grain),
            ],
            Self::Iron => &[Input(Armory, Iron), Input(Metalworks, Iron)],
            Self::Coal => &[Input(Armory, Coal), Input(Smelter, Coal), Input(Mint, Coal)],
            Self::Boards => &[SiteBoards, Input(Metalworks, Board), Input(Shipyard, Board)],
            // Follow the visible labels. Gold groupInfo reverses the last pair.
            Self::Water => &[
                Input(Bakery, Water),
                Input(Brewery, Water),
                Input(PigFarm, Water),
                Input(DonkeyBreeder, Water),
            ],
            Self::Tools => &[
                Tool(Tongs),
                Tool(Axe),
                Tool(Saw),
                Tool(Pickaxe),
                Tool(Hammer),
                Tool(Shovel),
                Tool(Crucible),
                Tool(Rod),
                Tool(Scythe),
                Tool(Cleaver),
                Tool(RollingPin),
                Tool(Bow),
            ],
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Priorities {
    pub(crate) tools: [u8; 12],
    #[serde(skip)]
    default_tools: [u8; 12],
    #[serde(skip)]
    pub(crate) base: [u8; 32],
    // The Free Play profile can differ from the edition's defaults.
    // Like base, this is scenario input, never another saved setting.
    #[serde(skip)]
    computer_iron: Option<[u8; 2]>,
    // Smaller transport rank takes precedence at a flag.
    #[serde(skip)]
    pub(crate) rank: [u8; 31],
    pub(crate) boards: u8,
    overrides: std::collections::BTreeMap<Priority, u8>,
}
impl Priority {
    fn canonical(self) -> Option<Self> {
        match self {
            OtherInput(id, m) => BuildingKind::ALL
                .into_iter()
                .find(|&k| k as u8 == id)
                .map(|k| Input(k, m)),
            p => Some(p),
        }
    }
}
impl Priorities {
    pub(super) fn computer_items(&mut self, items: &[[u8; 5]; 6]) {
        for (group, values) in PriorityGroup::GOODS.into_iter().zip(items) {
            for (&row, &value) in group.rows().iter().zip(values) {
                if row == SiteBoards {
                    self.boards = value;
                } else if self.get(row) != Some(value) {
                    self.overrides.insert(row, value);
                }
            }
        }
        self.computer_iron = Some([Armory, Metalworks].map(|k| self.weight(k, Iron)));
    }

    pub(super) fn normal_iron(&self) -> [u8; 2] {
        self.computer_iron
            .unwrap_or_else(|| [Armory, Metalworks].map(|k| self.base[k as usize]))
    }

    pub(crate) fn new(tools: [u8; 12], base: [u8; 32], rank: [u8; 31]) -> Self {
        Self {
            tools,
            default_tools: tools,
            base,
            computer_iron: None,
            rank,
            boards: 100,
            overrides: Default::default(),
        }
    }
    pub fn get(&self, which: Priority) -> Option<u8> {
        let which = which.canonical()?;
        match which {
            Tool(t) => Material::TOOLS
                .iter()
                .position(|&x| x == t)
                .map(|i| self.tools[i]),
            SiteBoards => Some(self.boards),
            Input(..) | OtherInput(..) => {
                if !PriorityGroup::GOODS
                    .iter()
                    .any(|g| g.rows().contains(&which))
                {
                    return None;
                }
                let index = match which {
                    Input(k, _) => k as usize,
                    OtherInput(id, _) => id as usize,
                    _ => unreachable!(),
                };
                Some(
                    self.overrides
                        .get(&which)
                        .copied()
                        .unwrap_or(self.base[index]),
                )
            }
        }
    }
    pub(super) fn reset(&mut self, group: PriorityGroup) {
        match group {
            PriorityGroup::Tools => self.tools = self.default_tools,
            PriorityGroup::Boards => self.boards = 100,
            _ => {}
        }
        self.overrides.retain(|p, _| !group.rows().contains(p));
    }
    pub(super) fn weight(&self, k: BuildingKind, m: Material) -> u8 {
        let w = if k.size() == Size::Mine { Fish } else { m };
        self.overrides
            .get(&Input(k, w))
            .copied()
            .unwrap_or(self.base[if k == Academy { Fortress } else { k } as usize])
    }
    pub(super) fn change(&mut self, which: Priority, up: bool) -> Option<u8> {
        let which = which.canonical()?;
        let v = self.get(which)?;
        let n = if up {
            (v + 10).min(100)
        } else {
            v.saturating_sub(10)
        };
        match which {
            SiteBoards => self.boards = n,
            Tool(m) => self.tools[m as usize - Tongs as usize] = n,
            Input(..) | OtherInput(..) => {
                self.overrides.remove(&which);
                if self.get(which) != Some(n) {
                    self.overrides.insert(which, n);
                }
            }
        }
        Some(n)
    }
    pub(super) fn tool(&self, rng: &mut crate::sim::GameplayRng) -> Option<Material> {
        let total = self.tools.iter().map(|&v| u16::from(v)).sum::<u16>();
        if total == 0 {
            return None;
        }
        let mut roll = rng.draw() % total;
        for (m, weight) in Material::TOOLS.into_iter().zip(self.tools) {
            if roll < u16::from(weight) {
                return Some(m);
            }
            roll -= u16::from(weight);
        }
        unreachable!()
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone, PartialEq, Eq)]
pub struct Production {
    pub produced: [u64; 31],
    pub used: [u64; 31],
    pub stored: [u64; 31],
    pub equipped: [u64; 31],
    pub planted: u64,
    pub trees_planted: u64,
    pub hunted: u64,
    pub quarried: u64,
    pub donkeys: u64,
    pub promotions: u64,
    pub extracted: u64,
    pub tools: u64,
}

impl Priorities {
    pub(super) fn defaults(&self) -> (&[u8; 12], &[u8; 32], &[u8; 31]) {
        (&self.default_tools, &self.base, &self.rank)
    }
    pub(super) fn restore_defaults(&mut self, source: &Self) -> bool {
        self.default_tools = source.default_tools;
        self.base = source.base;
        self.computer_iron = source.computer_iron;
        self.rank = source.rank;
        self.boards <= 100
            && self.tools.iter().all(|&n| n <= 100)
            && self.overrides.iter().all(|(&key, &v)| {
                v <= 100 && key.canonical() == Some(key) && self.get(key) == Some(v)
            })
    }
}
