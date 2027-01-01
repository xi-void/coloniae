use super::*;
use crate::{
    assets::native::Event,
    sim::replay::{
        save::{Save, Scenario},
        Command, Replay, Stamp,
    },
};

fn event(when: Condition, lane: Lane, victory: bool) -> Event {
    Event {
        lane,
        when,
        victory,
        reward: None,
        receipt: None,
        title: b"Journal".to_vec(),
        pages: vec![b"An island".to_vec()],
    }
}

fn scenario(events: Vec<Event>, check: impl FnOnce(&mut Network, &mut Logistics, &mut Campaign)) {
    super::super::tests::synthetic(|n, l, c| {
        let story = Story {
            key: Key {
                campaign: "islands".into(),
                mission: "south".into(),
            },
            goal: b"Land".to_vec(),
            victory_message: b"Done".to_vec(),
            names: vec![],
            events,
        };
        c.native = Some(NativeState::new(&story));
        c.world_mode = false;
        let spec = Arc::make_mut(&mut c.spec);
        spec.world_map = "south.wld".into();
        spec.native = Some(story);
        check(n, l, c)
    });
}

fn restore<'a>(run: &Replay<'a>) -> Replay<'a> {
    let save = Save::capture(run, "south.wld", Scenario::Settlement).unwrap();
    let bytes = save.encode().unwrap();
    assert_eq!(&bytes[8..10], &22u16.to_le_bytes());
    let snapshot = Save::decode(&bytes).unwrap();
    assert_eq!(snapshot.encode().unwrap(), bytes);
    let restored = snapshot.resume(run).unwrap();
    assert_eq!(restored.checkpoint(), run.checkpoint());
    restored
}

#[test]
fn native_campaign_queue_reward_debt_pages_and_terminal_resume() {
    use Condition::*;
    use Lane::*;
    let mut early = event(Occupied(Node { x: 12, y: 14 }), Diary, false);
    let mut goods = [0; 31];
    goods[Material::Board as usize] = 3;
    goods[Material::Fish as usize] = 5;
    early.reward = Some(goods);
    early.receipt = Some(b"Arrived".to_vec());
    early.pages.push(b"More".to_vec());
    scenario(
        vec![
            event(Elapsed(20), Diary, false),
            early,
            event(Elapsed(200), Diary, false),
            event(Elapsed(51), Diary, true),
            event(Elapsed(2), Side, false),
            event(Elapsed(1), Side, false),
            event(Elapsed(52), Side, false),
        ],
        |n, l, c| {
            l.depot.stock.wares[Material::Fish as usize] = u16::MAX;
            c.advance_native(n, l, 0);
            assert!(c.diary().is_none());
            assert_eq!(l.depot.stock.boards(), 0);
            assert_eq!(l.mailbox.serial(), 0);
            let mut run = Replay::prepared(Network::from_queries(n.queries()), l.clone(), 1234)
                .with_test_campaign(c.clone());
            let mut resumed = restore(&run);
            for r in [&mut run, &mut resumed] {
                r.settlement_turn(|_, home| home.depot.stock.wares[Material::Fish as usize] = 0);
            }
            let mut dialogs = Vec::new();
            for t in 1..=90 {
                if let Some(id) = run.campaign().unwrap().diary() {
                    dialogs.push(id);
                    for r in [&mut run, &mut resumed] {
                        r.schedule(
                            Stamp {
                                tick: t,
                                sequence: 0,
                            },
                            Command::Campaign(Order::Continue),
                        )
                        .unwrap();
                    }
                }
                assert_eq!(run.step(), resumed.step());
                if [1, 2, 20, 47, 51, 70].contains(&t) {
                    resumed = restore(&resumed);
                }
                assert_eq!(run.checkpoint(), resumed.checkpoint());
            }
            assert_eq!(dialogs, [5, 4, 0, 1, 1, 3]);
            let home = run.logistics().unwrap();
            assert_eq!(home.depot.stock.boards(), 3);
            assert_eq!(home.depot.stock.wares[Material::Fish as usize], 5);
            assert_eq!(home.mailbox.serial(), 2);
            let c = run.campaign().unwrap();
            assert_eq!(c.result(), ResultState::Victory);
            assert_eq!(c.briefing().unwrap().1, b"Done");
            let mut bad = c.clone();
            bad.native.as_mut().unwrap().pending = vec![3, 3];
            assert!(bad.validate_native(home, 90).is_err());
        },
    );
}

