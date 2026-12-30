//! Local, read-only queries. See docs/ARCHAEOLOGY.md for the distinction
//! between Gold's site calculation, a road step and final construction.
use super::{Direction, Layer, Node, World};
use std::collections::BTreeMap;

#[derive(serde::Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)] // Gold kind indices also address the blend matrix.
pub enum Ground {
    Meadow,
    Savannah,
    Mountain1,
    Mountain2,
    Snow,
    Swamp,
    Desert,
    Water,
    MountainMeadow,
    Texture7,
    Steppe,
    Lava,
    Texture17,
    Texture19,
}

impl Ground {
    fn meadow(self) -> bool {
        matches!(
            self,
            Self::Meadow | Self::Savannah | Self::Steppe | Self::MountainMeadow
        )
    }

    fn walk(self) -> bool {
        self.meadow()
            || matches!(
                self,
                Self::Mountain1 | Self::Mountain2 | Self::Desert | Self::Texture7
            )
    }

    fn joins(self) -> bool {
        !matches!(self, Self::Water | Self::Texture17 | Self::Texture19)
    }
}

/// Decoded from the installation. Kind 8 includes both fake water and mountain meadow.
#[derive(Clone, PartialEq, Eq)]
pub struct WorldRules {
    pub(crate) grounds: [Ground; 23],
    pub(crate) decor_removable: [bool; 55],
    pub(crate) decor_blocks: [bool; 55],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Terrain(pub [Ground; 6]);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Edge {
    pub walk: bool,
    pub swim: bool,
    pub joins_land: bool,
}

impl Terrain {
    pub fn edge(self, d: Direction) -> Edge {
        let a = self.0[d as usize];
        let b = self.0[(d as usize + 1) % 6];
        Edge {
            walk: a.walk() || b.walk(),
            swim: a == Ground::Water && b == Ground::Water,
            joins_land: a.joins() || b.joins(),
        }
    }

    pub fn any_swim(self) -> bool {
        Direction::ALL.into_iter().any(|d| self.edge(d).swim)
    }

    pub fn any_walk(self) -> bool {
        self.0.into_iter().any(Ground::walk)
    }

    pub fn fertile(self) -> bool {
        self.0
            .into_iter()
            .all(|g| g.meadow() && g != Ground::MountainMeadow)
    }

    pub fn mountain(self) -> bool {
        self.0
            .into_iter()
            .all(|g| matches!(g, Ground::Mountain1 | Ground::Mountain2))
    }

    pub fn meadow(self) -> bool {
        self.0.into_iter().all(Ground::meadow)
    }

    fn excluded(self) -> bool {
        use Ground::*;
        // Texture 17 contributes no "any" bit but breaks every "all" predicate.
        self.0
            .into_iter()
            .any(|g| matches!(g, Lava | Snow | Texture19))
            || self.0 == [Water; 6]
            || self.0 == [Swamp; 6]
            || (self.0.contains(&Water) && self.0.contains(&Swamp) && !self.any_walk())
    }
}

/// Connected components ignoring all removable obstacles. Shared by every
/// player on this sheet. Gold continent IDs need not follow walkable shores.
pub(super) struct WalkRegions {
    grounds: [Ground; 23],
    labels: Vec<u32>,
}

impl World {
    /// Build once after placing the starting depots, outside the tick loop.
    pub(crate) fn prepare_walk_regions(&mut self, rules: &WorldRules) {
        const OPEN: u32 = u32::MAX;
        let q = Queries::new(self, rules);
        let width = self.width();
        let mut labels: Vec<_> = (0..self.height())
            .flat_map(|y| (0..width).map(move |x| Node { x, y }))
            .map(|n| if q.terrain(n).excluded() { 0 } else { OPEN })
            .collect();
        let mut stack = Vec::new();
        for start in 0..labels.len() {
            if labels[start] != OPEN {
                continue;
            }
            // A sheet contains at most 256 × 256 nodes. Reserve zero for
            // excluded terrain, including deep water.
            let label = start as u32 + 1;
            labels[start] = label;
            stack.push(Node {
                x: start as i32 % width,
                y: start as i32 / width,
            });
            while let Some(at) = stack.pop() {
                for d in Direction::ALL {
                    let n = self.neighbour(at, d);
                    let next = &mut labels[(n.y * width + n.x) as usize];
                    if *next == OPEN {
                        *next = label;
                        stack.push(n);
                    }
                }
            }
        }
        self.walk_regions = Some(WalkRegions {
            grounds: rules.grounds,
            labels,
        });
    }
}

/// A mine is a separate category. Flag permission is independent of house size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Size {
    None,
    Flag,
    Small,
    Medium,
    Large,
    Mine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site {
    pub size: Size,
    pub can_flag: bool,
    pub can_pass: bool,
    pub can_grow: bool,
    pub road_blocked: bool,
    pub marked: bool,
}

impl Site {
    pub fn allows(self, request: Size) -> bool {
        match request {
            Size::None => false,
            Size::Flag => self.can_flag,
            Size::Small => matches!(self.size, Size::Small | Size::Medium | Size::Large),
            Size::Medium => matches!(self.size, Size::Medium | Size::Large),
            Size::Large | Size::Mine => self.size == request,
        }
    }

