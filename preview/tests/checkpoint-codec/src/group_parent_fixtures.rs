// Test-only generation of real full-health group snapshots.
// Set GROUP_PARENT_FIXTURE_DIR to export exact JSON files for the parent
// validator. Otherwise runs the same native contact assertions without I/O.
use crate::duel::{
    clamp_arena,
    group_core::{
        ConfiguredGroupEntry, EnemyKind, EnemyPose, GroupTraining, ScaledGroupEntry,
        StandardGroupEntry,
    },
    FighterClass, Keys, PlayerLoadout, Weapon,
};
use std::path::PathBuf;

type Point = [f32; 2];
fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}
fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}
fn mul(a: Point, s: f32) -> Point {
    [a[0] * s, a[1] * s]
}
fn length(a: Point) -> f32 {
    a[0].hypot(a[1])
}
fn unit(a: Point) -> Point {
    let len = length(a);
    if len > 0.0001 && len.is_finite() {
        mul(a, 1.0 / len)
    } else {
        [0., 0.]
    }
}

fn standard(class: FighterClass) -> GroupTraining {
    match class {
        FighterClass::Archer => GroupTraining::archer_core(),
        FighterClass::Mage => GroupTraining::mage_core(),
        _ => GroupTraining::with_class(class).unwrap(),
    }
}

fn dump(
    dir: &Option<PathBuf>,
    name: &str,
    group: &GroupTraining,
    class: FighterClass,
    armored: bool,
) {
    let raw = group.encode_dev_checkpoint(class, armored).unwrap();
    let restored = GroupTraining::decode_dev_checkpoint(&raw, class, armored).unwrap();
    assert_eq!(restored.encode_dev_checkpoint(class, armored).unwrap(), raw);
    for wrong in [
        FighterClass::Samurai,
        FighterClass::Barbarian,
        FighterClass::Archer,
        FighterClass::Mage,
    ] {
        if wrong != class {
            assert!(GroupTraining::decode_dev_checkpoint(&raw, wrong, armored).is_none());
        }
    }

    if let Some(dir) = dir {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join(format!("{name}.json")), raw).unwrap();
    }
}

