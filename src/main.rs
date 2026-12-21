mod controls;

use macroquad::prelude::*;
use controls::Controls;

const CLASSES: [&str; 5] = [
    "Самурай",
    "Варвар",
    "Лучница",
    "Маг",
    "Паладин",
];

const NAMES: [&str; 5] = [
    "Рэн Такаширо",
    "Бьорн Хальвар",
    "Эйрин Вейл",
    "Люциан Морвейн",
    "Альдрик",
];

const ABILITIES: [&str; 5] = [
    "Лунный разрез",
    "Раскол земли",
    "Дождь стрел",
    "Огненный шар",
    "Разящий свет",
];

const GOALS: [&str; 5] = [
    "Найти убийцу Аи",
    "Спасти свою семью",
    "Заработать свободу",
    "Получить запретную силу",
    "Искупить ошибки прошлого",
];

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Classes,
    Map,
    Battle,
    Reward,
    Death,
    Victory,
    Pause,
}

struct Hero {
    class: usize,
    pos: Vec3,
    hp: f32,
    max_hp: f32,
    damage: f32,
    speed: f32,
    armor: f32,
    stamina: f32,
    energy: f32,
    attack_cd: f32,
    ability_cd: f32,
    dodge_time: f32,
    dodge_dir: Vec3,
    immunity: f32,
    level: u32,
    xp: u32,
    souls: u32,
    potions: u32,
    kills: u32,
}

impl Hero {
    fn new(class: usize) -> Self {
        let hp = [120., 190., 100., 85., 170.][class];

        Self {
            class,
            pos: vec3(0., 0., 6.),
            hp,
            max_hp: hp,
            damage: [27., 42., 23., 30., 25.][class],
            speed: [5.5, 4., 5.8, 4.6, 4.2][class],
            armor: [0.12, 0.15, 0.05, 0.04, 0.35][class],
            stamina: 100.,
            energy: 100.,
            attack_cd: 0.,
            ability_cd: 0.,
            dodge_time: 0.,
            dodge_dir: Vec3::ZERO,
            immunity: 0.,
            level: 1,
            xp: 0,
            souls: 0,
            potions: 3,
            kills: 0,
        }
    }

    fn color(&self) -> Color {
        [MAROON, BROWN, DARKGREEN, PURPLE, GOLD][self.class]
    }

    fn restore(&mut self) {
        self.hp = self.max_hp;
        self.stamina = 100.;
        self.energy = 100.;
        self.potions = 3;
        self.attack_cd = 0.;
        self.ability_cd = 0.;
        self.dodge_time = 0.;
        self.immunity = 0.;
        self.pos = vec3(0., 0., 6.);
    }

    fn add_xp(&mut self, amount: u32) {
        self.xp = self.xp.saturating_add(amount);

        while self.level < 1000 {
            let required = 60 + self.level * 40;

            if self.xp < required {
                break;
            }

            self.xp -= required;
            self.level += 1;
            self.max_hp += 12.;
            self.damage += 3.;
            self.hp = self.max_hp;
        }
    }
}

struct Enemy {
    pos: Vec3,
    hp: f32,
    max_hp: f32,
    damage: f32,
    speed: f32,
    cooldown: f32,
    warning: f32,
    boss: bool,
    flash: f32,
}

struct Effect {
    pos: Vec3,
    radius: f32,
    life: f32,
    color: Color,
}

struct Game {
    screen: Screen,
    hero: Hero,
    enemies: Vec<Enemy>,
    effects: Vec<Effect>,
    cycle: u32,
    cleared: [bool; 3],
    location: usize,
    yaw: f32,
    controls: Controls,
}

impl Game {
    fn new(class: usize) -> Self {
        Self {
            screen: Screen::Map,
            hero: Hero::new(class),
            enemies: Vec::new(),
            effects: Vec::new(),
            cycle: 1,
            cleared: [false; 3],
            location: 0,
            yaw: 0.,
            controls: Controls::new(),
        }
    }

    fn start_battle(&mut self, location: usize) {
        self.location = location;
        self.hero.restore();
        self.enemies.clear();
        self.effects.clear();
        self.yaw = 0.;
        self.controls.reset();

        let count: usize = [3, 5, 1][location];

        let cycle_bonus = (self.cycle - 1) as f32;

        let hp_mult = 1. + cycle_bonus * 0.8;
        let damage_mult = 1. + cycle_bonus * 0.35;

        for i in 0..count {
            let angle =
                i as f32 * std::f32::consts::TAU / count as f32;

            let hp = [65., 95., 650.][location] * hp_mult;

            self.enemies.push(Enemy {
                pos: vec3(
                    angle.sin() * 5.,
                    0.,
                    -5. + angle.cos() * 3.,
                ),
                hp,
                max_hp: hp,
                damage: [12., 16., 28.][location] * damage_mult,
                speed: [1.8, 2.15, 2.5][location]
                    * (1. + cycle_bonus * 0.025).min(1.35),
                cooldown: 0.7 + i as f32 * 0.2,
                warning: 0.,
                boss: location == 2,
                flash: 0.,
            });
        }

        self.screen = Screen::Battle;
    }

