//! Gold post. Store the event at its original location, independent of the
//! lifetime of the building, crew or ship that was there.
use super::{Building, BuildingKind, Logistics, Node, VecDeque, World};
use serde::{Deserialize, Serialize};

const CAPACITY: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Notice {
    Occupied,
    Found(u8),
    Enabled,
    StoreReady,
    NoOre,
    DryWell,
    NoShore,
    ShipBuilt,
    Lost,
    Captured,
    NoFish,
    NoStone,
    ExpeditionReady,
    Landed,
    Lookout,
    LostLand,
    Hit,
    Attacked,
    SaveDue { hour: bool },
    Receipt(u8),
    Victory,
}

impl Notice {
    pub(crate) fn topic(self) -> usize {
        use Notice::*;
        match self {
            Occupied | Lost | Captured | Lookout | LostLand | Hit | Attacked => 1,
            Found(_) => 2,
            // No native emergency program yet. Gold puts exhausted
            // producers under miscellaneous, not the economy filter.
            _ => 4,
        }
    }

    fn sound(self) -> Option<u8> {
        match self {
            Self::Enabled => None,
            Self::Occupied | Self::Captured => Some(60),
            _ => Some(64),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Letter {
    pub id: u64,
    pub tick: u64,
    pub notice: Notice,
    pub at: Option<Node>,
    // Gold building number includes the HQ (24), absent from BuildingKind.
    pub building: Option<u8>,
    pub builder: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mailbox {
    serial: u64,
    read_through: u64,
    pub(crate) letters: VecDeque<Letter>,
}

impl Logistics {
    pub fn mailbox(&self) -> &Mailbox {
        &self.mailbox
    }
}

impl Mailbox {
    pub fn serial(&self) -> u64 {
        self.serial
    }

    pub(crate) fn saved(&mut self) {
        self.letters
            .retain(|m| !matches!(m.notice, Notice::SaveDue { .. }));
    }

    pub fn fresh(&self) -> bool {
        self.letters
            .back()
            .is_some_and(|m| m.id > self.read_through)
    }

    pub fn sound_since(&self, last: u64) -> Option<u8> {
        let m = self.letters.back()?;
        (m.id > last).then(|| m.notice.sound()).flatten()
    }

    pub(super) fn read(&mut self, through: u64) -> bool {
        if through > self.serial {
            return false;
        }
        self.read_through = self.read_through.max(through);
        true
    }

    pub(super) fn delete(&mut self, id: u64) -> bool {
        let Some(i) = self.letters.iter().position(|m| m.id == id) else {
            return false;
        };
        self.letters.remove(i);
        true
    }

    pub(super) fn building(&mut self, tick: u64, event: Notice, b: &Building) {
        self.post(tick, event, Some(b.position), Some(b.kind as u8), 0);
    }

    pub(super) fn exhausted(&mut self, tick: u64, b: &Building) {
        use BuildingKind::*;
        let event = match b.kind {
            Fishery => Notice::NoFish,
            Quarry => Notice::NoStone,
            Well => Notice::DryWell,
            CoalMine | GoldMine | GraniteMine | IronMine => Notice::NoOre,
            _ => return,
        };
        self.building(tick, event, b);
    }

    pub(super) fn located(&mut self, tick: u64, event: Notice, at: Node) {
        self.post(tick, event, Some(at), None, 0)
    }

    pub(super) fn post(
        &mut self,
        tick: u64,
        notice: Notice,
        at: Option<Node>,
        building: Option<u8>,
        builder: u8,
    ) {
        // Only attack letters have a mailbox-level suppression rule.
        if notice == Notice::Attacked
            && self
                .letters
                .iter()
                .any(|m| m.at == at && m.notice == notice)
        {
            return;
        }
        if self.letters.len() == CAPACITY {
            self.letters.pop_front();
        }
        self.serial += 1;
        self.letters.push_back(Letter {
            id: self.serial,
            tick,
            notice,
            at,
            building,
            builder,
        });
    }

    pub(super) fn valid(&self, tick: u64, world: &World) -> bool {
        if self.letters.len() > CAPACITY
            || self.serial > i64::MAX as u64
            || self.read_through > self.serial
        {
            return false;
        }
        let mut previous = (0, 0);
        self.letters.iter().all(|m| {
            use Notice::*;
            let ok = m.id > previous.0
                && m.id <= self.serial
                && m.tick >= previous.1
                && m.tick <= tick
                && m.builder < 7
                && m.at.is_none_or(|n| n == world.wrap(n))
                && m.building.is_none_or(|kind| kind < 32)
                && m.at.is_none()
                    == matches!(m.notice, Enabled | SaveDue { .. } | Receipt(_) | Victory)
                && match m.notice {
                    Found(i) => i <= 4 && m.building.is_none(),
                    ShipBuilt
                    | ExpeditionReady
                    | Landed
                    | SaveDue { .. }
                    | Receipt(_)
                    | Victory => m.building.is_none(),
                    _ => m.building.is_some(),
                };
            previous = (m.id, m.tick);
            ok
        })
    }
}

#[cfg(test)]
impl Mailbox {
    pub(crate) fn fixture(at: Node) -> Self {
        let mut mail = Self::default();
        mail.located(0, Notice::Found(2), at);
        mail.post(0, Notice::Enabled, None, Some(BuildingKind::Well as u8), 0);
        mail.post(
            0,
            Notice::NoFish,
            Some(at),
            Some(BuildingKind::Fishery as u8),
            0,
        );
        mail
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Notice::*;
    const A: Node = Node { x: 8, y: 7 };

    #[test]
    fn bounded_mail_attack_suppression_read_cursor_and_sound() {
        let mut m = Mailbox::default();
        m.post(0, Occupied, Some(A), Some(1), 0);
        assert!(m.fresh());
        assert_eq!(m.sound_since(0), Some(60));
        assert_eq!(m.sound_since(1), None);
        m.post(1, Enabled, None, Some(1), 0);
        assert_eq!(m.sound_since(1), None);
        for tick in 2..40 {
            m.post(tick, Attacked, Some(A), Some(1), 0);
        }
        assert_eq!(m.serial(), 3);
        assert_eq!(m.sound_since(2), Some(64));
        assert!(m.read(2) && m.fresh());
        assert!(m.read(3) && !m.fresh());
        assert!(m.delete(3) && !m.delete(3));
        m.post(40, Attacked, Some(A), Some(1), 0);
        assert_eq!(m.serial(), 4);
        for tick in 41..61 {
            m.located(tick, Found(0), A);
        }
        assert_eq!(m.letters.len(), 20);
        assert_eq!(m.letters.front().unwrap().tick, 41);
        assert_eq!(m.letters.back().unwrap().tick, 60);
        assert!(m.fresh());
        assert!(!m.read(25));
        assert!(!m.delete(4));
        m.post(61, Attacked, Some(A), Some(1), 0);
        assert_eq!(m.serial(), 25);
    }

    #[test]
    fn malformed_mail_is_rejected_before_render() {
        let w = World::new(32, 32).unwrap();
        let m = Mailbox::fixture(A);
        assert!(m.valid(0, &w));
        for change in [
            |m: &mut Letter| m.notice = Found(5),
            |m: &mut Letter| m.tick = 1,
            |m: &mut Letter| m.at = None,
            |m: &mut Letter| m.at = Some(Node { x: 32, y: 7 }),
            |m: &mut Letter| m.building = Some(32),
            |m: &mut Letter| m.id = 2,
        ] {
            let mut bad = m.clone();
            change(&mut bad.letters[0]);
            assert!(!bad.valid(0, &w));
        }
    }
}
