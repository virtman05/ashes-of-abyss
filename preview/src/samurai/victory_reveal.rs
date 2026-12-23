//! Presentation-only clock. Never serialized: a restored terminal checkpoint
//! settles immediately rather than replaying a cinematic or allowing combat.
#[derive(Default)]
pub(super) struct VictoryReveal(Option<f32>);

const SECONDS: f32 = 0.9;

/// Only Samurai and loaded rigs. Ordinary campaign fights remain instant;
/// ordinary free practice permits testing the actual authored clip quickly.
pub(super) fn eligible(samurai: bool, elite: bool, campaign: bool, ready: bool) -> bool {
    samurai && (elite || !campaign) && ready
}

impl VictoryReveal {
    pub(super) fn begin(&mut self) {
        self.0 = Some(0.0);
    }

    pub(super) fn phase(&self) -> Option<f32> {
        self.0.map(|elapsed| (elapsed / SECONDS).clamp(0.0, 1.0))
    }

    /// True only when the result may be posted. A default (including after
    /// checkpoint restore) has no cinematic and never delays settlement.
    pub(super) fn result_due(&mut self, real_delta: f32, result_posted: bool) -> bool {
        !result_posted && self.advance(real_delta)
    }

    fn advance(&mut self, real_delta: f32) -> bool {
        let Some(elapsed) = &mut self.0 else {
            return true;
        };
        if real_delta.is_finite() && real_delta >= 0.0 {
            *elapsed = (*elapsed + real_delta).min(SECONDS);
        }
        *elapsed >= SECONDS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eligibility_excludes_ordinary_campaign_and_other_classes() {
        for campaign in [false, true] {
            for elite in [false, true] {
                assert_eq!(eligible(true, elite, campaign, true), elite || !campaign);
                assert!(!eligible(false, elite, campaign, true));
                assert!(!eligible(true, elite, campaign, false));
            }
        }
    }

    #[test]
    fn slow_frame_and_restore_post_only_once() {
        for fresh in [false, true] {
            let mut reveal = VictoryReveal::default();
            if fresh {
                reveal.begin();
            }
            let mut posted = false;
            let mut messages = 0;
            for dt in [0.1, 1.7, 0.1, 0.8] {
                if reveal.result_due(dt, posted) {
                    posted = true;
                    messages += 1;
                }
            }
            assert_eq!(messages, 1);
        }
    }

    #[test]
    fn terminal_restore_has_no_replay() {
        let mut reveal = VictoryReveal::default();
        assert_eq!(reveal.phase(), None);
        assert!(reveal.advance(0.0));
    }

    #[test]
    fn one_bounded_clip_clock_preserves_terminal_result() {
        let mut reveal = VictoryReveal::default();
        reveal.begin();
        assert_eq!(reveal.phase(), Some(0.0));
        assert!(!reveal.advance(0.45));
        assert_eq!(reveal.phase(), Some(0.5));
        assert!(!reveal.advance(f32::NAN));
        assert!(!reveal.advance(-99.0));
        assert!(reveal.advance(0.45));
        assert_eq!(reveal.phase(), Some(1.0));
        assert!(reveal.advance(10.0));
        assert_eq!(reveal.phase(), Some(1.0));
        reveal = VictoryReveal::default();
        assert!(reveal.advance(0.0));
    }
}
