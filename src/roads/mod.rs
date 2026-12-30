//! Physical road topology. One construction cursor, no carrier or ware state.
mod construction;
mod index;
mod routing;
mod usage;
mod validate;
use crate::world::{
    Direction, Flag, Ground, Layer, Node, Queries, Road, World, WorldRules, SMALL_STONES,
};
pub use routing::{Load, Mode, Route, Search, Stats, FIND_LIMIT};
use std::collections::{BTreeMap, BTreeSet};
pub(crate) use usage::RoadUse;
pub use usage::UPGRADE_USES;

#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug,
)]
pub struct FlagId(u64);
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug,
)]
pub struct RoadId(u64);

impl FlagId {
    /// Network::apply rejects allocation at this value. The native ware
    /// record uses it for a cancelled order still awaiting a destination.
    pub(crate) const UNASSIGNED: Self = Self(u64::MAX);

    pub fn phase(self) -> u8 {
        (self.0 & 7) as u8
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Land,
    Water,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edit {
    Place(Node),
    Begin(FlagId, Kind),
    Step(Direction),
    Undo,
    Cancel,
    Finish,
    RemoveFlag(FlagId),
    RemoveRoad(RoadId),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change {
    Placed(FlagId),
    Preview(Node),
    Built { road: RoadId, to: FlagId },
    Cancelled,
    Removed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    ProtectedFlag,
    Capacity,
    WrongOwner,
    MissingFlag,
    MissingRoad,
    InvalidSite,
    Occupied,
    AlreadyBuilding,
    NoDraft,
    EmptyDraft,
    NotCoastal,
    Blocked,
    Loop,
    WaterLimit,
    Exhausted,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Junction {
    pub position: Node,
    pub flag: Flag,
    pub exits: [Option<RoadId>; 6],
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    pub from: FlagId,
    pub to: FlagId,
    pub kind: Kind,
    /// Wrapped physical nodes, including both endpoints.
    pub nodes: Vec<Node>,
    pub steps: Vec<Direction>,
}

impl Segment {
    pub fn other(&self, id: FlagId) -> Option<FlagId> {
        if self.from == id {
            Some(self.to)
        } else if self.to == id {
            Some(self.from)
        } else {
            None
        }
    }

    fn ends(&self) -> [(FlagId, Direction); 2] {
        [
            (self.from, self.steps[0]),
            (self.to, self.steps.last().unwrap().opposite()),
        ]
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub from: FlagId,
    pub kind: Kind,
    pub nodes: Vec<Node>,
    pub steps: Vec<Direction>,
    seen: BTreeMap<Node, usize>,
}

impl Draft {
    pub fn tip(&self) -> Node {
        *self.nodes.last().unwrap()
    }

    fn push(&mut self, d: Direction, node: Node) {
        self.nodes.push(node);
        self.steps.push(d);
        self.seen.insert(node, self.steps.len());
    }

    fn undo(&mut self) -> Result<Change, Error> {
        self.steps.pop().ok_or(Error::EmptyDraft)?;
        self.seen.remove(&self.nodes.pop().unwrap());
        Ok(Change::Preview(self.tip()))
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Default, PartialEq, Eq, Debug)]
pub(crate) struct Topology {
    #[serde(skip)]
    index: index::Index,
    // Derived from the other settlements. Foreign IDs never enter local routing.
    #[serde(skip)]
    pub(crate) foreign: OccupancyIndex,
    #[serde(skip)]
    pub(crate) usage: RoadUse,
    pub(crate) objects: BTreeMap<Node, u16>,
    pub(crate) footprints: BTreeSet<Node>,
    pub(crate) resources: BTreeMap<Node, u8>,
    pub(crate) claims: BTreeMap<Node, u8>,
    pub(crate) edges: BTreeMap<Node, u8>,
    pub(crate) borders: BTreeMap<Node, bool>,
    pub(crate) grades: BTreeMap<Node, u8>,
    entrances: BTreeSet<FlagId>,
    home: Option<FlagId>,
    flags: BTreeMap<FlagId, Junction>,
    positions: BTreeMap<Node, FlagId>,
    roads: BTreeMap<RoadId, Segment>,
    interiors: BTreeMap<Node, (RoadId, usize)>,
    cleared: BTreeSet<Node>,
    next_flag: u64,
    next_road: u64,
    revision: u64,
    draft: Option<Draft>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct OccupancyIndex {
    pub(crate) revisions: Vec<u64>,
    pub(crate) buildings: BTreeSet<Node>,
    pub(crate) footprints: BTreeSet<Node>,
    pub(crate) flags: BTreeMap<Node, Flag>,
    pub(crate) roads: BTreeSet<Node>,
    pub(crate) military: BTreeSet<Node>,
    // A zero replaces the imported object just as a live object does.
    pub(crate) scenery: BTreeMap<Node, u16>,
    pub(crate) changed_objects: BTreeSet<Node>,
    pub(crate) displaced_stones: Vec<Node>,
}

impl Topology {
    pub(crate) fn waterways(&self) -> impl Iterator<Item = RoadId> + '_ {
        self.roads
            .iter()
            .filter_map(|(&id, s)| (s.kind == Kind::Water).then_some(id))
    }
    pub(crate) fn generation(&self) -> u64 {
        self.revision
    }

    pub(crate) fn local_object(&self, at: Node) -> Option<u16> {
        self.objects
            .get(&at)
            .copied()
            .or_else(|| self.cleared(at).then_some(0))
    }

    pub(crate) fn object_override(&self, at: Node) -> Option<u16> {
        if self.foreign.buildings.contains(&at) {
            return Some(0x4000);
        }
        self.foreign
            .scenery
            .get(&at)
            .copied()
            .or_else(|| self.local_object(at))
    }

    /// Keep a single writer for a tree, quarry, crop or fading object.
    /// Fire and ashes already have synchronized timers in each settlement.
    pub(crate) fn retire_scenery(&mut self, at: Node) {
        if self
            .objects
            .get(&at)
            .is_some_and(|word| matches!(word & 0xfc00, 0xc400 | 0xcc00 | 0xd000 | 0xd400))
        {
            self.objects.insert(at, 0);
        }
    }

    // Impact already visits every settlement, including the writer.
    pub(crate) fn place_stones(&mut self, at: Node) {
        self.objects.insert(at, SMALL_STONES);
        self.foreign.scenery.remove(&at);
    }

    pub(crate) fn project_into(&self, other: &mut Self) {
        let index = &mut other.foreign;
        index.buildings.extend(
            self.objects
                .iter()
                .filter_map(|(&n, &v)| (v == 0x4000).then_some(n)),
        );
        index.footprints.extend(&self.footprints);
        index
            .flags
            .extend(self.flags.values().map(|j| (j.position, j.flag)));
        index.roads.extend(self.interiors.keys());
    }

    // Read-only candidate sets for the renderer. An entrance is always
    // at a junction. Building overrides are handled by objects.
    pub(crate) fn road_nodes(&self) -> impl Iterator<Item = Node> + '_ {
        self.positions.keys().chain(self.interiors.keys()).copied()
    }

    pub(crate) fn cleared_nodes(&self) -> impl Iterator<Item = Node> + '_ {
        self.cleared.iter().copied()
    }

    pub(crate) fn road_byte_inner(&self, n: Node, mut byte: u8) -> u8 {
        if self.objects.get(&n) == Some(&0x4000) {
            return 0x44;
        }
        // A projected tile needs a single position lookup for both
        // entrance styling and the outgoing road edges.
        let flag = self.positions.get(&n).copied();
        if flag.is_some_and(|id| self.home == Some(id) || self.entrances.contains(&id)) {
            byte |= 1 << 6;
        }
        let mut latest = None;
        let mut add = |d: Direction, id: RoadId| {
            let code = match self.roads[&id].kind {
                Kind::Land if self.usage.improved.contains(&id) => 2,
                Kind::Land => 1,
                Kind::Water => 3,
            };
            if latest.is_none_or(|old| id > old) {
                latest = Some(id);
                byte = (byte & 63) | (code << 6);
            }
            if (d as u8) < 3 {
                byte |= code << (2 * d as u8);
            }
        };
        if let Some(id) = flag {
            for (d, exit) in Direction::ALL.into_iter().zip(self.flags[&id].exits) {
                if let Some(r) = exit {
                    add(d, r);
                }
            }
        } else if let Some(&(id, i)) = self.interiors.get(&n) {
            let r = &self.roads[&id];
            add(r.steps[i - 1].opposite(), id);
            add(r.steps[i], id);
        }
        byte
    }

    pub(crate) fn flag(&self, n: Node) -> Option<Flag> {
        Some(self.flags[self.positions.get(&n)?].flag)
    }
    /// Flag IDs are monotonic. A removed flag has no remaining position
    /// record, but a surviving one must still be at the original entrance.
    pub(crate) fn historical_flag(&self, id: FlagId, position: Node) -> bool {
        id.0 < self.next_flag && self.flags.get(&id).is_none_or(|j| j.position == position)
    }
    pub(crate) fn cleared(&self, n: Node) -> bool {
        self.cleared.contains(&n)
    }
    pub(crate) fn has_road(&self, n: Node) -> bool {
        self.objects.get(&n) == Some(&0x4000)
            || self.interiors.contains_key(&n)
            || self.positions.get(&n).is_some_and(|id| {
                self.home == Some(*id)
                    || self.entrances.contains(id)
                    || self.flags[id].exits.iter().any(Option::is_some)
            })
    }

    // Only called after validation. Link and unlink touch exactly one path.
    fn link(&mut self, road: Segment) -> RoadId {
        let id = RoadId(self.next_road);
        self.next_road += 1;
        for (f, d) in road.ends() {
            let slot = &mut self.flags.get_mut(&f).unwrap().exits[d as usize];
            debug_assert!(slot.is_none());
            *slot = Some(id);
        }
        for (i, &node) in road.nodes[..road.steps.len()].iter().enumerate().skip(1) {
            let old = self.interiors.insert(node, (id, i));
            debug_assert!(old.is_none());
        }
        if let Some(g) = self.index.active() {
            g.connect(id, &road);
        }
        self.roads.insert(id, road);
        id
    }

    fn unlink(&mut self, id: RoadId) -> (Segment, u8) {
        let age = self.usage.remove(id);
        let road = self.roads.remove(&id).unwrap();
        if let Some(g) = self.index.active() {
            g.disconnect(&road);
        }
        for (f, d) in road.ends() {
            self.flags.get_mut(&f).unwrap().exits[d as usize] = None;
        }
        for node in &road.nodes[1..road.steps.len()] {
            self.interiors.remove(node);
        }
        (road, age)
    }

    pub(crate) fn clear_stones(&mut self, n: Node) {
        if self.objects.get(&n) == Some(&SMALL_STONES) {
            // Keep the underlying map object cleared after the debris is gone.
            self.objects.remove(&n);
            self.cleared.insert(n);
        }
    }

    pub(crate) fn clear_replaced(&mut self, n: Node) {
        self.clear_stones(n);
        if self.objects.get(&n).is_some_and(|v| v & 0xfc00 == 0xd400) {
            self.objects.insert(n, 0);
        }
    }

    fn insert_flag(&mut self, n: Node, flag: Flag) -> FlagId {
        let id = FlagId(self.next_flag);
        self.next_flag += 1;
        self.positions.insert(n, id);
        self.flags.insert(
            id,
            Junction {
                position: n,
                flag,
                exits: [None; 6],
            },
        );
        if let Some(g) = self.index.active() {
            g.add(id);
        }
        self.cleared.insert(n);
        self.foreign.scenery.remove(&n);
        self.clear_replaced(n);
        if let Some(&(road, i)) = self.interiors.get(&n) {
            let (mut first, age) = self.unlink(road);
            let second = Segment {
                from: id,
                to: first.to,
                kind: first.kind,
                nodes: first.nodes.split_off(i),
                steps: first.steps.split_off(i),
            };
            first.nodes.push(n);
            first.to = id;
            let a = self.link(first);
            let b = self.link(second);
            self.set_age(a, age);
            self.set_age(b, age);
        }
        id
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Back,
    Extend,
    Join(FlagId),
    Split(Flag),
}

pub struct Network<'a> {
    pub(crate) base: Queries<'a>,
    pub(crate) state: Topology,
}

impl<'a> Network<'a> {
    pub(crate) fn captured_entrance(&mut self, site: Node, owner: u8, large: bool) -> FlagId {
        let gate = self.base.world.neighbour(site, Direction::SouthEast);
        let id = self.state.insert_flag(
            gate,
            Flag {
                owner,
                landing: false,
            },
        );
        self.attach(site, id, large);
        id
    }

    pub(crate) fn attach(&mut self, site: Node, flag: FlagId, large: bool) {
        if large {
            for d in [Direction::West, Direction::NorthWest, Direction::NorthEast] {
                self.state
                    .footprints
                    .insert(self.base.world.neighbour(site, d));
            }
        }
        self.state.foreign.scenery.remove(&site);
        self.state.objects.insert(site, 0x4000);
        // TRANS::NewBuilding creates ROAD_NORMAL even on a mixed shore.
        // An existing landing flag was rejected at site validation.
        self.state.flags.get_mut(&flag).unwrap().flag.landing = false;
        self.state.entrances.insert(flag);
        self.state.revision += 1;
    }

    /// Remove only the door and occupied area. The junction and connected
    /// roads are separate objects. Earthwork already performed remains.
    pub(crate) fn detach(&mut self, site: Node, flag: FlagId, large: bool) {
        if large {
            for d in [Direction::West, Direction::NorthWest, Direction::NorthEast] {
                self.state
                    .footprints
                    .remove(&self.base.world.neighbour(site, d));
            }
        }
        self.state.objects.insert(site, 0);
        self.state.entrances.remove(&flag);
        self.state.revision += 1;
    }

    pub(crate) fn remove_headquarters(&mut self, at: Node) {
        self.state.home = None;
        self.set_object(at, 0);
        self.state.revision += 1;
    }

    /// The origin of an in-flight load is historical, unlike its target.
    pub(crate) fn allocated_flag(&self, flag: FlagId) -> bool {
        flag.0 < self.state.next_flag
    }

    pub(crate) fn survey(&mut self, n: Node, height: u8) {
        if self.base.world.elevation(n) == height {
            self.state.grades.remove(&n);
        } else {
            self.state.grades.insert(n, height);
        }
    }

    pub(crate) fn grades(&self) -> &BTreeMap<Node, u8> {
        &self.state.grades
    }

    pub(crate) fn set_object(&mut self, n: Node, value: u16) {
        let old = self.state.objects.insert(n, value);
        if !self.state.foreign.revisions.is_empty() {
            if old == Some(SMALL_STONES) && value != SMALL_STONES {
                self.state.foreign.displaced_stones.push(n);
            }
            // The writer must see its own edit even before the next player turn.
            self.state.foreign.scenery.remove(&n);
            self.state.foreign.changed_objects.insert(n);
        }
    }

    /// Validated during scenario creation, before the HQ occupies its footprint.
    pub(crate) fn depot_entrance(&mut self, n: Node, owner: u8) -> FlagId {
        let id = self.state.insert_flag(
            n,
            Flag {
                owner,
                landing: false,
            },
        );
        self.state.home = Some(id);
        self.state.revision += 1;
        id
    }

    pub fn new(world: &'a World, rules: &'a WorldRules) -> Self {
        Self::from_queries(Queries::new(world, rules))
    }

    pub(crate) fn from_queries(mut base: Queries<'a>) -> Self {
        let state = base.topology.take().cloned().unwrap_or_default();
        Self { base, state }
    }

    pub fn queries(&self) -> Queries<'_> {
        Queries {
            topology: Some(&self.state),
            ..self.base
        }
    }
    pub fn revision(&self) -> u64 {
        self.state.revision
    }
    pub fn draft(&self) -> Option<&Draft> {
        self.state.draft.as_ref()
    }
    pub(crate) fn segments(&self) -> impl Iterator<Item = (RoadId, &Segment)> {
        self.state.roads.iter().map(|(&id, r)| (id, r))
    }
    pub(crate) fn junctions(&self) -> impl Iterator<Item = (FlagId, Node)> + '_ {
        self.state.flags.iter().map(|(&id, j)| (id, j.position))
    }
    pub fn flag_at(&self, n: Node) -> Option<FlagId> {
        self.state.positions.get(&self.base.world.wrap(n)).copied()
    }
    pub fn flag(&self, id: FlagId) -> Option<&Junction> {
        self.state.flags.get(&id)
    }
    pub fn road(&self, id: RoadId) -> Option<&Segment> {
        self.state.roads.get(&id)
    }
    pub fn road_at(&self, n: Node) -> Option<RoadId> {
        self.state
            .interiors
            .get(&self.base.world.wrap(n))
            .map(|p| p.0)
    }

    pub(crate) fn offset(&self, id: RoadId, n: Node) -> Option<usize> {
        let r = self.road(id)?;
        if n == r.nodes[0] {
            Some(0)
        } else if n == *r.nodes.last()? {
            Some(r.steps.len())
        } else {
            self.state
                .interiors
                .get(&n)
                .filter(|(rid, _)| *rid == id)
                .map(|p| p.1)
        }
    }
    pub fn counts(&self) -> (usize, usize) {
        (self.state.flags.len(), self.state.roads.len())
    }

    /// Gold stores forward edges in E, SE, SW order, even for westbound travel.
    /// Use the newest surviving segment for a shared node's surface.
    pub fn road_byte(&self, n: Node) -> u8 {
        let n = self.base.world.wrap(n);
        let byte = if self.queries().former_hq(n) {
            0
        } else {
            self.base.world.get(Layer::Roads, n)
        };
        self.state.road_byte_inner(n, byte)
    }

    /// Committed surface with a construction preview, for display only.
    pub(crate) fn preview_byte(&self, n: Node) -> u8 {
        let n = self.base.world.wrap(n);
        let byte = self.road_byte(n);
        let Some(d) = self.draft().filter(|d| !d.steps.is_empty()) else {
            return byte;
        };
        let Some(&i) = d.seen.get(&n) else {
            return byte;
        };
        let code = if d.kind == Kind::Water { 3 } else { 1 };
        let mut result = (byte & 63) | (code << 6);
        let incoming = i.checked_sub(1).map(|p| d.steps[p].opposite());
        for dir in [incoming, d.steps.get(i).copied()].into_iter().flatten() {
            if (dir as u8) < 3 {
                result |= code << (dir as u8 * 2);
            }
        }
        result
    }

    pub fn mountain_road(&self, n: Node) -> bool {
        self.base.world.mountain_road(n)
            || (self.state.has_road(self.base.world.wrap(n)) && self.mountain_surface(n))
    }

    pub(crate) fn mountain_surface(&self, n: Node) -> bool {
        self.base
            .terrain(n)
            .0
            .iter()
            .any(|g| matches!(g, Ground::Mountain1 | Ground::Mountain2))
    }

    fn owned(&self, player: u8, id: FlagId) -> Result<&Junction, Error> {
        let f = self.flag(id).ok_or(Error::MissingFlag)?;
        if f.flag.owner != player {
            return Err(Error::WrongOwner);
        }
        Ok(f)
    }

    pub(crate) fn check_site(&self, player: u8, n: Node) -> Result<Flag, Error> {
        let q = self.queries();
        if q.owner(n) != Some(player) {
            return Err(Error::WrongOwner);
        }
        if q.flag(n).is_some() || self.base.world.get(Layer::Roads, n) != 0 {
            return Err(Error::Occupied);
        }
        if let Some(road) = self.road_at(n) {
            self.owned(player, self.state.roads[&road].from)?;
        }
        if !q.site(n).can_flag {
            return Err(Error::InvalidSite);
        }
        Ok(Flag {
            owner: player,
            landing: q.terrain(n).any_swim(),
        })
    }

    /// The preview is private to the builder and excluded from routing. A
    /// failed operation never commits part of a path or consumes an ID.
    pub fn apply(&mut self, player: u8, edit: Edit) -> Result<Change, Error> {
        if matches!(edit,Edit::RemoveFlag(id) if self.state.home==Some(id) || self.state.entrances.contains(&id))
        {
            return Err(Error::ProtectedFlag);
        }
        if player >= 7 {
            return Err(Error::WrongOwner);
        }
        if let Some(draft) = self.draft() {
            self.owned(player, draft.from)?;
            match edit {
                Edit::Cancel => {
                    self.state.draft = None;
                    return Ok(Change::Cancelled);
                }
                Edit::Undo => return self.state.draft.as_mut().unwrap().undo(),
                Edit::Finish | Edit::Step(_) => {}
                Edit::RemoveFlag(id) if id == draft.from => {}
                _ => return Err(Error::AlreadyBuilding),
            }
        }
        // A step can create a junction, split an old road and attach a third.
        if self.state.next_flag == u64::MAX
            || self.state.next_road > u64::MAX - 3
            || self.revision() == u64::MAX
        {
            return Err(Error::Exhausted);
        }
        let change = match edit {
            Edit::Place(node) => {
                let n = self.base.world.wrap(node);
                let flag = self.check_site(player, n)?;
                Change::Placed(self.state.insert_flag(n, flag))
            }
            Edit::Begin(from, kind) => {
                let n = self.owned(player, from)?.position;
                if kind == Kind::Water && !self.base.terrain(n).any_swim() {
                    return Err(Error::NotCoastal);
                }
                self.state.draft = Some(Draft {
                    from,
                    kind,
                    nodes: vec![n],
                    steps: vec![],
                    seen: BTreeMap::from([(n, 0)]),
                });
                Change::Preview(n)
            }
            Edit::Step(d) => self.step(player, d)?,
            Edit::Finish => {
                let draft = self.draft().ok_or(Error::NoDraft)?;
                if draft.steps.is_empty() {
                    return Err(Error::EmptyDraft);
                }
                let n = draft.tip();
                let flag = self.check_site(player, n)?;
                let to = self.state.insert_flag(n, flag);
                self.finish(to)
            }
            Edit::Undo | Edit::Cancel => return Err(Error::NoDraft),
            Edit::RemoveRoad(road) => {
                let r = self.road(road).ok_or(Error::MissingRoad)?;
                self.owned(player, r.from)?;
                self.state.unlink(road);
                Change::Removed
            }
            Edit::RemoveFlag(id) => {
                let junction = self.owned(player, id)?;
                let (n, exits) = (junction.position, junction.exits);
                self.state.draft = None;
                for road in exits.into_iter().flatten() {
                    self.state.unlink(road);
                }
                self.state.positions.remove(&n);
                self.state.usage.remove_flag(id);
                if let Some(g) = self.state.index.active() {
                    g.remove(id);
                }
                self.state.flags.remove(&id);
                Change::Removed
            }
        };
        if !matches!(change, Change::Preview(_)) {
            self.state.revision += 1;
        }
        Ok(change)
    }

    /// Inspect a direction without allocating a junction or touching the draft.
    pub(crate) fn preview_step(&self, player: u8, d: Direction) -> Result<Step, Error> {
        let draft = self.draft().ok_or(Error::NoDraft)?;
        self.owned(player, draft.from)?;
        if draft.steps.last() == Some(&d.opposite()) {
            return Ok(Step::Back);
        }
        self.forward_step(player, draft, draft.tip(), d)
    }

    // The automatic search also checks edges beyond the current tip. Undo
    // is a cursor operation, never an edge through the existing preview.
    fn forward_step(
        &self,
        player: u8,
        draft: &Draft,
        from: Node,
        d: Direction,
    ) -> Result<Step, Error> {
        let to = self.base.world.neighbour(from, d);
        if draft.seen.contains_key(&to) {
            return Err(Error::Loop);
        }
        if draft.steps.is_empty()
            && from == draft.tip()
            && self.state.flags[&draft.from].exits[d as usize].is_some()
        {
            return Err(Error::Occupied);
        }
        let road = match draft.kind {
            Kind::Land => Road::Land,
            Kind::Water if draft.steps.len() >= Road::WATER_LIMIT => return Err(Error::WaterLimit),
            Kind::Water => Road::Water {
                previous_steps: draft.steps.len() as u16,
            },
        };
        let end = self.flag_at(to);
        if let Some(id) = end {
            if self.owned(player, id)?.exits[d.opposite() as usize].is_some() {
                return Err(Error::Occupied);
            }
        } else if self.state.foreign.roads.contains(&to)
            || self.state.foreign.flags.contains_key(&to)
            || self.base.flag(to).is_some()
        {
            return Err(Error::Occupied);
        }
        if self.road_at(to).is_some() {
            // A legal approach to the interior splits and joins in one edit.
            // CURSORPANEL::SetCursor requests a plain flag even at a
            // swimmable junction. Explicit placement uses the menu rule.
            let mut flag = self.check_site(player, to)?;
            flag.landing = false;
            let edge = self.base.terrain(from).edge(d);
            if match draft.kind {
                Kind::Water => !edge.swim,
                Kind::Land => !self.base.terrain(to).any_walk() && !edge.walk,
            } {
                return Err(Error::Blocked);
            }
            return Ok(Step::Split(flag));
        } else if !self.queries().road_step(from, d, road, player) {
            return Err(Error::Blocked);
        }
        Ok(end.map_or(Step::Extend, Step::Join))
    }

    fn step(&mut self, player: u8, d: Direction) -> Result<Change, Error> {
        let plan = self.preview_step(player, d)?;
        let to = self.base.world.neighbour(self.draft().unwrap().tip(), d);
        let end = match plan {
            Step::Back => return self.state.draft.as_mut().unwrap().undo(),
            Step::Extend => None,
            Step::Split(flag) => Some(self.state.insert_flag(to, flag)),
            Step::Join(id) => Some(id),
        };
        self.state.draft.as_mut().unwrap().push(d, to);
        Ok(if let Some(id) = end {
            self.finish(id)
        } else {
            Change::Preview(to)
        })
    }

    fn finish(&mut self, to: FlagId) -> Change {
        let draft = self.state.draft.take().unwrap();
        for &n in &draft.nodes[1..draft.steps.len()] {
            let o = self.base.world.object(n);
            if o & 0xfc00 == 0xc800
                && self.base.rules.decor_removable.get(usize::from(o & 255)) == Some(&true)
            {
                self.state.cleared.insert(n);
            }
        }
        let road = self.state.link(Segment {
            from: draft.from,
            to,
            kind: draft.kind,
            nodes: draft.nodes,
            steps: draft.steps,
        });
        Change::Built { road, to }
    }
}

#[cfg(test)]
mod tests;
