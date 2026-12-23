use super::*;
const SESSION: Session = [1; 32];
const RUN: RunRef = [2; 16];
const RULES: RulesetId = [3; 32]; // synthetic; no production digest
const ID: EchoId = [4; 16];
fn build() -> Loadout {
    Loadout {
        class: "archer".into(),
        weapon: "longbow".into(),
        armor: "wind".into(),
        head: "wind".into(),
        hands: "wind".into(),
        feet: "wind".into(),
        talisman: Some("mirror".into()),
        boss_relic: Some("eclipse".into()),
        rune: Some("venom".into()),
        technique: Some("arrow-chain".into()),
        cards: vec!["shell".into(), "edge".into()],
        talents: 0b0000_0000_0011_0011,
        forge_weapon: 2,
        forge_armor: 1,
    }
}
fn record() -> VerifiedSource {
    VerifiedSource {
        run_ref: RUN,
        ruleset: RULES,
        cycle: 3,
        verified_campaigns: 0x0f,
        state: RunState::Victory,
        loadout: build(),
        earned_talent_points: 10,
        owned_gear: 1 << 6,
        owned_relics: 3,
        weapon_ranks: [0, 0, 0, 0, 0, 2, 0, 0],
        armor_ranks: [0, 0, 1],
        chosen_cards: 0b100001,
        consent_revision: Some(CONSENT_REVISION),
        reserved_echo_id: Some(ID),
    }
}
// Test-only synthetic backend. Does not exist in non-test builds.
struct Fixture(Option<VerifiedSource>);
impl Authority for Fixture {
    fn lookup(&self, session: &Session, run_ref: RunRef) -> Option<VerifiedSource> {
        if *session == SESSION && run_ref == RUN {
            self.0.clone()
        } else {
            None
        }
    }
}
fn req() -> Request {
    Request {
        protocol: 1,
        run_ref: RUN,
    }
}
fn pub_record(r: VerifiedSource) -> Result<EchoSnapshot, Reject> {
    prepare_publication(&Fixture(Some(r)), &SESSION, req(), RULES)
}
#[test]
fn anonymous_projection_and_canonical_cards() {
    let s = pub_record(record()).unwrap();
    assert_eq!(s.echo_id, ID);
    assert_eq!(s.protocol, 1);
    assert_eq!(s.ruleset, RULES);
    assert_eq!(s.loadout.cards, ["edge", "shell"]);
    assert_eq!(s.loadout.class, "archer");
    assert_eq!(validate_shape(&s, RULES), Ok(()));
}
#[test]
fn local_save_has_no_trusted_backend_record() {
    assert_eq!(
        prepare_publication(&Fixture(None), &SESSION, req(), RULES),
        Err(Reject::UnverifiedRun)
    );
    assert_eq!(
        prepare_publication(&Fixture(Some(record())), &[99; 32], req(), RULES),
        Err(Reject::UnverifiedRun)
    );
    assert_eq!(
        prepare_publication(
            &Fixture(Some(record())),
            &SESSION,
            Request {
                run_ref: [99; 16],
                ..req()
            },
            RULES
        ),
        Err(Reject::UnverifiedRun)
    );
    let mut r = record();
    r.run_ref = [99; 16];
    assert_eq!(pub_record(r), Err(Reject::UnverifiedRun));
}
#[test]
fn complete_ng3_is_strictly_required() {
    for mask in [0, 1, 3, 7, 0b1101, 0b1011, 0b1110, 0xff] {
        let mut r = record();
        r.verified_campaigns = mask;
        assert_eq!(pub_record(r), Err(Reject::Ng3Incomplete));
    }
    let mut r = record();
    r.cycle = 2;
    assert_eq!(pub_record(r), Err(Reject::Ng3Incomplete));
    let mut r = record();
    r.cycle = 4;
    r.state = RunState::Camp;
    assert!(pub_record(r).is_ok());
    let mut r = record();
    r.cycle = 4;
    r.state = RunState::Victory;
    assert_eq!(pub_record(r.clone()), Err(Reject::Ng3Incomplete));
    r.verified_campaigns = 31;
    assert!(pub_record(r).is_ok());
}
#[test]
fn encounter_is_gate_only_at_server_issued_ng4_node() {
    let mut r = record();
    let check = |r| authorize_encounter(&Fixture(Some(r)), &SESSION, req(), RULES);
    assert_eq!(check(r.clone()), Err(Reject::NotSafePoint));
    r.cycle = 4;
    r.state = RunState::Camp;
    assert_eq!(check(r.clone()), Err(Reject::NotSafePoint));
    r.state = RunState::EchoNode;
    assert_eq!(check(r.clone()), Ok(()));
    r.consent_revision = None;
    assert_eq!(check(r.clone()), Ok(())); // viewing does not publish user's own build
    r.verified_campaigns = 7;
    assert_eq!(check(r), Err(Reject::Ng3Incomplete));
}
#[test]
fn opt_in_revocation_and_version_are_required() {
    for consent in [None, Some(0), Some(2)] {
        let mut r = record();
        r.consent_revision = consent;
        assert_eq!(pub_record(r), Err(Reject::NoConsent));
    }
    let mut r = record();
    r.ruleset = [7; 32];
    assert_eq!(pub_record(r), Err(Reject::RulesetMismatch));
    let mut r = record();
    r.reserved_echo_id = None;
    assert_eq!(pub_record(r.clone()), Err(Reject::InvalidEchoId));
    r.reserved_echo_id = Some([0; 16]);
    assert_eq!(pub_record(r), Err(Reject::InvalidEchoId));
    assert_eq!(
        prepare_publication(
            &Fixture(Some(record())),
            &SESSION,
            Request {
                protocol: 99,
                ..req()
            },
            RULES
        ),
        Err(Reject::UnsupportedProtocol)
    );
    assert_eq!(
        prepare_publication(&Fixture(Some(record())), &SESSION, req(), [0; 32]),
        Err(Reject::RulesetMismatch)
    );
}
#[test]
fn strict_ids_not_runtime_fallbacks() {
    let mut l = build();
    l.class = "ghost".into();
    assert_eq!(validate_loadout(&l), Err(Reject::UnknownItem));
    let mut l = build();
    l.weapon = "axe".into();
    assert_eq!(validate_loadout(&l), Err(Reject::WrongClass));
    let mut l = build();
    l.technique = Some("riposte".into());
    assert_eq!(validate_loadout(&l), Err(Reject::WrongClass));
    let mut l = build();
    l.armor = "plain".into();
    assert_eq!(validate_loadout(&l), Err(Reject::UnknownItem));
    let mut l = build();
    l.head = "ronin".into();
    assert_eq!(validate_loadout(&l), Err(Reject::UnknownItem));
    let mut l = build();
    l.rune = Some("none".into());
    assert_eq!(validate_loadout(&l), Err(Reject::UnknownItem));
    let mut l = build();
    l.cards.push("edge".into());
    assert_eq!(validate_loadout(&l), Err(Reject::InvalidCards));
    let mut l = build();
    l.cards = CARDS.iter().take(4).map(|s| s.to_string()).collect();
    assert_eq!(validate_loadout(&l), Err(Reject::InvalidCards));
    let mut l = build();
    l.forge_armor = 4;
    assert_eq!(validate_loadout(&l), Err(Reject::InvalidForgeRank));
}
#[test]
fn reject_talent_overflow_missing_parent_exclusive_stance() {
    for bad in [0x8000, 0x3fff, 1 << 1, (1 << 6) | (1 << 8)] {
        let mut l = build();
        l.talents = bad;
        assert_eq!(validate_loadout(&l), Err(Reject::InvalidTalents));
    }
    let mut r = record();
    r.earned_talent_points = 3;
    assert_eq!(pub_record(r), Err(Reject::NotEarned));
}
#[test]
fn exact_server_entitlements() {
    let mut r = record();
    r.owned_gear = 0;
    assert_eq!(pub_record(r), Err(Reject::NotEarned));
    let mut r = record();
    r.owned_relics = 1;
    assert_eq!(pub_record(r), Err(Reject::NotEarned));
    let mut r = record();
    r.chosen_cards = 1;
    assert_eq!(pub_record(r), Err(Reject::NotEarned));
    let mut r = record();
    r.loadout.forge_weapon = 3;
    assert_eq!(pub_record(r), Err(Reject::NotEarned));
    let mut r = record();
    r.loadout.forge_armor = 0;
    assert_eq!(pub_record(r), Err(Reject::NotEarned));
    let mut r = record();
    r.weapon_ranks[0] = 1;
    assert_eq!(pub_record(r), Err(Reject::NotEarned));
}
#[test]
fn shape_is_not_authority() {
    let fake = EchoSnapshot {
        protocol: 1,
        ruleset: RULES,
        echo_id: ID,
        loadout: build(),
    };
    assert!(validate_shape(&fake, RULES).is_ok()); // a copied valid shape is easy to forge!
    assert_eq!(
        prepare_publication(&Fixture(None), &SESSION, req(), RULES),
        Err(Reject::UnverifiedRun)
    );
}

