use bevy::prelude::*;

use crate::level::LevelGeometry;

pub const FIRING_LINE: Vec2 = crate::ruins::TRAINING_LINE_XZ;
pub const TRIAL_SHOTS: u8 = 10;
const BOARD_RADIUS: f32 = 0.60;
const BOARD_DEPTH: f32 = 0.12;
const TARGET_XZ: [Vec2; 4] = [
    Vec2::new(-10., 10.42),
    Vec2::new(-5., 5.46),
    Vec2::new(-12., -4.60),
    Vec2::new(-3., -14.58),
];

#[derive(Component)]
pub struct TargetBoard {
    base: Vec3,
    moving: bool,
    pub motion: Vec3,
}

impl TargetBoard {
    /// Analytic front-face hit on a circular surface, not a cursor hit test.
    pub fn hit(board: &Transform, from: Vec3, to: Vec3) -> Option<(f32, u32)> {
        let q = board.rotation.inverse();
        let a = q * (from - board.translation);
        let b = q * (to - board.translation);
        let d = b - a;
        if d.z.abs() < 1e-6 {
            return None;
        }
        let face = if d.z < 0.0 {
            BOARD_DEPTH * 0.5
        } else {
            -BOARD_DEPTH * 0.5
        };
        let t = (face - a.z) / d.z;
        if !(0.0..=1.0).contains(&t) {
            return None;
        }
        let r = (a + d * t).truncate().length();
        Self::points(r).map(|p| (t, p))
    }
    fn points(r: f32) -> Option<u32> {
        (r <= BOARD_RADIUS).then(|| {
            if r <= 0.14 {
                100
            } else if r <= 0.34 {
                50
            } else {
                20
            }
        })
    }
}

#[derive(Resource, Default)]
pub struct Trial {
    pub active: bool,
    pub shots: u8,
    pub hits: u8,
    pub score: u32,
    pub pending: u8,
    pub revision: u32,
    pub last_points: Option<u32>,
}

impl Trial {
    pub fn reset(&mut self) {
        *self = Self {
            active: true,
            revision: self.revision.wrapping_add(1),
            ..default()
        };
    }
    pub fn begin_shot(&mut self) -> Option<u32> {
        if self.active {
            self.shots += 1;
            self.pending += 1;
            Some(self.revision)
        } else {
            None
        }
    }
    pub fn resolve(&mut self, serial: Option<u32>, points: Option<u32>) {
        if let Some(points) = points {
            self.last_points = Some(points);
        }
        if serial == Some(self.revision) && self.active {
            self.pending = self.pending.saturating_sub(1);
            if let Some(points) = points {
                self.hits += 1;
                self.score += points;
            }
        }
    }
}

pub fn spawn_range(
    mut commands: Commands,
    geom: Res<LevelGeometry>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if geom.portal {
        return;
    }
    let bark = materials.add(StandardMaterial {
        base_color: Color::srgb(0.27, 0.17, 0.10),
        perceptual_roughness: 0.93,
        ..default()
    });
    let cut = materials.add(StandardMaterial {
        base_color: Color::srgb(0.52, 0.36, 0.20),
        perceptual_roughness: 0.93,
        ..default()
    });
    let paint = |color| StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.84,
        ..default()
    };
    let red = materials.add(paint(Color::srgb(0.53, 0.19, 0.11)));
    let cream = materials.add(paint(Color::srgb(0.74, 0.61, 0.40)));
    let gold = materials.add(paint(Color::srgb(0.91, 0.61, 0.23)));
    let body = meshes.add(
        Cylinder::new(BOARD_RADIUS, BOARD_DEPTH)
            .mesh()
            .resolution(24),
    );
    let rings = [BOARD_RADIUS - 0.045, 0.34, 0.14]
        .map(|r| meshes.add(Cylinder::new(r, 0.011).mesh().resolution(28)));
    let leg = meshes.add(Cylinder::new(0.047, 1.52).mesh().resolution(6));
    let disk_orient = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    for (i, p) in TARGET_XZ.into_iter().enumerate() {
        let base = Vec3::new(p.x, geom.ground(p) + 1.42, p.y);
        let heading = (FIRING_LINE - p).normalize();
        commands
            .spawn((
                Name::new(format!("Мишень {} м", [5, 10, 20, 30][i])),
                Transform::from_translation(base)
                    .with_rotation(Quat::from_rotation_y(heading.x.atan2(heading.y))),
                Visibility::Inherited,
                TargetBoard {
                    base,
                    moving: i == 1,
                    motion: Vec3::ZERO,
                },
            ))
            .with_children(|target| {
                target.spawn((
                    Mesh3d(body.clone()),
                    MeshMaterial3d(cut.clone()),
                    Transform::from_rotation(disk_orient),
                ));
                for (j, m) in [red.clone(), cream.clone(), gold.clone()]
                    .into_iter()
                    .enumerate()
                {
                    target.spawn((
                        Mesh3d(rings[j].clone()),
                        MeshMaterial3d(m),
                        Transform::from_xyz(0., 0., 0.067 + j as f32 * 0.012)
                            .with_rotation(disk_orient),
                    ));
                }
                for side in [-1., 1.] {
                    target.spawn((
                        Mesh3d(leg.clone()),
                        MeshMaterial3d(bark.clone()),
                        Transform::from_xyz(side * 0.32, -0.65, -0.07)
                            .with_rotation(Quat::from_rotation_z(-side * 0.19)),
                    ));
                }
                target.spawn((
                    Mesh3d(leg.clone()),
                    MeshMaterial3d(bark.clone()),
                    Transform::from_xyz(0., -0.62, -0.32)
                        .with_rotation(Quat::from_rotation_x(-0.49)),
                ));
            });
    }
    // A round inset marker makes it clear where the labeled distances begin.
    let y = geom.ground(FIRING_LINE);
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.43, 0.032).mesh().resolution(8))),
        MeshMaterial3d(cream),
        Transform::from_xyz(FIRING_LINE.x, y + 0.013, FIRING_LINE.y),
    ));
}

pub fn move_target(
    time: Res<Time<Fixed>>,
    geom: Res<LevelGeometry>,
    mut boards: Query<(&mut TargetBoard, &mut Transform)>,
) {
    for (mut b, mut t) in &mut boards {
        if b.moving {
            let x = b.base.x + (time.elapsed_secs() * 1.25).sin() * 1.20;
            let previous = t.translation;
            t.translation.x = x;
            t.translation.y = geom.ground(Vec2::new(x, b.base.z)) + 1.42;
            b.motion = t.translation - previous;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_collision_scores_center_or_edges_and_misses() {
        let b = Transform::IDENTITY;
        for (x, p) in [
            (0., Some(100)),
            (0.27, Some(50)),
            (0.48, Some(20)),
            (0.75, None),
        ] {
            let hit =
                TargetBoard::hit(&b, Vec3::new(x, 0., 4.), Vec3::new(x, 0., -1.)).map(|h| h.1);
            assert_eq!(hit, p);
        }
    }
    #[test]
    fn earlier_trial_projectile_does_not_count_after_restart() {
        let mut t = Trial::default();
        t.reset();
        let old = t.begin_shot();
        t.reset();
        t.resolve(old, Some(100));
        assert_eq!((t.score, t.hits, t.pending), (0, 0, 0));
    }
}
