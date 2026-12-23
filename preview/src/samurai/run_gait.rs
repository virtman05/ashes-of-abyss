//! Distance clock for the normal player Run loop only. Combat clocks are separate.
// Both bundled actor rigs share the same 0.9333s Run animation. Sampled through
// the complete rig hierarchy, near-ground ball_l/r move back ~5.91 m/s in the
// authored clip. Use 5.9 m/s to reduce planted-foot slip, independently of FPS.
const RUN_PLANTED_METRES_PER_CLIP_SECOND: f32 = 5.9;
// Normal player movement is at most 5.3 m/s * 0.05 s = 0.265 m/update.
// Ignore restart/checkpoint teleports rather than scrub through many steps.
const MAX_RUN_STEP: f32 = 0.75;

#[derive(Default)]
pub(super) struct RunGait {
    previous: Option<[f32; 2]>,
    clip_seconds: f32,
}

impl RunGait {
    /// Observe actual root position, after all collision and movement clamps.
    pub(super) fn observe(&mut self, position: [f32; 2]) -> Option<f32> {
        if !position.into_iter().all(f32::is_finite) {
            self.previous = None;
            self.clip_seconds = 0.0;
            return None;
        }
        let previous = self.previous.replace(position)?;
        let distance = (position[0] - previous[0]).hypot(position[1] - previous[1]);
        if distance > MAX_RUN_STEP {
            self.clip_seconds = 0.0;
            return None;
        }
        Some(distance)
    }

    /// A blocked root must not keep walking in place. A first observation or
    /// checkpoint teleport has no displacement sample yet, and isn't a block.
    pub(super) fn blocked(distance: Option<f32>) -> bool {
        distance.is_some_and(|metres| metres < 0.001)
    }

    /// Seek the loop by actual travel; never use wall-clock time or alter combat.
    pub(super) fn seek(
        &mut self,
        running: bool,
        distance: Option<f32>,
        duration: f32,
    ) -> Option<f32> {
        if !running || !duration.is_finite() || duration <= 0.0 {
            self.clip_seconds = 0.0;
            return None;
        }
        let step = distance.unwrap_or(0.0) / RUN_PLANTED_METRES_PER_CLIP_SECOND;
        self.clip_seconds = (self.clip_seconds + step).rem_euclid(duration);
        Some(self.clip_seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_travel_has_same_gait_phase_at_different_update_rates() {
        let mut fast = RunGait::default();
        let mut slow = RunGait::default();
        assert_eq!(fast.observe([0.0, 0.0]), None);
        assert_eq!(slow.observe([0.0, 0.0]), None);
        for i in 1..=60 {
            let distance = fast.observe([0.0, i as f32 * 0.0775]);
            fast.seek(true, distance, 0.9333333);
        }
        for i in 1..=20 {
            let distance = slow.observe([0.0, i as f32 * 0.2325]);
            slow.seek(true, distance, 0.9333333);
        }
        assert!((fast.clip_seconds - slow.clip_seconds).abs() < 1e-5);
        assert!((fast.clip_seconds - 4.65 / 5.9).abs() < 1e-5);
    }

    #[test]
    fn clipped_step_wall_and_nonrun_reset_never_churn_the_feet() {
        let mut gait = RunGait::default();
        gait.observe([5.0, 0.0]);
        let distance = gait.observe([5.1, 0.0]);
        let before = gait.seek(true, distance, 0.9333333).unwrap();
        assert!((before - 0.1 / 5.9).abs() < 1e-5);
        let distance = gait.observe([5.1, 0.0]);
        assert!(RunGait::blocked(distance));
        assert_eq!(gait.seek(true, distance, 0.9333333), Some(before));
        assert_eq!(gait.seek(false, distance, 0.9333333), None);
        assert_eq!(gait.clip_seconds, 0.0);
        // A dodge or hit moves roots, but the normal Run clock stays reset.
        let distance = gait.observe([1.0, 1.0]);
        assert_eq!(distance, None);
        assert!(!RunGait::blocked(distance));
        assert_eq!(gait.seek(false, distance, 0.9333333), None);
        let distance = gait.observe([1.2, 1.0]);
        assert!((gait.seek(true, distance, 0.9333333).unwrap() - 0.2 / 5.9).abs() < 1e-5);
    }

    #[test]
    fn phase_wraps_and_invalid_position_does_not_poison_future_steps() {
        let mut gait = RunGait::default();
        gait.observe([0.0, 0.0]);
        for i in 1..=100 {
            let distance = gait.observe([0.0, i as f32 * 0.1]);
            let time = gait.seek(true, distance, 0.9333333).unwrap();
            assert!((0.0..0.9333333).contains(&time));
        }
        assert_eq!(gait.observe([f32::NAN, 1.0]), None);
        assert_eq!(gait.observe([2.0, 2.0]), None);
        assert_eq!(gait.seek(true, None, 0.9333333), Some(0.0));
    }
}
