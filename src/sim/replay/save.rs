//! Native snapshots. Version any change to serialized field or variant order.
//! Never write engine memory images.
use super::*;
use crate::logistics::Duty;
use bincode::Options;
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Component, Path};
use std::sync::atomic::{AtomicU64, Ordering};

const MAGIC: &[u8; 8] = b"S2RSAVE\0";
pub const VERSION: u16 = 1;
const CAMPAIGN: u16 = 2;
const PENDING_ROAD: u16 = 3;
const INTERACTION: u16 = 4;
const DISPATCH: u16 = 5;
const TRAFFIC: u16 = 6;
const MANAGEMENT: u16 = 7;
const OVERVIEW: u16 = 8;
const COMBAT: u16 = 9;
const EVACUATION: u16 = 10;
const MARITIME: u16 = 11;
const TRADE: u16 = 12;
const ITINERARIES: u16 = 13;
const DIRECT: u16 = 14;
const WATERWAYS: u16 = 15;
const SIEGE: u16 = 16;
const SURVEYS: u16 = 17;
const ACADEMY: u16 = 18;
const FIELD_DEFENSE: u16 = 19;
const DIPLOMACY: u16 = 20;
const OFFENSIVES: u16 = 21;
const NATIVE_CAMPAIGN: u16 = 22;
const HEADER: usize = 18;
const LIMIT: usize = 64 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Scenario {
    Settlement,
    Economy,
}

#[derive(Serialize, Deserialize)]
pub struct Save {
    map: String,
    scenario: Scenario,
    landscape: u32,
    installation: u32,
    sim: Simulation,
    pending: BTreeMap<Stamp, Command>,
    topology: Topology,
    logistics: Logistics,
    #[serde(skip)]
    campaign: Option<Box<Campaign>>,
}

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

fn codec() -> impl Options {
    bincode::DefaultOptions::new()
        .with_fixint_encoding()
        .with_little_endian()
        .with_limit(LIMIT as u64)
        .reject_trailing_bytes()
}

fn landscape(w: &World, legacy_animals: bool) -> u32 {
    let mut crc = crc32fast::Hasher::new();
    crc.update(&w.width().to_le_bytes());
    crc.update(&w.height().to_le_bytes());
    for layer in crate::world::STORED {
        crc.update(w.plane(layer));
    }
    for (n, kind) in w.animal_starts(legacy_animals) {
        crc.update(&n.x.to_le_bytes());
        crc.update(&n.y.to_le_bytes());
        crc.update(&[kind]);
    }
    crc.finalize()
}

fn installation(run: &Replay<'_>, l: &Logistics, traffic: bool) -> io::Result<u32> {
    let rules = run.network.base.rules;
    let data = codec()
        .serialize(&(
            &rules.grounds,
            &rules.decor_removable[..],
            &rules.decor_blocks[..],
            l.constants(),
        ))
        .map_err(invalid)?;
    let mut crc = crc32fast::Hasher::new();
    crc.update(&data);
    // Keep the original fingerprint for pre-traffic saves. Motion now
    // also depends on the species-specific weight and speed divisor.
    if traffic {
        crc.update(
            &codec()
                .serialize(&l.works.scripts.animal_gait)
                .map_err(invalid)?,
        );
    }
    Ok(crc.finalize())
}

// Restrict automatic map discovery to relative Gold map names. The host
// separately checks canonical paths against the installation root.
fn check_map(name: &str) -> io::Result<()> {
    let path = Path::new(name);
    if name.len() > 1024
        || name.chars().any(char::is_control)
        || !path.components().all(|c| matches!(c, Component::Normal(_)))
        || !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("wld") || ext.eq_ignore_ascii_case("swd"))
    {
        return Err(invalid("invalid relative Gold map identifier"));
    }
    Ok(())
}

// Appended independently of the v1 settlement and v2 campaign layouts.
// Home expeditions remain here. Rival field work is in the survey extension.
#[derive(Serialize, Deserialize, Default, PartialEq, Eq)]
struct Interaction {
    management: crate::logistics::Management,
    field: crate::logistics::campaign::FieldWork,
    lost: [u64; 31],
    posts: crate::logistics::campaign::Posts,
    alarms: crate::logistics::campaign::Alarms,
}

// Preserve the home pilot's memory for deterministic test tournaments.
// Home assignments and the human queue already have v4/v5 records.
#[derive(Serialize, Deserialize, Default, PartialEq, Eq)]
struct RivalSurvey {
    field: crate::logistics::campaign::FieldWork,
    queue: std::collections::VecDeque<(FlagId, Job)>,
    prospect: crate::logistics::campaign::Prospect,
}

#[derive(Serialize, Deserialize)]
struct Surveys {
    home: crate::logistics::campaign::Prospect,
    rivals: Vec<RivalSurvey>,
}

/// Per-settlement fields appended after the complete v5 payload. Include
/// defeated opponents too, in the same order as the base campaign.
#[derive(Serialize, Deserialize, Default, PartialEq, Eq)]
struct Activity {
    usage: crate::roads::RoadUse,
    donkeys: BTreeMap<crate::roads::RoadId, crate::logistics::WorkerId>,
    wildlife: crate::logistics::Wildlife,
}

fn has_activity(t: &Topology, l: &Logistics, campaign: Option<&Campaign>) -> bool {
    std::iter::once((t, l))
        .chain(campaign.into_iter().flat_map(|c| c.rival_states()))
        .any(|(t, l)| {
            t.usage != Default::default()
                || !l.donkeys.is_empty()
                || l.wildlife != Default::default()
        })
}

impl Activity {
    fn capture(t: &Topology, l: &Logistics) -> Self {
        Self {
            usage: t.usage.clone(),
            donkeys: l.donkeys.clone(),
            wildlife: l.wildlife.clone(),
        }
    }

    fn apply(self, t: &mut Topology, l: &mut Logistics) {
        t.usage = self.usage;
        l.donkeys = self.donkeys;
        l.wildlife = self.wildlife;
    }
}

impl Replay<'_> {
    /// Apply a successful host save as one deterministic mailbox edit at
    /// the current tick, including when paused. Plain checkpoints and
    /// recovery copies must retain all their original letters.
    pub fn save_slot<T>(
        &mut self,
        map: &str,
        scenario: Scenario,
        write: impl FnOnce(&Save, &Self) -> io::Result<T>,
    ) -> io::Result<T> {
        let mut slot = Save::capture(self, map, scenario)?;
        slot.logistics.mailbox.saved();
        // The host can already have issued the warning for the next tick.
        slot.pending
            .retain(|_, cmd| !matches!(cmd, Command::Manage(Manage::RemindSave { .. })));
        let result = write(&slot, self)?;
        self.logistics
            .as_mut()
            .expect("captured settlement")
            .mailbox = slot.logistics.mailbox;
        self.pending = slot.pending;
        Ok(result)
    }
}