#[test]
fn parent_fixtures_from_full_health_group_contacts() {
    let dir = std::env::var_os("GROUP_PARENT_FIXTURE_DIR").map(PathBuf::from);
    for class in [
        FighterClass::Samurai,
        FighterClass::Barbarian,
        FighterClass::Archer,
        FighterClass::Mage,
    ] {
        dump(
            &dir,
            &format!("initial-{class:?}"),
            &standard(class),
            class,
            false,
        );
    }

    // Actual movement from spawn and one E guard break. No state writes.
    let mut shield = GroupTraining::armored_dev_core();
    dump(
        &dir,
        "initial-armored",
        &shield,
        FighterClass::Samurai,
        true,
    );
    let mut pressed = false;
    let mut broke = false;
    for _ in 0..96 {
        let delta = sub(
            shield.enemies()[0].position,
            shield.player().player_location,
        );
        let d = length(delta);
        let aim = unit(delta);
        let walk = if d > 1.3 && !pressed { aim } else { [0., 0.] };
        let keys = if !pressed && walk == [0., 0.] {
            pressed = true;
            Keys {
                heavy: true,
                ..Default::default()
            }
        } else {
            Keys::default()
        };
        shield.locomotion(walk != [0., 0.]);
        shield.begin_input(keys, aim);
        let p = shield.controller_position(walk, 0.05);
        let ev = shield.resolve_after_move(0.05, p);
        if ev.shield_breaks[0] > 0 {
            dump(&dir, "actual-open", &shield, FighterClass::Samurai, true);
            broke = true;
            break;
        }
    }
    assert!(broke);

    // Drive actual full-health Archer: no direct HP, pose, coordinates,
    // cooldowns or resource writes. The planar native release socket at the
    // current player location is a core test fixture, not a renderer claim.
    let class = FighterClass::Archer;
    let mut g = standard(class);
    let mut one = false;
    let mut total = 0u32;
    for _ in 0..30000 {
        let p = g.player().player_location;
        let nearest = g
            .enemies()
            .iter()
            .filter(|e| e.alive())
            .min_by(|a, b| length(sub(a.position, p)).total_cmp(&length(sub(b.position, p))))
            .copied();
        let Some(e) = nearest else {
            break;
        };
        let d = length(sub(e.position, p));
        let aim = unit(sub(e.position, p));
        let outward = mul(aim, -1.);
        let retreat = add(p, mul(outward, 0.5));
        let clamped = clamp_arena(retreat[0], retreat[1]);
        let walk = if d < 4.2 {
            if length(sub(clamped, p)) < 0.24 {
                [aim[1], -aim[0]]
            } else {
                outward
            }
        } else if d > 5.0 {
            aim
        } else {
            [0., 0.]
        };
        let danger = g.active().is_some_and(|i| {
            let t = g.enemies()[i];
            t.pose == EnemyPose::Windup
                && t.elapsed >= t.kind.warning() - 0.20
                && t.kind.hits(t.position, t.heading, p)
        });
        let dodge = danger && g.player().dodge_left <= 0. && g.player().player.can_dodge();
        let free = g.player().player.free();
        let keys = Keys {
            light: !dodge,
            dash: !dodge && free && g.player().dash_left <= 0.,
            heavy: !dodge && free && g.player().heavy_left <= 0. && g.player().dash_left > 0.,
            dodge,
            ..Default::default()
        };
        g.locomotion(walk != [0., 0.]);
        g.begin_input(keys, if dodge { outward } else { aim });
        let p = g.controller_position(walk, 0.05);
        let ev = g.resolve_after_move_with_socket(0.05, p, Some((p, 1.2)));
        total += ev.hits.iter().map(|x| *x as u32).sum::<u32>();
        if !one && g.enemies().iter().filter(|e| !e.alive()).count() == 1 {
            dump(&dir, "actual-one-dead", &g, class, false);
            one = true;
        }
        if g.won() || g.lost() {
            break;
        }
    }
    assert!(one && g.won() && g.player().player_hp > 0);
    assert_eq!(total, 208);
    dump(&dir, "actual-win", &g, class, false);

    // Separate actual idle loss, still a single real player and both enemies.
    let mut g = standard(FighterClass::Samurai);
    for _ in 0..6000 {
        let p = g.player().player_location;
        g.step(0.05, Keys::default(), p, [0., -1.]);
        if g.lost() {
            break;
        }
    }
    assert!(g.lost() && g.enemies().iter().all(|e| e.alive()));
    dump(&dir, "actual-idle-loss", &g, FighterClass::Samurai, false);

    let mut archer = standard(FighterClass::Archer);
    for _ in 0..6000 {
        let p = archer.player().player_location;
        archer.step(0.05, Keys::default(), p, [0., -1.]);
        if archer.lost() {
            break;
        }
    }
    assert!(archer.lost() && archer.enemies().iter().all(|e| e.alive()));
    dump(
        &dir,
        "actual-archer-idle-loss",
        &archer,
        FighterClass::Archer,
        false,
    );

    // Real terminal fixtures for the other three fixed loadouts. Drive the
    // authoritative controller/actual contacts; no synthetic HP or cooldowns.
    for class in [
        FighterClass::Samurai,
        FighterClass::Barbarian,
        FighterClass::Mage,
    ] {
        let ranged = class == FighterClass::Mage;
        let mut g = standard(class);
        let mut one = false;
        let mut damage = 0u32;
        for _ in 0..30000 {
            let p = g.player().player_location;
            let nearest = g
                .enemies()
                .iter()
                .filter(|e| e.alive())
                .min_by(|a, b| length(sub(a.position, p)).total_cmp(&length(sub(b.position, p))))
                .copied();
            let Some(e) = nearest else {
                break;
            };
            let d = length(sub(e.position, p));
            let aim = unit(sub(e.position, p));
            let outward = mul(aim, -1.);
            let retreat = add(p, mul(outward, 0.5));
            let clamped = clamp_arena(retreat[0], retreat[1]);
            let walk = if ranged {
                if d < 4.2 {
                    if length(sub(clamped, p)) < 0.24 {
                        [aim[1], -aim[0]]
                    } else {
                        outward
                    }
                } else if d > 5.0 {
                    aim
                } else {
                    [0., 0.]
                }
            } else if d > 1.3 {
                aim
            } else {
                [0., 0.]
            };
            let danger = g.active().is_some_and(|i| {
                let t = g.enemies()[i];
                t.pose == EnemyPose::Windup
                    && t.elapsed >= t.kind.warning() - 0.20
                    && t.kind.hits(t.position, t.heading, p)
            });
            let dodge = danger && g.player().dodge_left <= 0. && g.player().player.can_dodge();
            let free = g.player().player.free();
            let keys = Keys {
                light: !dodge && (ranged || d <= 1.55),
                dash: !dodge && free && g.player().dash_left <= 0. && (ranged || d <= 2.6),
                heavy: !dodge
                    && free
                    && g.player().heavy_left <= 0.
                    && g.player().dash_left > 0.
                    && (ranged || d <= 2.8),
                dodge,
                ..Default::default()
            };
            g.locomotion(walk != [0., 0.]);
            g.begin_input(keys, if dodge { outward } else { aim });
            let p = g.controller_position(walk, 0.05);
            let ev = g.resolve_after_move_with_socket(0.05, p, Some((p, 1.2)));
            damage += ev.hits.iter().map(|x| *x as u32).sum::<u32>();
            if !one && g.enemies().iter().filter(|e| !e.alive()).count() == 1 {
                dump(
                    &dir,
                    &format!("actual-one-dead-{class:?}"),
                    &g,
                    class,
                    false,
                );
                one = true;
            }
            if g.won() || g.lost() {
                break;
            }
        }
        eprintln!(
            "{class:?}: player {}, enemies {:?}, damage {damage}",
            g.player().player_hp,
            g.enemies().map(|e| e.hp)
        );
        assert!(one && g.won(), "actual {class:?} full-health group win");
        assert_eq!(damage, 208);
        dump(&dir, &format!("actual-win-{class:?}"), &g, class, false);
    }
    for class in [FighterClass::Barbarian, FighterClass::Mage] {
        let mut g = standard(class);
        for _ in 0..6000 {
            let p = g.player().player_location;
            g.step(0.05, Keys::default(), p, [0., -1.]);
            if g.lost() {
                break;
            }
        }
        assert!(g.lost() && g.enemies().iter().all(|e| e.alive()));
        dump(
            &dir,
            &format!("actual-idle-loss-{class:?}"),
            &g,
            class,
            false,
        );
    }
}