#[test]
fn native_campaign_completions_survive_loss_and_enemy_stores_block_victory() {
    use Condition::*;
    use Lane::*;
    scenario(
        vec![
            event(Completed(BuildingKind::Harbor, 2), Diary, false),
            event(Contact, Diary, false),
            event(
                Without {
                    headquarters: true,
                    buildings: vec![BuildingKind::Storehouse, BuildingKind::Harbor],
                },
                Diary,
                true,
            ),
            event(HqLost, Side, false),
        ],
        |n, l, c| {
            let port = Node { x: 12, y: 9 };
            let f = l.found_site(n, 0, port, BuildingKind::Harbor).unwrap();
            for t in [1, 3] {
                l.tick = t;
                let b = l.works.buildings.get_mut(&f).unwrap();
                b.stage = Stage::Construction;
                for m in [Material::Board, Material::Stone] {
                    b.built[m as usize] = b.cost(m);
                }
                assert!(l.build_step(f));
                c.record_completions(l, t);
                c.advance_native(n, l, t);
                assert_eq!(c.diary().is_some(), t == 3);
            }
            let enemy = &mut c.rivals[0];
            let hq = enemy.economy.depot.position;
            l.works.revealed.insert(hq);
            c.borders(n, l);
            c.advance_native(n, l, 4);
            assert!(c.native.as_ref().unwrap().reached.contains(&1));
            let other = &mut c.rivals[0].economy;
            other.evacuation.hq_lost = true;
            other
                .works
                .buildings
                .insert(f, l.works.buildings[&f].clone());
            c.advance_native(n, l, 5);
            assert!(c.native.as_ref().unwrap().reached.contains(&3));
            assert_eq!(c.result(), ResultState::Playing);
            c.rivals[0]
                .economy
                .works
                .buildings
                .get_mut(&f)
                .unwrap()
                .stage = Stage::Construction;
            let mut lost = c.clone();
            lost.defeated = 1;
            lost.advance_native(n, l, 6);
            assert_eq!(lost.result(), ResultState::Defeat);
            c.advance_native(n, l, 6);
            assert_eq!(c.result(), ResultState::Victory);
        },
    );
}

#[test]
#[ignore = "requires German Gold and the external v1 Die Schuhe campaign"]
fn native_campaign_external_reference_conditions_and_receipts() {
    use crate::assets::Map;
    use Material::*;
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let key = Key {
        campaign: "tyrannus".into(),
        mission: "die_schuhe".into(),
    };
    let spec = key.load(&root).unwrap();
    let mut map = Map::load(&key.map_path(&spec.path()).unwrap()).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let (mut n, mut l, mut c) = Campaign::start(
        &mut map.world,
        &rules,
        spec,
        GoldStart::load(&root, Stock::Normal).unwrap(),
    )
    .unwrap();
    assert_eq!(
        c.spec.actors.iter().map(|p| p.cast / 3).collect::<Vec<_>>(),
        [0, 3, 3, 3, 1, 1]
    );
    for i in 1..=5 {
        assert!(!c.allied(0, i));
        for j in 1..=5 {
            assert_eq!(c.allied(i, j), i != j);
        }
    }
    let initial = l.depot.stock.clone();
    assert_eq!(c.diary(), Some(0));
    assert!(c.seen(Node { x: 57, y: 57 }));
    assert_eq!(c.native.as_ref().unwrap().reached.len(), 1);
    c.continue_diary();
    // Feed the normal observer a fast expansion before the first sawmill.
    for (x, y) in [(57, 57), (50, 62), (42, 53), (28, 34), (80, 80), (60, 30)] {
        n.state.claims.insert(Node { x, y }, 0);
    }
    c.advance_native(&n, &mut l, 15);
    assert_eq!(c.diary(), Some(9));
    assert_eq!(l.mailbox.serial(), 2);
    assert_eq!(l.depot.stock.boards(), initial.boards() + 50);
    c.continue_diary();
    for t in 16..=20 {
        let state = c.native.as_mut().unwrap();
        state.completed.insert(BuildingKind::Harbor, t - 15);
        c.advance_native(&n, &mut l, t);
    }
    assert_eq!(l.mailbox.serial(), 4);
    c.contacts |= 1 << 1;
    c.native
        .as_mut()
        .unwrap()
        .completed
        .insert(BuildingKind::Sawmill, 1);
    for r in &mut c.rivals {
        r.economy.evacuation.hq_lost = true;
    }
    c.advance_native(&n, &mut l, 21);
    assert_eq!(c.result(), ResultState::Victory);
    let mut shown = vec![];
    for t in (30..=240).step_by(15) {
        c.advance_native(&n, &mut l, t);
        if let Some(id) = c.diary() {
            shown.push(id);
            while c.diary().is_some() {
                c.continue_diary();
            }
        }
    }
    assert_eq!(shown, [10, 11, 12, 1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(l.mailbox.serial(), 6);
    let mut expected = initial;
    for (m, amount) in [
        (Board, 50),
        (Hammer, 15),
        (Axe, 10),
        (Pickaxe, 10),
        (Bow, 10),
        (Ham, 50),
        (Fish, 20),
        (Beer, 20),
        (Sword, 40),
        (Shield, 40),
    ] {
        expected.wares[m as usize] += amount;
    }
    assert_eq!(l.depot.stock, expected);
}
