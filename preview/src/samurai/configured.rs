//! One initial player build for every combat encounter. No campaign, renderer,
//! or storage concerns belong here; the query adapter lives in samurai/mod.rs.
use super::*;

pub struct PlayerLoadout {
    pub gear: Gear,
    pub class: FighterClass,
    pub technique: Technique,
    pub q_skill: QSkill,
    pub weapon: Weapon,
    pub armor: Armor,
    pub kit: Kit,
    pub cards: Cards,
    pub boss_relic: BossRelic,
    pub rune: Rune,
    pub talents: Talents,
    pub forge_weapon: String,
    pub forge_armor: String,
    pub start_hp: String,
    pub ultimate_available: bool,
}

impl PlayerLoadout {
    /// Fixed standard class kit. The group caller owns the exact entry HP;
    /// this remains a construction primitive, not an arbitrary query parser.
    pub fn standard(class: FighterClass, start_hp: u8) -> Self {
        Self {
            gear: Gear::Standard,
            class,
            technique: Technique::None,
            q_skill: QSkill::Dash,
            weapon: match class {
                FighterClass::Samurai => Weapon::Katana,
                FighterClass::Barbarian => Weapon::Axe,
                FighterClass::Archer => Weapon::Recurve,
                FighterClass::Mage => Weapon::RuneStaff,
            },
            armor: Armor::Ronin,
            kit: Kit::default(),
            cards: Cards::default(),
            boss_relic: BossRelic::None,
            rune: Rune::None,
            talents: Talents::default(),
            forge_weapon: "0".into(),
            forge_armor: "0".into(),
            start_hp: start_hp.to_string(),
            ultimate_available: false,
        }
    }
}

#[derive(Default)]
pub struct EncounterConfig {
    pub stalker: bool,
    pub elite: bool,
    pub boss: bool,
    pub shield: bool,
    pub mage: bool,
    pub chapter2: bool,
    pub queen: bool,
    pub mini: bool,
    pub cycle: u8,
    pub practice_phase: String,
}