// Differential checks against the actual game rules on the exact source
// path supplied by run-tests.sh. No Bevy, networking or user state.
#[allow(dead_code)]
mod duel {
    include!(env!("ASHES_DUEL_SOURCE"));
}
#[test]
fn all_legal_class_weapon_and_technique_combinations_match_duel() {
    use duel::*;
    for (i, class) in CLASSES.iter().enumerate() {
        for weapon in WEAPONS {
            let mut l = build();
            l.class = class.to_string();
            l.weapon = weapon.to_string();
            l.technique = None;
            let d = Duel::default()
                .with_class(FighterClass::from_query(class))
                .with_equipment(Weapon::from_query(weapon), Armor::Wind);
            let accepted = validate_loadout(&l).is_ok();
            assert_eq!(
                accepted,
                d.weapon == Weapon::from_query(weapon),
                "class {class} weapon {weapon}"
            );
            assert_eq!(accepted, index(WEAPONS, weapon).unwrap() / 2 == i);
        }
        for tech in TECHNIQUES {
            let mut l = build();
            l.class = class.to_string();
            l.weapon = WEAPONS[i * 2].into();
            l.technique = Some(tech.to_string());
            let d = Duel::default()
                .with_class(FighterClass::from_query(class))
                .with_technique(Technique::from_query(tech));
            assert_eq!(
                validate_loadout(&l).is_ok(),
                d.technique == Technique::from_query(tech),
                "class {class} technique {tech}"
            );
        }
    }
}
#[test]
fn exhaustive_masks_match_exact_duel_normalization() {
    for mask in 0..=u16::MAX {
        let from = duel::Talents::from_query(&mask.to_string());
        let projected = (0..14).fold(0u16, |acc, i| acc | if from.has(i) { 1 << i } else { 0 });
        assert_eq!(talent_mask_valid(mask), mask == projected, "mask {mask}");
    }
}

#[test]
fn whitelisted_ids_match_actual_duel_variants() {
    use duel::*;
    for id in GEAR {
        assert_eq!(Gear::from_query(id).id(), *id);
    }
    for id in RUNES {
        assert_ne!(Rune::from_query(id), Rune::None);
    }
    for id in RELICS {
        assert_ne!(BossRelic::from_query(id), BossRelic::None);
    }
    for id in CARDS {
        assert_eq!(Cards::from_query(id).count(), 1);
    }
    assert_eq!(Cards::from_query("fake").count(), 0);
    assert_eq!(Armor::from_query("ronin"), Armor::Ronin);
    assert_eq!(Armor::from_query("guard"), Armor::Guard);
    assert_eq!(Armor::from_query("wind"), Armor::Wind);
    assert_eq!(SetPiece::from_query("plain"), SetPiece::Plain);
    assert_eq!(SetPiece::from_query("guard"), SetPiece::Guard);
    assert_eq!(SetPiece::from_query("wind"), SetPiece::Wind);
}