    /// Comparison with the stored site byte. Never write back to the map.
    pub fn encoded(self) -> u8 {
        self.size as u8
            | ((!self.can_grow as u8) << 3)
            | ((!self.can_pass as u8) << 4)
            | ((!self.can_flag as u8) << 5)
            | ((self.road_blocked as u8) << 6)
            | ((self.marked as u8) << 7)
    }
}

/// Read-only facts needed at a potential endpoint. No network or placement.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flag {
    pub owner: u8,
    pub landing: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Road {
    Land,
    Water { previous_steps: u16 },
}

impl Road {
    pub(crate) const WATER_LIMIT: usize = 4;
}

#[derive(Clone, Copy)]
pub struct Queries<'a> {
    pub(crate) world: &'a World,
    pub(crate) rules: &'a WorldRules,
    pub(crate) topology: Option<&'a crate::roads::Topology>,
    pub(crate) flags: Option<&'a BTreeMap<Node, Flag>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Occupancy {
    Clear,
    PassOnly,
    Closed,
}

impl<'a> Queries<'a> {
    /// Editor start markers in WLD object data are not runtime flags.
    pub fn new(world: &'a World, rules: &'a WorldRules) -> Self {
        Self {
            world,
            rules,
            flags: None,
            topology: None,
        }
    }

    /// Optional fixture facts, keyed by wrapped coordinates.
    pub fn with_flags(mut self, flags: &'a BTreeMap<Node, Flag>) -> Self {
        self.flags = (!flags.is_empty()).then_some(flags);
        self
    }

    pub(crate) fn flag(self, n: Node) -> Option<Flag> {
        let n = self.world.wrap(n);
        self.topology
            .and_then(|t| t.flag(n).or_else(|| t.foreign.flags.get(&n).copied()))
            .or_else(|| self.flags?.get(&n).copied())
    }

    pub fn object(self, n: Node) -> u16 {
        let n = self.world.wrap(n);
        self.topology
            .and_then(|t| t.object_override(n))
            .unwrap_or_else(|| self.world.object(n))
    }

    pub fn elevation(self, n: Node) -> u8 {
        self.topology
            .and_then(|t| t.grades.get(&self.world.wrap(n)).copied())
            .unwrap_or_else(|| self.world.elevation(n))
    }

    pub fn slope(self, n: Node) -> u8 {
        let h = self.elevation(n);
        Direction::ALL
            .into_iter()
            .map(|d| h.abs_diff(self.elevation(self.world.neighbour(n, d))))
            .max()
            .unwrap()
    }

    // The scenario import bakes HQ stubs and three footprint bits into
    // the immutable sheet. A destroyed HQ leaves an explicit overlay.
    pub(crate) fn former_hq(self, n: Node) -> bool {
        let n = self.world.wrap(n);
        self.world.get(Layer::Roads, n) == 0x44
            && self.world.object(n) == 0x4000
            && self.topology.is_some_and(|t| t.objects.contains_key(&n))
    }

    pub fn has_road(self, n: Node) -> bool {
        (self.world.get(Layer::Roads, n) != 0 && !self.former_hq(n))
            || self.topology.is_some_and(|t| {
                t.has_road(self.world.wrap(n)) || t.foreign.roads.contains(&self.world.wrap(n))
            })
    }

    /// Uncontested military occupation is an overlay on the imported sheet.
    pub fn owner(self, n: Node) -> Option<u8> {
        self.topology
            .and_then(|t| t.claims.get(&self.world.wrap(n)))
            .copied()
            .or_else(|| self.world.owner(n))
            .filter(|&p| p != 7)
    }
    pub fn border(self, n: Node) -> bool {
        self.topology
            .and_then(|t| t.borders.get(&self.world.wrap(n)))
            .copied()
            .unwrap_or_else(|| self.world.border(n))
    }
    pub(crate) fn border_edges(self, n: Node) -> u8 {
        self.topology
            .and_then(|t| t.edges.get(&self.world.wrap(n)))
            .copied()
            .unwrap_or_else(|| self.world.get(Layer::Territory, n) & 0x70)
    }
    pub fn resource(self, n: Node) -> u8 {
        self.topology
            .and_then(|t| t.resources.get(&self.world.wrap(n)))
            .copied()
            .unwrap_or_else(|| self.world.get(Layer::Resources, n))
    }