    fn nearest(&self) -> Option<Vec3> {
        self.enemies
            .iter()
            .filter(|e| e.hp > 0.)
            .min_by(|a, b| {
                a.pos
                    .distance_squared(self.hero.pos)
                    .total_cmp(
                        &b.pos.distance_squared(self.hero.pos)
                    )
            })
            .map(|e| e.pos)
    }

    fn hit(
        &mut self,
        center: Vec3,
        radius: f32,
        power: f32,
        color: Color,
    ) {
        for enemy in &mut self.enemies {
            if enemy.hp > 0.
                && enemy.pos.distance(center) <= radius
            {
                enemy.hp -= power;
                enemy.flash = 0.15;
            }
        }

        self.effects.push(Effect {
            pos: center,
            radius,
            life: 0.35,
            color,
        });
    }

    fn attack(&mut self) {
        if self.hero.attack_cd > 0.
            || self.hero.stamina < 12.
            || self.hero.dodge_time > 0.
        {
            return;
        }

        let Some(target) = self.nearest() else {
            return;
        };

        let class = self.hero.class;

        let ranged = class == 2 || class == 3;

        let range = if ranged { 18. } else { 3.5 };

        if self.hero.pos.distance(target) > range {
            return;
        }

        self.hero.stamina -= 12.;

        self.hero.attack_cd =
            [0.32, 0.70, 0.43, 0.55, 0.48][class];

        let crit = rand::gen_range(0, 100) < 12;

        let damage = self.hero.damage
            * if crit { 2. } else { 1. };

        let center = if class == 1 {
            self.hero.pos
        } else {
            target
        };

        let radius = if class == 1 { 3.5 } else { 1. };

        self.hit(
            center,
            radius,
            damage,
            if crit { GOLD } else { WHITE },
        );
    }

    fn ability(&mut self) {
        if self.hero.energy < 35.
            || self.hero.ability_cd > 0.
            || self.hero.dodge_time > 0.
        {
            return;
        }

        let Some(target) = self.nearest() else {
            return;
        };

        let damage = self.hero.damage;

        self.hero.energy -= 35.;
        self.hero.ability_cd = 5.;

        match self.hero.class {
            0 => {
                self.hit(target, 3., damage * 3., SKYBLUE);
            }

            1 => {
                self.hit(
                    self.hero.pos,
                    6.,
                    damage * 2.8,
                    ORANGE,
                );
            }

            2 => {
                self.hit(target, 5., damage * 3., GREEN);
            }

            3 => {
                self.hit(target, 5., damage * 3.5, RED);
            }

            4 => {
                self.hit(target, 4., damage * 2.5, GOLD);

                self.hero.hp = (
                    self.hero.hp + self.hero.max_hp * 0.15
                ).min(self.hero.max_hp);
            }

            _ => {}
        }
    }