impl Save {
    pub fn capture(run: &Replay<'_>, map: &str, scenario: Scenario) -> io::Result<Self> {
        check_map(map)?;
        let l = run
            .logistics()
            .ok_or_else(|| invalid("native saves require a settlement"))?;
        let mut logistics = l.clone();
        logistics.animal_delta(run.world());
        let mut campaign = run.campaign.clone();
        if let Some(session) = &mut campaign {
            session.detach(run.world());
        }
        Ok(Self {
            campaign,
            map: map.into(),
            scenario,
            landscape: landscape(run.world(), false),
            installation: installation(
                run,
                l,
                has_activity(&run.network.state, l, run.campaign()),
            )?,
            sim: run.sim,
            pending: run.pending.clone(),
            topology: run.network.state.clone(),
            logistics,
        })
    }

    /// Host metadata only. The live mission specification is not serialized.
    pub fn player_cast(&self, root: &Path) -> Option<u8> {
        let c = self.campaign.as_ref()?;
        if let Some(config) = &c.free {
            return config.roster().next().map(|(_, cast)| cast);
        }
        let mission = if let Some(key) = c.native_key() {
            key.load(root)
        } else if c.world_mode() {
            crate::assets::Mission::world(root, c.chapter())
        } else {
            crate::assets::Mission::scripted(root, c.chapter())
        }
        .ok()?;
        mission.actors.first().map(|a| a.cast)
    }

    pub fn native_key(&self) -> Option<&crate::assets::native::Key> {
        self.campaign.as_ref()?.native_key()
    }

    pub fn mission(&self) -> Option<(bool, u8)> {
        self.campaign
            .as_ref()
            .filter(|c| !c.is_free() && c.native_key().is_none())
            .map(|c| (c.world_mode(), c.chapter()))
    }
    /// Reconstruct the campaign base before applying the snapshot. A legacy
    /// settlement must match the *entire* scripted roster. Never take new
    /// placement coordinates from a save or relax resume validation.
    pub fn mission_base(&self, root: &Path) -> io::Result<Option<crate::assets::Mission>> {
        use crate::assets::Mission;
        let Some(campaign) = self.campaign.as_deref() else {
            return Ok(None);
        };
        if let Some(key) = campaign.native_key() {
            let spec = key.load(root)?;
            if self.map != spec.path() || self.scenario != Scenario::Settlement {
                return Err(invalid("native campaign map mismatch"));
            }
            return Ok(Some(spec));
        }
        if let Some(free) = &campaign.free {
            return free.mission(root, &self.map).map(Some);
        }
        if campaign.world_mode() {
            return Mission::world(root, campaign.chapter()).map(Some);
        }
        let mut mission = Mission::scripted(root, campaign.chapter())?;
        let saved = std::iter::once(&self.logistics)
            .chain(campaign.rival_states().map(|(_, l)| l))
            .map(|l| Some(l.depot().position));
        if !saved.eq(mission.actors.iter().map(|actor| actor.hq)) {
            mission.apply_map_starts(root)?;
        }
        Ok(Some(mission))
    }

    pub fn map(&self) -> &str {
        &self.map
    }
    pub fn scenario(&self) -> Scenario {
        self.scenario
    }
    pub fn tick(&self) -> u64 {
        self.sim.ticks()
    }

    pub fn encode(&self) -> io::Result<Vec<u8>> {
        self.encode_version(true)
    }

    fn water_service(&self) -> bool {
        std::iter::once((&self.topology, &self.logistics))
            .chain(self.campaign.iter().flat_map(|c| c.rival_states()))
            .any(|(t, l)| l.water_service(t))
    }