#[test]
fn parent_wounded_fixtures_from_real_contacts() {
    fixed_entry_fixtures(false);
}

#[test]
fn parent_ng2_fixtures_from_real_contacts() {
    fixed_entry_fixtures(true);
}

fn fixed_entry_fixtures(ng2: bool) {
    let dir = std::env::var_os("GROUP_PARENT_FIXTURE_DIR").map(PathBuf::from);
    for (class, max) in [
        (FighterClass::Samurai, 100),
        (FighterClass::Barbarian, 120),
        (FighterClass::Archer, 90),
        (FighterClass::Mage, 85),
    ] {
        let entry_hp = if ng2 { max } else { max - 19 };
        let prefix = if ng2 { "ng2" } else { "wounded" };
        let entry = if ng2 {
            ScaledGroupEntry::ng2_full(class).unwrap()
        } else {
            ScaledGroupEntry::from_standard(StandardGroupEntry::new(class, entry_hp).unwrap())
        };
        let full = StandardGroupEntry::new(class, max).unwrap();
        let dump_profile = |name: &str, g: &GroupTraining| {
            let raw = g.encode_scaled_checkpoint(entry).unwrap();
            let restore = GroupTraining::decode_scaled_checkpoint(&raw, entry).unwrap();
            assert_eq!(restore.encode_scaled_checkpoint(entry).unwrap(), raw);
            assert!(GroupTraining::decode_standard_entry_checkpoint(&raw, full).is_none());
            assert!(GroupTraining::decode_dev_checkpoint(&raw, class, false).is_none());
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&raw).unwrap()["player"]["start_hp"],
                entry_hp
            );
            assert!(restore.player().player_hp <= entry_hp);
            if let Some(dir) = &dir {
                std::fs::create_dir_all(dir).unwrap();
                std::fs::write(dir.join(format!("{prefix}-{name}-{class:?}.json")), raw).unwrap();
            }
        };
        let mut g = GroupTraining::from_scaled_entry(entry).unwrap();
        assert_eq!(
            [g.enemy_max_hp(0), g.enemy_max_hp(1)],
            if ng2 { [120, 136] } else { [96, 112] }
        );
        assert_eq!(
            g.enemies().map(|e| e.hp),
            [g.enemy_max_hp(0), g.enemy_max_hp(1)]
        );
        dump_profile("initial", &g);
        // Wait for the first actual incoming enemy contact; no direct health
        // changes. Then play the same real fight from that damaged state.
        for _ in 0..6000 {
            let p = g.player().player_location;
            g.step(0.05, Keys::default(), p, [0., -1.]);
            if g.player().player_hp < entry_hp {
                break;
            }
        }
        let hurt_hp = g.player().player_hp;
        assert_eq!(entry_hp - hurt_hp, if ng2 { 18 } else { 14 });
        assert!(hurt_hp > 0 && hurt_hp < entry_hp);
        dump_profile("incoming", &g);
        let ranged = matches!(class, FighterClass::Archer | FighterClass::Mage);
        let mut one = false;
        let mut total = 0u32;
        for _ in 0..30000 {
            let p = g.player().player_location;
            let nearest = g
                .enemies()
                .iter()
                .filter(|e| e.alive())
                .min_by(|a, b| length(sub(a.position, p)).total_cmp(&length(sub(b.position, p))))
                .copied();
            let Some(e) = nearest else {
                break;
            };
            let d = length(sub(e.position, p));
            let aim = unit(sub(e.position, p));
            let outward = mul(aim, -1.);
            let retreat = add(p, mul(outward, 0.5));
            let clamped = clamp_arena(retreat[0], retreat[1]);
            let walk = if ranged {
                if d < 4.2 {
                    if length(sub(clamped, p)) < 0.24 {
                        [aim[1], -aim[0]]
                    } else {
                        outward
                    }
                } else if d > 5.0 {
                    aim
                } else {
                    [0., 0.]
                }
            } else if d > 1.3 {
                aim
            } else {
                [0., 0.]
            };
            let danger = g.active().is_some_and(|i| {
                let t = g.enemies()[i];
                t.pose == EnemyPose::Windup
                    && t.elapsed >= t.kind.warning() - 0.20
                    && t.kind.hits(t.position, t.heading, p)
            });
            let dodge = danger && g.player().dodge_left <= 0. && g.player().player.can_dodge();
            let free = g.player().player.free();
            let keys = Keys {
                light: !dodge && (ranged || d <= 1.55),
                dash: !dodge && free && g.player().dash_left <= 0. && (ranged || d <= 2.6),
                heavy: !dodge
                    && free
                    && g.player().heavy_left <= 0.
                    && g.player().dash_left > 0.
                    && (ranged || d <= 2.8),
                dodge,
                ..Default::default()
            };
            g.locomotion(walk != [0., 0.]);
            g.begin_input(keys, if dodge { outward } else { aim });
            let p = g.controller_position(walk, 0.05);
            let ev = g.resolve_after_move_with_socket(0.05, p, Some((p, 1.2)));
            total += ev.hits.iter().map(|x| *x as u32).sum::<u32>();
            if !one && g.enemies().iter().filter(|e| !e.alive()).count() == 1 {
                dump_profile("one-dead", &g);
                one = true;
            }
            if g.won() || g.lost() {
                break;
            }
        }
        eprintln!("{prefix} {class:?}: entry {entry_hp}, incoming {hurt_hp}, terminal {}, enemies {:?}, damage {total}",g.player().player_hp,g.enemies().map(|e|e.hp));
        assert!(one && g.won(), "actual {prefix} {class:?} group win");
        assert_eq!(total, if ng2 { 256 } else { 208 });
        assert!(g.player().player_hp <= hurt_hp);
        dump_profile("win", &g);
        let mut g = GroupTraining::from_scaled_entry(entry).unwrap();
        for _ in 0..6000 {
            let p = g.player().player_location;
            g.step(0.05, Keys::default(), p, [0., -1.]);
            if g.lost() {
                break;
            }
        }
        assert!(g.lost() && g.enemies().iter().all(|e| e.alive()));
        dump_profile("loss", &g);
    }
}