impl Duel {
    /// Preserve the normal arena's initialization order: class before
    /// equipment/technique, target flags before NG scaling and practice phase,
    /// final entry HP after player gear. A future group can use the same
    /// player build with an inert ordinary target; this does not enable it.
    pub fn configured(loadout: PlayerLoadout, encounter: EncounterConfig) -> Self {
        Self::equipped(encounter.stalker, loadout.gear)
            .with_class(loadout.class)
            .with_technique(loadout.technique)
            .with_q_skill(loadout.q_skill)
            .with_equipment(loadout.weapon, loadout.armor)
            .with_kit(loadout.kit)
            .with_cards(loadout.cards)
            .with_boss_relic(loadout.boss_relic)
            .with_rune(loadout.rune)
            .with_talents(loadout.talents)
            .with_forge(&loadout.forge_weapon, &loadout.forge_armor)
            .with_elite_guard(encounter.elite)
            .with_boss(encounter.boss)
            .with_shield(encounter.shield)
            .with_mage(encounter.mage)
            .with_chapter2(encounter.chapter2, encounter.queen)
            .with_mini(encounter.mini)
            .with_cycle(encounter.cycle)
            .with_start_hp(&loadout.start_hp)
            .with_ultimate_available(loadout.ultimate_available)
            .with_practice_phase(&encounter.practice_phase)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configured_matches_original_builder_for_four_classes_and_encounters() {
        for class in [
            FighterClass::Samurai,
            FighterClass::Barbarian,
            FighterClass::Archer,
            FighterClass::Mage,
        ] {
            for (f, phase, hp, forge_weapon, forge_armor, ultimate_available, cycle) in [
                ([false; 8], "", "17", "3", "2", false, 4),
                (
                    [true, false, false, false, false, false, false, true],
                    "2",
                    "",
                    "2",
                    "1",
                    true,
                    1,
                ),
                (
                    [false, true, true, false, false, true, true, false],
                    "3",
                    "999",
                    "99",
                    "bad",
                    false,
                    255,
                ),
                (
                    [false, false, false, true, true, true, false, true],
                    "nonsense",
                    "-12",
                    "1",
                    "3",
                    true,
                    2,
                ),
            ] {
                let [stalker, elite, boss, shield, mage, chapter2, queen, mini] = f;
                let gear = Gear::from_query("seal");
                let technique = Technique::from_query("arrow-chain");
                let weapon = Weapon::Longbow;
                let armor = Armor::Wind;
                let kit = Kit {
                    head: SetPiece::Wind,
                    hands: SetPiece::Guard,
                    feet: SetPiece::Wind,
                };
                let cards = Cards::from_query("focus,echo,shell");
                let boss_relic = BossRelic::Crown;
                let rune = Rune::Frost;
                let talents = Talents::from_query("1107");
                // Freeze the original Arena::default builder, including its
                // handling of unsupported class/technique/weapon combinations.
                let original = Duel::equipped(stalker, gear)
                    .with_class(class)
                    .with_technique(technique)
                    .with_equipment(weapon, armor)
                    .with_kit(kit)
                    .with_cards(cards)
                    .with_boss_relic(boss_relic)
                    .with_rune(rune)
                    .with_talents(talents)
                    .with_forge(forge_weapon, forge_armor)
                    .with_elite_guard(elite)
                    .with_boss(boss)
                    .with_shield(shield)
                    .with_mage(mage)
                    .with_chapter2(chapter2, queen)
                    .with_mini(mini)
                    .with_cycle(cycle)
                    .with_start_hp(hp)
                    .with_ultimate_available(ultimate_available)
                    .with_practice_phase(phase);
                let actual = Duel::configured(
                    PlayerLoadout {
                        gear,
                        class,
                        technique,
                        q_skill: QSkill::Dash,
                        weapon,
                        armor,
                        kit,
                        cards,
                        boss_relic,
                        rune,
                        talents,
                        forge_weapon: forge_weapon.into(),
                        forge_armor: forge_armor.into(),
                        start_hp: hp.into(),
                        ultimate_available,
                    },
                    EncounterConfig {
                        stalker,
                        elite,
                        boss,
                        shield,
                        mage,
                        chapter2,
                        queen,
                        mini,
                        cycle,
                        practice_phase: phase.into(),
                    },
                );
                assert_eq!(
                    (
                        actual.gear,
                        actual.class,
                        actual.technique,
                        actual.weapon,
                        actual.armor,
                        actual.kit
                    ),
                    (
                        original.gear,
                        original.class,
                        original.technique,
                        original.weapon,
                        original.armor,
                        original.kit
                    )
                );
                assert_eq!(
                    (
                        actual.cards,
                        actual.boss_relic,
                        actual.rune,
                        actual.talents,
                        actual.forge_weapon,
                        actual.forge_armor
                    ),
                    (
                        original.cards,
                        original.boss_relic,
                        original.rune,
                        original.talents,
                        original.forge_weapon,
                        original.forge_armor
                    )
                );
                assert_eq!(
                    (
                        actual.player_hp,
                        actual.start_hp,
                        actual.target_hp,
                        actual.cycle
                    ),
                    (
                        original.player_hp,
                        original.start_hp,
                        original.target_hp,
                        original.cycle
                    )
                );
                assert_eq!(
                    (
                        actual.stalker,
                        actual.elite,
                        actual.boss,
                        actual.shield,
                        actual.mage,
                        actual.chapter2,
                        actual.queen,
                        actual.mini
                    ),
                    (
                        original.stalker,
                        original.elite,
                        original.boss,
                        original.shield,
                        original.mage,
                        original.chapter2,
                        original.queen,
                        original.mini
                    )
                );
                assert_eq!(
                    (
                        actual.practice_phase,
                        actual.boss_phase,
                        actual.elite_phase_two,
                        actual.ultimate_available,
                        actual.ultimate_used
                    ),
                    (
                        original.practice_phase,
                        original.boss_phase,
                        original.elite_phase_two,
                        original.ultimate_available,
                        original.ultimate_used
                    )
                );
                #[cfg(feature = "checkpoint-codec")]
                assert_eq!(
                    serde_json::to_value(&actual).unwrap(),
                    serde_json::to_value(&original).unwrap()
                );
            }
        }
    }
}