    fn encode_version(&self, maritime: bool) -> io::Result<Vec<u8>> {
        let extension = Interaction {
            management: self.logistics.management().clone(),
            field: self.logistics.field.clone(),
            lost: self.logistics.lost,
            posts: self.logistics.local_posts.clone(),
            alarms: self
                .campaign
                .as_ref()
                .map(|c| c.alarms.clone())
                .unwrap_or_default(),
        };
        let (activity, rates): (Vec<_>, Vec<_>) =
            std::iter::once((&self.topology, &self.logistics))
                .chain(self.campaign.iter().flat_map(|c| c.rival_states()))
                .map(|(t, l)| (Activity::capture(t, l), l.works.starting_rates))
                .unzip();
        let traffic = (
            self,
            &self.campaign,
            &extension,
            &self.logistics.field_orders,
            &activity,
        );
        // Old readers cannot interpret an explicit page command or a
        // physical load awaiting a destination. Inspect the records, since
        // the transient retry index is rebuilt only on resume.
        let needs_management = rates.iter().any(|r| *r != [0; 32])
            || self
                .pending
                .values()
                .any(|cmd| matches!(cmd, Command::Manage(Manage::SetStoragePage(..))))
            || std::iter::once(&self.logistics)
                .chain(
                    self.campaign
                        .iter()
                        .flat_map(|c| c.rival_states().map(|(_, l)| l)),
                )
                .any(|l| l.wares().any(|(_, w)| w.target == FlagId::UNASSIGNED));
        let free = self.campaign.as_ref().and_then(|c| c.free);
        let histories: Vec<_> = std::iter::once(&self.logistics.history)
            .chain(
                self.campaign
                    .iter()
                    .flat_map(|c| c.rival_states().map(|(_, l)| &l.history)),
            )
            .collect();
        let post = &self.logistics.mailbox;
        let has_orders = self.pending.values().any(|cmd| {
            matches!(
                cmd,
                Command::Manage(
                    Manage::DeleteMail(_) | Manage::ReadMail(_) | Manage::RemindSave { .. }
                )
            )
        });
        // The interaction extension carries only the human loss ledger.
        // Destroyed gate cargo and demolished buildings affect other sides too.
        let (version, payload) =
            if let Some(session) = self.campaign.as_ref().filter(|c| {
                c.combat != Default::default() || c.opponents().any(|l| l.lost != [0; 31])
            }) {
                let losses: Vec<_> = session.opponents().map(|l| &l.lost).collect();
                let extra = (&session.combat, losses);
                (
                    COMBAT,
                    codec()
                        .serialize(&(((traffic, rates), histories, post, free), extra))
                        .map_err(invalid)?,
                )
            } else if free.is_some()
                || has_orders
                || *post != Default::default()
                || histories.iter().any(|h| !h.is_empty())
            {
                // Keep the entire v7 prefix and the same settlement order. Window
                // selections and audio playback cursors belong to the desktop.
                (
                    OVERVIEW,
                    codec()
                        .serialize(&((traffic, rates), histories, post, free))
                        .map_err(invalid)?,
                )
            } else if needs_management {
                (
                    MANAGEMENT,
                    codec().serialize(&(traffic, rates)).map_err(invalid)?,
                )
            } else if activity.iter().any(|a| a != &Activity::default()) {
                (TRAFFIC, codec().serialize(&traffic).map_err(invalid)?)
            } else if !self.logistics.field_orders.is_empty() {
                (
                    DISPATCH,
                    codec()
                        .serialize(&(
                            self,
                            &self.campaign,
                            extension,
                            &self.logistics.field_orders,
                        ))
                        .map_err(invalid)?,
                )
            } else if extension != Interaction::default()
                || self.pending.values().any(|c| c.interaction())
                || self.logistics.workers().any(|w| {
                    matches!(
                        w.duty,
                        Duty::Transfer(_) | Duty::EvacuatingPorter | Duty::Expedition
                    )
                })
            {
                (
                    INTERACTION,
                    codec()
                        .serialize(&(self, &self.campaign, extension))
                        .map_err(invalid)?,
                )
            } else if self
                .pending
                .values()
                .any(|c| matches!(c, Command::RoadTo { .. }))
            {
                (
                    PENDING_ROAD,
                    codec()
                        .serialize(&(self, &self.campaign))
                        .map_err(invalid)?,
                )
            } else if let Some(c) = &self.campaign {
                (CAMPAIGN, codec().serialize(&(self, c)).map_err(invalid)?)
            } else {
                (VERSION, codec().serialize(self).map_err(invalid)?)
            };

        // Preserve the established codecs. The prefix identifies the inner
        // layout, destroyed HQs in Activity order and the global search bit.
        let mut destroyed = 0u8;
        let searched = u8::from(self.logistics.evacuation.searched);
        let mut fleeing = false;
        for (i, (t, l)) in std::iter::once((&self.topology, &self.logistics))
            .chain(self.campaign.iter().flat_map(|c| c.rival_states()))
            .enumerate()
        {
            if i >= 7 {
                return Err(invalid("too many player records"));
            }
            destroyed |= u8::from(l.evacuation.hq_lost) << i;
            fleeing |= l.workers().any(|w| matches!(w.duty, Duty::Homeless(_)))
                || t.objects.values().copied().any(crate::world::bones);
        }
        let (version, payload) = if destroyed != 0 || searched != 0 || fleeing {
            let mut extended = Vec::with_capacity(3 + payload.len());
            extended.extend([version as u8, destroyed, searched]);
            extended.extend(payload);
            (EVACUATION, extended)
        } else {
            (version, payload)
        };
        // Preserve the exact layout of old campaign saves. The bounded
        // extension precedes the complete inner payload (including v10).
        let pending_trade = self.pending.values().any(|cmd| {
            matches!(
                cmd,
                Command::Campaign(Order::Trade(_)) | Command::Maritime(_)
            )
        });
        let (version, payload) = if let Some(state) = self
            .campaign
            .as_deref()
            .filter(|_| maritime)
            .and_then(|c| c.maritime_records(pending_trade))
        {
            let routes = self
                .campaign
                .as_deref()
                .and_then(|c| c.trade_records(pending_trade));
            let (outer, extra) = if let Some(trade) = routes {
                let legacy = !self
                    .pending
                    .values()
                    .any(|cmd| matches!(cmd, Command::Maritime(_)));
                let direct = !trade.manual.is_empty() || self.pending.values().any(|cmd| {
                    matches!(cmd, Command::Maritime(m) if matches!(m.as_ref(), crate::logistics::campaign::MaritimeOrder::Transport(..)))
                });
                if direct {
                    (
                        DIRECT,
                        codec()
                            .serialize(&(state, trade, &trade.manual))
                            .map_err(invalid)?,
                    )
                } else if let Some(pair) = legacy.then(|| trade.pairs()).flatten() {
                    (TRADE, codec().serialize(&(state, pair)).map_err(invalid)?)
                } else {
                    (
                        ITINERARIES,
                        codec().serialize(&(state, trade)).map_err(invalid)?,
                    )
                }
            } else {
                (MARITIME, codec().serialize(&state).map_err(invalid)?)
            };
            let mut extended = Vec::with_capacity(5 + extra.len() + payload.len());
            extended.push(version as u8);
            extended.extend((extra.len() as u32).to_le_bytes());
            extended.extend(extra);
            extended.extend(payload);
            (outer, extended)
        } else {
            (version, payload)
        };
        // The worker and order fields retain their existing layouts.
        // Mark water assignments and the appended recovery duty so older
        // readers cannot silently drop equipment or treat a boat as land staff.
        let (version, payload) = if self.water_service() {
            let mut extended = Vec::with_capacity(payload.len() + 1);
            extended.push(version as u8);
            extended.extend(payload);
            (WATERWAYS, extended)
        } else {
            (version, payload)
        };
        // Preserve the entire inner format, including optional water service.
        // Idle catapults need only the ordinary stocks and reservations.
        let (version, payload) =
            if let Some(session) = self.campaign.as_deref().filter(|c| !c.siege.is_empty()) {
                let extra = codec().serialize(&session.siege).map_err(invalid)?;
                let mut extended = Vec::with_capacity(5 + extra.len() + payload.len());
                extended.push(version as u8);
                extended.extend((extra.len() as u32).to_le_bytes());
                extended.extend(extra);
                extended.extend(payload);
                (SIEGE, extended)
            } else {
                (version, payload)
            };
        let (version, payload) = if let Some(session) = self.campaign.as_deref().filter(|c| {
            self.logistics.prospect != Default::default()
                || c.opponents().any(|l| {
                    l.field != Default::default()
                        || !l.field_orders.is_empty()
                        || l.prospect != Default::default()
                })
        }) {
            let records = Surveys {
                home: self.logistics.prospect.clone(),
                rivals: session
                    .opponents()
                    .map(|l| RivalSurvey {
                        field: l.field.clone(),
                        queue: l.field_orders.clone(),
                        prospect: l.prospect.clone(),
                    })
                    .collect(),
            };
            let extra = codec().serialize(&records).map_err(invalid)?;
            let mut extended = Vec::with_capacity(5 + extra.len() + payload.len());
            extended.push(version as u8);
            extended.extend((extra.len() as u32).to_le_bytes());
            extended.extend(extra);
            extended.extend(payload);
            (SURVEYS, extended)
        } else {
            (version, payload)
        };
        // The extra enum value is never sent under a classic version.
        let academy = std::iter::once(&self.logistics)
            .chain(self.campaign.iter().flat_map(|c| c.opponents()))
            .any(|l| l.buildings().any(|b| b.kind == BuildingKind::Academy))
            || self.pending.values().any(|cmd| {
                matches!(
                    cmd,
                    Command::Academy { .. }
                        | Command::Found {
                            kind: BuildingKind::Academy,
                            ..
                        }
                )
            });
        let orders: Vec<_> = self
            .campaign
            .iter()
            .flat_map(|c| c.opponents())
            .map(|l| l.management().computer_orders())
            .collect();
        let (version, payload) = if academy || orders.iter().any(|m| *m != Default::default()) {
            let mut extra = codec().serialize(&orders).map_err(invalid)?;
            // Optional sparse tail. The original v18 header without it
            // restores every school at its default capacity.
            let targets: Vec<_> = std::iter::once(&self.logistics)
                .chain(self.campaign.iter().flat_map(|c| c.opponents()))
                .enumerate()
                .flat_map(|(side, l)| {
                    l.works
                        .academy_targets
                        .iter()
                        .map(move |(&f, &n)| (side as u8, f, n))
                })
                .collect();
            if !targets.is_empty() {
                codec()
                    .serialize_into(&mut extra, &targets)
                    .map_err(invalid)?;
            }
            let mut extended = Vec::with_capacity(5 + extra.len() + payload.len());
            extended.push(version as u8);
            extended.extend((extra.len() as u32).to_le_bytes());
            extended.extend(extra);
            extended.extend(payload);
            (ACADEMY, extended)
        } else {
            (version, payload)
        };
        let (version, payload) = if let Some(field) = self
            .campaign
            .as_ref()
            .and_then(|c| c.field_defense_record())
        {
            let mut extra = codec().serialize(field).map_err(invalid)?;
            if !field.displaced.is_empty() {
                codec()
                    .serialize_into(&mut extra, &field.displaced)
                    .map_err(invalid)?;
            }
            let mut extended = Vec::with_capacity(5 + extra.len() + payload.len());
            extended.push(version as u8);
            extended.extend((extra.len() as u32).to_le_bytes());
            extended.extend(extra);
            extended.extend(payload);
            (FIELD_DEFENSE, extended)
        } else {
            (version, payload)
        };
        let (version, payload) =
            if let Some(c) = self.campaign.as_ref().filter(|c| c.broken_links != 0) {
                let mut extended = Vec::with_capacity(payload.len() + 2);
                extended.extend([version as u8, c.broken_links]);
                extended.extend(payload);
                (DIPLOMACY, extended)
            } else {
                (version, payload)
            };
        let (version, payload) =
            if let Some(c) = self.campaign.as_ref().filter(|c| !c.offensives.is_empty()) {
                let extra = codec().serialize(&c.offensives).map_err(invalid)?;
                let mut extended = Vec::with_capacity(5 + extra.len() + payload.len());
                extended.push(version as u8);
                extended.extend((extra.len() as u32).to_le_bytes());
                extended.extend(extra);
                extended.extend(payload);
                (OFFENSIVES, extended)
            } else {
                (version, payload)
            };
        let (version, payload) =
            if let Some(state) = self.campaign.as_ref().and_then(|c| c.native.as_ref()) {
                let extra = codec().serialize(state).map_err(invalid)?;
                let mut extended = Vec::with_capacity(5 + extra.len() + payload.len());
                extended.push(version as u8);
                extended.extend((extra.len() as u32).to_le_bytes());
                extended.extend(extra);
                extended.extend(payload);
                (NATIVE_CAMPAIGN, extended)
            } else {
                (version, payload)
            };
        if payload.len() > LIMIT {
            return Err(invalid("save exceeds size limit"));
        }
        let mut bytes = Vec::with_capacity(HEADER + payload.len());
        bytes.extend(MAGIC);
        bytes.extend(version.to_le_bytes());
        bytes.extend((payload.len() as u32).to_le_bytes());
        bytes.extend(crc32fast::hash(&payload).to_le_bytes());
        bytes.extend(payload);
        Ok(bytes)
    }

    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() < HEADER || &bytes[..8] != MAGIC {
            return Err(invalid("missing S2RS save header"));
        }
        let version = u16::from_le_bytes([bytes[8], bytes[9]]);
        if !matches!(
            version,
            VERSION
                | CAMPAIGN
                | PENDING_ROAD
                | INTERACTION
                | DISPATCH
                | TRAFFIC
                | MANAGEMENT
                | OVERVIEW
                | COMBAT
                | EVACUATION
                | MARITIME
                | TRADE
                | ITINERARIES
                | DIRECT
                | WATERWAYS
                | SIEGE
                | SURVEYS
                | ACADEMY
                | FIELD_DEFENSE
                | DIPLOMACY
                | OFFENSIVES
                | NATIVE_CAMPAIGN
        ) {
            return Err(invalid(format!(
                "unsupported native save version {version}, expected 1 through 22"
            )));
        }
        let len = u32::from_le_bytes(bytes[10..14].try_into().unwrap()) as usize;
        let payload = &bytes[HEADER..];
        if len > LIMIT || payload.len() != len {
            return Err(invalid("bad native save length"));
        }
        if bytes[14..18] != crc32fast::hash(payload).to_le_bytes() {
            return Err(invalid("native save checksum mismatch"));
        }
        let (version, payload, native) = if version == NATIVE_CAMPAIGN {
            let [inner, a, b, c, d, rest @ ..] = payload else {
                return Err(invalid("missing native campaign record"));
            };
            let len = u32::from_le_bytes([*a, *b, *c, *d]) as usize;
            if !(CAMPAIGN..=OFFENSIVES).contains(&u16::from(*inner)) || len > 8192 {
                return Err(invalid("invalid native campaign record"));
            }
            let (records, body) = rest
                .split_at_checked(len)
                .ok_or_else(|| invalid("bad native campaign record length"))?;
            let state: crate::logistics::campaign::NativeState = codec()
                .with_limit(8192)
                .deserialize(records)
                .map_err(invalid)?;
            if !state.key.valid() {
                return Err(invalid("invalid native campaign identity"));
            }
            (u16::from(*inner), body, Some(state))
        } else {
            (version, payload, None)
        };
        let (version, payload, offensives) = if version == OFFENSIVES {
            let [inner, a, b, c, d, rest @ ..] = payload else {
                return Err(invalid("missing offensive history"));
            };
            let len = u32::from_le_bytes([*a, *b, *c, *d]) as usize;
            if !(CAMPAIGN..=DIPLOMACY).contains(&u16::from(*inner)) || len > 4096 {
                return Err(invalid("invalid offensive history"));
            }
            let (records, body) = rest
                .split_at_checked(len)
                .ok_or_else(|| invalid("bad offensive history length"))?;
            (
                u16::from(*inner),
                body,
                Some(codec().deserialize(records).map_err(invalid)?),
            )
        } else {
            (version, payload, None)
        };
        let (version, payload, broken) = if version == DIPLOMACY {
            let [inner, links, rest @ ..] = payload else {
                return Err(invalid("missing treaty record"));
            };
            if !(CAMPAIGN..=FIELD_DEFENSE).contains(&u16::from(*inner))
                || *links == 0
                || links & 0x81 != 0
            {
                return Err(invalid("invalid treaty record"));
            }
            (u16::from(*inner), rest, *links)
        } else {
            (version, payload, 0)
        };
        let (version, payload, defense) = if version == FIELD_DEFENSE {
            let [inner, a, b, c, d, rest @ ..] = payload else {
                return Err(invalid("missing defense inner version"));
            };
            if !(CAMPAIGN..=ACADEMY).contains(&u16::from(*inner)) {
                return Err(invalid("invalid defense inner version"));
            }
            let len = u32::from_le_bytes([*a, *b, *c, *d]) as usize;
            let (records, body) = rest
                .split_at_checked(len)
                .ok_or_else(|| invalid("bad defense length"))?;
            let mut tail = records;
            let mut field: crate::logistics::campaign::FieldDefense =
                codec().deserialize_from(&mut tail).map_err(invalid)?;
            if !tail.is_empty() {
                field.displaced = codec().deserialize(tail).map_err(invalid)?;
            }
            (u16::from(*inner), body, Some(field))
        } else {
            (version, payload, None)
        };
        let (version, payload, orders) = if version == ACADEMY {
            let [inner, a, b, c, d, rest @ ..] = payload else {
                return Err(invalid("missing academy inner version"));
            };
            if !(VERSION..=SURVEYS).contains(&u16::from(*inner)) {
                return Err(invalid("invalid academy inner version"));
            }
            let len = u32::from_le_bytes([*a, *b, *c, *d]) as usize;
            let (records, body) = rest
                .split_at_checked(len)
                .ok_or_else(|| invalid("bad academy length"))?;
            let mut tail = records;
            let orders: Vec<crate::logistics::Management> =
                codec().deserialize_from(&mut tail).map_err(invalid)?;
            let targets: Vec<(u8, FlagId, u8)> = if tail.is_empty() {
                Vec::new()
            } else {
                codec().deserialize(tail).map_err(invalid)?
            };
            (u16::from(*inner), body, Some((orders, targets)))
        } else {
            (version, payload, None)
        };
        let (version, payload, surveys) = if version == SURVEYS {
            let [inner, a, b, c, d, rest @ ..] = payload else {
                return Err(invalid("truncated survey records"));
            };
            let inner = u16::from(*inner);
            if !(CAMPAIGN..=SIEGE).contains(&inner) {
                return Err(invalid("invalid survey inner version"));
            }
            let len = u32::from_le_bytes([*a, *b, *c, *d]) as usize;
            let (extra, body) = rest
                .split_at_checked(len)
                .ok_or_else(|| invalid("bad survey length"))?;
            (
                inner,
                body,
                Some(codec().deserialize::<Surveys>(extra).map_err(invalid)?),
            )
        } else {
            (version, payload, None)
        };
        let (version, payload, siege) = if version == SIEGE {
            let [inner, a, b, c, d, rest @ ..] = payload else {
                return Err(invalid("truncated siege records"));
            };
            let inner = u16::from(*inner);
            if !(CAMPAIGN..=WATERWAYS).contains(&inner) {
                return Err(invalid("invalid siege inner version"));
            }
            let len = u32::from_le_bytes([*a, *b, *c, *d]) as usize;
            let (extra, body) = rest
                .split_at_checked(len)
                .ok_or_else(|| invalid("bad siege length"))?;
            (
                inner,
                body,
                Some(codec().deserialize(extra).map_err(invalid)?),
            )
        } else {
            (version, payload, None)
        };
        let legacy_water = version != WATERWAYS;
        let (version, payload) = if legacy_water {
            (version, payload)
        } else {
            let Some((&inner, body)) = payload.split_first() else {
                return Err(invalid("missing waterway payload"));
            };
            if !(VERSION..=DIRECT).contains(&u16::from(inner)) {
                return Err(invalid("invalid waterway inner version"));
            }
            (u16::from(inner), body)
        };
        let (version, payload, maritime) =
            if matches!(version, MARITIME | TRADE | ITINERARIES | DIRECT) {
                let [inner, a, b, c, d, rest @ ..] = payload else {
                    return Err(invalid("truncated maritime records"));
                };
                let inner = u16::from(*inner);
                if !(CAMPAIGN..=EVACUATION).contains(&inner) {
                    return Err(invalid("invalid maritime inner version"));
                }
                let len = u32::from_le_bytes([*a, *b, *c, *d]) as usize;
                let (extra, body) = rest
                    .split_at_checked(len)
                    .ok_or_else(|| invalid("bad maritime length"))?;
                let records = if version == DIRECT {
                    let (freight, mut trade, manual): (
                        _,
                        crate::logistics::campaign::TradeState,
                        _,
                    ) = codec().deserialize(extra).map_err(invalid)?;
                    trade.manual = manual;
                    (freight, trade)
                } else if version == TRADE {
                    let (freight, old): (_, crate::logistics::campaign::LegacyTrade) =
                        codec().deserialize(extra).map_err(invalid)?;
                    (freight, old.into())
                } else if version == ITINERARIES {
                    codec().deserialize(extra).map_err(invalid)?
                } else {
                    (
                        codec().deserialize(extra).map_err(invalid)?,
                        Default::default(),
                    )
                };
                (inner, body, Some(records))
            } else {
                (version, payload, None)
            };
        let (version, payload, destroyed, searched) = if version == EVACUATION {
            let [inner, destroyed, searched, rest @ ..] = payload else {
                return Err(invalid("truncated evacuation records"));
            };
            let inner = u16::from(*inner);
            if !(VERSION..=COMBAT).contains(&inner) {
                return Err(invalid("invalid inner save version"));
            }
            (inner, rest, *destroyed, *searched)
        } else {
            (version, payload, 0, 0)
        };
        let mut snapshot: Self = if version >= INTERACTION {
            let (mut base, session, extension): (Self, Option<Box<Campaign>>, Interaction) =
                if version >= TRAFFIC {
                    // v1–v6 stored the live building counters but had no
                    // previous per-kind sample. Keep zero until the next scan.
                    let mut combat = None;
                    let mut rates = Vec::<[u8; 32]>::new();
                    let mut histories = Vec::<crate::logistics::History>::new();
                    let mut post = crate::logistics::mail::Mailbox::default();
                    let mut free = None::<crate::logistics::campaign::FreeConfig>;
                    let (mut base, mut campaign, interaction, queue, activity): (
                        Self,
                        Option<Box<Campaign>>,
                        _,
                        _,
                        Vec<Activity>,
                    ) = if version >= OVERVIEW {
                        let ((traffic, samples), rows, mailbox, session) = if version == COMBAT {
                            let (previous, extra) =
                                codec().deserialize(payload).map_err(invalid)?;
                            combat = Some(extra);
                            previous
                        } else {
                            codec().deserialize(payload).map_err(invalid)?
                        };
                        (rates, histories, post, free) = (samples, rows, mailbox, session);
                        traffic
                    } else if version == MANAGEMENT {
                        let (traffic, samples) = codec().deserialize(payload).map_err(invalid)?;
                        rates = samples;
                        traffic
                    } else {
                        codec().deserialize(payload).map_err(invalid)?
                    };
                    if version >= MANAGEMENT && rates.len() != activity.len() {
                        return Err(invalid("wrong number of productivity records"));
                    }
                    if let Some((extra, losses)) = combat {
                        let losses: Vec<[u64; 31]> = losses;
                        let session = campaign
                            .as_mut()
                            .ok_or_else(|| invalid("combat without campaign"))?;
                        if losses.len() != session.opponents().count() {
                            return Err(invalid("wrong number of rival loss records"));
                        }
                        session.combat = extra;
                        for ((_, rival), lost) in session.rival_states_mut().zip(losses) {
                            rival.lost = lost;
                        }
                    }
                    if version >= OVERVIEW && histories.len() != activity.len() {
                        return Err(invalid("wrong number of history records"));
                    }
                    if let Some(f) = free {
                        let c = campaign
                            .as_mut()
                            .ok_or_else(|| invalid("free game missing session"))?;
                        if !f.valid()
                            || c.chapter() != 0
                            || c.world_mode()
                            || f.players() != c.opponents().count() + 1
                        {
                            return Err(invalid("invalid free game roster"));
                        }
                        c.free = Some(f);
                    }
                    base.logistics.mailbox = post;
                    let mut histories = histories.into_iter();
                    let mut rates = rates.into_iter();
                    let mut records = activity.into_iter();
                    for (t, l) in std::iter::once((&mut base.topology, &mut base.logistics))
                        .chain(campaign.iter_mut().flat_map(|c| c.rival_states_mut()))
                    {
                        records
                            .next()
                            .ok_or_else(|| invalid("missing road and wildlife records"))?
                            .apply(t, l);
                        if let Some(h) = histories.next() {
                            if !h.valid(l.tick()) {
                                return Err(invalid("invalid economic statistics"));
                            }
                            l.history = h;
                        }
                        if let Some(sample) = rates.next() {
                            l.works.starting_rates = sample;
                            if !l.works.valid_rates() {
                                return Err(invalid("invalid productivity rates"));
                            }
                        }
                    }
                    if records.next().is_some() {
                        return Err(invalid("unexpected player activity"));
                    }
                    base.logistics.field_orders = queue;
                    (base, campaign, interaction)
                } else if version == DISPATCH {
                    let (mut base, campaign, interaction, queue): (Self, _, _, _) =
                        codec().deserialize(payload).map_err(invalid)?;
                    base.logistics.field_orders = queue;
                    (base, campaign, interaction)
                } else {
                    codec().deserialize(payload).map_err(invalid)?
                };
            base.campaign = session;
            if !base.logistics.restore_management(extension.management) {
                return Err(invalid("invalid depot or production settings"));
            }
            if let Some(c) = &mut base.campaign {
                c.alarms = extension.alarms;
            } else if extension.alarms != Default::default() {
                return Err(invalid("defense alarm outside a campaign"));
            }
            base.logistics.field = extension.field;
            if base.campaign.is_some() && extension.posts != Default::default() {
                return Err(invalid("duplicate occupation roster"));
            }
            base.logistics.local_posts = extension.posts;
            base.logistics.lost = extension.lost;
            base
        } else if version == PENDING_ROAD {
            let (mut base, session): (Self, Option<Box<Campaign>>) =
                codec().deserialize(payload).map_err(invalid)?;
            base.campaign = session;
            base
        } else if version == CAMPAIGN {
            let (mut base, session): (Self, Box<Campaign>) =
                codec().deserialize(payload).map_err(invalid)?;
            base.campaign = Some(session);
            base
        } else {
            codec().deserialize(payload).map_err(invalid)?
        };
        for (i, l) in std::iter::once(&mut snapshot.logistics)
            .chain(
                snapshot
                    .campaign
                    .iter_mut()
                    .flat_map(|c| c.rival_states_mut().map(|(_, l)| l)),
            )
            .enumerate()
        {
            if i >= 7 {
                return Err(invalid("too many player records"));
            }
            l.evacuation.hq_lost = destroyed & (1 << i) != 0;
            l.evacuation.searched = i == 0 && searched == 1;
        }
        check_map(&snapshot.map)?;
        // Ordered maps must not hide duplicate keys or noncanonical entries.
        if let Some((orders, targets)) = orders {
            let mut previous = None;
            for (side, f, places) in targets {
                if previous >= Some((side, f)) {
                    return Err(invalid("unordered academy targets"));
                }
                previous = Some((side, f));
                let l = std::iter::once(&mut snapshot.logistics)
                    .chain(
                        snapshot
                            .campaign
                            .iter_mut()
                            .flat_map(|c| c.rival_states_mut().map(|(_, l)| l)),
                    )
                    .nth(usize::from(side))
                    .ok_or_else(|| invalid("invalid academy owner"))?;
                l.works.academy_targets.insert(f, places);
            }
            let mut sides = snapshot
                .campaign
                .iter_mut()
                .flat_map(|c| c.rival_states_mut());
            for value in orders {
                let (_, l) = sides
                    .next()
                    .ok_or_else(|| invalid("extra military orders"))?;
                if value != value.computer_orders() || !l.restore_management(value) {
                    return Err(invalid("invalid military orders"));
                }
            }
            if sides.next().is_some() {
                return Err(invalid("missing military orders"));
            }
        }
        if let Some(records) = surveys {
            let session = snapshot
                .campaign
                .as_mut()
                .ok_or_else(|| invalid("surveys without campaign"))?;
            if records.rivals.len() != session.opponents().count() {
                return Err(invalid("wrong number of survey records"));
            }
            snapshot.logistics.prospect = records.home;
            for ((_, l), saved) in session.rival_states_mut().zip(records.rivals) {
                l.field = saved.field;
                l.field_orders = saved.queue;
                l.prospect = saved.prospect;
            }
        }
        if let Some(records) = siege {
            let session = snapshot
                .campaign
                .as_mut()
                .ok_or_else(|| invalid("siege without campaign"))?;
            session.siege = records;
        }
        let extended = maritime.is_some();
        if let Some((records, trade)) = maritime {
            let session = snapshot
                .campaign
                .as_mut()
                .ok_or_else(|| invalid("maritime state without campaign"))?;
            session.restore_maritime(records);
            session.restore_trade(trade);
        }
        if let Some(field) = defense {
            snapshot
                .campaign
                .as_mut()
                .ok_or_else(|| invalid("field defense without campaign"))?
                .restore_field_defense(field);
        }
        if broken != 0 {
            let session = snapshot
                .campaign
                .as_mut()
                .filter(|c| !c.is_free())
                .ok_or_else(|| invalid("treaty record outside campaign"))?;
            session.broken_links = broken;
        }
        if let Some(records) = offensives {
            snapshot
                .campaign
                .as_mut()
                .ok_or_else(|| invalid("offensive history outside campaign"))?
                .offensives = records;
        }
        if let Some(native) = native {
            snapshot
                .campaign
                .as_mut()
                .filter(|c| !c.is_free() && !c.world_mode() && c.chapter() != 0)
                .ok_or_else(|| invalid("native mission outside campaign"))?
                .native = Some(native);
        } else if snapshot.logistics.mailbox.letters.iter().any(|m| {
            matches!(
                m.notice,
                crate::logistics::mail::Notice::Receipt(_)
                    | crate::logistics::mail::Notice::Victory
            )
        }) {
            return Err(invalid("native mail outside campaign"));
        }
        if snapshot.encode_version(extended)? != bytes {
            return Err(invalid("noncanonical save records"));
        }
        if !extended {
            if let Some(session) = &mut snapshot.campaign {
                session.migrate_maritime();
            }
        }
        Ok(snapshot)
    }

    pub fn read(path: &Path) -> io::Result<Self> {
        // Do not block on a FIFO placed in a slot directory.
        if !fs::metadata(path)?.is_file() {
            return Err(invalid("expected a regular save file"));
        }
        let file = File::open(path)?;
        if !file.metadata()?.is_file() {
            return Err(invalid("expected a regular save file"));
        }
        let mut data = Vec::new();
        file.take((LIMIT + HEADER + 1) as u64)
            .read_to_end(&mut data)?;
        Self::decode(&data)
    }

    /// Build a separate candidate using the immutable inputs of a fresh
    /// or currently running settlement. The caller swaps only on success.
    pub fn resume<'a>(mut self, base: &Replay<'a>) -> io::Result<Replay<'a>> {
        if self.native_key().is_some()
            && (self.scenario != Scenario::Settlement
                || base.campaign().and_then(|c| c.native_key()) != self.native_key()
                || base
                    .campaign()
                    .is_none_or(|c| c.native_map() != Some(&self.map)))
        {
            return Err(invalid("native campaign identity or map mismatch"));
        }
        let original = base
            .logistics()
            .ok_or_else(|| invalid("load requires a settlement"))?;
        // Recreate only the former startup filters. The kind-zero repair
        // is specific to Roman IV. All other fingerprints still apply.
        let legacy_animals = self.landscape != landscape(base.world(), false);
        if legacy_animals
            && (self.landscape != landscape(base.world(), true)
                || (self.mission() != Some((false, 4))
                    && base.world().animals.iter().any(|&(_, kind)| kind == 0)))
        {
            return Err(invalid(format!(
                "map mismatch, open {} or use --load",
                self.map
            )));
        }
        if self.installation
            != installation(
                base,
                original,
                has_activity(&self.topology, &self.logistics, self.campaign.as_deref()),
            )?
        {
            return Err(invalid("incompatible installation or simulation rules"));
        }
        let tick = self.tick();
        if tick > i64::MAX as u64
            || u64::from(self.sim.frame()) != (tick + 1) % u64::from(super::super::FRAME_PERIOD)
            || self.pending.keys().any(|stamp| stamp.tick <= tick)
        {
            return Err(invalid("invalid simulation phase or command time"));
        }
        if !self.water_service() {
            // Leave the decoded file byte-stable for slot metadata validation.
            // Only a live continuation should acquire new staffing orders.
            self.logistics.restore_water_orders(&self.topology);
            if let Some(session) = &mut self.campaign {
                for (t, l) in session.rival_states_mut() {
                    l.restore_water_orders(t);
                }
            }
        }
        let mut network = Network {
            base: base.network.base,
            state: self.topology,
        };
        let players = base
            .campaign()
            .map_or(1, |s| s.opponents().count() as u8 + 1);
        network.validate_for(0, players).map_err(invalid)?;
        self.logistics
            .rebind(original, base.world(), legacy_animals)
            .map_err(invalid)?;
        self.logistics.validate(&network, tick).map_err(invalid)?;
        self.logistics.restore_freight(&network);
        if !self
            .logistics
            .local_posts
            .valid_local(base.world(), &self.logistics)
        {
            return Err(invalid("invalid local occupation roster"));
        }
        match (&mut self.campaign, base.campaign()) {
            (Some(c), Some(initial)) => c
                .rebind(
                    initial,
                    &mut network,
                    &mut self.logistics,
                    tick,
                    legacy_animals,
                )
                .map_err(invalid)?,
            (None, None) => {}
            _ => return Err(invalid("campaign mismatch, use --load")),
        }
        Ok(Replay {
            campaign: self.campaign,
            sim: self.sim,
            pending: self.pending,
            network,
            logistics: Some(self.logistics),
        })
    }

    /// The caller supplies the installation root so even an accidentally
    /// redirected save directory cannot overwrite original files.
    pub fn write(&self, path: &Path, installation: &Path) -> io::Result<u32> {
        let data = self.encode()?;
        let crc = u32::from_le_bytes(data[14..18].try_into().unwrap());
        replace(path, installation, |out| out.write_all(&data))?;
        Ok(crc)
    }
}

