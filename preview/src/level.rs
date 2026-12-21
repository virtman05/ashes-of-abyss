use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Surface {
    Wood,
    Stone,
    Metal,
    Earth,
}

#[derive(Clone, Copy, Debug)]
pub struct Obstacle {
    pub center: Vec3,
    pub half: Vec3,
    pub surface: Surface,
}

#[derive(Resource)]
pub struct LevelGeometry {
    pub portal: bool,
    pub half_size: Vec2,
    pub floor: fn(f32, f32) -> f32,
    pub obstacles: Vec<Obstacle>,
}

impl LevelGeometry {
    pub fn ground(&self, at: Vec2) -> f32 {
        (self.floor)(at.x, at.y)
    }

    pub fn slide(&self, start: Vec2, delta: Vec2, radius: f32) -> Vec2 {
        let n = (delta.length() / 0.1).ceil().max(1.0) as u32;
        let step = delta / n as f32;
        let mut p = start;
        for _ in 0..n {
            if self.passable(p, p + step, radius) {
                p += step;
            } else {
                for d in [Vec2::new(step.x, 0.0), Vec2::new(0.0, step.y)] {
                    if self.passable(p, p + d, radius) {
                        p += d;
                    }
                }
            }
        }
        p
    }

    fn passable(&self, start: Vec2, p: Vec2, r: f32) -> bool {
        let g = self.ground(p);
        (p.abs() + Vec2::splat(r)).cmple(self.half_size).all()
            && g - self.ground(start) <= 0.12 + p.distance(start)
            && self.obstacles.iter().all(|b| {
                let d =
                    (p - Vec2::new(b.center.x, b.center.z)).abs() - Vec2::new(b.half.x, b.half.z);
                d.max(Vec2::ZERO).length_squared() >= r * r
                    || b.center.y + b.half.y <= g + 0.14
                    || b.center.y - b.half.y >= g + 1.7
            })
    }

    pub fn visible_distance(&self, focus: Vec3, ray: Vec3, distance: f32, radius: f32) -> f32 {
        self.cast(focus, focus + ray * distance, radius)
            .map_or(distance, |(t, _)| (distance * t - 0.035).max(0.0))
    }

    /// Nearest collision fraction on the segment. Terrain is sampled on the same heightfield
    /// used by movement; built structures are analytic AABBs and cannot be tunneled through.
    pub fn cast(&self, from: Vec3, to: Vec3, padding: f32) -> Option<(f32, Surface)> {
        let delta = to - from;
        let mut hit = None;
        for b in &self.obstacles {
            if let Some(t) = segment_aabb(from, delta, b.center, b.half + Vec3::splat(padding)) {
                if hit.is_none_or(|(best, _)| t < best) {
                    hit = Some((t, b.surface));
                }
            }
        }
        let limit = hit.map_or(1.0, |(t, _)| t);
        let steps = ((delta.length() * limit) / 0.24).ceil().max(1.0) as u32;
        let mut previous = 0.0;
        for i in 0..=steps {
            let t = limit * i as f32 / steps as f32;
            let p = from + t * delta;
            if p.y - padding <= self.ground(Vec2::new(p.x, p.z)) {
                let (mut lo, mut hi) = (previous, t);
                for _ in 0..7 {
                    let mid = (lo + hi) / 2.0;
                    let p = from + mid * delta;
                    if p.y - padding <= self.ground(Vec2::new(p.x, p.z)) {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                return Some((hi, Surface::Earth));
            }
            previous = t;
        }
        hit
    }
}

pub fn segment_aabb(from: Vec3, delta: Vec3, center: Vec3, half: Vec3) -> Option<f32> {
    let relative = from - center;
    let (mut enter, mut exit) = (0.0_f32, 1.0_f32);
    for a in 0..3 {
        if delta[a].abs() < 1e-7 {
            if relative[a].abs() > half[a] {
                return None;
            }
        } else {
            let t1 = (-half[a] - relative[a]) / delta[a];
            let t2 = (half[a] - relative[a]) / delta[a];
            enter = enter.max(t1.min(t2));
            exit = exit.min(t1.max(t2));
            if enter > exit {
                return None;
            }
        }
    }
    Some(enter)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swept_wall_crosses_at_first_face() {
        let t = segment_aabb(
            Vec3::Z,
            Vec3::NEG_Z * 40.0,
            Vec3::NEG_Z * 5.0,
            Vec3::new(2., 2., 0.02),
        )
        .unwrap();
        assert!((t - 5.98 / 40.0).abs() < 1e-5);
        assert!(segment_aabb(
            Vec3::new(3., 0., 1.),
            Vec3::NEG_Z * 40.0,
            Vec3::NEG_Z * 5.0,
            Vec3::new(2., 2., 0.02)
        )
        .is_none());
    }
    #[test]
    fn camera_and_arrows_share_the_wall() {
        let g = LevelGeometry {
            portal: false,
            half_size: Vec2::splat(30.),
            floor: |_, _| 0.,
            obstacles: vec![Obstacle {
                center: Vec3::new(0., 2., -3.),
                half: Vec3::new(2., 2., 0.2),
                surface: Surface::Stone,
            }],
        };
        assert!(g.visible_distance(Vec3::Y, Vec3::NEG_Z, 6., 0.18) < 2.8);
        assert_eq!(
            g.cast(Vec3::Y, Vec3::new(0., 1., -10.), 0.).unwrap().1,
            Surface::Stone
        );
        assert_eq!(g.cast(Vec3::Y, Vec3::NEG_Y, 0.).unwrap().1, Surface::Earth);
    }
}
