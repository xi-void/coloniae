//! A single pair on an unobstructed approach. The rival can take either role.
use super::*;
use crate::{
    assets::{FlagSprites, Graphics, Workers},
    render::{Camera, Renderer, Resolution},
    sim::{replay::Replay, Pacer, TICK},
};
use std::path::PathBuf;

#[test]
#[ignore = "requires German Gold game files"]
fn consecutive_gate_duels_preserve_checkpoints() {
    let path = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let gfx = Graphics::load(&path, 0).unwrap();
    let flags = FlagSprites::load(&path, 0).unwrap();
    let art = Workers::load(&path, &gfx, &flags).unwrap();
    let size = Resolution::ALL[3];
    for (attacker, field, role) in [
        (0, false, "defender"),
        (1, true, "attacker"),
        (0, true, "interceptor"),
        (1, false, "home_gate"),
    ] {
        super::super::super::tests::synthetic(|net, l, c| {
            Arc::make_mut(&mut c.spec).actors[1].cast = 9;
            let (origin, defender) = if attacker == 1 {
                (c.rivals[0].economy.depot.position, &mut *l)
            } else {
                (l.depot.position, &mut c.rivals[0].economy)
            };
            let target = defender.depot.position;
            defender.depot.stock.workers[Job::Private as usize] = 1;
            if !field {
                defender.initialize_reserve();
                defender.fill_reserve();
            }
            let w = net.base.world;
            let gate = w.neighbour(target, Direction::SouthEast);
            let start = w.neighbour(gate, Direction::West);
            for y in 0..w.height() {
                for x in 0..w.width() {
                    c.domain.seen.insert(Node { x, y });
                }
            }
            c.military.battles.push(Battle {
                target,
                attacker,
                defender: 1 - attacker,
                rank: 0,
                origin,
                march: Journey::new(start, VecDeque::from([gate])),
                attack_hp: 3,
                defense_hp: 0,
                next_attack: true,
            });
            let replay = || {
                Replay::prepared(Network::from_queries(net.queries()), l.clone(), 1234)
                    .with_test_campaign(c.clone())
            };
            let mut run = replay();
            let mut reference = replay();
            let camera = Camera::at_site(w, net, gate).with_resolution(size);
            let mut renderer = Renderer::with_resolution(w, &gfx, size);
            let mut pacer = Pacer::default();
            let mut ready = 0;
            let mut fall = 0;
            let mut out = std::env::var_os("S2_DUEL_FRAMES").map(|dir| {
                let dir = PathBuf::from(dir);
                (
                    std::io::BufWriter::new(
                        std::fs::File::create_new(dir.join(format!("{role}.rgb"))).unwrap(),
                    ),
                    std::fs::File::create_new(dir.join(format!("{role}.log"))).unwrap(),
                )
            });
            for _ in 0..1024 {
                assert_eq!(pacer.advance(TICK), 1);
                assert_eq!(run.step(), reference.step());
                let campaign = run.campaign().unwrap();
                let duel = campaign.combat.duels.get(&target);
                match duel.map(|d| d.pose) {
                    Some(Pose::Ready) => {
                        assert_eq!(duel.unwrap().field, field);
                        ready += 1;
                    }
                    Some(Pose::Fall) => fall += 1,
                    _ => {}
                }
                let pixels = renderer.draw_settlement(camera, 0, &run, &flags, &art);
                if let Some((stream, log)) = &mut out {
                    use std::io::Write;
                    let (x, y) = size.center();
                    let width = size.size().0;
                    for row in y - 64..y + 16 {
                        let left = row as usize * width + x as usize - 80;
                        for pixel in &pixels[left..left + 160] {
                            stream.write_all(&pixel.to_be_bytes()[1..]).unwrap();
                        }
                    }
                    writeln!(
                        log,
                        "{},{:?},{:?}",
                        run.simulation().ticks(),
                        duel,
                        run.simulation()
                    )
                    .unwrap();
                }
                assert_eq!(run.checkpoint(), reference.checkpoint());
                if campaign.armies().is_empty() {
                    break;
                }
            }
            assert_eq!(ready, 8);
            assert_eq!(fall, 12);
            assert!(run.campaign().unwrap().armies().is_empty());
        });
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn paired_uniforms_match_every_nation_rank_side_and_script_tick() {
    let path = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let gfx = Graphics::load(&path, 0).unwrap();
    let flags = FlagSprites::load(&path, 0).unwrap();
    let art = Workers::load(&path, &gfx, &flags).unwrap();
    super::super::super::tests::synthetic(|net, l, c| {
        let w = net.base.world;
        let at = Node { x: 24, y: 30 };
        let target = w.neighbour(at, Direction::NorthWest);
        c.domain.seen.extend([at, target]);
        let mut renderer = Renderer::with_resolution(w, &gfx, Resolution::VGA);
        for nation in 0..4 {
            // Include a Roman rival facing a non-Roman human, so resolving
            // against the preselected home art also fails this test.
            let home = (nation + 1) % 4;
            let cast = &mut Arc::make_mut(&mut c.spec).actors;
            cast[0].cast = 3 * home as u8;
            cast[1].cast = 3 * nation as u8 + 1;
            for rank in 0..5 {
                for right in [true, false] {
                    let rival = u8::from(right);
                    let other = 4 - rank;
                    c.military.battles = vec![Battle {
                        target,
                        attacker: 1 - rival,
                        defender: rival,
                        rank: if right { other } else { rank },
                        origin: l.depot.position,
                        march: Journey::new(at, VecDeque::new()),
                        attack_hp: 3,
                        defense_hp: 3,
                        next_attack: right,
                    }];
                    for pose in [
                        Pose::Emerge,
                        Pose::Enter,
                        Pose::Return,
                        Pose::Ready,
                        Pose::Hit,
                        Pose::Parry,
                        Pose::Miss(false),
                        Pose::Miss(true),
                        Pose::Fall,
                    ] {
                        for elapsed in 0..pose.duration() {
                            c.combat.duels.insert(
                                target,
                                Duel {
                                    rank: if right { rank } else { other },
                                    field: false,
                                    pose,
                                    elapsed,
                                },
                            );
                            let run = Replay::prepared(
                                Network::from_queries(net.queries()),
                                l.clone(),
                                1234,
                            )
                            .with_test_campaign(c.clone());
                            let mut pair = [
                                (
                                    nation,
                                    Fighter {
                                        owner: 1,
                                        rank,
                                        enemy: other,
                                        right,
                                        pose,
                                        frame: elapsed,
                                    },
                                ),
                                (
                                    home,
                                    Fighter {
                                        owner: 0,
                                        rank: other,
                                        enemy: rank,
                                        right: !right,
                                        pose: match pose {
                                            Pose::Emerge | Pose::Enter | Pose::Return => pose,
                                            Pose::Ready | Pose::Fall => Pose::Ready,
                                            _ => Pose::Strike,
                                        },
                                        frame: if pose == Pose::Fall { 7 } else { elapsed },
                                    },
                                ),
                            ];
                            if right {
                                pair.reverse()
                            }
                            renderer.assert_duel_frame(&run, &flags, &art, at, pair);
                        }
                    }
                }
            }
        }
    });
}