    fn marked(self, n: Node) -> bool {
        (self.world.get(Layer::Sites, n) & 0x80 != 0
            && ![Direction::East, Direction::SouthEast, Direction::SouthWest]
                .into_iter()
                .any(|d| self.former_hq(self.world.neighbour(n, d))))
            || self.topology.is_some_and(|t| {
                t.footprints.contains(&self.world.wrap(n))
                    || t.foreign.footprints.contains(&self.world.wrap(n))
            })
    }

    pub fn terrain(self, n: Node) -> Terrain {
        // Map::decode validates both texture planes before a World can escape.
        Terrain(
            self.world
                .triangles(n)
                .map(|id| self.rules.grounds[usize::from(id)]),
        )
    }

    fn occupancy(self, n: Node, terrain: Terrain) -> Occupancy {
        if terrain.excluded() {
            return Occupancy::Closed;
        }
        match self.obstacles(n) {
            Occupancy::Clear if self.border(n) => Occupancy::PassOnly,
            other => other,
        }
    }

    fn obstacles(self, n: Node) -> Occupancy {
        let object = self.object(n);
        let class = object & 0xfc00;
        // Ashes permit passage, but the site is released only at clearance.
        if self.flag(n).is_some() || matches!(class, 0xc400 | 0xe000) {
            return Occupancy::PassOnly;
        }
        let solid_decor = class == 0xc800
            && self
                .rules
                .decor_blocks
                .get(usize::from(object & 255))
                .copied()
                .unwrap_or(true);
        if solid_decor
            || object & 0xc000 == 0x4000
            || matches!(class, 0xcc00 | 0xd000 | 0xdc00 | 0xe400)
            || self.marked(n)
        {
            Occupancy::Closed
        } else {
            Occupancy::Clear
        }
    }

    fn near_flag(self, n: Node) -> bool {
        (self.flags.is_some() || self.topology.is_some())
            && Direction::ALL
                .into_iter()
                .any(|d| self.flag(self.world.neighbour(n, d)).is_some())
    }

    fn entrance(self, n: Node) -> bool {
        if self.border(n)
            || self
                .topology
                .is_some_and(|t| t.foreign.flags.contains_key(&n) || t.foreign.roads.contains(&n))
        {
            return false;
        }
        if let Some(flag) = self.flag(n) {
            return !flag.landing;
        }
        self.occupancy(n, self.terrain(n)) == Occupancy::Clear && !self.near_flag(n)
    }

    fn walk_region(self, n: Node) -> Option<u32> {
        let regions = self.world.walk_regions.as_ref()?;
        if regions.grounds != self.rules.grounds {
            return None;
        }
        let p = self.world.wrap(n);
        Some(regions.labels[(p.y * self.world.width() + p.x) as usize])
    }

    /// Same decision as Site::can_pass. Borders restrict building, never
    /// passage. All object, flag and footprint checks remain live.
    pub(crate) fn can_pass(self, n: Node) -> bool {
        let excluded = self
            .walk_region(n)
            .map_or_else(|| self.terrain(n).excluded(), |id| id == 0);
        !excluded && self.obstacles(n) != Occupancy::Closed
    }

    /// A walk may leave a closed start. In that case, or without a matching
    /// index, let the ordinary search decide. Only reject proven disconnections.
    pub(crate) fn can_approach(self, from: Node, via: Node) -> bool {
        if let (Some(start), Some(end)) = (self.walk_region(from), self.walk_region(via)) {
            return end != 0
                && (start == 0 || start == end)
                && self.obstacles(via) != Occupancy::Closed;
        }
        self.can_pass(via)
    }

    /// Planting needs the same clear neighbourhood as a building site,
    /// but no entrance, flag spacing, levelling or house-size calculation.
    pub(crate) fn can_grow(self, n: Node) -> bool {
        self.can_grow_at(n, None)
    }

    pub(crate) fn can_plant_tree(self, n: Node, hut: Node) -> bool {
        self.can_grow_at(n, Some(hut))
    }

    fn can_grow_at(self, n: Node, forester: Option<Node>) -> bool {
        let terrain = self.terrain(n);
        terrain.fertile()
            && self.occupancy(n, terrain) == Occupancy::Clear
            && !self.has_road(n)
            && self.nearby_trees(n, forester).is_some()
    }