#[test]
fn configured_v7_real_contacts_terminal_and_lease_are_not_legacy() {
    const VISIT: &str = "0123456789abcdef0123456789abcdef";
    const LEASE: &str = "fedcba9876543210fedcba9876543210";
    const NEXT: &str = "abcdef0123456789abcdef0123456789";
    let class = FighterClass::Archer;
    let mut loadout = PlayerLoadout::standard(class, 71);
    loadout.weapon = Weapon::Longbow;
    let entry = ConfiguredGroupEntry::new(loadout, 2).unwrap();
    let mut g = GroupTraining::from_configured_entry(&entry);
    let initial = g
        .encode_campaign_checkpoint_v7(&entry, VISIT, LEASE)
        .unwrap();
    let (_, summary) =
        GroupTraining::decode_campaign_checkpoint_v7(&initial, &entry, VISIT, LEASE).unwrap();
    assert_eq!(
        (summary.version, summary.player_hp, summary.ultimate_used),
        (7, 71, false)
    );
    assert_eq!(
        summary.enemies.map(|e| (e.id, e.kind, e.hp, e.pose)),
        [
            (0, EnemyKind::Guard, 120, EnemyPose::Approach),
            (1, EnemyKind::Sweeper, 136, EnemyPose::Approach)
        ]
    );
    let legacy = g.encode_configured_checkpoint(&entry).unwrap();
    assert!(GroupTraining::decode_campaign_checkpoint_v7(&legacy, &entry, VISIT, LEASE).is_none());
    assert!(GroupTraining::decode_configured_checkpoint(&initial, &entry).is_none());
    assert!(GroupTraining::decode_campaign_checkpoint_v7(&initial, &entry, VISIT, NEXT).is_none());
    assert!(GroupTraining::decode_campaign_checkpoint_v7(&initial, &entry, NEXT, LEASE).is_none());
    assert!(g
        .encode_campaign_checkpoint_v7(&entry, "bad", LEASE)
        .is_none());
    let wrong = ConfiguredGroupEntry::new(PlayerLoadout::standard(class, 71), 2).unwrap();
    assert!(GroupTraining::decode_campaign_checkpoint_v7(&initial, &wrong, VISIT, LEASE).is_none());
    let v: serde_json::Value = serde_json::from_str(&initial).unwrap();
    for version in [1, 4, 5, 6, 8] {
        let mut b = v.clone();
        b["version"] = version.into();
        assert!(
            GroupTraining::decode_campaign_checkpoint_v7(&b.to_string(), &entry, VISIT, LEASE)
                .is_none()
        );
    }
    for (field, val) in [
        ("kind", serde_json::json!("group-training")),
        ("other", serde_json::json!(true)),
        ("visit", serde_json::json!(NEXT)),
        ("lease", serde_json::json!(NEXT)),
    ] {
        let mut b = v.clone();
        b[field] = val;
        assert!(
            GroupTraining::decode_campaign_checkpoint_v7(&b.to_string(), &entry, VISIT, LEASE)
                .is_none()
        );
    }
    for (field, val) in [
        ("target_hp", serde_json::json!(0)),
        ("player_hp", serde_json::json!(72)),
        ("ultimate_used", serde_json::json!(true)),
    ] {
        let mut b = v.clone();
        b["state"]["player"][field] = val;
        assert!(
            GroupTraining::decode_campaign_checkpoint_v7(&b.to_string(), &entry, VISIT, LEASE)
                .is_none()
        );
    }
    let mut b = v.clone();
    b["state"]["enemies"].as_array_mut().unwrap().swap(0, 1);
    assert!(
        GroupTraining::decode_campaign_checkpoint_v7(&b.to_string(), &entry, VISIT, LEASE)
            .is_none()
    );
    let mut b = v.clone();
    b["state"]["enemies"][0]["hp"] = 121.into();
    assert!(
        GroupTraining::decode_campaign_checkpoint_v7(&b.to_string(), &entry, VISIT, LEASE)
            .is_none()
    );

    // Real Longbow inputs, movement and planar native socket fixture. Save
    // mid-flight and continue the actual one authoritative combat state.
    let mut restored_once = false;
    let mut one = false;
    let mut total = 0u32;
    for _ in 0..30000 {
        let p = g.player().player_location;
        let nearest = g
            .enemies()
            .iter()
            .filter(|e| e.alive())
            .min_by(|a, b| length(sub(a.position, p)).total_cmp(&length(sub(b.position, p))))
            .copied();
        let Some(e) = nearest else {
            break;
        };
        let d = length(sub(e.position, p));
        let aim = unit(sub(e.position, p));
        let outward = mul(aim, -1.);
        let retreat = add(p, mul(outward, 0.5));
        let clamped = clamp_arena(retreat[0], retreat[1]);
        let walk = if d < 4.2 {
            if length(sub(clamped, p)) < 0.24 {
                [aim[1], -aim[0]]
            } else {
                outward
            }
        } else if d > 5.0 {
            aim
        } else {
            [0., 0.]
        };
        let danger = g.active().is_some_and(|i| {
            let t = g.enemies()[i];
            t.pose == EnemyPose::Windup
                && t.elapsed >= t.kind.warning() - 0.20
                && t.kind.hits(t.position, t.heading, p)
        });
        let dodge = danger && g.player().dodge_left <= 0. && g.player().player.can_dodge();
        let free = g.player().player.free();
        let keys = Keys {
            light: !dodge,
            dash: !dodge && free && g.player().dash_left <= 0.,
            heavy: !dodge && free && g.player().heavy_left <= 0. && g.player().dash_left > 0.,
            dodge,
            ..Default::default()
        };
        g.locomotion(walk != [0., 0.]);
        g.begin_input(keys, if dodge { outward } else { aim });
        let p = g.controller_position(walk, 0.05);
        let ev = g.resolve_after_move_with_socket(0.05, p, Some((p, 1.2)));
        total += ev.hits.iter().map(|x| *x as u32).sum::<u32>();
        if !restored_once && !g.flights().is_empty() {
            let raw = g
                .encode_campaign_checkpoint_v7(&entry, VISIT, LEASE)
                .unwrap();
            let (restored, summary) =
                GroupTraining::decode_campaign_checkpoint_v7(&raw, &entry, VISIT, LEASE).unwrap();
            assert!(summary.enemies.iter().all(|e| e.hp > 0));
            assert_eq!(
                restored
                    .encode_campaign_checkpoint_v7(&entry, VISIT, LEASE)
                    .unwrap(),
                raw
            );
            g = restored;
            restored_once = true;
        }
        if !one && g.enemies().iter().filter(|e| !e.alive()).count() == 1 {
            let raw = g
                .encode_campaign_checkpoint_v7(&entry, VISIT, LEASE)
                .unwrap();
            let (_, summary) =
                GroupTraining::decode_campaign_checkpoint_v7(&raw, &entry, VISIT, LEASE).unwrap();
            assert_eq!(
                summary
                    .enemies
                    .iter()
                    .filter(|e| e.pose == EnemyPose::Down && e.hp == 0)
                    .count(),
                1
            );
            assert!(summary.player_hp > 0);
            one = true;
        }
        if g.won() || g.lost() {
            break;
        }
    }

    assert!(restored_once && one && g.won() && !g.lost());
    assert_eq!(total, 256);
    let raw = g
        .encode_campaign_checkpoint_v7(&entry, VISIT, LEASE)
        .unwrap();
    let (restored, summary) =
        GroupTraining::decode_campaign_checkpoint_v7(&raw, &entry, VISIT, LEASE).unwrap();
    assert_eq!(summary.player_hp, g.player().player_hp);
    assert!(summary.player_hp > 0 && !summary.ultimate_used);
    assert_eq!(
        summary.enemies.map(|e| (e.id, e.kind, e.hp, e.pose)),
        [
            (0, EnemyKind::Guard, 0, EnemyPose::Down),
            (1, EnemyKind::Sweeper, 0, EnemyPose::Down)
        ]
    );
    assert_eq!(
        restored
            .encode_campaign_checkpoint_v7(&entry, VISIT, LEASE)
            .unwrap(),
        raw
    );
    // Explicit owner-controlled re-encoding only, old lease never accepted by new lease.
    let rotated = restored
        .encode_campaign_checkpoint_v7(&entry, VISIT, NEXT)
        .unwrap();
    assert!(GroupTraining::decode_campaign_checkpoint_v7(&rotated, &entry, VISIT, LEASE).is_none());
    assert!(GroupTraining::decode_campaign_checkpoint_v7(&rotated, &entry, VISIT, NEXT).is_some());
    let mut loss = GroupTraining::from_configured_entry(&entry);
    for _ in 0..6000 {
        let p = loss.player().player_location;
        loss.step(0.05, Keys::default(), p, [0., -1.]);
        if loss.lost() {
            break;
        }
    }
    assert!(loss.lost() && !loss.won());
    let raw = loss
        .encode_campaign_checkpoint_v7(&entry, VISIT, LEASE)
        .unwrap();
    let (_, summary) =
        GroupTraining::decode_campaign_checkpoint_v7(&raw, &entry, VISIT, LEASE).unwrap();
    assert_eq!(summary.player_hp, 0);
    assert!(summary
        .enemies
        .iter()
        .all(|e| e.hp > 0 && e.pose != EnemyPose::Down));
}
