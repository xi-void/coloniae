//! Freies Spiel uses the shared world and rival planners without a script.
use super::*;

/// Menu slots keep their colors when another computer is turned off.
/// The human, if assigned to row two, is swapped into the first slot.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FreeConfig {
    pub(crate) leaders: [u8; 7],
    pub(crate) active: u8,
    pub(crate) human: Option<u8>,
    pub(crate) alliances: u8,
    pub(crate) goal: u8,
    pub(crate) explore: bool,
    pub(crate) shuffle: Option<u32>,
    pub(crate) stock: Stock,
    // In single player only the human can initiate an attack on an ally.
    // The initial teams are equivalence classes. Unally therefore always
    // removes the human from their entire team, leaving its other links.
    seceded: bool,
    winners: u8,
}

impl Default for FreeConfig {
    fn default() -> Self {
        Self {
            leaders: std::array::from_fn(|i| i as u8),
            active: 0,
            human: Some(0),
            alliances: 0,
            goal: 0,
            explore: true,
            shuffle: None,
            stock: Stock::Normal,
            seceded: false,
            winners: 0,
        }
    }
}

impl FreeConfig {
    pub fn stock(&self) -> Stock {
        self.stock
    }
    pub(super) fn allies(&self, player: u8, initial: u8) -> u8 {
        if !self.seceded {
            initial
        } else if player == 0 {
            0
        } else {
            initial & !1
        }
    }
    pub fn randomized(&self) -> bool {
        self.shuffle.is_some()
    }
    pub fn with_seed(mut self, seed: u32) -> Self {
        self.shuffle = self.shuffle.map(|_| seed);
        self
    }
    pub fn players(&self) -> usize {
        self.active.count_ones() as usize
    }
    pub(crate) fn initial(self) -> Self {
        Self {
            seceded: false,
            winners: 0,
            ..self
        }
    }

    pub(crate) fn reset_roster(&mut self, count: u8) {
        self.active = (1 << count) - 1;
        self.human = Some(0);
        self.leaders = std::array::from_fn(|i| i as u8);
        for i in 1..count {
            self.select(i, self.leaders[i as usize]);
        }
    }

    fn select(&mut self, slot: u8, first: u8) {
        let next = (0..12)
            .map(|d| (first + d) % 12)
            .find(|&c| {
                self.leaders
                    .iter()
                    .enumerate()
                    .all(|(i, &v)| self.active & (1 << i) == 0 || c != v)
            })
            .expect("seven players share twelve portraits");
        self.leaders[slot as usize] = next;
    }

    pub(crate) fn cycle(&mut self, slot: u8) {
        self.select(slot, self.leaders[slot as usize] + 1);
    }

    pub(crate) fn toggle(&mut self, slot: u8) {
        if self.active & (1 << slot) == 0 {
            self.select(slot, self.leaders[slot as usize]);
        } else if self.human == Some(slot) {
            self.human = None;
        }
        self.active ^= 1 << slot;
    }

    pub(crate) fn valid(&self) -> bool {
        let Some(human @ 0..=1) = self.human else {
            return false;
        };
        let mut used = 0u16;
        if self.active & (1 << human) == 0
            || self.active > 127
            || self.goal > 2
            || self.alliances > 2
            || self.seceded && self.alliances != 2
            || self.winners != 0 && (self.goal == 0 || self.winners >> self.players() != 0)
        {
            return false;
        }
        for (i, &id) in self.leaders.iter().enumerate() {
            if id >= 12 {
                return false;
            }
            if self.active & (1 << i) != 0 {
                if used & (1 << id) != 0 {
                    return false;
                }
                used |= 1 << id;
            }
        }
        true
    }

