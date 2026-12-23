//! Visual-only classification. No combat state is changed here.
use super::duel::{Action, Cue, Move, Shot};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ImpactKind {
    Basic,
    FinishingLight,
    Dash,
    Heavy,
    Projectile(Shot),
    Ultimate,
}

impl ImpactKind {
    pub(super) fn power(self) -> bool {
        !matches!(self, Self::Basic | Self::Projectile(Shot::Normal))
    }
}

/// HP decrease beyond periodic ticks is an authoritative damaging contact.
/// Prefer the actual contact cue and actual incoming Flight, never whatever
/// pose the player happens to hold when a previously released shot arrives.
/// An overlapping ultimate plus an ambiguous overwritten cue is rendered as
/// generic damage, rather than inventing a particular landed skill.
pub(super) fn confirmed_impact(
    hp_delta: u16,
    periodic: u8,
    cue: Option<Cue>,
    incoming: Option<Shot>,
    action: Action,
    heavy_contact: bool,
    dash_contact: bool,
    ult_impacts: u8,
) -> Option<ImpactKind> {
    use ImpactKind::*;
    if hp_delta <= u16::from(periodic) {
        return None;
    }
    let kind = match cue {
        Some(Cue::Arrow(shot, _)) => Projectile(shot),
        Some(Cue::Light(3, _)) => FinishingLight,
        Some(Cue::Light(..)) => Basic,
        Some(Cue::Dash(_)) => Dash,
        Some(Cue::Heavy(_)) => Heavy,
        Some(Cue::UltimateImpact(..)) if incoming.is_none() && !heavy_contact && !dash_contact => {
            Ultimate
        }
        _ if ult_impacts != 0 => {
            if incoming.is_none()
                && !heavy_contact
                && !dash_contact
                && !matches!(action.pose, Move::Light(_))
            {
                Ultimate
            } else {
                Basic
            }
        }
        // Phase/win, posture and incoming-player-damage cues can supersede
        // the successful target contact. Flight takes precedence in Duel.
        _ if incoming.is_some() && !matches!(cue, Some(Cue::ShieldBlock | Cue::Miss)) => {
            Projectile(incoming.unwrap())
        }
        _ if heavy_contact && !matches!(cue, Some(Cue::ShieldBlock | Cue::Miss)) => Heavy,
        _ if dash_contact && !matches!(cue, Some(Cue::ShieldBlock | Cue::Miss)) => Dash,
        _ => Basic,
    };
    Some(kind)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn action(pose: Move) -> Action {
        let mut a = Action::default();
        a.pose = pose;
        a
    }
    #[test]
    fn actual_projectile_outlives_current_action_and_overwritten_cue() {
        for pose in [Move::Dodge, Move::Heavy, Move::Idle] {
            let a = action(pose);
            for shot in [Shot::Normal, Shot::Pierce, Shot::Volley] {
                assert_eq!(
                    confirmed_impact(
                        18,
                        0,
                        Some(Cue::ElitePhase),
                        Some(shot),
                        a,
                        pose == Move::Heavy,
                        false,
                        0
                    ),
                    Some(ImpactKind::Projectile(shot))
                );
            }
        }
    }

    #[test]
    fn no_target_effect_from_miss_block_reflection_or_periodic_only() {
        let a = action(Move::Heavy);
        for cue in [Cue::Miss, Cue::ShieldBlock, Cue::Hurt(12)] {
            assert_eq!(
                confirmed_impact(0, 0, Some(cue), Some(Shot::Pierce), a, true, false, 0),
                None
            );
            assert_eq!(
                confirmed_impact(8, 8, Some(cue), Some(Shot::Pierce), a, true, false, 0),
                None
            );
        }
    }

    #[test]
    fn distinct_actual_contact_and_ambiguous_simultaneous_pulse() {
        let a = action(Move::Heavy);
        assert_eq!(
            confirmed_impact(8, 0, Some(Cue::StanceFinisher(8)), None, a, true, false, 0),
            Some(ImpactKind::Heavy)
        );
        assert_eq!(
            confirmed_impact(
                8,
                0,
                Some(Cue::ElitePhase),
                None,
                action(Move::Dash),
                false,
                true,
                0
            ),
            Some(ImpactKind::Dash)
        );
        assert_eq!(
            confirmed_impact(
                10,
                0,
                Some(Cue::UltimateImpact(
                    super::super::duel::FighterClass::Mage,
                    10
                )),
                Some(Shot::Pierce),
                a,
                true,
                false,
                1
            ),
            Some(ImpactKind::Basic)
        );
        assert!(!ImpactKind::Projectile(Shot::Normal).power());
        assert!(ImpactKind::Projectile(Shot::Pierce).power());
    }
}
