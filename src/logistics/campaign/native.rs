//! Native event state is independent of the legacy RTX slot machine.
//! Only campaign ticks and the existing Continue order advance this state.
use super::*;
use crate::{
    assets::native::{Condition, Key, Lane, Story},
    logistics::mail::Notice,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct NativeState {
    pub key: Key,
    reached: BTreeSet<u8>,
    pending: Vec<u8>,
    owed: BTreeSet<u8>,
    completed: BTreeMap<BuildingKind, u64>,
    next_dialog: u64,
    page: u16,
}

impl NativeState {
    pub(super) fn new(story: &Story) -> Self {
        Self {
            key: story.key.clone(),
            reached: BTreeSet::new(),
            pending: Vec::new(),
            owed: BTreeSet::new(),
            completed: BTreeMap::new(),
            next_dialog: 0,
            page: 0,
        }
    }

    fn reach(&mut self, story: &Story, id: u8) {
        if self.reached.insert(id) {
            self.pending.push(id);
            if story.events[id as usize].reward.is_some() {
                self.owed.insert(id);
            }
        }
    }

    fn next(&self, story: &Story, won: bool) -> Option<usize> {
        if self.pending.is_empty() {
            return None;
        }
        if let Some(i) = self
            .pending
            .iter()
            .position(|&id| story.events[id as usize].lane == Lane::Side)
        {
            return Some(i);
        }
        for (i, e) in story.events.iter().enumerate() {
            if e.lane == Lane::Side {
                continue;
            }
            if !won && !self.reached.contains(&(i as u8)) {
                return None;
            }
            if let Some(n) = self.pending.iter().position(|&id| id as usize == i) {
                return Some(n);
            }
        }
        None
    }

    fn deliver(&mut self, story: &Story, home: &mut Logistics) {
        self.owed.retain(|&id| {
            let event = &story.events[id as usize];
            let grant = event.reward.as_ref().expect("validated outstanding reward");
            // Accept the entire consignment at one live warehouse, HQ first
            // then flag ID. A failed attempt must leave every count intact.
            let destination = home
                .depots()
                .find(|d| {
                    Material::ALL.iter().all(|&m| {
                        let i = m as usize;
                        grant[i] == 0
                            || (home.accepts(d.flag, StockItem::Ware(m))
                                && d.stock.wares[i].checked_add(grant[i]).is_some())
                    })
                })
                .map(|d| d.flag);
            let Some(flag) = destination else { return true };
            for (have, &add) in home.store_mut(flag).stock.wares.iter_mut().zip(grant) {
                *have += add;
            }
            home.works.wake.store(grant);
            if event.receipt.is_some() {
                home.mailbox
                    .post(home.tick, Notice::Receipt(id), None, None, 0);
            }
            false
        });
    }
}

impl Campaign {
    pub(crate) fn native_map(&self) -> Option<&str> {
        self.spec
            .native
            .as_ref()
            .map(|_| self.spec.world_map.as_str())
    }

    pub fn native_key(&self) -> Option<&Key> {
        self.native.as_ref().map(|state| &state.key)
    }

    pub fn player_name(&self, slot: u8) -> Option<&[u8]> {
        self.spec
            .native
            .as_ref()?
            .names
            .get(slot as usize)
            .filter(|s| !s.is_empty())
            .map(Vec::as_slice)
    }

    pub(crate) fn native_letter(&self, notice: Notice) -> Option<&[u8]> {
        let story = self.spec.native.as_ref()?;
        match notice {
            Notice::Receipt(id) => story.events.get(id as usize)?.receipt.as_deref(),
            Notice::Victory => Some(&story.victory_message),
            _ => None,
        }
    }

    pub(crate) fn diary_title(&self) -> Option<&[u8]> {
        Some(
            &self
                .spec
                .native
                .as_ref()?
                .events
                .get(self.diary? as usize)?
                .title,
        )
    }

    pub fn final_diary(&self) -> bool {
        if self.outcome != ResultState::Victory {
            return false;
        }
        let Some(story) = &self.spec.native else {
            return true;
        };
        self.diary.is_some_and(|id| {
            let event = &story.events[id as usize];
            event.victory && self.native.as_ref().unwrap().page as usize + 1 == event.pages.len()
        })
    }

    pub(super) fn native_briefing(&self) -> Option<(&[u8], &[u8])> {
        let story = self.spec.native.as_ref()?;
        let page = self.native.as_ref()?.page as usize;
        let body = self
            .last_text
            .and_then(|id| story.events.get(id as usize))
            .and_then(|event| event.pages.get(page))
            .map_or(&[][..], Vec::as_slice);
        let hint = if self.outcome == ResultState::Victory {
            &story.victory_message
        } else {
            &story.goal
        };
        Some((body, hint))
    }

    pub(super) fn continue_diary(&mut self) {
        if let (Some(state), Some(story), Some(id)) =
            (&mut self.native, &self.spec.native, self.diary)
        {
            if state.page as usize + 1 < story.events[id as usize].pages.len() {
                state.page += 1;
                return;
            }
            state.page = 0;
        }
        self.diary = None;
    }

    pub(super) fn validate_native(&self, home: &Logistics, tick: u64) -> Result<(), &'static str> {
        let (Some(state), Some(story)) = (&self.native, &self.spec.native) else {
            return if self.native.is_none() && self.spec.native.is_none() {
                Ok(())
            } else {
                Err("native campaign type mismatch")
            };
        };
        let won = self.outcome == ResultState::Victory;
        let shown = |id: u8| state.reached.contains(&id) && !state.pending.contains(&id);
        if state.key != story.key
            || self.world_mode
            || self.free.is_some()
            || self.broken_links != 0
            || self.unlock != 0
            || !self.counts.is_empty()
            || self.active.iter().any(Option::is_some)
            || state
                .reached
                .iter()
                .any(|&id| id as usize >= story.events.len())
            || state.pending.iter().collect::<BTreeSet<_>>().len() != state.pending.len()
            || state.pending.iter().any(|id| !state.reached.contains(id))
            || state.owed.iter().any(|id| {
                !state.reached.contains(id) || story.events[*id as usize].reward.is_none()
            })
            || self.last_text.is_some_and(|id| !shown(id))
            || self.diary.is_some_and(|id| {
                Some(id) != self.last_text
                    || state.page as usize >= story.events[id as usize].pages.len()
            })
            || self.diary.is_none() && state.page != 0
            || state.next_dialog > tick + 15
            || state
                .completed
                .values()
                .try_fold(0u64, |a, b| a.checked_add(*b))
                != Some(home.works.stats.built)
            || story.events.iter().enumerate().any(|(i, e)| {
                let reached = state.reached.contains(&(i as u8));
                (e.victory && reached != won) || (matches!(e.when, Condition::Started) && !reached)
            })
            || home.mailbox.letters.iter().any(|m| match m.notice {
                Notice::Receipt(id) => {
                    !state.reached.contains(&id)
                        || state.owed.contains(&id)
                        || self.native_letter(m.notice).is_none()
                }
                Notice::Victory => !won,
                _ => false,
            })
        {
            return Err("invalid native campaign state");
        }
        let mut gap = false;
        for (i, e) in story
            .events
            .iter()
            .enumerate()
            .filter(|(_, e)| e.lane == Lane::Diary)
        {
            if shown(i as u8) {
                if gap {
                    return Err("out-of-order native diary");
                }
            } else if !won || state.reached.contains(&(i as u8)) || e.victory {
                gap = true;
            }
        }
        Ok(())
    }

    // Only inspect the home building list on a completion tick. Sample before
    // combat can remove a finished building. Demolition never undoes a credit.
    pub(super) fn record_completions(&mut self, home: &Logistics, tick: u64) {
        let Some(state) = self.native.as_mut() else {
            return;
        };
        if state.completed.values().sum::<u64>() != home.works.stats.built {
            for b in home.buildings().filter(|b| b.completed == Some(tick)) {
                *state.completed.entry(b.kind).or_default() += 1;
            }
        }
    }

    pub(super) fn advance_native(&mut self, net: &Network, home: &mut Logistics, tick: u64) {
        let story = self.spec.native.as_ref().unwrap();
        let state = self.native.as_mut().unwrap();
        if self.outcome == ResultState::Playing {
            if self.defeated & 1 != 0 {
                self.outcome = ResultState::Defeat;
                return;
            }
            let allies = self.spec.actors[0].allies;
            let enemies = || {
                self.rivals
                    .iter()
                    .map(|r| &r.economy)
                    .filter(|l| allies & (1 << l.depot.owner) == 0)
            };
            // Finish sampling this tick even if victory precedes a side event in the book.
            for (i, event) in story.events.iter().enumerate() {
                let id = i as u8;
                if state.reached.contains(&id) {
                    continue;
                }
                let fire = match &event.when {
                    Condition::Started => true,
                    Condition::Elapsed(t) => tick >= *t,
                    Condition::Occupied(n) => net.queries().owner(*n) == Some(0),
                    Condition::Seen(n) => self.domain.seen.contains(n),
                    Condition::Contact => self.contacts & !allies & !1 != 0,
                    Condition::HqLost => enemies().any(|l| !l.has_headquarters()),
                    Condition::Completed(k, n) => {
                        state.completed.get(k).copied().unwrap_or(0) >= u64::from(*n)
                    }
                    Condition::Without {
                        headquarters,
                        buildings,
                    } => enemies().all(|l| {
                        (!headquarters || !l.has_headquarters())
                            && (buildings.is_empty()
                                || !l.buildings().any(|b| {
                                    b.stage == Stage::Ready && buildings.contains(&b.kind)
                                }))
                    }),
                };
                if fire {
                    state.reach(story, id);
                    if event.victory {
                        self.outcome = ResultState::Victory;
                        home.mailbox.post(home.tick, Notice::Victory, None, None, 0);
                    }
                }
            }
        }
        if self.outcome == ResultState::Defeat {
            return;
        }
        state.deliver(story, home);
        if self.diary.is_none() && tick >= state.next_dialog {
            if let Some(i) = state.next(story, self.outcome == ResultState::Victory) {
                self.diary = Some(state.pending.remove(i));
                self.last_text = self.diary;
                state.next_dialog = tick + 15;
            }
        }
    }
}

#[cfg(test)]
mod tests;