    pub(crate) fn roster(&self) -> impl Iterator<Item = (u8, u8)> + '_ {
        (0u8..7).filter_map(|slot| {
            let source = if slot < 2 && self.human == Some(1) {
                1 - slot
            } else {
                slot
            };
            (self.active & (1 << source) != 0).then_some((slot, self.leaders[source as usize]))
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ComputerPolicy {
    pub items: [[u8; 5]; 6],
    pub tools: [u8; 12],
    pub mood: [u8; 7],
    pub attack_tick: u16,
    pub attack_tries: u16,
    pub min_threat: u8,
    pub min_attackers: u8,
    pub max_soldiers: u8,
    pub attack_chance: u8,
    pub strong_chance: u8,
    pub own_bonus: u16,
    pub values: [u16; 11],
    pub bonus: [i16; 4],
    pub hq_tick: u16,
    pub hq_min: u8,
}

impl ComputerPolicy {
    pub(super) fn apply(&self, l: &mut Logistics) {
        l.works.priorities.tools = self.tools;
        l.works.priorities.computer_items(&self.items);
        l.works.management.computer_mood(self.mood);
    }
}

impl Campaign {
    pub fn is_free(&self) -> bool {
        self.free.is_some()
    }
    pub(crate) fn winner(&self) -> Option<u8> {
        let winners = self.free?.winners;
        (winners != 0).then(|| winners.trailing_zeros() as u8)
    }
    pub(crate) fn won(&self, player: u8) -> bool {
        self.free
            .is_some_and(|f| player < 7 && f.winners & (1 << player) != 0)
    }
    /// Losing a territorial race still allows Weiter. An eliminated
    /// economy cannot issue new orders.
    pub fn halted(&self) -> bool {
        if self.is_free() {
            self.defeated & 1 != 0
        } else {
            self.result() == ResultState::Defeat
        }
    }
    pub(crate) fn open_world(&self) -> bool {
        self.free.is_some_and(|f| !f.explore)
    }
    pub(crate) fn color_slot(&self, owner: u8) -> u8 {
        self.free
            .as_ref()
            .and_then(|f| f.roster().nth(owner as usize))
            .map_or(owner, |(slot, _)| slot)
    }
    pub(super) fn alliance_row(&self, player: u8) -> u8 {
        let Some(actor) = self.spec.actors.get(usize::from(player)) else {
            return 0;
        };
        if let Some(f) = self.free {
            f.allies(player, actor.allies)
        } else if player == 0 {
            actor.allies & !self.broken_links
        } else if self.broken_links & (1 << player) != 0 {
            actor.allies & !1
        } else {
            actor.allies
        }
    }

    pub(crate) fn allied(&self, player: u8, other: u8) -> bool {
        other < 7 && self.alliance_row(player) & (1 << other) != 0
    }

    // Gold Unally(0, victim) follows one outgoing row, never its
    // transitive closure. Only links incident to the human can change.
    fn severable(&self, victim: u8) -> u8 {
        let actors = &self.spec.actors;
        let peers = actors[usize::from(victim)].allies | (1 << victim);
        let mut linked = actors[0].allies;
        for (i, actor) in actors.iter().enumerate().skip(1) {
            if actor.allies & 1 != 0 {
                linked |= 1 << i;
            }
        }
        peers & linked & !1
    }

    pub(super) fn human_hostilities(&mut self, victim: u8) {
        if self.is_free() {
            if self.allied(0, victim) {
                self.break_treaty();
            }
        } else {
            self.broken_links |= self.severable(victim);
        }
    }

    pub(super) fn restore_diplomacy(&mut self) -> Result<(), &'static str> {
        if self.is_free() {
            return if self.broken_links == 0 {
                Ok(())
            } else {
                Err("campaign treaties in Free Play")
            };
        }
        // Older files have no record of completed sorties. A live human
        // column is unambiguous evidence of a successful dispatch.
        let mut live = 0;
        for b in self.armies().iter().filter(|b| b.attacker == 0) {
            if b.defender == 0 || usize::from(b.defender) >= self.spec.players() {
                return Err("invalid human target");
            }
            live |= self.severable(b.defender);
        }
        if self.broken_links == 0 {
            self.broken_links = live;
        }
        // A stored mask must be a union of complete legal one-hop breaks.
        // A protected target must first be released by a different attack.
        let mut possible = 0;
        loop {
            let before = possible;
            for p in 1..self.spec.players() as u8 {
                let links = self.severable(p);
                let protected = self.spec.actors[0].allies & !possible;
                if links & !self.broken_links == 0 && protected & (1 << p) == 0 {
                    possible |= links;
                }
            }
            if possible == before {
                break;
            }
        }
        if self.broken_links != possible || live & !possible != 0 {
            return Err("invalid campaign treaty changes");
        }
        Ok(())
    }

    pub(super) fn validate_free(&self, base: &Self) -> Result<(), &'static str> {
        if self.free.map(FreeConfig::initial) != base.free.map(FreeConfig::initial) {
            return Err("free game settings differ");
        }
        if let Some(f) = self.free {
            if f.seceded && base.spec.actors[0].allies == 0 {
                return Err("no free-game treaty to break");
            }
            if let Some(p) = self.winner() {
                let team = base
                    .spec
                    .actors
                    .get(p as usize)
                    .ok_or("missing winner")?
                    .allies
                    | 1 << p;
                let now = if f.seceded {
                    if p == 0 {
                        1
                    } else {
                        team & !1
                    }
                } else {
                    team
                };
                if f.winners != team && f.winners != now {
                    return Err("invalid free-game team");
                }
            }
            if !f.valid()
                || self.rivals.len() + 1 != f.players()
                || self.world_mode
                || self.chapter != 0
                || self.unlock != 0
                || self.diary.is_some()
                || !self.counts.is_empty()
                || self.active.iter().any(Option::is_some)
                || self.outcome != self.free_result(f.winners)
            {
                return Err("invalid free game result");
            }
        }
        Ok(())
    }
    pub(super) fn may_secede(&self) -> bool {
        self.free.is_some_and(|f| f.alliances == 2 && !f.seceded)
    }

    pub(super) fn break_treaty(&mut self) {
        assert!(self.may_secede());
        if let Some(f) = &mut self.free {
            f.seceded = true;
        }
    }
    fn free_result(&self, winners: u8) -> ResultState {
        if winners & 1 != 0 {
            ResultState::Victory
        } else if winners != 0 || self.defeated & 1 != 0 {
            ResultState::Defeat
        } else {
            ResultState::Playing
        }
    }

    pub(super) fn check_free_goal(&mut self, l: &Logistics, frame: u16) {
        let f = self.free.unwrap();
        if f.winners != 0 {
            return;
        }
        if self.defeated & 1 != 0 {
            self.outcome = ResultState::Defeat;
        }
        if f.goal == 0 || frame % 160 != 159 {
            return;
        }
        let mut land = [0u32; 7];
        let mut alive = 0u8;
        for economy in std::iter::once(l).chain(self.opponents()) {
            let p = economy.depot.owner;
            if self.defeated & (1 << p) == 0 {
                alive |= 1 << p;
                land[p as usize] = u32::from(economy.depot.land);
            }
        }
        let total: u32 = land.iter().sum();
        for (i, player) in self.spec.actors.iter().enumerate() {
            if alive & (1 << i) == 0 {
                continue;
            }
            let team = f.allies(i as u8, player.allies) | (1 << i);
            let done = if f.goal == 1 {
                let area: u32 = land
                    .iter()
                    .enumerate()
                    .filter(|(p, _)| team & (1 << p) != 0)
                    .map(|(_, n)| n)
                    .sum();
                total > 0 && area * 4 >= total * 3
            } else {
                // Domination counts opposing completed buildings, including isolated posts.
                alive & !team == 0
            };
            if done {
                self.free.as_mut().unwrap().winners = team;
                self.outcome = self.free_result(team);
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::Map,
        sim::replay::{
            save::{Save, Scenario},
            Replay,
        },
    };
    use std::path::PathBuf;

    const RING: &str = "DATA/MAPS4/KARTE01.WLD";

    fn before_offensives(bytes: &[u8]) -> (u16, &[u8]) {
        let outer = u16::from_le_bytes(bytes[8..10].try_into().unwrap());
        let body = &bytes[18..];
        if outer == 21 {
            let size = u32::from_le_bytes(body[1..5].try_into().unwrap()) as usize;
            return (u16::from(body[0]), &body[5 + size..]);
        }
        (outer, body)
    }

    fn before_academy(bytes: &[u8]) -> (u16, &[u8]) {
        let (mut outer, mut body) = before_offensives(bytes);
        for version in [19, 18] {
            if outer == version {
                let size = u32::from_le_bytes(body[1..5].try_into().unwrap()) as usize;
                outer = u16::from(body[0]);
                body = &body[5 + size..];
            }
        }
        (outer, body)
    }

    // A demolition can now happen during an automatic shot. Verify the
    // survey and optional siege records before checking the loss ledger.
    fn before_surveys(bytes: &[u8], firing: bool) -> (u16, &[u8]) {
        let (mut version, mut body) = before_academy(bytes);
        assert_eq!(version, 17);
        for layer in [17, 16] {
            if layer == 16 {
                assert_eq!(version == 16, firing);
            }
            if version == layer {
                let size = u32::from_le_bytes(body[1..5].try_into().unwrap()) as usize;
                version = body[0].into();
                body = &body[5 + size..];
            }
        }
        (version, body)
    }

    #[test]
    fn free_roster_retains_colors_with_gaps_and_swaps_the_human() {
        let mut f = FreeConfig::default();
        f.reset_roster(4);
        assert_eq!(
            f.roster().collect::<Vec<_>>(),
            [(0, 0), (1, 4), (2, 5), (3, 6)]
        );
        f.toggle(2);
        f.human = Some(1);
        assert_eq!(f.roster().collect::<Vec<_>>(), [(0, 4), (1, 0), (3, 6)]);
        assert!(f.valid());
        f.toggle(1);
        assert!(!f.valid());
        f.toggle(1);
        f.human = Some(1);
        f.leaders[1] = 0;
        assert!(!f.valid());
        f.reset_roster(7);
        for i in 0..7 {
            for _ in 0..12 {
                f.cycle(i);
                assert!(f.valid());
            }
        }
        assert!(!FreeConfig { active: 255, ..f }.valid());
        assert!(!FreeConfig { goal: 3, ..f }.valid());
        assert!(!FreeConfig { winners: 1, ..f }.valid());
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn free_settlements_resume_and_develop() {
        let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let mut f = FreeConfig {
            alliances: 1,
            goal: 2,
            stock: Stock::High,
            explore: false,
            shuffle: Some(42),
            ..Default::default()
        };
        f.reset_roster(4);
        f.cycle(0);
        let rules = WorldRules::load(&root).unwrap();
        let stock = GoldStart::load(&root, Stock::Normal).unwrap();
        let high = GoldStart::load(&root, Stock::High).unwrap();
        let mut a = Map::load(&root.join(RING)).unwrap();
        let mut b = Map::load(&root.join(RING)).unwrap();
        let spec = f.mission(&root, RING).unwrap();
        let fixed = FreeConfig { shuffle: None, ..f }
            .mission(&root, RING)
            .unwrap();
        for (actor, i) in spec.actors.iter().zip([2, 3, 1, 0]) {
            assert_eq!(actor.hq, fixed.actors[i].hq);
        }
        let mut run = Replay::mission(&mut a.world, &rules, spec, stock.clone(), 1234).unwrap();
        let c = run.campaign().unwrap();
        assert!(c.is_free() && !c.world_mode() && c.diary().is_none());
        assert_eq!((c.cast(0), c.cast(1), c.opponents().count()), (1, 4, 3));
        assert!(c.allied(1, 2) && !c.allied(0, 1));
        for l in std::iter::once(run.logistics().unwrap()).chain(c.opponents()) {
            assert!(c.visible(l.depot.position));
            assert_eq!(l.depot.stock, high.inventory);
        }
        let ticks = std::env::var("S2_FREE_TICKS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(5000u64);
        for _ in 0..ticks {
            run.step();
        }
        for l in run.campaign().unwrap().opponents() {
            eprintln!(
                "Der Ring player {} tick {} buildings {} workers {} wares {}",
                l.depot.owner,
                l.tick,
                l.buildings().count(),
                l.workers().count(),
                l.wares().count()
            );
            assert!(l.buildings().count() > 0);
        }
        let bytes = Save::capture(&run, RING, Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        let save = Save::decode(&bytes).unwrap();
        let c = run.campaign().unwrap();
        let (mut version, mut body) = before_academy(&bytes);
        if version == 17 {
            (version, body) = before_surveys(&bytes, !c.siege.is_empty());
        }
        // The 100k shuffle can reach a field battle before capture.
        // Match live losses and remains, keeping the peaceful 5k control.
        let home = run.logistics().unwrap();
        let evacuation = home.evacuation.searched
            || std::iter::once((&run.network().state, home))
                .chain(c.rival_states())
                .any(|(t, l)| {
                    !l.has_headquarters()
                        || l.workers().any(|w| matches!(w.duty, Duty::Homeless(_)))
                        || t.objects.values().copied().any(crate::world::bones)
                });
        assert_eq!(version == 10, evacuation);
        let combat = c.combat != Default::default() || c.opponents().any(|l| l.lost != [0; 31]);
        if ticks == 5000 {
            assert_eq!(version, 8);
        }
        if evacuation {
            version = body[0].into();
        }
        assert_eq!(version, if combat { 9 } else { 8 });
        assert_eq!(save.mission(), None);
        let base = Replay::mission(
            &mut b.world,
            &rules,
            save.mission_base(&root).unwrap().unwrap(),
            stock,
            1234,
        )
        .unwrap();
        let mut restored = save.resume(&base).unwrap();
        assert!(
            run.campaign() == restored.campaign(),
            "campaign state differs on restore"
        );
        assert_eq!(run.checkpoint(), restored.checkpoint());
        for _ in 0..512 {
            assert_eq!(run.step(), restored.step());
        }
        assert_eq!(run.checkpoint(), restored.checkpoint());
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn free_occupation_keeps_rival_losses_in_the_first_frontier_battle() {
        let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let f = FreeConfig {
            active: 0b1111,
            goal: 2,
            stock: Stock::High,
            explore: false,
            ..Default::default()
        };
        let rules = WorldRules::load(&root).unwrap();
        let start = GoldStart::load(&root, Stock::Normal).unwrap();
        let mut map = Map::load(&root.join(RING)).unwrap();
        let mut run = Replay::mission(
            &mut map.world,
            &rules,
            f.mission(&root, RING).unwrap(),
            start,
            1234,
        )
        .unwrap();
        let mut peak = 0;
        // A field alarm and the first demolition need not coincide. Capture
        // the v19 record while it is live and follow it through the loss.
        let mut defended: Option<Replay<'_>> = None;
        let first = (1..=100_000)
            .find(|tick| {
                let applied = run.step();
                let session = run.campaign().unwrap();
                if let Some(copy) = &mut defended {
                    assert_eq!(copy.step(), applied);
                } else if session.field_defense_record().is_some() {
                    println!("first field defense record at tick {tick}");
                    let bytes = Save::capture(&run, RING, Scenario::Settlement)
                        .unwrap()
                        .encode()
                        .unwrap();
                    assert_eq!(before_offensives(&bytes).0, 19);
                    let copy = Save::decode(&bytes).unwrap().resume(&run).unwrap();
                    assert!(copy.checkpoint() == run.checkpoint());
                    defended = Some(copy);
                }
                peak = peak.max(session.armies().len());
                session
                    .opponents()
                    .any(|l| l.demolition_losses().iter().any(|&v| v != 0))
            })
            .expect("no rival demolition losses in the first 100,000 ticks");
        println!("first rival loss at tick {first}");
        assert!(defended.unwrap().checkpoint() == run.checkpoint());
        let bytes = Save::capture(&run, RING, Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        // The economic decisions move the loss relative to the alarm.
        // Require the v18 Academy layer even when a live field defense
        // puts a v19 envelope around it.
        let (version, nested) = before_offensives(&bytes);
        if run.campaign().unwrap().field_defense_record().is_some() {
            assert_eq!(version, 19);
            assert_eq!(nested[0], 18);
        } else {
            assert_eq!(version, 18);
        }
        let firing = !run.campaign().unwrap().siege.is_empty();
        let (outer, body) = before_surveys(&bytes, firing);
        let ledger = if outer == 10 {
            u16::from(body[0])
        } else {
            outer
        };
        assert_eq!(ledger, 9);
        let mut twin = Save::decode(&bytes).unwrap().resume(&run).unwrap();
        assert!(twin.checkpoint() == run.checkpoint());

        // Gate casualties cannot place remains on a flag. Exercise the
        // combined v10/v9 record on a separate copy of the exact loss,
        // with a controlled field death on an empty home tile.
        let mut field = Save::decode(&bytes).unwrap().resume(&run).unwrap();
        field.automate_home(|session, net, l, _| {
            let at = fields::nearby(net.base.world, l.depot.position, 6)
                .find(|&at| {
                    net.queries().object(at) == 0
                        && net.queries().flag(at).is_none()
                        && net.queries().can_pass(at)
                })
                .unwrap();
            l.leave_bones(net, at);
            session.sync_occupancy(net, l);
            assert!(crate::world::bones(net.queries().object(at)));
        });
        let with_bones = Save::capture(&field, RING, Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        let (outer, body) = before_surveys(&with_bones, firing);
        assert_eq!((outer, body[0]), (10, 9));
        let copy = Save::decode(&with_bones).unwrap().resume(&run).unwrap();
        assert!(copy.checkpoint() == field.checkpoint());

        for _ in 0..4000 {
            assert_eq!(twin.step(), run.step());
            peak = peak.max(run.campaign().unwrap().armies().len());
        }
        assert!(peak >= 3);
        assert!(twin.checkpoint() == run.checkpoint());
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn free_supported_original_scenarios_start_at_every_configured_hq() {
        let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let rules = WorldRules::load(&root).unwrap();
        let start = GoldStart::load(&root, Stock::Normal).unwrap();
        for dir in ["DATA/MAPS3", "DATA/MAPS4"] {
            let mut paths = std::fs::read_dir(root.join(dir))
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .collect::<Vec<_>>();
            paths.sort();
            for path in paths
                .into_iter()
                .filter(|p| p.extension().is_some_and(|ext| ext == "WLD"))
            {
                let p = path.strip_prefix(&root).unwrap().to_str().unwrap();
                let mut map = match Map::load(&path) {
                    // Preserve the M002 fail-closed policy for Das Dreieck.
                    Err(e)
                        if p == "DATA/MAPS3/AKARTE08.WLD"
                            && e.to_string().contains("shifted map layout") =>
                    {
                        continue
                    }
                    other => other.unwrap(),
                };
                let mut f = FreeConfig::default();
                f.reset_roster(std::fs::read(&path).unwrap()[35]);
                let spec = f.mission(&root, p).unwrap();
                let mut run = Replay::mission(&mut map.world, &rules, spec, start.clone(), 1234)
                    .unwrap_or_else(|e| panic!("{p} failed to place: {e}"));
                assert_eq!(run.campaign().unwrap().opponents().count() + 1, f.players());
                for _ in 0..8 {
                    run.step();
                }
            }
        }
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn free_domination_records_the_winning_team_across_restart() {
        let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let rules = WorldRules::load(&root).unwrap();
        let start = GoldStart::load(&root, Stock::Normal).unwrap();
        let mut f = FreeConfig {
            alliances: 2,
            goal: 2,
            stock: Stock::Low,
            ..Default::default()
        };
        f.reset_roster(4);
        f.toggle(2);
        f.leaders[0] = 3;
        f.leaders[3] = 5;
        let mut a = Map::load(&root.join(RING)).unwrap();
        let mut b = Map::load(&root.join(RING)).unwrap();
        let mut run = Replay::mission(
            &mut a.world,
            &rules,
            f.mission(&root, RING).unwrap(),
            start.clone(),
            1234,
        )
        .unwrap();
        assert_eq!(
            run.logistics().unwrap().depot.stock,
            GoldStart::load(&root, Stock::Low).unwrap().inventory
        );
        let c = run.campaign().unwrap();
        assert_eq!(c.color_slot(2), 3);
        assert!(c.allied(0, 1) && c.allied(1, 2));
        let mut broken = c.clone();
        broken.break_treaty();
        assert!(!broken.allied(0, 1) && !broken.allied(2, 0) && broken.allied(1, 2));
        assert!(broken.validate_free(c).is_ok());
        assert!(c.validate_free(&broken).is_ok());
        for _ in 0..158 {
            run.step();
        }
        let c = run.campaign().unwrap();
        assert!((0..3).all(|p| c.won(p)));
        assert_eq!(c.result(), ResultState::Victory);
        assert_eq!(c.unlocked(), 0);
        let bytes = Save::capture(&run, RING, Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        let save = Save::decode(&bytes).unwrap();
        let base = Replay::mission(
            &mut b.world,
            &rules,
            save.mission_base(&root).unwrap().unwrap(),
            start,
            1234,
        )
        .unwrap();
        let restored = save.resume(&base).unwrap();
        assert_eq!(run.checkpoint(), restored.checkpoint());
    }

    #[test]
    #[ignore = "requires German Gold game files"]
    fn free_limits_victory_and_defeat_use_configured_alliances() {
        let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
        let rules = WorldRules::load(&root).unwrap();
        let start = GoldStart::load(&root, Stock::Normal).unwrap();
        for (file, players) in [
            ("DATA/MAPS3/AKARTE01.WLD", 2),
            ("DATA/MAPS3/AKARTE10.WLD", 7),
            (RING, 4),
        ] {
            let mut f = FreeConfig {
                goal: 1,
                alliances: 1,
                ..Default::default()
            };
            f.reset_roster(players);
            let mut map = Map::load(&root.join(file)).unwrap();
            let (_, mut l, mut c) = Campaign::start(
                &mut map.world,
                &rules,
                f.mission(&root, file).unwrap(),
                start.clone(),
            )
            .unwrap();
            assert_eq!(c.opponents().count(), usize::from(players - 1));
            assert!(!c.visible(c.rivals[0].economy.depot.position));
            l.depot.land = 100;
            for r in &mut c.rivals {
                r.economy.depot.land = 100;
            }
            c.check_free_goal(&l, 158);
            assert_eq!(c.result(), ResultState::Playing);
            c.check_free_goal(&l, 159);
            if players >= 4 {
                assert_eq!((c.winner(), c.result()), (Some(1), ResultState::Defeat));
            } else {
                assert_eq!(c.winner(), None);
                l.depot.land = 300;
                c.check_free_goal(&l, 319);
                assert_eq!((c.winner(), c.result()), (Some(0), ResultState::Victory));
            }
            assert_eq!(c.unlocked(), 0);
            if players < 7 {
                f.reset_roster(players + 1);
                assert!(f.mission(&root, file).is_err());
            }
        }
    }
}