    fn update(&mut self, dt: f32, dir: Vec3) {
        self.hero.attack_cd =
            (self.hero.attack_cd - dt).max(0.);

        self.hero.ability_cd =
            (self.hero.ability_cd - dt).max(0.);

        self.hero.immunity =
            (self.hero.immunity - dt).max(0.);

        self.hero.stamina =
            (self.hero.stamina + dt * 22.).min(100.);

        self.hero.energy =
            (self.hero.energy + dt * 8.).min(100.);

        if self.hero.dodge_time > 0. {
            self.hero.pos += self.hero.dodge_dir * dt * 11.;

            self.hero.dodge_time =
                (self.hero.dodge_time - dt).max(0.);
        } else {
            self.hero.pos += dir * self.hero.speed * dt;
        }

        if self.hero.pos.length() > 14. {
            self.hero.pos = self.hero.pos.normalize() * 14.;
        }

        for effect in &mut self.effects {
            effect.life -= dt;
        }

        self.effects.retain(|effect| effect.life > 0.);

        for enemy in &mut self.enemies {
            if enemy.hp <= 0. {
                continue;
            }

            enemy.flash = (enemy.flash - dt).max(0.);

            let delta = self.hero.pos - enemy.pos;
            let distance = delta.length();

            let range = if enemy.boss { 3.8 } else { 2.2 };

            let phase = if enemy.boss {
                if enemy.hp < enemy.max_hp * 0.3 {
                    2.
                } else if enemy.hp < enemy.max_hp * 0.65 {
                    1.
                } else {
                    0.
                }
            } else {
                0.
            };

            if enemy.warning > 0. {
                enemy.warning -= dt;

                if enemy.warning <= 0. {
                    if distance < range
                        && self.hero.immunity <= 0.
                    {
                        let damage = enemy.damage
                            * (1. + phase * 0.2)
                            * (1. - self.hero.armor);

                        self.hero.hp -= damage;
                        self.hero.immunity = 0.3;
                    }

                    enemy.cooldown = 1.25 - phase * 0.2;
                }
            } else {
                enemy.cooldown -= dt;

                if distance > range * 0.75 {
                    enemy.pos += delta.normalize_or_zero()
                        * enemy.speed
                        * (1. + phase * 0.15)
                        * dt;
                } else if enemy.cooldown <= 0. {
                    enemy.warning =
                        if enemy.boss { 0.9 } else { 0.65 };
                }
            }
        }

        if self.hero.hp <= 0. {
            self.screen = Screen::Death;
            return;
        }

        let mut gained_xp = 0u32;
        let mut gained_souls = 0u32;

        for enemy in &self.enemies {
            if enemy.hp <= 0. {
                self.hero.kills =
                    self.hero.kills.saturating_add(1);

                gained_xp += if enemy.boss { 500 } else { 35 };

                gained_souls +=
                    if enemy.boss { 1000 } else { 25 };
            }
        }

        self.enemies.retain(|enemy| enemy.hp > 0.);

        self.hero.add_xp(
            (gained_xp as f32
                * (1. + (self.cycle - 1) as f32 * 0.6))
                as u32
        );

        self.hero.souls = self.hero.souls.saturating_add(
            (gained_souls as f32
                * (1. + (self.cycle - 1) as f32 * 0.8))
                as u32
        );

        if self.enemies.is_empty() {
            let first = !self.cleared[self.location];

            self.cleared[self.location] = true;

            self.screen = if self.location == 2 {
                Screen::Victory
            } else if first || rand::gen_range(0, 100) < 15 {
                Screen::Reward
            } else {
                Screen::Map
            };
        }
    }
}

fn config() -> Conf {
    Conf {
        window_title: "Пепел Бездны".to_string(),
        window_width: 1280,
        window_height: 720,
        high_dpi: false,
        ..Default::default()
    }
}

fn scale() -> f32 {
    (screen_width() / 1280.)
        .min(screen_height() / 720.)
        .max(0.01)
}

fn origin() -> Vec2 {
    vec2(
        (screen_width() - 1280. * scale()) / 2.,
        (screen_height() - 720. * scale()) / 2.,
    )
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    let s = scale();
    let o = origin();

    Rect::new(
        o.x + x * s,
        o.y + y * s,
        w * s,
        h * s,
    )
}

fn label(
    font: &Font,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: Color,
) {
    let o = origin();
    let s = scale();

    draw_text_ex(
        text,
        o.x + x * s,
        o.y + y * s,
        TextParams {
            font: Some(font),
            font_size: (size * s).max(1.) as u16,
            color,
            ..Default::default()
        },
    );
}

fn center(
    font: &Font,
    text: &str,
    y: f32,
    size: f32,
    color: Color,
) {
    let width = measure_text(
        text,
        Some(font),
        (size * scale()).max(1.) as u16,
        1.,
    ).width;

    label(
        font,
        text,
        640. - width / (2. * scale()),
        y,
        size,
        color,
    );
}

fn pressed(r: Rect) -> bool {
    let (x, y) = mouse_position();

    if is_mouse_button_pressed(MouseButton::Left)
        && r.contains(vec2(x, y))
    {
        return true;
    }

    touches().iter().any(|t| {
        t.phase == TouchPhase::Started
            && r.contains(t.position)
    })
}

fn held(r: Rect) -> bool {
    let (x, y) = mouse_position();

    if is_mouse_button_down(MouseButton::Left)
        && r.contains(vec2(x, y))
    {
        return true;
    }

    touches().iter().any(|t| {
        !matches!(
            t.phase,
            TouchPhase::Ended | TouchPhase::Cancelled
        ) && r.contains(t.position)
    })
}

fn button(font: &Font, r: Rect, title: &str) -> bool {
    let background = if held(r) {
        Color::from_rgba(91, 60, 34, 245)
    } else {
        Color::from_rgba(27, 24, 35, 235)
    };

    draw_rectangle(r.x, r.y, r.w, r.h, background);

    draw_rectangle_lines(
        r.x,
        r.y,
        r.w,
        r.h,
        2.,
        Color::from_rgba(180, 139, 74, 255),
    );

    let mut size = (24. * scale()).max(1.) as u16;

    let m = measure_text(title, Some(font), size, 1.);

    if m.width > r.w * 0.91 {
        size = (
            size as f32 * r.w * 0.91 / m.width
        ).max(1.) as u16;
    }

    let m = measure_text(title, Some(font), size, 1.);

    draw_text_ex(
        title,
        r.x + (r.w - m.width) * 0.5,
        r.y + r.h * 0.5 + m.height * 0.5,
        TextParams {
            font: Some(font),
            font_size: size,
            color: WHITE,
            ..Default::default()
        },
    );

    pressed(r)
}

