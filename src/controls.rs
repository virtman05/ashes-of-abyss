use macroquad::prelude::*;

pub struct Controls {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub sensitivity: f32,

    pub movement: Vec3,

    pub attack: bool,
    pub block: bool,
    pub dodge: bool,
    pub sprint: bool,
    pub heal: bool,

    pub skills: [bool; 4],

    pub lock_target: bool,
    pub mobile: bool,

    previous_mouse: Option<Vec2>,
    previous_touch: Option<(u64, Vec2)>,

    smooth_distance: f32,
    smooth_position: Option<Vec3>,
}

impl Controls {
    pub fn new() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.30,
            distance: 5.5,
            sensitivity: 0.004,

            movement: Vec3::ZERO,

            attack: false,
            block: false,
            dodge: false,
            sprint: false,
            heal: false,

            skills: [false; 4],

            lock_target: false,
            mobile: false,

            previous_mouse: None,
            previous_touch: None,

            smooth_distance: 5.5,
            smooth_position: None,
        }
    }

    pub fn reset(&mut self) {
        self.yaw = 0.0;
        self.pitch = 0.30;
        self.distance = 5.5;

        self.smooth_distance = 5.5;
        self.smooth_position = None;

        self.previous_mouse = None;
        self.previous_touch = None;

        self.lock_target = false;
    }

    pub fn detect_device(&mut self) {
        if !touches().is_empty() {
            if !self.mobile {
                self.previous_mouse = None;
            }

            self.mobile = true;
        }

        if is_key_pressed(KeyCode::W)
            || is_key_pressed(KeyCode::A)
            || is_key_pressed(KeyCode::S)
            || is_key_pressed(KeyCode::D)
        {
            self.mobile = false;
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.detect_device();

        self.attack = false;
        self.block = false;
        self.dodge = false;
        self.sprint = false;
        self.heal = false;

        self.skills = [false; 4];
        self.movement = Vec3::ZERO;

        if self.mobile {
            self.touch_camera();
        } else {
            self.desktop_controls(dt);
        }

        let smoothing = 1.0 - (-12.0 * dt).exp();

        self.smooth_distance +=
            (self.distance - self.smooth_distance)
                * smoothing;
    }

    fn desktop_controls(&mut self, dt: f32) {
        let (mx, my) = mouse_position();

        let current = vec2(mx, my);

        if let Some(previous) = self.previous_mouse {
            let delta = current - previous;

            if delta.length() < 250.0 {
                self.yaw += delta.x * self.sensitivity;

                self.pitch +=
                    delta.y * self.sensitivity * 0.7;
            }
        }

        self.previous_mouse = Some(current);

        self.pitch = self.pitch.clamp(0.08, 1.05);

        let (_, wheel) = mouse_wheel();

        if wheel != 0.0 {
            self.distance -= wheel.signum() * 0.5;

            self.distance =
                self.distance.clamp(2.8, 10.0);
        }

        if is_key_down(KeyCode::Q) {
            self.yaw -= dt * 2.5;
        }

        if is_key_down(KeyCode::E) {
            self.yaw += dt * 2.5;
        }

        let mut input = Vec2::ZERO;

        if is_key_down(KeyCode::W) {
            input.y += 1.0;
        }

        if is_key_down(KeyCode::S) {
            input.y -= 1.0;
        }

        if is_key_down(KeyCode::A) {
            input.x -= 1.0;
        }

        if is_key_down(KeyCode::D) {
            input.x += 1.0;
        }

        if input.length() > 1.0 {
            input = input.normalize();
        }

        self.movement =
            self.forward() * input.y
                + self.right() * input.x;

        self.attack =
            is_mouse_button_down(MouseButton::Left)
                || is_key_down(KeyCode::J);

        self.block =
            is_mouse_button_down(MouseButton::Right);

        self.dodge =
            is_key_pressed(KeyCode::Space);

        self.sprint =
            is_key_down(KeyCode::LeftShift);

        self.heal =
            is_key_pressed(KeyCode::H);

        self.skills[0] =
            is_key_pressed(KeyCode::Key1);

        self.skills[1] =
            is_key_pressed(KeyCode::Key2);

        self.skills[2] =
            is_key_pressed(KeyCode::Key3);

        self.skills[3] =
            is_key_pressed(KeyCode::Key4);

        if is_mouse_button_pressed(MouseButton::Middle) {
            self.lock_target = !self.lock_target;
        }
    }

    fn touch_camera(&mut self) {
        let width = screen_width();
        let height = screen_height();

        let mut active = None;

        for touch in touches() {
            if matches!(
                touch.phase,
                TouchPhase::Ended
                    | TouchPhase::Cancelled
            ) {
                continue;
            }

            let p = touch.position;

            let camera_zone =
                p.x > width * 0.35
                    && p.x < width * 0.82
                    && p.y < height * 0.72;

            if !camera_zone {
                continue;
            }

            active = Some((touch.id, p));

            if let Some((old_id, old_pos)) =
                self.previous_touch
            {
                if old_id == touch.id {
                    let delta = p - old_pos;

                    self.yaw += delta.x * 0.007;

                    self.pitch += delta.y * 0.004;
                }
            }

            break;
        }

        self.previous_touch = active;

        self.pitch = self.pitch.clamp(0.08, 1.05);
    }

    pub fn forward(&self) -> Vec3 {
        vec3(
            self.yaw.sin(),
            0.0,
            -self.yaw.cos(),
        )
    }

    pub fn right(&self) -> Vec3 {
        vec3(
            self.yaw.cos(),
            0.0,
            self.yaw.sin(),
        )
    }

    pub fn face_target(
        &mut self,
        hero: Vec3,
        target: Vec3,
        dt: f32,
    ) {
        let delta = target - hero;

        if delta.length_squared() < 0.01 {
            return;
        }

        let desired =
            delta.x.atan2(-delta.z);

        let difference = desired - self.yaw;

        let shortest = difference
            .sin()
            .atan2(difference.cos());

        self.yaw += shortest
            * (1.0 - (-10.0 * dt).exp());
    }

    pub fn camera(
        &mut self,
        hero: Vec3,
        dt: f32,
    ) -> Camera3D {
        let forward = self.forward();
        let right = self.right();

        let target =
            hero
                + Vec3::Y * 1.35
                + forward * 0.65;

        let horizontal =
            self.smooth_distance * self.pitch.cos();

        let vertical =
            self.smooth_distance * self.pitch.sin();

        let desired =
            target
                - forward * horizontal
                + Vec3::Y * vertical
                + right * 0.45;

        let mut position = match self.smooth_position {
            Some(previous) => {
                let t = 1.0 - (-18.0 * dt).exp();

                previous.lerp(desired, t)
            }

            None => desired,
        };

        position.y = position.y.max(0.65);

        self.smooth_position = Some(position);

        Camera3D {
            position,
            target,
            up: Vec3::Y,
            fovy: 55.0_f32.to_radians(),
            ..Default::default()
        }
    }

    pub fn movement_speed(
        &self,
        base_speed: f32,
        stamina: f32,
    ) -> f32 {
        if self.block {
            base_speed * 0.45
        } else if self.sprint && stamina > 5.0 {
            base_speed * 1.65
        } else {
            base_speed
        }
    }

    pub fn draw_crosshair(&self) {
        if self.mobile {
            return;
        }

        let x = screen_width() * 0.5;
        let y = screen_height() * 0.5;

        let color = if self.lock_target {
            GOLD
        } else {
            Color::from_rgba(235, 225, 200, 180)
        };

        draw_circle_lines(
            x,
            y,
            5.0,
            1.5,
            color,
        );

        for side in [-1.0_f32, 1.0] {
            draw_line(
                x + side * 8.0,
                y,
                x + side * 13.0,
                y,
                1.5,
                color,
            );

            draw_line(
                x,
                y + side * 8.0,
                x,
                y + side * 13.0,
                1.5,
                color,
            );
        }
    }
}
