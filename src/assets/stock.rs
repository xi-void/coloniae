//! Read the stock records and movement rates from the supplied edition.
//! Keep the executable outside the build and never execute it.
use super::{invalid, Reader, Result};
use crate::logistics::{BuildingKind, GoldStart, Inventory, Material, Priorities, Stock};
use crate::world::WorldRules;
use std::path::Path;

impl GoldStart {
    pub fn load(root: &Path, stock: Stock) -> Result<Self> {
        let exe = super::records(root)?;
        WorldRules::parse(&exe)?;
        let mut r = Reader(&exe[0x1caf6a..]);
        let mut inventory = Inventory::default();
        let mut used = std::collections::BTreeSet::new();
        let scale = match stock {
            Stock::Low => 1,
            Stock::Normal => 2,
            Stock::High => 4,
        };
        for _ in 0..39 {
            let category = r.word()?;
            let code = r.word()? as usize;
            let number = r
                .word()?
                .checked_mul(scale)
                .filter(|n| *n <= 255)
                .ok_or_else(|| invalid("invalid HQ stock count"))?;
            let entries: &mut [u16] = match category {
                0 => &mut inventory.wares,
                1 => &mut inventory.workers,
                _ => return Err(invalid("unknown HQ stock category")),
            };
            if !used.insert((category, code)) {
                return Err(invalid("duplicate HQ stock entry"));
            }
            *entries
                .get_mut(code)
                .ok_or_else(|| invalid("invalid HQ stock id"))? = number;
        }
        r.tag(u16::MAX)?;
        let mut speeds = [[0; 4]; 3];
        let mut table = Reader(&exe[0x1cb288..]);
        for row in &mut speeds {
            row.copy_from_slice(table.take(4)?);
            if row.iter().any(|v| !(1..=31).contains(v)) {
                return Err(invalid("invalid slope speed"));
            }
        }
        validate_industries(&exe)?;
        let tools = exe[0x1cb30f..0x1cb31b].try_into().unwrap();
        let base = exe[0x1cb329..0x1cb349].try_into().unwrap();
        // orderInit indexes the group byte of each packed WARECARRY.
        let order = &exe[0x1cb31b..0x1cb329];
        let mut rank = [0; 31];
        for (i, item) in rank.iter_mut().enumerate() {
            let group = exe[0x1cb4b8 + 5 * i + 4];
            *item = *order
                .get(group as usize)
                .filter(|&&r| usize::from(r) < order.len())
                .ok_or_else(|| invalid("invalid Gold transport priority"))?;
        }
        let priorities = Priorities::new(tools, base, rank);
        if priorities
            .tools
            .iter()
            .chain(&priorities.base)
            .any(|&v| v > 100)
        {
            return Err(invalid("invalid Gold production priority"));
        }
        let scripts = super::Scripts::load(root, &exe)?.into();
        Ok(Self {
            priorities,
            inventory,
            speeds,
            scripts,
        })
    }
}

// The executable was already checked by WorldRules. Compare each supported
// contract with the packed 27-byte BLDTYPE and 8-byte Roman jobInfo record.
fn validate_industries(exe: &[u8]) -> Result<()> {
    for k in BuildingKind::ALL
        .into_iter()
        .filter(|&k| k != BuildingKind::Academy)
    {
        let i = 0x1cb60c + 27 * k as usize;
        let row = exe
            .get(i..i + 27)
            .ok_or_else(|| invalid("missing building rule"))?;
        let size = match k.size() {
            crate::world::Size::Small => 1,
            crate::world::Size::Medium => 2,
            crate::world::Size::Mine => 3,
            _ => 4,
        };
        let j = 0x1cb96c + k.job() as usize * 8;
        let job = if k.store() { 255 } else { k.job() as u8 };
        if row[3] != job
            || row[0]
                != if k.store() {
                    2
                } else if k.garrison() > 0 {
                    3
                } else {
                    1
                }
            || row[18] != k.radius()
            || row[19] != k.sight()
            || row[21]
                != if k == BuildingKind::Lookout {
                    1
                } else {
                    k.garrison()
                }
            || row[7] != k.steps()
            || row[16] != k.cost(Material::Board)
            || row[17] != k.cost(Material::Stone)
            || row[22] != size
            || k.output().is_some_and(|m| row[4] != m as u8)
            || (!k.store()
                && exe.get(j + 3).copied() != Some(k.job().tool().map_or(255, |m| m as u8)))
        {
            return Err(invalid(format!("unsupported Gold rules for {k:?}")));
        }
        for i in 0..4 {
            match k.inputs().get(i) {
                Some(&m) if row[8 + i] == m as u8 && row[12 + i] == k.capacity(m) => {}
                None if row[8 + i] == 255 => {}
                _ => return Err(invalid(format!("unsupported {k:?} inputs"))),
            }
        }
    }
    Ok(())
}
