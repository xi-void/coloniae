//! Gold production dependencies. Ware and job discriminants address the
//! original inventory. Only explicitly supported industries can be ordered.
use crate::world::Size;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
    Coal = 11,
    Ore,
    Gold,
    Iron,
    Tongs = 16,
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
}
use Material::*;

impl Material {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Job {
    Helper,
    Woodcutter,
    Fisher,
    Carpenter = 4,
    Farmer = 7,
    Miller,
    Baker,
    Butcher,
    Miner,
    PigBreeder = 13,
    Founder = 15,
    Metalworker = 17,
    Builder = 19,
    Leveler,
}
impl Job {
    pub(crate) fn tool(self) -> Option<Material> {
        Some(match self {
            Self::Builder => Hammer,
            Self::Leveler => Shovel,
            Self::Carpenter => Saw,
            Self::Woodcutter => Axe,
            Self::Farmer => Scythe,
            Self::Baker => RollingPin,
            Self::Miner => Pickaxe,
            Self::Fisher => Rod,
            Self::Butcher => Cleaver,
            Self::Founder => Crucible,
            Self::Metalworker => Tongs,
            Self::Helper | Self::Miller | Self::PigBreeder => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(usize)]
pub enum BuildingKind {
    Woodcutter = 0,
    Fishery = 3,
    Sawmill = 5,
    Farm,
    PigFarm,
    Slaughterhouse = 9,
    Mill,
    Bakery,
    Smelter,
    Metalworks,
    GoldMine = 18,
    IronMine,
    CoalMine,
    GraniteMine,
    Well = 30,
}
use BuildingKind::*;

pub(crate) const FOOD: &[Material] = &[Fish, Bread, Ham];
impl BuildingKind {
    pub const ALL: [Self; 15] = [
        Woodcutter,
        Sawmill,
        Fishery,
        Well,
        Farm,
        Mill,
        Bakery,
        PigFarm,
        Slaughterhouse,
        Smelter,
        Metalworks,
        GraniteMine,
        CoalMine,
        IronMine,
        GoldMine,
    ];
    pub fn name(self) -> &'static str {
        match self {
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
            Woodcutter | Fishery | Well => Size::Small,
            Farm | PigFarm => Size::Large,
            IronMine | GoldMine | GraniteMine | CoalMine => Size::Mine,
            _ => Size::Medium,
        }
    }
    pub fn cost(self, ware: Material) -> u8 {
        match (self.size(), ware) {
            (Size::Large, Board | Stone) => 3,
            (Size::Mine, Board) => 4,
            (_, Board) | (Size::Medium, Stone) => 2,
            _ => 0,
        }
    }
    pub fn job(self) -> Job {
        match self {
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
            PigFarm => &[Grain, Water],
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
            Woodcutter | Metalworks => 14,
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
            Metalworks => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    SiteBoards,
    Input(BuildingKind, Material),
    Tool(Material),
    /// A Gold preference whose consumer has no playable workplace yet.
    OtherInput(u8, Material),
}
use Priority::*;
/// Scope of a Gold defaults command. Each setting belongs to exactly one group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
                OtherInput(8, Grain),
                OtherInput(17, Grain),
            ],
            Self::Iron => &[OtherInput(14, Iron), Input(Metalworks, Iron)],
            Self::Coal => &[
                OtherInput(14, Coal),
                Input(Smelter, Coal),
                OtherInput(15, Coal),
            ],
            Self::Boards => &[SiteBoards, Input(Metalworks, Board), OtherInput(16, Board)],
            // Follow the visible labels. Gold groupInfo reverses the last pair.
            Self::Water => &[
                Input(Bakery, Water),
                OtherInput(17, Water),
                Input(PigFarm, Water),
                OtherInput(8, Water),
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Priorities {
    pub(crate) tools: [u8; 12],
    default_tools: [u8; 12],
    pub(crate) base: [u8; 32],
    // Smaller transport rank takes precedence at a flag.
    pub(crate) rank: [u8; 31],
    pub(crate) boards: u8,
    overrides: std::collections::BTreeMap<Priority, u8>,
}
impl Priorities {
    pub(crate) fn new(tools: [u8; 12], base: [u8; 32], rank: [u8; 31]) -> Self {
        Self {
            tools,
            default_tools: tools,
            base,
            rank,
            boards: 100,
            overrides: Default::default(),
        }
    }
    pub fn get(&self, which: Priority) -> Option<u8> {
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
            .unwrap_or(self.base[k as usize])
    }
    pub(super) fn change(&mut self, which: Priority, up: bool) -> Option<u8> {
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

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Production {
    pub produced: [u64; 31],
    pub used: [u64; 31],
    pub stored: [u64; 31],
    pub equipped: [u64; 31],
    pub planted: u64,
    pub extracted: u64,
    pub tools: u64,
}