fn menu_button(
    font: &Font,
    index: usize,
    text: &str,
) -> bool {
    button(
        font,
        rect(390., 175. + index as f32 * 75., 500., 60.),
        text,
    )
}

fn bar(
    x: f32,
    y: f32,
    width: f32,
    percentage: f32,
    color: Color,
) {
    let r = rect(x, y, width, 18.);

    draw_rectangle(r.x, r.y, r.w, r.h, BLACK);

    draw_rectangle(
        r.x,
        r.y,
        r.w * percentage.clamp(0., 1.),
        r.h,
        color,
    );

    draw_rectangle_lines(
        r.x, r.y, r.w, r.h, 1., GRAY,
    );
}

fn ring(pos: Vec3, radius: f32, color: Color) {
    for i in 0..40 {
        let a = i as f32 * std::f32::consts::TAU / 40.;
        let b =
            (i + 1) as f32 * std::f32::consts::TAU / 40.;

        draw_line_3d(
            pos + vec3(
                a.cos() * radius,
                0.07,
                a.sin() * radius,
            ),
            pos + vec3(
                b.cos() * radius,
                0.07,
                b.sin() * radius,
            ),
            color,
        );
    }
}

fn draw_fighter(
    position: Vec3,
    color: Color,
    size: f32,
    class: Option<usize>,
    swing: f32,
) {
    let bob = (get_time() as f32 * 4.).sin() * 0.025;

    let p = position + Vec3::Y * bob;

    let part = |offset: Vec3, dims: Vec3, c: Color| {
        draw_cube(
            p + offset * size,
            dims * size,
            None,
            c,
        );
    };

    for side in [-1., 1.] {
        part(
            vec3(side * 0.18, 0.35, 0.),
            vec3(0.25, 0.7, 0.32),
            DARKGRAY,
        );

        part(
            vec3(side * 0.18, 0.11, -0.05),
            vec3(0.29, 0.22, 0.44),
            BLACK,
        );
    }

    part(
        vec3(0., 1., 0.),
        vec3(0.72, 0.83, 0.43),
        color,
    );

    part(
        vec3(0., 1.62, 0.),
        vec3(0.48, 0.48, 0.48),
        GRAY,
    );

    part(
        vec3(0., 1.65, -0.25),
        vec3(0.38, 0.1, 0.04),
        BLACK,
    );

    part(
        vec3(-0.47, 1.08, 0.),
        vec3(0.22, 0.7, 0.28),
        color,
    );

    part(
        vec3(0.47, 1.08 + swing, -swing),
        vec3(0.22, 0.7, 0.28),
        color,
    );

    part(
        vec3(0., 0.8, 0.),
        vec3(0.78, 0.13, 0.48),
        BROWN,
    );

    match class {
        Some(0) => {
            part(
                vec3(0., 1.9, 0.),
                vec3(0.84, 0.12, 0.72),
                MAROON,
            );

            part(
                vec3(0.65, 1.45 + swing, -0.25),
                vec3(0.075, 1.65, 0.09),
                WHITE,
            );
        }

        Some(1) => {
            part(
                vec3(0.63, 1.25 + swing, 0.),
                vec3(0.12, 1.65, 0.12),
                BROWN,
            );

            part(
                vec3(0.63, 2. + swing, 0.),
                vec3(0.95, 0.55, 0.25),
                GRAY,
            );
        }

        Some(2) => {
            part(
                vec3(0., 1.8, 0.),
                vec3(0.56, 0.3, 0.55),
                DARKGREEN,
            );

            draw_line_3d(
                p + vec3(0.5, 0.4, 0.) * size,
                p + vec3(0.9, 1.2, 0.) * size,
                GOLD,
            );

            draw_line_3d(
                p + vec3(0.9, 1.2, 0.) * size,
                p + vec3(0.5, 2., 0.) * size,
                GOLD,
            );
        }

        Some(3) => {
            part(
                vec3(0.65, 1.1, 0.),
                vec3(0.11, 2.2, 0.11),
                BROWN,
            );

            draw_sphere(
                p + vec3(0.65, 2.3, 0.) * size,
                0.21 * size,
                None,
                VIOLET,
            );
        }

        Some(4) => {
            part(
                vec3(-0.67, 1., -0.1),
                vec3(0.72, 1.15, 0.16),
                GOLD,
            );

            part(
                vec3(0.65, 1.4 + swing, 0.),
                vec3(0.14, 1.4, 0.12),
                WHITE,
            );
        }

        _ => {
            part(
                vec3(0., 1.63, 0.25),
                vec3(0.34, 0.09, 0.04),
                RED,
            );

            part(
                vec3(0.6, 1.2, 0.),
                vec3(0.15, 1.45, 0.15),
                DARKGRAY,
            );
        }
    }
}

