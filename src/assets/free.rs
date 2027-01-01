//! Resolve a free-game request using only the supplied Gold installation.
use super::{invalid, mission::Start, Mission, Result};
use crate::{
    logistics::{
        campaign::{ComputerPolicy, FreeConfig},
        GoldStart,
    },
    sim::GameplayRng,
};
use std::{io::Read, path::Path};

pub(super) fn fingerprint_roster(exe: &[u8], digest: &mut crc32fast::Hasher) -> Result<()> {
    digest.update(
        exe.get(0x1c81e0..0x1c8270)
            .ok_or_else(|| invalid("missing Gold roster"))?,
    );
    digest.update(
        exe.get(0x1ce274..0x1ce80c)
            .ok_or_else(|| invalid("missing AI parameters"))?,
    );
    Ok(())
}

pub(crate) fn cast_record(exe: &[u8], id: u8) -> Result<(u8, u8, &str)> {
    let offset = 0x1c81e0 + usize::from(id) * 12;
    let row = exe
        .get(offset..offset + 12)
        .ok_or_else(|| invalid("missing leader"))?;
    let name = std::str::from_utf8(row[2..].split(|&v| v == 0).next().unwrap())
        .map_err(|_| invalid("invalid leader name"))?;
    if id >= 12 || row[0] >= 4 || row[1] >= 4 || !name.starts_with("cast_") {
        return Err(invalid("invalid Gold leader"));
    }
    Ok((row[0], row[1], name))
}

pub(super) fn policy(exe: &[u8], index: u8) -> Result<ComputerPolicy> {
    // Packed AI_PARAMS records. Only the settings used by the native
    // economy and attack scheduler are materialized.
    let start = 0x1ce274 + usize::from(index) * 358;
    let row = exe
        .get(start..start + 358)
        .ok_or_else(|| invalid("missing computer settings"))?;
    let word = |at: usize| u16::from_le_bytes([row[at], row[at + 1]]);
    let percent = |at| {
        u8::try_from(word(at))
            .ok()
            .filter(|&n| n <= 100)
            .ok_or_else(|| invalid("invalid AI setting"))
    };
    let mut items = [[0; 5]; 6];
    for (i, n) in items.iter_mut().flatten().enumerate() {
        *n = percent(40 + 2 * i)?;
    }
    // Water is displayed in a different order than groupInfo.
    items[5].swap(2, 3);
    let mut tools = [0; 12];
    for (i, n) in tools.iter_mut().enumerate() {
        *n = percent(100 + 2 * i)?;
    }
    let mut mood = [0; 7];
    for (i, n) in mood.iter_mut().enumerate() {
        *n = percent(188 + 2 * i)?;
        let step = if (1..=3).contains(&i) { 25 } else { 10 };
        if *n % step != 0 {
            return Err(invalid("invalid AI military step"));
        }
    }
    let attack_tick = word(260);
    let min_attackers = percent(266)?;
    let hq_tick = word(306);
    if attack_tick == 0
        || min_attackers == 0
        || hq_tick == 0
        || word(262) == 0
        || word(264) > 2
        || word(268) == 0
        || word(308) == 0
    {
        return Err(invalid("invalid AI attack settings"));
    }
    Ok(ComputerPolicy {
        items,
        tools,
        mood,
        attack_tick,
        min_attackers,
        attack_tries: word(262),
        min_threat: percent(264)?,
        max_soldiers: percent(268)?,
        attack_chance: percent(270)?,
        strong_chance: percent(272)?,
        own_bonus: word(274),
        values: std::array::from_fn(|i| word(276 + 2 * i)),
        bonus: std::array::from_fn(|i| word(298 + 2 * i) as i16),
        hq_tick,
        hq_min: percent(308)?,
    })
}

#[cfg(test)]
impl Mission {
    pub(crate) fn benchmark_leaders(&mut self, root: &Path) -> Result<Vec<u8>> {
        let exe = super::records(root)?;
        self.actors
            .iter_mut()
            .enumerate()
            .map(|(i, actor)| {
                let (nation, index, _) = cast_record(&exe, actor.cast)?;
                if self.free.is_some() && i == 0 {
                    actor.computer = Some(policy(&exe, index)?);
                }
                Ok(nation)
            })
            .collect()
    }
}

impl FreeConfig {
    /// Validate slots against the original header again on every load.
    /// No map coordinates or player parameters are trusted from the save.
    pub fn mission(&self, root: &Path, map: &str) -> Result<Mission> {
        let file = root.join(map).canonicalize()?;
        if !self.valid() || !file.starts_with(root.canonicalize()?) {
            return Err(invalid("invalid free game request"));
        }
        let mut header = [0; 84];
        std::fs::File::open(file)?.read_exact(&mut header)?;
        let limit = header[35];
        if &header[..10] != b"WORLD_V1.0" || !(1..=7).contains(&limit) || self.active >> limit != 0
        {
            return Err(invalid("unsupported free map roster"));
        }
        let mut starts = Vec::new();
        for i in 0..7 {
            if let Some(at) = Mission::map_start(&header, i)? {
                if starts.contains(&at) {
                    return Err(invalid("duplicate HQ start"));
                }
                starts.push(at);
            }
        }
        if starts.len() < self.players() {
            return Err(invalid("insufficient HQ positions"));
        }
        if let Some(seed) = self.shuffle {
            let mut rng = GameplayRng::new(seed);
            for _ in 0..100 {
                let i = usize::from(rng.draw()) % starts.len();
                let j = usize::from(rng.draw()) % starts.len();
                starts.swap(i, j);
            }
        }
        let exe = super::records(root)?;
        let stock = GoldStart::load(root, self.stock)?.inventory;
        let initial = self.initial();
        let mut digest = crc32fast::Hasher::new();
        digest.update(&header);
        digest.update(&bincode::serialize(&initial).map_err(|_| invalid("invalid free setup"))?);
        fingerprint_roster(&exe, &mut digest)?;
        let mut mission = Mission {
            free: Some(initial),
            enabled: u32::MAX,
            world_map: map.to_owned(),
            fingerprint: digest.finalize(),
            bobs: u8::from(header[34] == 1),
            ..Mission::default()
        };
        let mut nations = Vec::new();
        for ((_, cast), hq) in self.roster().zip(starts) {
            let (nation, index, _) = cast_record(&exe, cast)?;
            let computer = if nations.is_empty() {
                None
            } else {
                Some(policy(&exe, index)?)
            };
            nations.push(nation);
            mission.actors.push(Start {
                hq: Some(hq),
                stock: stock.clone(),
                cast,
                computer,
                ..Start::default()
            });
        }
        for (i, actor) in mission.actors.iter_mut().enumerate() {
            for (j, &nation) in nations.iter().enumerate() {
                if i != j
                    && match self.alliances {
                        1 => i != 0 && j != 0,
                        2 => nations[i] == nation,
                        _ => false,
                    }
                {
                    actor.allies |= 1 << j;
                }
            }
        }
        Ok(mission)
    }
}
