//! Gold campaign scheduling. Static scenario inputs are rebound on load.
mod army;
mod native;
pub(crate) use native::NativeState;
mod computer;
#[cfg(test)]
pub(super) use computer::review_transport;
pub(crate) use computer::Prospect;
#[cfg(test)]
pub(crate) mod evaluation;
mod field;
mod free;
pub(crate) use free::ComputerPolicy;
pub use free::FreeConfig;
mod ships;
mod shipyard;
pub(crate) use shipyard::hull_boards;
pub(super) use shipyard::YardEvent;
mod territory;
use super::*;
use crate::{
    assets::{mission::Trigger, Mission},
    roads::Topology,
    sim::GameplayRng,
    world::Layer,
};
pub use army::Battle;
pub(crate) use army::{Alarms, FieldDefense, Fighter, Pose, Posts};
use field::Party;
pub use field::{FieldView, FieldWork};
use serde::{Deserialize, Serialize};
pub use ships::{
    MaritimeOrder, NameTarget, ShipOrder, TradeLeg, TradeOrder, TradeRoute, TradeStatus, TradeStop,
    Transfer, TransferList, Vessel, SHIP_CAPACITY,
};
use std::sync::Arc;
use territory::Domain;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Order {
    Continue,
    Survey(Node),
    Attack(Node),
    Ships(Node),
    Expedition(Node),
    Sail(Node),
    Found,
    Scout(Node),
    Sortie(Node, u8, bool),
    Explore(u16, Direction),
    Land(u16),
    Recall(u16),
    Trade(TradeOrder),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResultState {
    #[default]
    Playing,
    Victory,
    Defeat,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Rival {
    topology: Topology,
    economy: Logistics,
    mind: computer::Planner,
}

impl Rival {
    /// Roads and structures are per settlement. A unit extracted by one
    /// player must already be absent when the next player queries the map.
    fn on_map<T>(
        &mut self,
        home: &mut Network,
        action: impl FnOnce(&mut Network, &mut Logistics, &mut computer::Planner) -> T,
    ) -> T {
        let mut view = Network {
            base: home.base,
            state: std::mem::take(&mut self.topology),
        };
        debug_assert!(view.state.resources.is_empty());
        view.state.resources = std::mem::take(&mut home.state.resources);
        let result = action(&mut view, &mut self.economy, &mut self.mind);
        home.state.resources = std::mem::take(&mut view.state.resources);
        self.topology = view.state;
        result
    }
}

/// Older campaigns depleted the same deposit independently. Account for
/// each withdrawal once. Already produced wares stay where they were.
fn merge_deposits(net: &mut Network, old: BTreeMap<Node, u8>) -> Result<(), &'static str> {
    for (n, remaining) in old {
        let start = net.base.world.get(Layer::Resources, n);
        if start & 0xf8 != remaining & 0xf8 || remaining > start {
            return Err("invalid legacy deposit");
        }
        let current = net.queries().resource(n);
        net.state.resources.insert(
            n,
            (start & 0xf8) | (current & 7).saturating_sub(start - remaining),
        );
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Campaign {
    #[serde(skip)]
    spec: Arc<Mission>,
    #[serde(skip)]
    pub(crate) free: Option<FreeConfig>,
    // Only the human's treaty links can change. Optional native v20 record.
    #[serde(skip)]
    pub(crate) broken_links: u8,
    #[serde(skip)]
    pub(crate) offensives: army::Offensives,
    #[serde(skip)]
    pub(crate) native: Option<NativeState>,
    chapter: u8,
    world_mode: bool,
    fingerprint: u32,
    rivals: Vec<Rival>,
    initial_failures: u8,
    enabled: u32,
    active: Vec<Option<u8>>,
    counts: BTreeMap<u8, u16>,
    contacts: u8,
    found: BTreeSet<u8>,
    diary: Option<u8>,
    last_text: Option<u8>,
    outcome: ResultState,
    unlock: u16,
    defeated: u8,
    domain: Domain,
    military: army::Military,
    #[serde(skip)]
    pub(crate) alarms: Alarms,
    #[serde(skip)]
    pub(crate) combat: army::Combat,
    #[serde(skip)]
    pub(crate) siege: army::Siege,
    maritime: ships::Fleet,
    parties: Vec<Party>,
    signals: u64,
}

impl Campaign {
    pub fn chapter(&self) -> u8 {
        self.chapter
    }
    pub fn world_mode(&self) -> bool {
        self.world_mode
    }
    pub fn result(&self) -> ResultState {
        self.outcome
    }
    pub fn unlocked(&self) -> u16 {
        self.unlock
    }
    pub fn diary(&self) -> Option<u8> {
        self.diary
    }
    pub fn signals(&self) -> u64 {
        self.signals
    }
    pub(crate) fn briefing_index(&self) -> Option<usize> {
        self.last_text.map(usize::from)
    }
    pub fn briefing(&self) -> Option<(&[u8], &[u8])> {
        if self.native.is_some() {
            return self.native_briefing();
        }
        let i = self.last_text? as usize;
        Some((self.spec.diary.get(i)?, self.spec.diary.get(i + 1)?))
    }
    pub(crate) fn cast(&self, owner: u8) -> u8 {
        self.spec.actors[usize::from(owner)].cast
    }
    pub fn bobs(&self) -> usize {
        self.spec.bobs.into()
    }
    pub fn tent(&self) -> Option<[usize; 3]> {
        self.spec.tent
    }
    pub fn permits(&self, k: BuildingKind) -> bool {
        k.enabled(self.enabled)
    }
    pub fn opponents(&self) -> impl Iterator<Item = &Logistics> {
        self.rivals.iter().map(|r| &r.economy)
    }
    pub(super) fn count_campaign_units(&self, home: &Logistics, side: u8, totals: &mut Overview) {
        if side == 0 {
            self.maritime.count_expeditions(totals);
        }
        for (owner, rank, _) in self.defenders() {
            if owner == side {
                totals.add_rank(rank);
            }
        }
        for b in self.armies().iter().filter(|b| b.attacker == side) {
            totals.add_rank(b.rank);
        }
        // A reinforcement can arrive after the resident falls. The
        // physical post still owns those ranks even if the territorial
        // claim lapses at the end of combat. No new defender is created.
        let army = if side == 0 {
            home
        } else {
            &self.rivals[usize::from(side) - 1].economy
        };
        for (at, ranks) in &self.military.posts.ranks {
            let owner = self
                .domain
                .captured
                .get(at)
                .copied()
                .or_else(|| self.domain.origins.get(at).map(|&(s, _)| s));
            if owner == Some(side)
                || (owner.is_none()
                    && army
                        .building_at(*at)
                        .is_some_and(|b| b.kind.garrison() > 0 && b.stage == Stage::Ready))
            {
                for &rank in ranks {
                    totals.add_rank(rank);
                }
            }
        }
    }
    pub fn rejected_sites(&self) -> u8 {
        self.initial_failures
    }
    pub(crate) fn explored_count(&self) -> usize {
        self.domain.seen.len()
    }
    pub fn seen(&self, n: Node) -> bool {
        self.open_world() || self.domain.seen.contains(&n)
    }
    pub fn encountered(&self, player: u8) -> bool {
        player < 7 && self.contacts & (1 << player) != 0
    }
    pub fn armies(&self) -> &[Battle] {
        &self.military.battles
    }
    pub fn ships(&self) -> &[Vessel] {
        &self.maritime.vessels
    }
    pub(crate) fn rival_states(&self) -> impl Iterator<Item = (&Topology, &Logistics)> {
        self.rivals.iter().map(|r| (&r.topology, &r.economy))
    }

    pub(crate) fn rival_states_mut(
        &mut self,
    ) -> impl Iterator<Item = (&mut Topology, &mut Logistics)> {
        self.rivals
            .iter_mut()
            .map(|r| (&mut r.topology, &mut r.economy))
    }

    pub(crate) fn rival_views(&self) -> impl Iterator<Item = (&Topology, &Logistics)> {
        self.rivals
            .iter()
            // Evacuees, surviving infrastructure and ruins outlive defeat.
            .filter(|r| {
                !r.economy.has_headquarters() || self.defeated & (1 << r.economy.depot.owner) == 0
            })
            .map(|r| (&r.topology, &r.economy))
    }
    pub(crate) fn start<'a>(
        world: &'a mut World,
        rules: &'a WorldRules,
        spec: Mission,
        stock: GoldStart,
    ) -> Result<(Network<'a>, Logistics, Self), String> {
        if spec.actors.is_empty() || spec.actors.len() > 7 {
            return Err("bad campaign roster".into());
        }
        let mut lands = Vec::new();
        for (i, p) in spec.actors.iter().enumerate() {
            let at = p.hq.ok_or("no campaign HQ")?;
            if world.wrap(at) != at {
                return Err("off-map HQ".into());
            }
            lands.push(
                depot::found(world, rules, at, i as u8, spec.free.is_some())
                    .map_err(|why| format!("HQ {i} {at:?}: {why:?}"))?,
            );
        }
        for &(at, kind) in &spec.animals {
            if world.wrap(at) != at {
                return Err(format!("invalid animal position {at:?}"));
            }
            // RTX kinds are figure indices. Zero is a polar bear, unlike
            // the one-based species codes in the WLD trailer.
            world.animals.push((at, kind));
        }
        world.prepare_walk_regions(rules);
        let mut teams = Vec::new();
        let mut failures = 0;
        for (i, p) in spec.actors.iter().enumerate() {
            let mut start = stock.clone();
            if !spec.is_world() {
                start.inventory = p.stock.clone()
            }
            let (mut net, mut l) =
                Logistics::at_headquarters(world, rules, p.hq.unwrap(), i as u8, lands[i], start);
            // The campaign cast supplies attack pacing only. Keep the
            // scripted economy and existing occupation settings intact.
            if let Some(policy) = p.computer.as_ref().filter(|_| spec.free.is_some()) {
                policy.apply(&mut l);
            }
            for &(n, k) in &p.sites {
                if let Err(error) = l.place_mission_site(&mut net, i as u8, n, k) {
                    eprintln!("Scripted {k:?} at {n:?} for {i}: {error:?}");
                    failures += 1
                }
            }
            // SET_HOUSE is scenario setup. Bind restrictions only after
            // those orders, before any autonomous construction can run.
            if i != 0 {
                l.computer_barriers = spec.barriers.clone();
            }
            l.disabled = !spec.enabled;
            l.contest = true;
            l.computer_scouts = i != 0 || p.computer.is_some();
            teams.push((net, l));
        }
        let (mut net, mut l) = teams.remove(0);
        let mut active = vec![None; 40];
        for (slot, &id) in active.iter_mut().zip(&spec.active) {
            *slot = Some(id)
        }
        let rivals = teams
            .into_iter()
            .map(|(n, economy)| Rival {
                topology: n.state,
                economy,
                mind: Default::default(),
            })
            .collect();
        let mut session = Self {
            native: spec.native.as_ref().map(NativeState::new),
            free: spec.free,
            broken_links: 0,
            offensives: Default::default(),
            chapter: spec.chapter,
            world_mode: spec.is_world(),
            fingerprint: spec.fingerprint,
            enabled: spec.enabled,
            active,
            counts: Default::default(),
            diary: None,
            last_text: None,
            contacts: 0,
            found: Default::default(),
            rivals,
            initial_failures: failures,
            outcome: Default::default(),
            unlock: 0,
            defeated: 0,
            domain: Default::default(),
            alarms: Alarms::default(),
            combat: Default::default(),
            siege: Default::default(),
            military: Default::default(),
            maritime: Default::default(),
            parties: vec![],
            signals: 0,
            spec: Arc::new(spec),
        };
        session.borders(&mut net, &mut l);
        if session.native.is_some() {
            session.advance_native(&net, &mut l, 0);
        }
        Ok((net, l, session))
    }

    pub(crate) fn detach(&mut self, world: &World) {
        for side in &mut self.rivals {
            side.economy.animal_delta(world)
        }
    }
    pub(crate) fn rebind(
        &mut self,
        base: &Self,
        net: &mut Network,
        l: &mut Logistics,
        tick: u64,
        legacy_animals: bool,
    ) -> Result<(), &'static str> {
        if (
            self.chapter,
            self.world_mode,
            self.fingerprint,
            self.rivals.len(),
        ) != (
            base.chapter,
            base.world_mode,
            base.fingerprint,
            base.rivals.len(),
        ) {
            return Err("campaign mission mismatch");
        }
        self.validate_free(base)?;
        self.spec = base.spec.clone();
        self.restore_diplomacy()?;
        self.validate_native(l, tick)?;
        let w = net.base.world;
        if !self.offensives.valid(w, self.spec.players(), tick)
            || self.active.len() != 40
            || self
                .active
                .iter()
                .flatten()
                .chain(self.counts.keys())
                .any(|i| !self.spec.events.contains_key(i))
            || self.native.is_none()
                && self
                    .diary
                    .into_iter()
                    .chain(self.last_text)
                    .any(|i| i as usize + 1 >= self.spec.diary.len())
            || self.enabled & self.spec.enabled != self.spec.enabled
            || self.unlock > 1023
            || !self.domain.valid(w, self.spec.players())
            || self.signals > i64::MAX as u64
            || self.counts.values().any(|&v| v > 256)
            || self.defeated >= 1 << self.spec.players()
            || self.unlock
                & !if self.world_mode {
                    self.spec.successors
                } else {
                    self.spec
                        .events
                        .values()
                        .filter_map(|e| e.unlock)
                        .fold(0, |mask, bits| mask | bits)
                }
                != 0
            || self.parties.iter().any(|p| !p.valid(w, l))
            || !self.military.valid(w, self.spec.players())
            || !self.siege.valid(net, &self.rivals, tick)
            || !self.alarms.valid(w, &self.military.battles)
            || !self.maritime.valid(net, l)
        {
            return Err("invalid mission state");
        }
        l.disabled = !self.enabled;
        l.contest = true;
        self.maritime.bind_yards(net, l)?;
        for (side, fresh) in self.rivals.iter_mut().zip(&base.rivals) {
            let view = Network {
                base: net.base,
                state: std::mem::take(&mut side.topology),
            };
            let owner = fresh.economy.depot.owner;
            view.validate_for(owner, self.spec.players() as u8)?;
            side.economy.rebind(&fresh.economy, w, legacy_animals)?;
            // The management extension holds human choices only. Opponent
            // military settings are fixed by their fingerprinted profile.
            if let Some(policy) = self.spec.actors[owner as usize]
                .computer
                .as_ref()
                .filter(|_| self.free.is_some())
            {
                side.economy.works.management.computer_mood(policy.mood);
            }
            side.economy.disabled = !self.spec.enabled;
            side.economy.contest = true;
            side.economy.validate(&view, tick)?;
            side.economy.restore_freight(&view);
            if view.state.claims != net.state.claims {
                return Err("inconsistent campaign ownership");
            }
            side.topology = view.state;
            merge_deposits(net, std::mem::take(&mut side.topology.resources))?;
        }
        self.migrate_field(net, l)?;
        self.restore_posts(net, l)?;
        self.sync_occupancy(net, l);
        Ok(())
    }
    pub(crate) fn command(
        &mut self,
        cmd: Order,
        net: &mut Network,
        l: &mut Logistics,
    ) -> Result<(), &'static str> {
        if cmd == Order::Continue {
            self.continue_diary();
            return Ok(());
        }
        if self.halted() {
            return Err("Defeated");
        }
        match cmd {
            Order::Ships(_) if !self.ship_selection() => Err("Ships require a Roman campaign"),
            Order::Survey(at) => l.expedition(net, at, Job::Geologist),
            Order::Scout(at) => l.expedition(net, at, Job::Scout),
            Order::Sortie(at, count, strong) => self.sortie(net, l, at, count, strong),
            Order::Attack(at) => self.sortie(net, l, at, 1, true),
            _ => self.maritime.command(cmd, net, l),
        }
    }

    // Gold counts finished buildings separately from sites. In particular,
    // a disconnected garrison still projects land without a supply depot.
    fn check_survivors(&mut self, home: &Logistics) {
        for side in std::iter::once(home).chain(self.rivals.iter().map(|r| &r.economy)) {
            if !side.has_headquarters() {
                let bit = 1 << side.depot.owner;
                if !side.stores.is_empty() || side.buildings().any(|b| b.stage == Stage::Ready) {
                    self.defeated &= !bit;
                } else {
                    self.defeated |= bit;
                }
            }
        }
    }

    pub(crate) fn advance(
        &mut self,
        net: &mut Network,
        l: &mut Logistics,
        tick: u64,
        frame: u16,
        rng: &mut GameplayRng,
    ) {
        self.record_completions(l, tick);
        self.advance_yards(net, l, rng);
        self.check_survivors(l);
        self.sync_occupancy(net, l);
        for i in 0..self.rivals.len() {
            let side = (i + 1) as u8;
            let allies = self.alliance_row(side);
            let pulse =
                tick % 40 == u64::from(self.color_slot(side)) && self.defeated & (1 << side) == 0;
            let due = pulse && self.rivals[i].mind.due(tick);
            // Observe before the owner's topology is lent to the economy.
            let opposition = due.then(|| self.opposition(net, l, side));
            let r = &mut self.rivals[i];
            let rev = r.topology.generation();
            let deaths = r.on_map(net, |view, economy, mind| {
                // Gold has one store search across all figures. Pass that
                // opportunity through the roster and persist it only at home.
                economy.evacuation.searched = l.evacuation.searched;
                let built = economy.works.stats.built;
                let deaths =
                    economy.advance_economy(view, tick, frame, rng, Some(&self.military.posts));
                if built != economy.works.stats.built {
                    computer::Planner::completed(economy);
                }
                // Use the ordinary expedition phase in this owner's map.
                // Rival reports cannot trigger home discoveries or letters.
                economy.advance_field(view, None, rng);
                l.evacuation.searched = std::mem::take(&mut economy.evacuation.searched);
                // TRANS calls a board every tenth tick. BLACK_BOARD::Tick
                // runs its master agents only when the low three bits also
                // equal this color slot, i.e. every fortieth tick.
                if let Some(front) = opposition.filter(|_| economy.depots().next().is_some()) {
                    mind.review(
                        view,
                        economy,
                        &self.military.posts,
                        allies,
                        &self.domain.captured,
                        front,
                    );
                } else if pulse && !due {
                    computer::follow_tools(economy);
                }
                deaths
            });
            for at in deaths {
                if r.topology.objects.get(&at).is_none_or(|&obj| obj == 0)
                    && r.topology.flag(at).is_none()
                {
                    l.leave_bones(net, at);
                }
            }
            if r.topology.generation() != rev || !r.topology.foreign.changed_objects.is_empty() {
                self.sync_occupancy(net, l);
            }
        }
        l.advance_field(net, Some(self), rng);
        if (frame + 4).is_multiple_of(32) {
            let defender = |at| self.combat.gate_defender(at);
            l.promote_garrisons(&mut self.military.posts.ranks, defender);
            for r in &mut self.rivals {
                r.economy
                    .promote_garrisons(&mut self.military.posts.ranks, defender);
            }
        }
        self.war(net, l, frame, rng);
        for r in &mut self.rivals {
            r.topology.usage.decay(frame);
        }
        self.shipping_reinforcements(net, l, frame);
        self.signals += self.maritime.advance(net, l, frame) as u64;
        for &(at, r) in self.maritime.views() {
            self.contacts |= self.domain.reveal(
                net,
                std::iter::once(at).chain(fields::nearby(net.base.world, at, r)),
            );
        }
        self.borders(net, l);
        // Only now have exposed workplaces been removed and the surviving
        // military sources had a chance to reclaim their surroundings.
        self.check_survivors(l);
        if self.native.is_some() {
            self.advance_native(net, l, tick);
            return;
        }
        if self.free.is_some() {
            self.check_free_goal(l, frame);
            return;
        }
        if self.outcome != ResultState::Playing {
            if frame % 20 == 14 && !self.world_mode && self.outcome == ResultState::Victory {
                self.events(net, l)
            }
            return;
        }
        if self.defeated & 1 != 0 || (self.world_mode && !l.has_headquarters()) {
            self.outcome = ResultState::Defeat;
            return;
        }
        if self.world_mode {
            // TRANS uses CheckHQs exclusively on World maps. Roman chapters
            // continue to use CheckEvents even when the last enemy HQ falls.
            if frame % 160 == 159
                && self.rivals.iter().all(|r| {
                    !r.economy.has_headquarters()
                        || self.defeated & (1 << r.economy.depot.owner) != 0
                })
            {
                self.outcome = ResultState::Victory;
                self.unlock = self.spec.successors;
            }
        } else if frame % 20 == 14 {
            self.events(net, l)
        }
    }
    // German chapter IX writes outside MISS208. The other nine objectives
    // all replace the closed gate at the ownership target. See M009_CAMPAIGN.
    fn place_event(&self, net: &mut Network, n: Node, kind: u8) {
        if net.base.world.wrap(n) == n {
            net.set_object(n, 0xc800 | u16::from(kind));
            return;
        }
        if self.chapter == 9 && n == (Node { x: 19, y: 127 }) && kind == 48 {
            let target = Node { x: 127, y: 48 };
            if net.queries().object(target) == 0xc816 {
                net.set_object(target, 0xc817)
            }
        }
    }
    fn events(&mut self, net: &mut Network, l: &mut Logistics) {
        use Trigger::*;
        for k in 0..self.active.len() {
            let Some(id) = self.active[k] else { continue };
            let e = &self.spec.events[&id];
            let fire = match e.trigger {
                Now => true,
                Count(n) => self.counts.get(&id).copied().unwrap_or(0) >= n,
                Land(n) => l.depot.land >= n,
                Owned(n) => net.queries().owner(n) == Some(0),
                Seen(n) => self.seen(n),
                Contact(p) => self.encountered(p),
                Found(v) => self.found.contains(&v),
                Ware(i, n) => {
                    let stores: u32 = l.depots().map(|d| u32::from(d.stock.wares[i])).sum();
                    let held: u32 = l.buildings().map(|b| u32::from(b.stock[i])).sum();
                    let travel = l
                        .wares
                        .values()
                        .filter(|w| w.material as usize == i && w.location != Location::Reserved)
                        .count();
                    stores + held + travel as u32 + self.maritime.freight_wares(i) >= u32::from(n)
                }
                Houses(kind, n) => {
                    l.buildings()
                        .filter(|b| b.kind as usize == kind && b.stage == Stage::Ready)
                        .count()
                        >= n as usize
                }
                Object(at, kind) => {
                    self.place_event(net, at, kind);
                    // Scripted objects can replace a stone after the border pass.
                    self.sync_occupancy(net, l);
                    self.active[k] = None;
                    continue;
                }
            };
            if !fire {
                continue;
            }
            if e.text.is_some() {
                if self.diary.is_some() {
                    continue;
                }
                self.diary = e.text;
                self.last_text = e.text;
            }
            for kind in 0..32 {
                if e.enable & (1 << kind) != 0 {
                    l.mailbox.post(
                        l.tick,
                        crate::logistics::mail::Notice::Enabled,
                        None,
                        Some(kind),
                        0,
                    );
                }
            }
            self.enabled |= e.enable;
            l.disabled = !self.enabled;
            if e.counter != 255 {
                let count = self.counts.entry(e.counter).or_default();
                *count = count.saturating_add(1);
            }
            for &next in &e.start {
                if let Some(slot) = self.active.iter_mut().find(|s| s.is_none()) {
                    *slot = Some(next)
                }
            }
            if let Some(unlock) = e.unlock {
                self.outcome = ResultState::Victory;
                self.unlock = unlock
            }
            self.active[k] = None;
        }
    }
}
#[cfg(test)]
mod tests;

pub(crate) use ships::{LegacyTrade, TradeState};