fn render_world(game: &mut Game, dt: f32) {
    game.controls.update(dt);

    if game.controls.lock_target {
        if let Some(target) = game.nearest() {
            game.controls.face_target(
                game.hero.pos,
                target,
                dt,
            );
        }
    }

    game.yaw = game.controls.yaw;

    let camera = game.controls.camera(
        game.hero.pos,
        dt,
    );

    set_camera(&camera);

    draw_cube(
        vec3(0., -0.2, 0.),
        vec3(50., 0.4, 50.),
        None,
        Color::from_rgba(45, 51, 45, 255),
    );

    ring(Vec3::ZERO, 14., DARKGRAY);

    for i in 0..36 {
        let angle = i as f32 * 2.39996;
        let distance = 16. + (i % 5) as f32;

        let p = vec3(
            angle.cos() * distance,
            0.,
            angle.sin() * distance,
        );

        draw_cube(
            p + Vec3::Y * 1.5,
            vec3(0.55, 3., 0.55),
            None,
            BROWN,
        );

        for n in 0..3 {
            draw_cylinder(
                p + Vec3::Y * (2.5 + n as f32 * 0.9),
                0.1,
                1.8 - n as f32 * 0.3,
                2.5,
                None,
                Color::from_rgba(24, 55, 42, 255),
            );
        }
    }

    for i in 0..10 {
        let angle =
            i as f32 * std::f32::consts::TAU / 10.;

        let p = vec3(
            angle.cos() * 15.,
            0.,
            angle.sin() * 15.,
        );

        draw_cube(
            p + Vec3::Y * 2.,
            vec3(1., 4., 1.),
            None,
            GRAY,
        );

        draw_cube(
            p + Vec3::Y * 4.,
            vec3(1.4, 0.3, 1.4),
            None,
            DARKGRAY,
        );

        let fire = 0.25
            + (get_time() as f32 * 5. + i as f32)
                .sin() * 0.04;

        draw_sphere(
            p + Vec3::Y * 4.4,
            fire,
            None,
            ORANGE,
        );
    }

    let hero_color = if game.hero.immunity > 0. {
        SKYBLUE
    } else {
        game.hero.color()
    };

    draw_fighter(
        game.hero.pos,
        hero_color,
        if game.hero.dodge_time > 0. { 0.65 } else { 1. },
        Some(game.hero.class),
        game.hero.attack_cd.min(0.3),
    );

    for enemy in &game.enemies {
        let size = if enemy.boss { 2.1 } else { 1. };

        let color = if enemy.flash > 0. {
            WHITE
        } else if enemy.boss {
            MAROON
        } else {
            DARKGRAY
        };

        draw_fighter(
            enemy.pos,
            color,
            size,
            None,
            0.,
        );

        let p = enemy.pos + Vec3::Y * (2.35 * size);

        draw_cube(
            p,
            vec3(1.6, 0.09, 0.12),
            None,
            BLACK,
        );

        draw_cube(
            p + Vec3::Y * 0.04,
            vec3(
                1.6 * enemy.hp / enemy.max_hp,
                0.1,
                0.13,
            ),
            None,
            RED,
        );

        if enemy.warning > 0. {
            let radius =
                if enemy.boss { 3.8 } else { 2.2 };

            ring(enemy.pos, radius, RED);
            ring(enemy.pos, radius - 0.1, ORANGE);
        }
    }

    for effect in &game.effects {
        let t = 1. - effect.life / 0.35;

        ring(
            effect.pos,
            effect.radius * t,
            effect.color,
        );

        ring(
            effect.pos + Vec3::Y * 0.2,
            effect.radius * t * 0.9,
            effect.color,
        );
    }

    set_default_camera();
}

