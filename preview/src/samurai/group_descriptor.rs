//! Strict physical projection of the parent-owned GroupEntry descriptor.
//! Parent still owns route legality, earned budgets, original card order,
//! immutable descriptor equality, lease ownership and all accounting.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(transparent)]
struct NullableId(Option<String>);
fn required_nullable<'de, D: serde::Deserializer<'de>>(d: D) -> Result<NullableId, D::Error> {
    // deserialize_with forces a missing-field error; literal JSON null still
    // maps to the explicit unequipped state.
    <NullableId as serde::Deserialize>::deserialize(d)
}

impl NullableId {
    fn parse<T>(&self, allowed: &[&str], parse: impl FnOnce(&str) -> T) -> Option<T> {
        match self.0.as_deref() {
            None => Some(parse("")),
            Some(id) if allowed.contains(&id) => Some(parse(id)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FrozenKit {
    head: String,
    hands: String,
    feet: String,
}
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FrozenLoadout {
    fighter: String,
    #[serde(deserialize_with = "required_nullable")]
    gear: NullableId,
    #[serde(deserialize_with = "required_nullable")]
    boss_relic: NullableId,
    #[serde(deserialize_with = "required_nullable")]
    rune: NullableId,
    #[serde(deserialize_with = "required_nullable")]
    technique: NullableId,
    weapon: String,
    armor: String,
    kit: FrozenKit,
    talents: u16,
    cards: Vec<String>,
    forge_weapon: u8,
    forge_armor: u8,
}
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FrozenDescriptor {
    descriptor_version: u8,
    kind: String,
    route_version: u8,
    route_seed: String,
    campaign: u8,
    path: Vec<String>,
    node: String,
    visit_token: String,
    cycle: u8,
    entry_hp: u8,
    max_hp: u8,
    ultimate_available: bool,
    loadout: FrozenLoadout,
}

fn strict_id<T>(id: &str, allowed: &[&str], parse: impl FnOnce(&str) -> T) -> Option<T> {
    allowed.contains(&id).then(|| parse(id))
}
fn route_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

impl FrozenDescriptor {
    fn physical(&self, visit: &str, v3: bool) -> Option<ConfiguredGroupEntry> {
        if self.descriptor_version != 1
            || self.kind != "ordinary-group"
            || if v3 {
                self.route_version != 3 || self.node != "north-gate" || !self.path.is_empty()
            } else {
                self.route_version != 2
            }
            || !(1..=2).contains(&self.campaign)
            || self.route_seed.len() != 8
            || !self
                .route_seed
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
            || !valid_campaign_token(visit)
            || self.visit_token != visit
            || self.path.len() > 64
            || !route_id(&self.node)
            || self
                .path
                .iter()
                .enumerate()
                .any(|(i, id)| !route_id(id) || id == &self.node || self.path[..i].contains(id))
        {
            return None;
        }
        let entry = ConfiguredGroupEntry::new(self.parse_loadout()?, self.cycle).ok()?;
        (entry.expected.max_hp() == self.max_hp).then_some(entry)
    }

    // Same exact strict IDs for configured V7 group and future V3 V1 duel.
    fn parse_loadout(&self) -> Option<PlayerLoadout> {
        let l = &self.loadout;
        let class = strict_id(
            &l.fighter,
            &["samurai", "barbarian", "archer", "mage"],
            FighterClass::from_query,
        )?;
        let piece = |id: &str| strict_id(id, &["plain", "guard", "wind"], SetPiece::from_query);
        if l.cards.len() > 3
            || l.cards.iter().enumerate().any(|(i, c)| {
                !["edge", "echo", "focus", "aftershock", "breath", "shell"].contains(&c.as_str())
                    || l.cards[..i].contains(c)
            })
        {
            return None;
        }
        let cards = Cards::from_query(&l.cards.join(","));
        let talents = Talents::from_query(&l.talents.to_string());
        if cards.count() as usize != l.cards.len() || talents.0 != l.talents {
            return None;
        }
        Some(PlayerLoadout {
            class,
            gear: l.gear.parse(
                &[
                    "seal",
                    "fang",
                    "amber",
                    "scout",
                    "ash",
                    "execution",
                    "mirror",
                    "bastion",
                    "oath",
                ],
                Gear::from_query,
            )?,
            boss_relic: l
                .boss_relic
                .parse(&["crown", "eclipse"], BossRelic::from_query)?,
            rune: l
                .rune
                .parse(&["blood", "ember", "frost", "venom"], Rune::from_query)?,
            technique: l.technique.parse(
                &[
                    "riposte",
                    "follow-through",
                    "wind-step",
                    "crimson-mark",
                    "berserk",
                    "eagle-eye",
                    "arrow-chain",
                    "resonance",
                    "ash-circle",
                ],
                Technique::from_query,
            )?,
            // The frozen V7 descriptor does not admit a non-default Q.
            // Its deny_unknown_fields schema rejects any added qSkill.
            q_skill: QSkill::Dash,
            weapon: strict_id(
                &l.weapon,
                &[
                    "katana", "storm", "axe", "maul", "recurve", "longbow", "staff", "orb",
                ],
                Weapon::from_query,
            )?,
            armor: strict_id(&l.armor, &["ronin", "guard", "wind"], Armor::from_query)?,
            kit: Kit {
                head: piece(&l.kit.head)?,
                hands: piece(&l.kit.hands)?,
                feet: piece(&l.kit.feet)?,
            },
            cards,
            talents,
            forge_weapon: l.forge_weapon.to_string(),
            forge_armor: l.forge_armor.to_string(),
            start_hp: self.entry_hp.to_string(),
            ultimate_available: self.ultimate_available,
        })
    }
}

/// Exact ordinary V1 descriptors along the explicitly admitted mixed-route
/// spine. No group family or arbitrary encounter flags.
pub(crate) struct FrozenDuelBridge {
    descriptor: FrozenDescriptor,
    expected: Duel,
}
impl FrozenDuelBridge {
    pub(crate) fn parse_route_v3(raw: &str, visit: &str) -> Option<Self> {
        if raw.len() > 8192 {
            return None;
        }
        let d: FrozenDescriptor = serde_json::from_str(raw).ok()?;
        let shield = match d.node.as_str() {
            "shield-watch"
                if d.path
                    .iter()
                    .map(String::as_str)
                    .eq(["north-gate", "road-market"]) =>
            {
                true
            }
            "supply-watch"
                if d.path.iter().map(String::as_str).eq([
                    "north-gate",
                    "road-market",
                    "shield-watch",
                    "wood-market",
                ]) =>
            {
                false
            }
            _ => return None,
        };
        if d.descriptor_version != 1
            || d.kind != "duel-v1"
            || d.route_version != 3
            || !(1..=2).contains(&d.campaign)
            || d.route_seed.len() != 8
            || !d
                .route_seed
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
            || !valid_campaign_token(visit)
            || d.visit_token != visit
        {
            return None;
        }
        // Reuse the exact configured loadout validator, not a permissive query
        // parser. Its sentinel is only a build check, never this duel target.
        let build = ConfiguredGroupEntry::new(d.parse_loadout()?, d.cycle).ok()?;
        if build.expected.max_hp() != d.max_hp {
            return None;
        }
        let expected = Duel::configured(
            d.parse_loadout()?,
            EncounterConfig {
                shield,
                mini: shield,
                cycle: d.cycle,
                ..Default::default()
            },
        );
        if expected.start_hp != d.entry_hp
            || expected.player_hp != d.entry_hp
            || expected.max_hp() != d.max_hp
            || expected.ultimate_available != d.ultimate_available
            || expected.cycle != d.cycle
            || expected.shield != shield
            || expected.mini != shield
            || expected.stalker
            || expected.mage
            || expected.elite
            || expected.boss
            || expected.chapter2
            || expected.queen
        {
            return None;
        }
        Some(Self {
            descriptor: d,
            expected,
        })
    }
    pub(crate) fn expected(&self) -> &Duel {
        &self.expected
    }
    pub(crate) fn entry_value(&self) -> Option<serde_json::Value> {
        serde_json::to_value(&self.descriptor).ok()
    }
}

/// No mutable expected player and no renderer query. Construct from the exact
/// frozen descriptor read from trusted parent storage. The native physical
/// parser knows all class-compatible loadouts; renderer admission is separate
/// and deliberately rejects unimplemented equipped geometry.
pub(crate) struct FrozenGroupBridge {
    descriptor: FrozenDescriptor,
    entry: ConfiguredGroupEntry,
}
#[derive(serde::Serialize)]
struct FrozenSummary<'a> {
    #[serde(flatten)]
    physical: ConfiguredCampaignSummary,
    entry: &'a FrozenDescriptor,
}
#[derive(serde::Serialize)]
struct FrozenRebound<'a> {
    raw: String,
    summary: FrozenSummary<'a>,
}
impl FrozenGroupBridge {
    pub(crate) fn parse(raw: &str, visit: &str) -> Option<Self> {
        Self::parse_family(raw, visit, false)
    }
    /// Explicit registry-backed DEV V3: north-gate is the first route node,
    /// not a V2 alias; no previous path is legal at this entry.
    pub(crate) fn parse_route_v3(raw: &str, visit: &str) -> Option<Self> {
        Self::parse_family(raw, visit, true)
    }
    fn parse_family(raw: &str, visit: &str, v3: bool) -> Option<Self> {
        if raw.len() > 16384 {
            return None;
        }
        let descriptor: FrozenDescriptor = serde_json::from_str(raw).ok()?;
        let entry = descriptor.physical(visit, v3)?;
        Some(Self { descriptor, entry })
    }
    /// V3 gated renderer uses shared real Eirin Longbow node/nock plus the
    /// actual shared Samurai/Eirin head/forearm/shin kit geometry. Ronin torso
    /// only, plus the shared animated-hand Barbarian Maul. Other alternate
    /// weapons and Mage/Barbarian nonplain kit remain
    /// unavailable, never silently rendered as base. Exact group browser
    /// acceptance for new equipped combinations remains a separate gate.
    pub(crate) fn visual_supported(&self) -> bool {
        let p = &self.entry.expected;
        let weapon = match p.class {
            FighterClass::Samurai => Weapon::Katana,
            FighterClass::Barbarian => Weapon::Axe,
            FighterClass::Archer => Weapon::Recurve,
            FighterClass::Mage => Weapon::RuneStaff,
        };
        (p.weapon == weapon
            || p.class == FighterClass::Archer && p.weapon == Weapon::Longbow
            || p.class == FighterClass::Barbarian && p.weapon == Weapon::Maul)
            && p.armor == Armor::Ronin
            && (p.kit == Kit::default()
                || matches!(p.class, FighterClass::Archer | FighterClass::Samurai))
    }
    pub(crate) fn matches_descriptor(&self, raw: &str) -> bool {
        serde_json::from_str::<FrozenDescriptor>(raw).ok().as_ref() == Some(&self.descriptor)
    }
    pub(crate) fn fresh(&self) -> GroupTraining {
        GroupTraining::from_configured_entry(&self.entry)
    }
    pub(crate) fn encode(&self, group: &GroupTraining, visit: &str, lease: &str) -> Option<String> {
        if visit != self.descriptor.visit_token {
            return None;
        }
        group.encode_campaign_checkpoint_bound(
            &self.entry,
            visit,
            lease,
            Some(serde_json::to_value(&self.descriptor).ok()?),
        )
    }
    pub(crate) fn decode(
        &self,
        raw: &str,
        visit: &str,
        lease: &str,
    ) -> Option<(GroupTraining, ConfiguredCampaignSummary)> {
        if visit != self.descriptor.visit_token {
            return None;
        }
        GroupTraining::decode_campaign_checkpoint_bound(
            raw,
            &self.entry,
            visit,
            lease,
            Some(serde_json::to_value(&self.descriptor).ok()?),
        )
    }
    pub(crate) fn validate_json(&self, raw: &str, visit: &str, lease: &str) -> Option<String> {
        let (_, physical) = self.decode(raw, visit, lease)?;
        serde_json::to_string(&FrozenSummary {
            physical,
            entry: &self.descriptor,
        })
        .ok()
    }
    pub(crate) fn rebind_json(
        &self,
        raw: &str,
        visit: &str,
        old: &str,
        new: &str,
    ) -> Option<String> {
        if old == new {
            return None;
        }
        let (g, _) = self.decode(raw, visit, old)?;
        let raw = self.encode(&g, visit, new)?;
        let (_, physical) = self.decode(&raw, visit, new)?;
        serde_json::to_string(&FrozenRebound {
            raw,
            summary: FrozenSummary {
                physical,
                entry: &self.descriptor,
            },
        })
        .ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    const VISIT: &str = "0123456789abcdef0123456789abcdef";
    const LEASE: &str = "fedcba9876543210fedcba9876543210";
    const NEW: &str = "abcdef0123456789abcdef0123456789";
    fn descriptor(fighter: &str, weapon: &str, hp: u8) -> Value {
        json!({"descriptorVersion":1,"kind":"ordinary-group","routeVersion":2,"routeSeed":"deadbeef","campaign":2,
          "path":["north-gate"],"node":"risk-group","visitToken":VISIT,"cycle":0,"entryHp":hp-19,"maxHp":hp,
          "ultimateAvailable":true,"loadout":{"fighter":fighter,"gear":null,"bossRelic":null,"rune":null,"technique":null,
          "weapon":weapon,"armor":"ronin","kit":{"head":"plain","hands":"plain","feet":"plain"},"talents":0,"cards":[],"forgeWeapon":0,"forgeArmor":0}})
    }
    fn parse(v: &Value) -> Option<FrozenGroupBridge> {
        FrozenGroupBridge::parse(&v.to_string(), VISIT)
    }
    #[test]
    fn exact_oath_masks_are_admitted_but_conflicts_never_silently_change_loadout() {
        for (fighter, weapon, hp) in [
            ("samurai", "katana", 100),
            ("barbarian", "axe", 120),
            ("archer", "recurve", 90),
            ("mage", "staff", 85),
        ] {
            for mask in [16384, 32768, 49152] {
                let mut d = descriptor(fighter, weapon, hp);
                d["loadout"]["talents"] = json!(mask);
                let b = parse(&d);
                assert_eq!(b.is_some(), mask != 49152);
                if let Some(b) = b {
                    let raw = b.encode(&b.fresh(), VISIT, LEASE).unwrap();
                    assert!(b.validate_json(&raw, VISIT, LEASE).is_some());
                    assert_eq!(serde_json::from_str::<Value>(&raw).unwrap()["entry"], d);
                }
            }
        }
    }
    #[test]
    fn v3_duel_descriptor_is_exact_shield_watch_and_v1_duel_rules() {
        for (fighter, weapon, hp) in [
            ("samurai", "katana", 100),
            ("barbarian", "axe", 120),
            ("archer", "recurve", 90),
            ("mage", "staff", 85),
        ] {
            for cycle in 0..=4 {
                let mut d = descriptor(fighter, weapon, hp);
                d["kind"] = json!("duel-v1");
                d["routeVersion"] = json!(3);
                d["node"] = json!("shield-watch");
                d["path"] = json!(["north-gate", "road-market"]);
                d["cycle"] = json!(cycle);
                d["ultimateAvailable"] = json!(false);
                d["loadout"]["cards"] = json!(["edge"]);
                let b = FrozenDuelBridge::parse_route_v3(&d.to_string(), VISIT).unwrap();
                assert_eq!(b.entry_value().unwrap(), d);
                let expected = b.expected();
                assert!(expected.shield && expected.mini && !expected.elite && !expected.boss);
                assert_eq!(expected.cycle, cycle);
                assert_eq!(expected.player_hp, hp - 19);
                assert!(!expected.ultimate_available);
                // Actual existing V1 Duel validation, not a handcrafted HP-only rule.
                let snapshot = expected.checkpoint_copy();
                assert!(snapshot.validates_checkpoint(expected));
                let mut forged = snapshot.checkpoint_copy();
                forged.player_hp = hp;
                assert!(!forged.validates_checkpoint(expected));
                let mut forged = snapshot.checkpoint_copy();
                forged.target_hp = 0;
                assert!(!forged.validates_checkpoint(expected));
                let mut forged = snapshot.checkpoint_copy();
                forged.shield = false;
                assert!(!forged.validates_checkpoint(expected));
                assert!(FrozenGroupBridge::parse_route_v3(&d.to_string(), VISIT).is_none());
                for (field, bad) in [
                    ("kind", json!("ordinary-group")),
                    ("routeVersion", json!(2)),
                    ("node", json!("old-bridge")),
                    ("path", json!(["north-gate"])),
                    ("entryHp", json!(0)),
                    ("maxHp", json!(1)),
                ] {
                    let mut wrong = d.clone();
                    wrong[field] = bad;
                    assert!(FrozenDuelBridge::parse_route_v3(&wrong.to_string(), VISIT).is_none());
                }
            }
        }
    }

    #[test]
    fn v3_supply_watch_is_regular_guard_with_exact_path_and_checkpoint() {
        for (fighter, weapon, hp) in [
            ("samurai", "katana", 100),
            ("barbarian", "axe", 120),
            ("archer", "recurve", 90),
            ("mage", "staff", 85),
        ] {
            for cycle in 0..=4 {
                let mut d = descriptor(fighter, weapon, hp);
                d["kind"] = json!("duel-v1");
                d["routeVersion"] = json!(3);
                d["node"] = json!("supply-watch");
                d["path"] = json!(["north-gate", "road-market", "shield-watch", "wood-market"]);
                d["cycle"] = json!(cycle);
                d["ultimateAvailable"] = json!(false);
                let b = FrozenDuelBridge::parse_route_v3(&d.to_string(), VISIT).unwrap();
                let expected = b.expected();
                assert_eq!(b.entry_value().unwrap(), d);
                assert_eq!(expected.target_hp, 96 + 12 * cycle as u16);
                assert_eq!(expected.player_hp, hp - 19);
                assert!(!expected.ultimate_available);
                assert!(!expected.shield && !expected.mini && !expected.boss && !expected.elite);
                let snapshot = expected.checkpoint_copy();
                assert!(snapshot.validates_checkpoint(expected));
                let mut wrong = snapshot.checkpoint_copy();
                wrong.shield = true;
                wrong.mini = true;
                assert!(!wrong.validates_checkpoint(expected));
                let mut wrong = d.clone();
                wrong["node"] = json!("shield-watch");
                assert!(FrozenDuelBridge::parse_route_v3(&wrong.to_string(), VISIT).is_none());
                wrong = d.clone();
                wrong["path"] = json!(["north-gate", "road-market", "shield-watch", "ash-altar"]);
                assert!(FrozenDuelBridge::parse_route_v3(&wrong.to_string(), VISIT).is_none());
            }
        }
    }

    #[test]
    fn exact_frozen_physical_projection_all_classes_and_ng() {
        for (fighter, weapon, hp, class) in [
            ("samurai", "katana", 100, FighterClass::Samurai),
            ("barbarian", "axe", 120, FighterClass::Barbarian),
            ("archer", "recurve", 90, FighterClass::Archer),
            ("mage", "staff", 85, FighterClass::Mage),
        ] {
            for cycle in 0..=4 {
                let mut d = descriptor(fighter, weapon, hp);
                d["cycle"] = json!(cycle);
                d["loadout"]["cards"] = json!(["focus", "echo"]);
                d["loadout"]["talents"] = json!(3);
                d["loadout"]["forgeWeapon"] = json!(2);
                d["loadout"]["forgeArmor"] = json!(1);
                d["loadout"]["rune"] = json!("frost");
                d["loadout"]["bossRelic"] = json!("crown");
                let bridge = parse(&d).unwrap();
                assert!(bridge.visual_supported());
                let g = bridge.fresh();
                assert_eq!(g.player.class, class);
                assert_eq!(g.player.player_hp, hp - 19);
                assert_eq!(g.enemies.map(|e| e.hp), [96 + 12 * cycle, 112 + 12 * cycle]);
                let raw = bridge.encode(&g, VISIT, LEASE).unwrap();
                let summary: Value =
                    serde_json::from_str(&bridge.validate_json(&raw, VISIT, LEASE).unwrap())
                        .unwrap();
                assert_eq!(summary["entry"], d);
                assert_eq!(summary["playerHp"], hp - 19);
                let re: Value =
                    serde_json::from_str(&bridge.rebind_json(&raw, VISIT, LEASE, NEW).unwrap())
                        .unwrap();
                assert_eq!(re["summary"]["entry"], d);
                assert_eq!(re["summary"]["lease"], NEW);
                assert!(bridge
                    .validate_json(re["raw"].as_str().unwrap(), VISIT, LEASE)
                    .is_none());
                assert!(bridge
                    .validate_json(re["raw"].as_str().unwrap(), VISIT, NEW)
                    .is_some());
                assert!(bridge.validate_json(&raw, NEW, LEASE).is_none());
                let mut wrong = d.clone();
                wrong["loadout"]["forgeWeapon"] = json!(3);
                assert!(parse(&wrong)
                    .unwrap()
                    .validate_json(&raw, VISIT, LEASE)
                    .is_none());
            }
        }
        let mut d = descriptor("archer", "longbow", 110);
        d["cycle"] = json!(3);
        d["entryHp"] = json!(81);
        d["loadout"]["gear"] = json!("seal");
        d["loadout"]["technique"] = json!("arrow-chain");
        d["loadout"]["rune"] = json!("frost");
        d["loadout"]["armor"] = json!("guard");
        d["loadout"]["kit"] = json!({"head":"wind","hands":"guard","feet":"wind"});
        d["loadout"]["forgeWeapon"] = json!(2);
        d["loadout"]["forgeArmor"] = json!(3);
        d["loadout"]["talents"] = json!(3);
        d["ultimateAvailable"] = json!(false);
        let b = parse(&d).unwrap();
        assert!(!b.visual_supported());
        let mut g = b.fresh();
        assert_eq!(
            (
                g.player.weapon,
                g.player.armor,
                g.player.start_hp,
                g.player.max_hp(),
                g.player.forge_weapon,
                g.player.forge_armor
            ),
            (Weapon::Longbow, Armor::Guard, 81, 110, 2, 3)
        );
        assert_eq!(
            g.player.kit,
            Kit {
                head: SetPiece::Wind,
                hands: SetPiece::Guard,
                feet: SetPiece::Wind
            }
        );
        assert!(!g.activate_test_ultimate());
        assert_eq!(g.enemies.map(|e| e.hp), [132, 148]);
    }
    #[test]
    fn actual_generalized_mage_f_contact_and_rebind_preserve_one_charge() {
        let d = descriptor("mage", "staff", 85);
        let bridge = parse(&d).unwrap();
        let mut g = bridge.fresh();
        assert!(g.activate_test_ultimate());
        let mut pulse = 0;
        for _ in 0..60 {
            let p = g.player.player_location;
            let e = g.step(0.05, Keys::default(), p, [0., -1.]);
            if e.ultimate_pulses != 0 {
                pulse = e.ultimate_pulses;
                assert!(e.ultimate_hits.iter().any(|&hp| hp > 0));
                break;
            }
        }
        assert_eq!(pulse, 1);
        let old = bridge.encode(&g, VISIT, LEASE).unwrap();
        let rebound: Value =
            serde_json::from_str(&bridge.rebind_json(&old, VISIT, LEASE, NEW).unwrap()).unwrap();
        assert_eq!(rebound["summary"]["entry"], d);
        assert_eq!(rebound["summary"]["ultimateUsed"], true);
        let (mut restored, _) = bridge
            .decode(rebound["raw"].as_str().unwrap(), VISIT, NEW)
            .unwrap();
        assert!(!restored.activate_test_ultimate());
        let mut seen = pulse;
        for _ in 0..40 {
            let p = g.player.player_location;
            let q = restored.player.player_location;
            let a = g.step(0.05, Keys::default(), p, [0., -1.]);
            let b = restored.step(0.05, Keys::default(), q, [0., -1.]);
            assert_eq!(a.ultimate_pulses, b.ultimate_pulses);
            assert_eq!(a.ultimate_hits, b.ultimate_hits);
            assert_eq!(seen & b.ultimate_pulses, 0);
            seen |= b.ultimate_pulses;
            assert_eq!(
                bridge.encode(&g, VISIT, NEW),
                bridge.encode(&restored, VISIT, NEW)
            );
            if g.won() || g.lost() || g.player.player.free() {
                break;
            }
        }
        assert!(restored.player.ultimate_used);
    }
    #[test]
    fn v3_north_gate_is_explicit_family_and_binds_full_descriptor() {
        let mut d = descriptor("mage", "staff", 85);
        d["routeVersion"] = json!(3);
        d["path"] = json!([]);
        d["node"] = json!("north-gate");
        assert!(parse(&d).is_none());
        let bridge = FrozenGroupBridge::parse_route_v3(&d.to_string(), VISIT).unwrap();
        assert!(bridge.visual_supported());
        let mut g = bridge.fresh();
        assert!(bridge.matches_descriptor(&d.to_string()));
        let raw = bridge.encode(&g, VISIT, LEASE).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&raw).unwrap()["entry"], d);
        let mut v2 = d.clone();
        v2["routeVersion"] = json!(2);
        let v2bridge = parse(&v2).unwrap();
        assert!(FrozenGroupBridge::parse_route_v3(&v2.to_string(), VISIT).is_none());
        assert!(v2bridge.validate_json(&raw, VISIT, LEASE).is_none());
        let v2raw = v2bridge.encode(&v2bridge.fresh(), VISIT, LEASE).unwrap();
        assert!(bridge.validate_json(&v2raw, VISIT, LEASE).is_none());
        let fixed = g
            .encode_campaign_checkpoint_v7(&bridge.entry, VISIT, LEASE)
            .unwrap();
        assert!(bridge.validate_json(&fixed, VISIT, LEASE).is_none());
        let mut null: Value = serde_json::from_str(&fixed).unwrap();
        null["entry"] = Value::Null;
        assert!(GroupTraining::decode_campaign_checkpoint_v7(
            &null.to_string(),
            &bridge.entry,
            VISIT,
            LEASE
        )
        .is_none());
        let mut missing: Value = serde_json::from_str(&raw).unwrap();
        missing.as_object_mut().unwrap().remove("entry");
        assert!(bridge
            .validate_json(&missing.to_string(), VISIT, LEASE)
            .is_none());

        assert!(
            GroupTraining::decode_campaign_checkpoint_v7(&raw, &bridge.entry, VISIT, LEASE)
                .is_none()
        );
        for (k, v) in [
            ("path", json!(["ash-grove"])),
            ("node", json!("forest-track")),
            ("routeVersion", json!(1)),
        ] {
            let mut bad = d.clone();
            bad[k] = v;
            assert!(FrozenGroupBridge::parse_route_v3(&bad.to_string(), VISIT).is_none());
        }
        let mut changed = d.clone();
        changed["routeSeed"] = json!("abcd1234");
        let other = FrozenGroupBridge::parse_route_v3(&changed.to_string(), VISIT).unwrap();
        assert!(!bridge.matches_descriptor(&changed.to_string()));
        assert!(other.validate_json(&raw, VISIT, LEASE).is_none());
        // Real F commit/contact in exact V3 first-node geometry; bound packet
        // rebind retains all physical state and one-use future pulses.
        assert!(g.activate_test_ultimate());
        for _ in 0..60 {
            let p = g.player.player_location;
            let e = g.step(0.05, Keys::default(), p, [0., -1.]);
            if e.ultimate_pulses != 0 {
                assert!(e.ultimate_hits.iter().any(|&hp| hp > 0));
                break;
            }
        }
        let old = bridge.encode(&g, VISIT, LEASE).unwrap();
        let re: Value =
            serde_json::from_str(&bridge.rebind_json(&old, VISIT, LEASE, NEW).unwrap()).unwrap();
        assert_eq!(re["summary"]["entry"], d);
        assert_eq!(re["summary"]["ultimateUsed"], true);
        let (restored, _) = bridge
            .decode(re["raw"].as_str().unwrap(), VISIT, NEW)
            .unwrap();
        assert_eq!(
            bridge.encode(&g, VISIT, NEW),
            bridge.encode(&restored, VISIT, NEW)
        );
        // Even physical-equal card order is bound at the packet boundary.
        let mut a = d.clone();
        a["loadout"]["cards"] = json!(["echo", "focus"]);
        let ab = FrozenGroupBridge::parse_route_v3(&a.to_string(), VISIT).unwrap();
        let packet = ab.encode(&ab.fresh(), VISIT, LEASE).unwrap();
        a["loadout"]["cards"] = json!(["focus", "echo"]);
        let ba = FrozenGroupBridge::parse_route_v3(&a.to_string(), VISIT).unwrap();
        assert!(ba.validate_json(&packet, VISIT, LEASE).is_none());
    }
    #[test]
    fn v3_actual_longbow_and_selected_kit_contact_roundtrip() {
        let mut d = descriptor("archer", "longbow", 90);
        d["routeVersion"] = json!(3);
        d["path"] = json!([]);
        d["node"] = json!("north-gate");
        d["cycle"] = json!(2);
        d["loadout"]["kit"] = json!({"head":"guard","hands":"wind","feet":"guard"});
        let bridge = FrozenGroupBridge::parse_route_v3(&d.to_string(), VISIT).unwrap();
        assert!(bridge.visual_supported());
        let mut g = bridge.fresh();
        assert_eq!(g.player.weapon, Weapon::Longbow);
        assert_eq!(g.player.shot_range(), 9.);
        assert_eq!(
            g.player.kit,
            Kit {
                head: SetPiece::Guard,
                hands: SetPiece::Wind,
                feet: SetPiece::Guard
            }
        );
        let mut actual = 0;
        for i in 0..60 {
            let p = g.player.player_location;
            let aim = unit(sub(g.enemies[0].position, p));
            g.begin_input(
                Keys {
                    dash: i == 0,
                    ..Default::default()
                },
                aim,
            );
            let e = g.resolve_after_move_with_socket(0.05, p, Some((p, 1.25)));
            if !g.flights().is_empty() {
                let raw = bridge.encode(&g, VISIT, LEASE).unwrap();
                let (restored, summary) = bridge.decode(&raw, VISIT, LEASE).unwrap();
                assert_eq!(summary.enemies[0].hp, 120);
                assert_eq!(restored.player.weapon, Weapon::Longbow);
                assert_eq!(bridge.encode(&restored, VISIT, LEASE).unwrap(), raw);
                g = restored;
            }
            if e.hits.iter().any(|&v| v > 0) {
                actual = e.hits[0];
                break;
            }
        }
        assert_eq!(actual, 48);
        let mut samurai = descriptor("samurai", "katana", 100);
        samurai["loadout"]["kit"] = d["loadout"]["kit"].clone();
        assert!(parse(&samurai).unwrap().visual_supported());
        for (f, w) in [("mage", "staff"), ("barbarian", "axe")] {
            let mut x = descriptor(f, w, if f == "mage" { 85 } else { 120 });
            x["loadout"]["kit"] = d["loadout"]["kit"].clone();
            assert!(!parse(&x).unwrap().visual_supported());
        }
        d["loadout"]["armor"] = json!("guard");
        assert!(!FrozenGroupBridge::parse_route_v3(&d.to_string(), VISIT)
            .unwrap()
            .visual_supported());
    }
    #[test]
    fn v3_maul_visual_admission_keeps_exact_typed_damage_and_checkpoint() {
        let mut d = descriptor("barbarian", "maul", 120);
        d["routeVersion"] = json!(3);
        d["path"] = json!([]);
        d["node"] = json!("north-gate");
        let bridge = FrozenGroupBridge::parse_route_v3(&d.to_string(), VISIT).unwrap();
        assert!(bridge.visual_supported());
        let mut group = bridge.fresh();
        assert_eq!(group.player.weapon, Weapon::Maul);
        assert_eq!(group.player.player_hp, 101);
        assert_eq!(group.player.heavy_damage(), 16);
        assert_eq!(group.player.heavy_radius(), 4.1);
        // Actual E against two independently advancing targets, no injury/reward injection.
        let mut hits = [0; 2];
        for i in 0..80 {
            let p = group.player.player_location;
            let aim = unit(sub(group.enemies[0].position, p));
            let moving = if i < 6 {
                [p[0] + aim[0] * 0.22, p[1] + aim[1] * 0.22]
            } else {
                p
            };
            group.begin_input(
                Keys {
                    heavy: i == 6,
                    ..Default::default()
                },
                aim,
            );
            let e = group.resolve_after_move_with_socket(0.05, moving, None);
            if i == 8 {
                let raw = bridge.encode(&group, VISIT, LEASE).unwrap();
                let (restored, _) = bridge.decode(&raw, VISIT, LEASE).unwrap();
                assert_eq!(bridge.encode(&restored, VISIT, LEASE).unwrap(), raw);
                assert_eq!(restored.player.weapon, Weapon::Maul);
                let mut wrong = d.clone();
                wrong["loadout"]["weapon"] = json!("axe");
                let axe = FrozenGroupBridge::parse_route_v3(&wrong.to_string(), VISIT).unwrap();
                assert!(axe.decode(&raw, VISIT, LEASE).is_none());
                group = restored;
            }
            for i in 0..2 {
                hits[i] += e.hits[i];
            }
            if hits.iter().all(|&h| h > 0) {
                break;
            }
        }
        assert_eq!(hits, [16, 16]);
        let mut bad = d.clone();
        bad["loadout"]["kit"]["head"] = json!("guard");
        assert!(!FrozenGroupBridge::parse_route_v3(&bad.to_string(), VISIT)
            .unwrap()
            .visual_supported());
        let mut bad = d.clone();
        bad["loadout"]["armor"] = json!("guard");
        assert!(!FrozenGroupBridge::parse_route_v3(&bad.to_string(), VISIT)
            .unwrap()
            .visual_supported());
        let fixed = GroupTraining::from_configured_entry(&ConfiguredGroupEntry::maul_dev());
        assert_eq!(fixed.player.weapon, Weapon::Maul);
        assert_eq!(fixed.player.player_hp, 120);
        assert!(!fixed.player.ultimate_available);
    }
    #[test]
    fn strict_descriptor_rejects_malformed_unknown_and_coerced_fields() {
        let good = descriptor("mage", "staff", 85);
        for (key, value) in [
            ("routeVersion", json!(3)),
            ("descriptorVersion", json!(2)),
            ("kind", json!("group-training")),
            ("campaign", json!(0)),
            ("cycle", json!(5)),
            ("routeSeed", json!("DEADBEEF")),
            ("entryHp", json!(86)),
            ("maxHp", json!(84)),
            ("visitToken", json!(NEW)),
            ("node", json!("north-gate")),
            ("path", json!(["north-gate", "north-gate"])),
            ("extra", json!(true)),
        ] {
            let mut d = good.clone();
            d[key] = value;
            assert!(parse(&d).is_none(), "{key}");
        }
        for (key, value) in [
            ("fighter", json!("wizard")),
            ("weapon", json!("axe")),
            ("weapon", json!("invalid")),
            ("gear", json!("")),
            ("bossRelic", json!("fake")),
            ("rune", json!("fake")),
            ("technique", json!("riposte")),
            ("armor", json!("fake")),
            ("talents", json!(2)),
            ("talents", json!(49152)),
            ("cards", json!(["echo", "echo"])),
            ("cards", json!(["fake"])),
            ("cards", json!(["echo", "focus", "edge", "shell"])),
            ("forgeWeapon", json!(4)),
            ("forgeArmor", json!(-1)),
            (
                "kit",
                json!({"head":"plain","hands":"plain","feet":"unknown"}),
            ),
            ("extra", json!(true)),
        ] {
            let mut d = good.clone();
            d["loadout"][key] = value;
            assert!(parse(&d).is_none(), "{key}");
        }
        for key in ["gear", "bossRelic", "rune", "technique"] {
            let mut d = good.clone();
            d["loadout"].as_object_mut().unwrap().remove(key);
            assert!(parse(&d).is_none(), "{key} must be explicit null");
        }
        let mut alt = good.clone();
        alt["loadout"]["weapon"] = json!("orb");
        assert!(!parse(&alt).unwrap().visual_supported());
        let mut alt = good.clone();
        alt["loadout"]["kit"]["head"] = json!("guard");
        assert!(!parse(&alt).unwrap().visual_supported());
    }
}