    // None means a neighbouring building or object prevents both planting
    // and construction. A tree only limits the size of a future building.
    fn nearby_trees(self, n: Node, forester: Option<Node>) -> Option<bool> {
        let mut tree = false;
        for d in Direction::ALL {
            let neighbour = self.world.neighbour(n, d);
            let o = self.object(neighbour);
            // The forester's small hut leaves its W, NW and NE nodes free.
            // From one of those nodes the hut lies in the opposite direction.
            if o & 0xc000 == 0x4000
                && forester == Some(neighbour)
                && matches!(
                    d,
                    Direction::East | Direction::SouthEast | Direction::SouthWest
                )
            {
                continue;
            }
            if o & 0xc000 == 0x4000 || matches!(o & 0xfc00, 0xcc00 | 0xd000 | 0xdc00 | 0xe000) {
                return None;
            }
            tree |= o & 0xfc00 == 0xc400;
        }
        Some(tree)
    }

    pub fn site(self, n: Node) -> Site {
        let w = self.world;
        let terrain = self.terrain(n);
        let occupancy = self.occupancy(n, terrain);
        let can_flag = occupancy == Occupancy::Clear
            && !self.near_flag(n)
            && !self
                .topology
                .is_some_and(|t| t.foreign.roads.contains(&w.wrap(n)));
        let mut site = Site {
            size: if can_flag { Size::Flag } else { Size::None },
            can_flag,
            can_pass: occupancy != Occupancy::Closed,
            can_grow: false,
            road_blocked: occupancy != Occupancy::Clear || self.has_road(n),
            marked: self.marked(n),
        };
        if site.road_blocked {
            return site;
        }
        let Some(tree) = self.nearby_trees(n, None) else {
            return site;
        };
        site.can_grow = terrain.fertile();
        let entrance = w.neighbour(n, Direction::SouthEast);
        if !self.entrance(entrance) {
            return site;
        }
        let rise = self.elevation(entrance).saturating_sub(self.elevation(n));
        if terrain.mountain() && rise <= 3 {
            site.size = Size::Mine;
        } else if terrain.meadow() && rise <= 1 && self.slope(n) <= 3 {
            site.size = if tree {
                Size::Small
            } else {
                self.house_size(n)
            };
        }
        site
    }

    fn house_size(self, n: Node) -> Size {
        use Direction::*;
        let w = self.world;
        let height = self.elevation(n);
        let mut medium = [West, NorthWest, NorthEast].into_iter().any(|d| {
            let part = w.neighbour(n, d);
            self.has_road(part) || self.flag(part).is_some()
        });
        // The twelve vertices of ring two are the six corners and six midpoints.
        for (i, d) in Direction::ALL.into_iter().enumerate() {
            let first = w.neighbour(n, d);
            for second in [d, Direction::ALL[(i + 1) % 6]] {
                let other = w.neighbour(first, second);
                if height.abs_diff(self.elevation(other)) > 2 {
                    return Size::Small;
                }
                medium |= self.object(other) & 0xc000 == 0x4000;
            }
        }
        if medium {
            Size::Medium
        } else {
            Size::Large
        }
    }

    pub fn may_place(self, n: Node, player: u8, size: Size) -> bool {
        self.owner(n) == Some(player) && self.site(n).allows(size)
    }

    /// One forward step, including the panel's endpoint ownership check.
    /// Origin, undo, splitting and final path validation belong to construction.
    pub fn road_step(self, from: Node, d: Direction, road: Road, player: u8) -> bool {
        let w = self.world;
        let to = w.neighbour(from, d);
        let flag = self.flag(to);
        if player >= 7 || flag.is_some_and(|f| f.owner != player) {
            return false;
        }
        let edge = self.terrain(from).edge(d);
        match road {
            Road::Land => {
                let destination = self.terrain(to);
                (destination.any_walk() || edge.walk)
                    && (flag.is_some()
                        || (self.occupancy(to, destination) == Occupancy::Clear
                            && !self.has_road(to)))
            }
            Road::Water { previous_steps } => {
                usize::from(previous_steps) < Road::WATER_LIMIT
                    && edge.swim
                    && (flag.is_some()
                        || (!self.has_road(to)
                            && self.owner(to) == Some(player)
                            && !self.border(to)))
            }
        }
    }
}

impl WorldRules {
    /// Synthetic terrain for standalone headless scenarios without game data.
    pub fn uniform_fixture(ground: Ground) -> Self {
        Self {
            grounds: [ground; 23],
            decor_blocks: [false; 55],
            decor_removable: [false; 55],
        }
    }
}