fn battle_ui(
    game: &mut Game,
    font: &Font,
    dt: f32,
) {
    label(
        font,
        &format!(
            "{}  Ур. {}",
            CLASSES[game.hero.class],
            game.hero.level,
        ),
        25., 33., 25., GOLD,
    );

    bar(
        25., 45., 300.,
        game.hero.hp / game.hero.max_hp,
        RED,
    );

    bar(
        25., 69., 300.,
        game.hero.energy / 100.,
        BLUE,
    );

    bar(
        25., 93., 300.,
        game.hero.stamina / 100.,
        GREEN,
    );

    label(
        font,
        &format!(
            "Души: {}   Врагов: {}",
            game.hero.souls,
            game.enemies.len(),
        ),
        25., 140., 21., WHITE,
    );

    if let Some(boss) =
        game.enemies.iter().find(|e| e.boss)
    {
        center(
            font,
            "КОРОЛЬ ГНИЛИ",
            38., 27., GOLD,
        );

        bar(
            410., 52., 460.,
            boss.hp / boss.max_hp,
            MAROON,
        );
    }

    if button(
        font,
        rect(1120., 20., 135., 55.),
        "Пауза",
    ) || is_key_pressed(KeyCode::Escape)
    {
        game.screen = Screen::Pause;
        return;
    }
    // Управление на компьютере
    if !game.controls.mobile {
        let dir = game.controls.movement;

        // Атака левой кнопкой мыши
        if game.controls.attack
            && !game.controls.block
        {
            game.attack();
        }

        // Уклонение
        if game.controls.dodge
            && game.hero.stamina >= 25.
            && game.hero.dodge_time <= 0.
        {
            game.hero.stamina -= 25.;
            game.hero.dodge_time = 0.4;
            game.hero.immunity = 0.38;

            game.hero.dodge_dir =
                if dir.length() > 0.1 {
                    dir.normalize()
                } else {
                    -game.controls.forward()
                };
        }

        // Лечение
        if game.controls.heal
            && game.hero.potions > 0
            && game.hero.hp < game.hero.max_hp
        {
            game.hero.potions -= 1;

            game.hero.hp = (
                game.hero.hp
                    + game.hero.max_hp * 0.45
            ).min(game.hero.max_hp);
        }

        // Способность класса
        if game.controls.skills[0]
            && !game.controls.block
        {
            game.ability();
        }

        // Бег и замедление при блокировании
        let original_speed = game.hero.speed;

        game.hero.speed =
            game.controls.movement_speed(
                original_speed,
                game.hero.stamina,
            );

        if game.controls.sprint
            && !game.controls.block
            && dir.length() > 0.1
            && game.hero.stamina > 5.
        {
            game.hero.stamina =
                (game.hero.stamina - dt * 38.)
                    .max(0.);
        }

        // Блокирование правой кнопкой мыши
        let original_armor = game.hero.armor;

        if game.controls.block
            && game.hero.stamina > 5.
            && game.hero.dodge_time <= 0.
        {
            game.hero.armor =
                (original_armor + 0.55).min(0.90);

            game.hero.stamina =
                (game.hero.stamina - dt * 30.)
                    .max(0.);

            center(
                font,
                "БЛОК",
                530.,
                25.,
                SKYBLUE,
            );
        }

        // Прицел
        game.controls.draw_crosshair();

        // Компактная панель управления
        let panel = rect(
            270., 620., 740., 80.,
        );

        draw_rectangle(
            panel.x,
            panel.y,
            panel.w,
            panel.h,
            Color::from_rgba(10, 12, 18, 205),
        );

        draw_rectangle_lines(
            panel.x,
            panel.y,
            panel.w,
            panel.h,
            2.,
            Color::from_rgba(172, 136, 71, 230),
        );

        let ability_text =
            if game.hero.ability_cd > 0. {
                format!(
                    "[1] {} — {:.1} сек.",
                    ABILITIES[game.hero.class],
                    game.hero.ability_cd,
                )
            } else {
                format!(
                    "[1] {}",
                    ABILITIES[game.hero.class],
                )
            };

        center(
            font,
            &ability_text,
            650.,
            23.,
            GOLD,
        );

        center(
            font,
            &format!(
                "ЛКМ — Удар   ПКМ — Блок   Space — Перекат   H — Зелье ({})",
                game.hero.potions,
            ),
            682.,
            18.,
            WHITE,
        );

        // Обновление боя
        game.update(dt, dir);

        // Возвращаем базовые характеристики
        game.hero.speed = original_speed;
        game.hero.armor = original_armor;

        // Не отображаем мобильные кнопки на ПК
        return;
    }
    let left = rect(30., 300., 85., 60.);
    let right = rect(130., 300., 85., 60.);

    button(font, left, "<");
    button(font, right, ">");

    if held(left) || is_key_down(KeyCode::Q) {
        game.yaw -= dt * 2.5;
    }

    if held(right) || is_key_down(KeyCode::E) {
        game.yaw += dt * 2.5;
    }

    let mut movement = Vec2::ZERO;

    if is_key_down(KeyCode::W) {
        movement.y += 1.;
    }

    if is_key_down(KeyCode::S) {
        movement.y -= 1.;
    }

    if is_key_down(KeyCode::A) {
        movement.x -= 1.;
    }

    if is_key_down(KeyCode::D) {
        movement.x += 1.;
    }

    let stick = rect(35., 430., 225., 225.);

    let middle = vec2(
        stick.x + stick.w / 2.,
        stick.y + stick.h / 2.,
    );

    draw_circle_lines(
        middle.x,
        middle.y,
        stick.w / 2.,
        4.,
        GRAY,
    );

    let mut pointer = None;

    let (mx, my) = mouse_position();

    if is_mouse_button_down(MouseButton::Left)
        && stick.contains(vec2(mx, my))
    {
        pointer = Some(vec2(mx, my));
    }

    for touch in touches() {
        if stick.contains(touch.position)
            && !matches!(
                touch.phase,
                TouchPhase::Ended | TouchPhase::Cancelled
            )
        {
            pointer = Some(touch.position);
        }
    }

    if let Some(p) = pointer {
        let delta = (p - middle) / (stick.w / 2.);

        movement = vec2(delta.x, -delta.y);

        draw_circle(
            p.x, p.y,
            26. * scale(),
            GOLD,
        );
    } else {
        draw_circle(
            middle.x, middle.y,
            26. * scale(),
            GRAY,
        );
    }

    if movement.length() > 1. {
        movement = movement.normalize();
    }

    let forward = vec3(
        game.yaw.sin(),
        0.,
        -game.yaw.cos(),
    );

    let side = vec3(
        game.yaw.cos(),
        0.,
        game.yaw.sin(),
    );

    let dir =
        forward * movement.y + side * movement.x;

    let attack = rect(1060., 500., 180., 145.);

    button(font, attack, "УДАР");

    if held(attack) || is_key_down(KeyCode::J) {
        game.attack();
    }

    if button(
        font,
        rect(860., 550., 175., 90.),
        "Уклонение",
    ) || is_key_pressed(KeyCode::Space)
    {
        if game.hero.stamina >= 25.
            && game.hero.dodge_time <= 0.
        {
            game.hero.stamina -= 25.;
            game.hero.dodge_time = 0.4;
            game.hero.immunity = 0.38;

            game.hero.dodge_dir =
                if dir.length() > 0.1 {
                    dir.normalize()
                } else {
                    -forward
                };
        }
    }

    if button(
        font,
        rect(1070., 390., 170., 80.),
        &format!("Зелье: {}", game.hero.potions),
    ) || is_key_pressed(KeyCode::H)
    {
        if game.hero.potions > 0
            && game.hero.hp < game.hero.max_hp
        {
            game.hero.potions -= 1;

            game.hero.hp = (
                game.hero.hp + game.hero.max_hp * 0.45
            ).min(game.hero.max_hp);
        }
    }

    let ability_title = if game.hero.ability_cd > 0. {
        format!("{:.1} сек.", game.hero.ability_cd)
    } else {
        ABILITIES[game.hero.class].to_string()
    };

    if button(
        font,
        rect(500., 565., 300., 95.),
        &ability_title,
    ) || is_key_pressed(KeyCode::Key1)
    {
        game.ability();
    }

    game.update(dt, dir);
}