/// Keep both native progress and save slots outside the installation.
pub fn state_directory(parent: &Path, installation: &Path) -> io::Result<std::path::PathBuf> {
    let root = installation.canonicalize()?;
    if parent
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(invalid("ambiguous save directory"));
    }
    let parent = std::path::absolute(parent)?;
    let mut existing = parent.as_path();
    while !existing.try_exists()? {
        existing = existing
            .parent()
            .ok_or_else(|| invalid("invalid save directory"))?;
    }
    if existing.canonicalize()?.starts_with(&root) {
        return Err(invalid("refusing a save inside the game installation"));
    }
    fs::create_dir_all(&parent)?;
    let dir = parent.canonicalize()?;
    if dir.starts_with(root) {
        return Err(invalid("refusing a save inside the game installation"));
    }
    Ok(dir)
}

fn replace(
    path: &Path,
    installation: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let name = path
        .file_name()
        .ok_or_else(|| invalid("missing save filename"))?;
    if path.extension() != Some("s2rs".as_ref()) {
        return Err(invalid("expected .s2rs filename"));
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let dir = state_directory(parent, installation)?;
    let target = dir.join(name);
    let (tmp, mut file) = loop {
        let tmp = dir.join(format!(
            ".save-{}-{}.tmp",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)
        {
            Ok(f) => break (tmp, f),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let result = write(&mut file)
        .and_then(|_| file.sync_all())
        .and_then(|_| fs::rename(&tmp, target));
    if let Err(e) = result {
        let _ = fs::remove_file(tmp);
        return Err(e);
    }
    File::open(dir)?.sync_all()
}

/// Owning candidate for a host that must keep another, borrowed world live
/// until validation succeeds. Moving this package cannot separate a replay
/// from the exact world and rules against which it passed resume().
pub struct Prepared {
    world: World,
    rules: WorldRules,
    state: Option<Restored>,
}

struct Restored {
    campaign: Option<Box<Campaign>>,
    logistics: Option<Logistics>,
    topology: Topology,
    sim: Simulation,
    pending: BTreeMap<Stamp, Command>,
}

impl Prepared {
    pub fn new<E>(
        snapshot: Save,
        mut map: crate::assets::Map,
        rules: &WorldRules,
        start: impl for<'a> FnOnce(&'a mut crate::assets::Map, &'a WorldRules) -> Result<Replay<'a>, E>,
    ) -> Result<Self, E>
    where
        E: From<io::Error>,
    {
        let mut base = start(&mut map, rules)?;
        base.initialize_reserve();
        let replay = snapshot.resume(&base)?;
        let state = Restored {
            campaign: replay.campaign,
            logistics: replay.logistics,
            topology: replay.network.state,
            sim: replay.sim,
            pending: replay.pending,
        };
        Ok(Self {
            world: map.world,
            rules: rules.clone(),
            state: Some(state),
        })
    }
    pub fn take(&mut self) -> Option<Replay<'_>> {
        let state = self.state.take()?;
        Some(Replay {
            campaign: state.campaign,
            logistics: state.logistics,
            sim: state.sim,
            pending: state.pending,
            network: Network {
                base: Queries::new(&self.world, &self.rules),
                state: state.topology,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::Scripts,
        logistics::{Inventory, Priorities},
        world::Ground,
    };

    fn stock() -> GoldStart {
        GoldStart {
            inventory: Inventory::default(),
            speeds: [[10; 4]; 3],
            scripts: Scripts::fixture().into(),
            priorities: Priorities::new([10; 12], [80; 32], [0; 31]),
        }
    }

    fn base<'a>(w: &'a mut World, r: &'a WorldRules) -> Replay<'a> {
        Replay::with_hq(w, r, Node { x: 16, y: 16 }, stock(), 1234).unwrap()
    }

    #[test]
    fn saving_only_expires_reminders_on_success_even_between_ticks() {
        let mut world = World::new(32, 32).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let mut run = base(&mut world, &rules);
        let l = run.logistics.as_mut().unwrap();
        l.mailbox = crate::logistics::mail::Mailbox::fixture(l.depot().position);
        let other = l.mailbox.clone();
        let warning = |hour| Command::Manage(Manage::RemindSave { hour });
        for (sequence, hour) in [false, true].into_iter().enumerate() {
            run.schedule(
                Stamp {
                    tick: 1,
                    sequence: sequence as u32,
                },
                warning(hour),
            )
            .unwrap();
        }
        run.step();
        let due = Stamp {
            tick: 2,
            sequence: u32::MAX - 1,
        };
        run.schedule(due, warning(false)).unwrap();
        let read = Stamp {
            tick: 2,
            sequence: 0,
        };
        run.schedule(read, Command::Manage(Manage::ReadMail(other.serial())))
            .unwrap();
        let before = run.checkpoint();
        let map = "test.wld";
        let mode = Scenario::Settlement;
        let result: io::Result<()> =
            run.save_slot(map, mode, |_, _| Err(io::Error::other("write failed")));
        assert!(result.is_err() && run.checkpoint() == before);
        let retained = run.logistics().unwrap().mailbox();
        assert_eq!(retained.letters.len(), other.letters.len() + 2);
        let last = retained.serial();
        let bytes = run.save_slot(map, mode, |s, _| s.encode()).unwrap();
        let mail = run.logistics().unwrap().mailbox();
        assert_eq!(mail.letters, other.letters);
        assert_eq!(mail.serial(), last);
        assert!(run.scheduled(read) && !run.scheduled(due));
        let mut loaded = Save::decode(&bytes).unwrap().resume(&run).unwrap();
        assert!(loaded.checkpoint() == run.checkpoint());
        assert_eq!(run.step(), loaded.step());
        assert_eq!(loaded.logistics().unwrap().mailbox().letters, other.letters);
    }

    #[test]
    fn productivity_history_is_kept_separately_for_each_settlement() {
        use crate::{
            assets::{mission::Start, Mission},
            logistics::BuildingKind,
        };
        let mut world = World::new(64, 48).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let spec = Mission {
            chapter: 1,
            world_map: "synthetic".into(),
            enabled: u32::MAX,
            actors: [12, 34]
                .map(|x| Start {
                    hq: Some(Node { x, y: 14 }),
                    ..Default::default()
                })
                .to_vec(),
            ..Default::default()
        };
        let mut run = Replay::mission(&mut world, &rules, spec, stock(), 1234).unwrap();
        let (_, opponent) = run
            .campaign
            .as_mut()
            .unwrap()
            .rival_states_mut()
            .next()
            .unwrap();
        opponent.works.starting_rates[BuildingKind::Mill as usize] = 88;
        let bytes = Save::capture(&run, "test.wld", Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        assert_eq!(&bytes[8..10], &MANAGEMENT.to_le_bytes());
        let restored = Save::decode(&bytes).unwrap().resume(&run).unwrap();
        assert_eq!(restored.checkpoint(), run.checkpoint());
    }

    #[test]
    fn history_from_a_later_checkpoint_cannot_precede_its_first_boundary() {
        let mut world = World::new(32, 32).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let mut run = base(&mut world, &rules);
        let mut early = Save::capture(&run, "test.wld", Scenario::Settlement).unwrap();
        for _ in 0..179 {
            run.step();
        }
        let now = Save::capture(&run, "test.wld", Scenario::Settlement).unwrap();
        let bytes = now.encode().unwrap();
        assert_eq!(&bytes[8..10], &OVERVIEW.to_le_bytes());
        assert_eq!(
            Save::decode(&bytes)
                .unwrap()
                .resume(&run)
                .unwrap()
                .checkpoint(),
            run.checkpoint()
        );
        early.logistics.history = now.logistics.history;
        let err = Save::decode(&early.encode().unwrap())
            .err()
            .expect("future observations");
        assert_eq!(err.to_string(), "invalid economic statistics");
    }

    #[test]
    fn menu_maps_retain_component_and_extension_checks() {
        for name in ["WORLDS/demo.SWD", "DATA/MAPS4/test.wld"] {
            assert!(check_map(name).is_ok())
        }
        for name in [
            "../demo.swd",
            "/tmp/demo.SWD",
            "WORLDS/../demo.swd",
            "WORLDS/demo.swd.exe",
        ] {
            assert!(check_map(name).is_err())
        }
    }

    #[test]
    fn reject_corruption_incompatible_inputs_and_noncanonical_time() {
        let mut world = World::new(32, 32).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let mut run = base(&mut world, &rules);
        run.step();
        let before = run.checkpoint();
        let save = Save::capture(&run, "MAPS/test.WLD", Scenario::Settlement).unwrap();
        let bytes = save.encode().unwrap();
        assert_eq!(&bytes[..10], b"S2RSAVE\0\x01\0");
        for end in 0..bytes.len() {
            assert!(Save::decode(&bytes[..end]).is_err());
        }
        for i in [0, 8, 10, 14, HEADER, bytes.len() - 1] {
            let mut bad = bytes.clone();
            bad[i] ^= 1;
            assert!(Save::decode(&bad).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(Save::decode(&trailing).is_err());
        for case in 0..6 {
            let mut bad = Save::decode(&bytes).unwrap();
            match case {
                0 => bad.sim.frame = 0,
                1 => {
                    bad.pending.insert(
                        Stamp {
                            tick: 1,
                            sequence: 1,
                        },
                        Command::DrawForTest,
                    );
                }
                2 => bad.installation ^= 1,
                3 => bad.landscape ^= 1,
                4 => {
                    bad.topology.claims.insert(Node { x: 99, y: 3 }, 0);
                }
                _ => bad.map = "../outside.wld".into(),
            };
            // Valid checksum, invalid state. No partially installed data.
            assert!(Save::decode(&bad.encode().unwrap())
                .and_then(|s| s.resume(&run))
                .is_err());
            assert_eq!(before, run.checkpoint());
        }
        let mut other = World::new(32, 32).unwrap();
        other.plane_mut(Layer::Height)[0] = 9;
        let different = base(&mut other, &rules);
        assert!(save.resume(&different).is_err());
    }

    #[test]
    fn replacement_is_atomic_copyable_and_keeps_the_installation_read_only() {
        let dir = std::env::temp_dir().join(format!(
            "coloniae-native-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let root = dir.join("game");
        fs::create_dir(&root).unwrap();
        let file = dir.join("state/slot.s2rs");
        let mut world = World::new(32, 32).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let mut run = base(&mut world, &rules);
        for tick in 0..15 {
            let s = Save::capture(&run, "map.wld", Scenario::Settlement).unwrap();
            s.write(&file, &root).unwrap();
            let failure = replace(&file, &root, |out| {
                out.write_all(b"partial")?;
                Err(io::Error::other("simulated failure"))
            });
            assert!(failure.is_err());
            assert_eq!(Save::read(&file).unwrap().tick(), tick);
            assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
            run.step();
        }
        assert!(Save::read(&dir).is_err());
        let copy = dir.join("copy.s2rs");
        fs::copy(&file, &copy).unwrap();
        fs::remove_file(file).unwrap();
        let s = Save::read(&copy).unwrap();
        std::os::unix::fs::symlink(&root, dir.join("alias")).unwrap();
        assert!(s.write(&dir.join("alias/sub/slot.s2rs"), &root).is_err());
        assert_eq!(fs::read_dir(root).unwrap().count(), 0);
        let mut loaded = s.resume(&run).unwrap();
        loaded.step();
        assert_eq!(run.checkpoint(), loaded.checkpoint());
        fs::remove_dir_all(&dir).unwrap();
    }
}
