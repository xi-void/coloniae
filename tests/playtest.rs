//! Run once per platform on the same Gold data. Exchange the checkpoint in a
//! disposable directory and compare the printed checksum after continuation.
use coloniae::{
    assets::Map,
    logistics::{GoldStart, Stock},
    sim::replay::{
        save::{Save, Scenario},
        Replay,
    },
    world::WorldRules,
};
use std::{env, fs, path::PathBuf};

#[test]
#[ignore = "requires Gold and a disposable S2_PLAYTEST_DIR"]
fn portable_playtest_checkpoint() {
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let dir = PathBuf::from(env::var_os("S2_PLAYTEST_DIR").unwrap());
    let path = dir.join("Grüße aus Rom.s2rs");
    let name = "DATA/MAPS/MISS200.WLD";
    let rules = WorldRules::load(&root).unwrap();
    let mut map = Map::load(&root.join(name)).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut live =
        Replay::with_hq(&mut map.world, &rules, map.start.unwrap(), stock, 1234).unwrap();
    live.initialize_reserve();
    for _ in 0..48 {
        live.step();
    }
    let capture = |r: &Replay<'_>| Save::capture(r, name, Scenario::Settlement).unwrap();
    if !path.try_exists().unwrap() {
        capture(&live).write(&path, &root).unwrap();
    }
    assert_eq!(fs::read(&path).unwrap(), capture(&live).encode().unwrap());
    let mut resumed = Save::read(&path).unwrap().resume(&live).unwrap();
    for _ in 0..128 {
        assert_eq!(live.step(), resumed.step());
    }
    let bytes = capture(&live).encode().unwrap();
    assert_eq!(bytes, capture(&resumed).encode().unwrap());
    assert!(live.checkpoint() == resumed.checkpoint());
    println!("tick 176 archive CRC32 {:08x}", crc32fast::hash(&bytes));
}