#[macroquad::main(config)]
async fn main() {
    let font = match load_ttf_font("font.ttf").await {
        Ok(font) => font,

        Err(_) => {
            loop {
                clear_background(BLACK);

                draw_text(
                    "Font loading error: font.ttf",
                    30.,
                    70.,
                    30.,
                    RED,
                );

                next_frame().await;
            }
        }
    };

    let mut game = Game::new(0);

    game.screen = Screen::Classes;

    loop {
        let dt = get_frame_time().min(0.04);

        clear_background(
            Color::from_rgba(15, 17, 27, 255)
        );

        match game.screen {
            Screen::Classes => {
                center(
                    &font,
                    "ПЕПЕЛ БЕЗДНЫ",
                    75., 50., GOLD,
                );

                center(
                    &font,
                    "ВЫБЕРИ СВОЕГО ГЕРОЯ",
                    125., 25., GRAY,
                );

                for i in 0..5 {
                    let title = format!(
                        "{} — {}",
                        CLASSES[i],
                        NAMES[i],
                    );

                    if menu_button(&font, i, &title) {
                        game = Game::new(i);
                    }

                    label(
                        &font,
                        GOALS[i],
                        915.,
                        212. + i as f32 * 75.,
                        17.,
                        GRAY,
                    );
                }

                center(
                    &font,
                    "Каждая победа — начало нового цикла",
                    635., 23., GRAY,
                );

                center(
                    &font,
                    "Rust Edition  |  Alpha 0.11",
                    685., 18., GOLD,
                );
            }

            Screen::Map => {
                center(
                    &font,
                    "ПРОКЛЯТЫЙ ЛЕС",
                    65., 43., GOLD,
                );

                center(
                    &font,
                    &format!(
                        "{}  |  Уровень {}  |  Цикл {}",
                        NAMES[game.hero.class],
                        game.hero.level,
                        game.cycle,
                    ),
                    110., 25., WHITE,
                );

                let areas = [
                    "Забытые руины",
                    "Охотничьи угодья — фарм",
                    "Босс — Король гнили",
                ];

                for i in 0..3 {
                    let open = i < 2 || game.cleared[0];

                    let title = if open {
                        areas[i].to_string()
                    } else {
                        format!("{} — закрыто", areas[i])
                    };

                    if menu_button(&font, i, &title) && open {
                        game.start_battle(i);
                    }
                }

                label(
                    &font,
                    "Характеристики",
                    40., 200., 26., GOLD,
                );

                let stats = [
                    format!(
                        "Здоровье: {:.0}",
                        game.hero.max_hp,
                    ),
                    format!(
                        "Урон: {:.0}",
                        game.hero.damage,
                    ),
                    format!(
                        "Защита: {:.0}%",
                        game.hero.armor * 100.,
                    ),
                    format!(
                        "Души: {}",
                        game.hero.souls,
                    ),
                    format!(
                        "Побеждено: {}",
                        game.hero.kills,
                    ),
                    format!(
                        "Опыт: {} / {}",
                        game.hero.xp,
                        60 + game.hero.level * 40,
                    ),
                ];

                for (i, stat) in stats.iter().enumerate() {
                    label(
                        &font,
                        stat,
                        40.,
                        245. + i as f32 * 40.,
                        21.,
                        WHITE,
                    );
                }

                if menu_button(
                    &font, 4,
                    "Купить +3 урона — 100 душ",
                ) && game.hero.souls >= 100
                {
                    game.hero.souls -= 100;
                    game.hero.damage += 3.;
                }

                if menu_button(
                    &font, 5,
                    "Купить +15 здоровья — 100 душ",
                ) && game.hero.souls >= 100
                {
                    game.hero.souls -= 100;
                    game.hero.max_hp += 15.;
                }

                center(
                    &font,
                    GOALS[game.hero.class],
                    665., 23., GRAY,
                );
            }

            Screen::Battle => {
                render_world(&mut game, dt);
                battle_ui(&mut game, &font, dt);
            }

            Screen::Reward => {
                center(
                    &font,
                    "ПОБЕДА",
                    80., 55., GOLD,
                );

                center(
                    &font,
                    "Выбери одно усиление",
                    130., 25., WHITE,
                );

                if menu_button(
                    &font, 0,
                    "Жизненная сила: +25 здоровья",
                ) {
                    game.hero.max_hp += 25.;
                    game.screen = Screen::Map;
                }

                if menu_button(
                    &font, 1,
                    "Закалённая сталь: +6 урона",
                ) {
                    game.hero.damage += 6.;
                    game.screen = Screen::Map;
                }

                if menu_button(
                    &font, 2,
                    "Каменная кожа: +5% защиты",
                ) {
                    game.hero.armor =
                        (game.hero.armor + 0.05).min(0.75);

                    game.screen = Screen::Map;
                }

                if menu_button(
                    &font, 3,
                    "Получить 200 душ",
                ) {
                    game.hero.souls =
                        game.hero.souls.saturating_add(200);

                    game.screen = Screen::Map;
                }
            }

            Screen::Death => {
                center(
                    &font,
                    "ТЫ ПОГИБ",
                    185., 65., RED,
                );

                center(
                    &font,
                    "Даже поражение делает тебя опытнее.",
                    255., 25., GRAY,
                );

                if menu_button(
                    &font, 3,
                    "Вернуться на карту",
                ) {
                    game.screen = Screen::Map;
                }
            }

            Screen::Victory => {
                center(
                    &font,
                    "КОРОЛЬ ГНИЛИ ПОВЕРЖЕН",
                    90., 43., GOLD,
                );

                center(
                    &font,
                    "Испытание первого мира завершено.",
                    155., 25., WHITE,
                );

                center(
                    &font,
                    "Открыт тестовый временной разлом.",
                    215., 24., VIOLET,
                );

                center(
                    &font,
                    "Уровень и усиления сохранятся.",
                    265., 23., GRAY,
                );

                center(
                    &font,
                    "Противники станут сильнее.",
                    305., 23., RED,
                );

                if menu_button(
                    &font, 3,
                    "Начать следующий цикл",
                ) {
                    game.cycle =
                        game.cycle.saturating_add(1);

                    game.cleared = [false; 3];

                    game.hero.restore();

                    game.screen = Screen::Map;
                }

                if menu_button(
                    &font, 4,
                    "Продолжить текущий цикл",
                ) {
                    game.screen = Screen::Map;
                }
            }

            Screen::Pause => {
                center(
                    &font,
                    "ПАУЗА",
                    110., 50., GOLD,
                );

                if menu_button(
                    &font, 1,
                    "Продолжить",
                ) {
                    game.screen = Screen::Battle;
                }

                if menu_button(
                    &font, 2,
                    "Вернуться на карту",
                ) {
                    game.screen = Screen::Map;
                }
            }
        }

        next_frame().await;
    }
}
