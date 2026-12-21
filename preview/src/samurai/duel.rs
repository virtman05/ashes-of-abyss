#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Move {
    #[default]
    Idle,
    Walk,
    Run,
    Dodge,
    Heavy,
    Light(u8),
    Parry,
    Dash,
    Hit,
    Windup,
    AreaWindup,
    Lunge,
    Retreat,
    Countered,
    Down,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cue {
    #[default]
    Ready,
    Windup,
    AreaWindup,
    LungeWarning,
    LungeMiss,
    Miss,
    Light(u8, u8),
    Dash(u8),
    Heavy(u8),
    Dodge,
    DodgeAvoided,
    AreaBlast,
    NoStamina,
    Parry,
    Hurt(u8),
    Win,
    Loss,
}

#[derive(Clone, Copy, Default)]
pub struct Keys {
    pub light: bool,
    pub parry: bool,
    pub dash: bool,
    pub dodge: bool,
    pub heavy: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Action {
    pub pose: Move,
    pub elapsed: f32,
    contact_done: bool,
}

impl Action {
    fn new(pose: Move) -> Self {
        Self {
            pose,
            elapsed: 0.0,
            contact_done: false,
        }
    }

    pub const fn duration(self) -> f32 {
        match self.pose {
            Move::Light(1) => 0.61,
            Move::Light(2) => 0.64,
            Move::Light(_) => 0.72,
            Move::Parry => 0.49,
            Move::Dash => 0.42,
            Move::Dodge => 0.72,
            Move::Heavy => 0.99,
            Move::Hit => 0.31,
            Move::Windup => 0.67,
            Move::AreaWindup => 1.23,
            Move::Lunge => 0.81,
            Move::Retreat => 0.57,
            Move::Countered => 0.84,
            _ => 1.0,
        }
    }

    fn contact_at(&mut self, time: f32) -> bool {
        if self.contact_done || self.elapsed < time {
            return false;
        }
        self.contact_done = true;
        true
    }

    pub fn free(self) -> bool {
        matches!(self.pose, Move::Idle | Move::Walk | Move::Run)
    }
    pub fn can_dodge(self) -> bool {
        self.free() || matches!(self.pose, Move::Light(_)) && self.elapsed >= LIGHT_CONTACT + 0.06
    }
}

pub const MAX_PLAYER_HP: u8 = 100;
pub const MAX_TARGET_HP: u8 = 96;
pub const STALKER_HP: u8 = 78;
pub const LUNGE_BEGIN: f32 = 0.40;
pub const LUNGE_CONTACT: f32 = 0.68;
pub const DASH_RECHARGE: f32 = 1.35;
pub const HEAVY_RECHARGE: f32 = 3.2;
pub const DODGE_COST: f32 = 26.0;
pub const LIGHT_CONTACT: f32 = 0.25;
pub const HEAVY_CONTACT: f32 = 0.59;
pub const HEAVY_RADIUS: f32 = 3.20;
pub const HEAVY_DAMAGE: u8 = 15;
pub const ENEMY_AREA_CONTACT: f32 = 0.93;
pub const ENEMY_AREA_RADIUS: f32 = 2.65;
pub const DODGE_IFRAME_START: f32 = 0.15;
pub const DODGE_IFRAME_END: f32 = 0.43;
pub const DODGE_MOVEMENT: f32 = 0.62;
const PARRY_RECHARGE: f32 = 0.66;
const PARRY_BEGIN: f32 = 0.05;
const PARRY_END: f32 = 0.25;

pub struct Duel {
    pub player_hp: u8,
    pub target_hp: u8,
    pub stalker: bool,
    pub target_bearing: f32,
    pub player: Action,
    pub target: Action,
    pub cue: Cue,
    pub cue_left: f32,
    pub dash_left: f32,
    pub heavy_left: f32,
    pub stamina: f32,
    stamina_delay: f32,
    pub parry_left: f32,
    pub target_wait: f32,
    pub won: bool,
    pub lost: bool,
    buffered: bool,
    next_area: bool,
}

impl Default for Duel {
    fn default() -> Self {
        Self {
            player_hp: MAX_PLAYER_HP,
            target_hp: MAX_TARGET_HP,
            stalker: false,
            target_bearing: 1.0,
            player: Action::default(),
            target: Action::default(),
            cue: Cue::Ready,
            cue_left: 0.0,
            dash_left: 0.0,
            heavy_left: 0.0,
            stamina: 100.0,
            stamina_delay: 0.0,
            parry_left: 0.0,
            target_wait: 0.7,
            won: false,
            lost: false,
            buffered: false,
            next_area: false,
        }
    }
}

impl Duel {
    pub fn new(stalker: bool) -> Self {
        Self {
            stalker,
            target_hp: if stalker { STALKER_HP } else { MAX_TARGET_HP },
            ..Self::default()
        }
    }

    pub fn input(&mut self, keys: Keys) {
        if self.won || self.lost {
            return;
        }
        if keys.dodge && self.player.can_dodge() {
            if self.stamina < DODGE_COST {
                self.signal(Cue::NoStamina);
                return;
            }
            self.stamina -= DODGE_COST;
            self.stamina_delay = 0.72;
            self.player = Action::new(Move::Dodge);
            self.buffered = false;
            self.signal(Cue::Dodge);
            return;
        }
        if keys.light && matches!(self.player.pose, Move::Light(1 | 2)) {
            self.buffered = true;
        }
        if !self.player.free() {
            return;
        }
        if keys.heavy && self.heavy_left <= 0.0 {
            self.player = Action::new(Move::Heavy);
            self.heavy_left = HEAVY_RECHARGE;
        } else if keys.parry && self.parry_left <= 0.0 {
            self.player = Action::new(Move::Parry);
            self.parry_left = PARRY_RECHARGE;
        } else if keys.dash && self.dash_left <= 0.0 {
            self.player = Action::new(Move::Dash);
            self.dash_left = DASH_RECHARGE;
        } else if keys.light {
            self.player = Action::new(Move::Light(1));
            self.buffered = false;
        }
    }

    fn signal(&mut self, cue: Cue) {
        self.cue = cue;
        self.cue_left = 0.8;
    }

    pub fn tick(&mut self, dt: f32, distance: f32, facing: f32) -> Option<Cue> {
        if self.won || self.lost {
            return None;
        }
        self.cue_left = (self.cue_left - dt).max(0.0);
        self.dash_left = (self.dash_left - dt).max(0.0);
        self.heavy_left = (self.heavy_left - dt).max(0.0);
        self.stamina_delay = (self.stamina_delay - dt).max(0.0);
        if self.stamina_delay == 0.0 {
            self.stamina = (self.stamina + 29.0 * dt).min(100.0);
        }
        self.parry_left = (self.parry_left - dt).max(0.0);
        self.target_wait = (self.target_wait - dt).max(0.0);
        self.player.elapsed += dt;
        self.target.elapsed += dt;
        let attack = match self.player.pose {
            Move::Light(i) => self.player.contact_at(LIGHT_CONTACT).then(|| {
                let damage = [16, 20, 32][i.saturating_sub(1).min(2) as usize];
                (1.72, 0.37, damage, Cue::Light(i, damage))
            }),
            Move::Dash => self
                .player
                .contact_at(0.235)
                .then_some((1.95, 0.12, 31, Cue::Dash(31))),
            Move::Heavy => self.player.contact_at(HEAVY_CONTACT).then_some((
                HEAVY_RADIUS,
                -1.01,
                HEAVY_DAMAGE,
                Cue::Heavy(HEAVY_DAMAGE),
            )),
            _ => None,
        };
        let mut outcome = None;
        if let Some((reach, arc, damage, cue)) = attack {
            if distance <= reach && facing >= arc {
                self.target_hp = self.target_hp.saturating_sub(damage);
                if self.target_hp == 0 {
                    self.won = true;
                    self.target = Action::new(Move::Down);
                    outcome = Some(Cue::Win);
                } else {
                    if !matches!(
                        self.target.pose,
                        Move::Windup | Move::AreaWindup | Move::Lunge
                    ) || self.target.pose == Move::Windup && matches!(cue, Cue::Heavy(_))
                    {
                        self.target = Action::new(Move::Hit);
                        self.target_wait = if matches!(cue, Cue::Light(1 | 2, _)) {
                            0.74
                        } else {
                            0.45
                        };
                    }
                    outcome = Some(cue);
                }
            } else {
                outcome = Some(Cue::Miss);
            }
        }
        let area = self.target.pose == Move::AreaWindup;
        let lunge = self.target.pose == Move::Lunge;
        let attack_contact = if area {
            ENEMY_AREA_CONTACT
        } else if lunge {
            LUNGE_CONTACT
        } else {
            0.57
        };
        if !self.won
            && matches!(
                self.target.pose,
                Move::Windup | Move::AreaWindup | Move::Lunge
            )
            && self.target.contact_at(attack_contact)
        {
            let reach = if area {
                ENEMY_AREA_RADIUS
            } else if lunge {
                1.72
            } else {
                2.04
            };
            let bearing = self.target_bearing.clamp(-1.0, 1.0);
            let across = distance * (1.0 - bearing * bearing).sqrt();
            if distance <= reach && (!lunge || bearing > 0.0 && across <= 0.56) {
                if self.player.pose == Move::Dodge
                    && (DODGE_IFRAME_START..=DODGE_IFRAME_END).contains(&self.player.elapsed)
                {
                    outcome = Some(Cue::DodgeAvoided);
                } else if !area
                    && self.player.pose == Move::Parry
                    && (PARRY_BEGIN..=PARRY_END).contains(&self.player.elapsed)
                    && facing > 0.05
                {
                    self.target = Action::new(Move::Countered);
                    self.target_wait = 0.30;
                    outcome = Some(Cue::Parry);
                } else {
                    let damage = if area {
                        19
                    } else if lunge {
                        21
                    } else {
                        24
                    };
                    self.player_hp = self.player_hp.saturating_sub(damage);
                    self.player = Action::new(if self.player_hp == 0 {
                        Move::Down
                    } else {
                        Move::Hit
                    });
                    self.buffered = false;
                    self.lost = self.player_hp == 0;
                    outcome = Some(if self.lost {
                        Cue::Loss
                    } else {
                        Cue::Hurt(damage)
                    });
                }
            } else if lunge {
                outcome = Some(Cue::LungeMiss);
            } else if area {
                outcome = Some(Cue::AreaBlast);
            }
        }
        if !self.won && !self.lost {
            if !self.player.free() && self.player.elapsed >= self.player.duration() {
                let next = match self.player.pose {
                    Move::Light(i) if i < 3 && self.buffered => Move::Light(i + 1),
                    _ => Move::Idle,
                };
                self.buffered = false;
                self.player = Action::new(next);
            }
            if !self.target.free() && self.target.elapsed >= self.target.duration() {
                if matches!(self.target.pose, Move::Windup | Move::AreaWindup) {
                    self.target_wait = 0.88;
                }
                let retreat =
                    self.stalker && matches!(self.target.pose, Move::Lunge | Move::Countered);
                if self.target.pose == Move::Retreat {
                    self.target_wait = 0.40;
                }
                self.target = if retreat {
                    Action::new(Move::Retreat)
                } else {
                    Action::default()
                };
            }
            if self.target.free() && self.stalker && distance <= 2.85 && self.target_wait <= 0.0 {
                self.target = Action::new(Move::Lunge);
                if outcome.is_none() {
                    outcome = Some(Cue::LungeWarning);
                }
            } else if self.target.free()
                && !self.stalker
                && distance <= 1.9
                && self.target_wait <= 0.0
            {
                let pose = if self.next_area {
                    Move::AreaWindup
                } else {
                    Move::Windup
                };
                self.next_area = !self.next_area;
                self.target = Action::new(pose);
                if outcome.is_none() {
                    outcome = Some(if pose == Move::AreaWindup {
                        Cue::AreaWindup
                    } else {
                        Cue::Windup
                    });
                }
            }
        }
        if let Some(cue) = outcome {
            self.signal(cue);
        }
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(d: &mut Duel, frames: usize, range: f32, facing: f32) {
        for _ in 0..frames {
            d.tick(0.01, range, facing);
        }
    }
    const LIGHT: Keys = Keys {
        light: true,
        parry: false,
        dash: false,
        dodge: false,
        heavy: false,
    };
    const PARRY: Keys = Keys {
        light: false,
        parry: true,
        dash: false,
        dodge: false,
        heavy: false,
    };
    const DASH: Keys = Keys {
        light: false,
        parry: false,
        dash: true,
        dodge: false,
        heavy: false,
    };

    #[test]
    fn one_press_lands_once_and_combo_needs_buffered_presses() {
        let mut d = Duel {
            target_wait: 5.0,
            ..Default::default()
        };
        d.input(LIGHT);
        run(&mut d, 29, 1.2, 1.0);
        assert_eq!(d.target_hp, 80);
        d.input(LIGHT);
        run(&mut d, 61, 1.2, 1.0);
        assert_eq!(d.target_hp, 60);
        d.input(LIGHT);
        run(&mut d, 67, 1.2, 1.0);
        assert_eq!(d.target_hp, 28);
        run(&mut d, 67, 1.2, 1.0);
        assert_eq!(d.target_hp, 28);
    }

    #[test]
    fn out_of_range_or_turned_away_misses_and_dash_has_cooldown() {
        let mut d = Duel {
            target_wait: 5.0,
            ..Default::default()
        };
        d.input(LIGHT);
        run(&mut d, 65, 2.7, 1.0);
        assert_eq!(d.cue, Cue::Miss);
        d.input(LIGHT);
        run(&mut d, 65, 1.4, -1.0);
        assert_eq!(d.target_hp, 96);
        d.input(DASH);
        run(&mut d, 43, 1.85, 1.0);
        assert_eq!(d.target_hp, 65);
        d.input(DASH);
        assert_ne!(d.player.pose, Move::Dash);
    }

    #[test]
    fn parry_disables_telegraphed_hit_only_in_active_window() {
        let mut on_time = Duel {
            target: Action::new(Move::Windup),
            ..Default::default()
        };
        run(&mut on_time, 42, 1.4, 1.0);
        on_time.input(PARRY);
        run(&mut on_time, 20, 1.4, 1.0);
        assert_eq!(on_time.cue, Cue::Parry);
        assert_eq!(on_time.player_hp, 100);
        assert_eq!(on_time.target.pose, Move::Countered);
        let mut early = Duel {
            target: Action::new(Move::Windup),
            ..Default::default()
        };
        early.input(PARRY);
        run(&mut early, 64, 1.4, 1.0);
        assert_eq!(early.player_hp, 76);
        assert_eq!(early.cue, Cue::Hurt(24));
    }

    #[test]
    fn dodge_has_timed_immunity_and_real_stamina_cost() {
        let dodge = Keys {
            dodge: true,
            ..Default::default()
        };
        let mut d = Duel {
            target: Action::new(Move::Windup),
            ..Default::default()
        };
        run(&mut d, 34, 1.4, 1.0);
        d.input(dodge);
        assert_eq!(d.stamina, 74.0);
        run(&mut d, 27, 1.4, 1.0);
        assert_eq!(d.cue, Cue::DodgeAvoided);
        assert_eq!(d.player_hp, 100);
        run(&mut d, 57, 3.0, 1.0);
        assert!(d.stamina > 74.0);
        d.stamina = 10.0;
        d.input(dodge);
        assert_eq!(d.cue, Cue::NoStamina);
        assert!(d.player.free());
        let mut late = Duel {
            target: Action::new(Move::Windup),
            ..Default::default()
        };
        run(&mut late, 9, 1.4, 1.0);
        late.input(dodge);
        run(&mut late, 55, 1.4, 1.0);
        assert_eq!(late.player_hp, 76);
    }

    #[test]
    fn dodge_cancels_only_light_recovery_and_discards_buffered_combo() {
        let dodge = Keys {
            dodge: true,
            ..Default::default()
        };
        let mut d = Duel {
            target_wait: 5.0,
            ..Default::default()
        };
        d.input(LIGHT);
        run(&mut d, 8, 1.4, 1.0);
        d.input(dodge);
        assert_eq!(d.player.pose, Move::Light(1));
        assert_eq!(d.stamina, 100.0);
        d.input(LIGHT);
        run(&mut d, 26, 1.4, 1.0);
        assert_eq!(d.target_hp, 80);
        d.input(dodge);
        assert_eq!(d.player.pose, Move::Dodge);
        assert_eq!(d.stamina, 74.0);
        run(&mut d, 75, 1.4, 1.0);
        assert!(d.player.free());
        assert_eq!(d.target_hp, 80);
        d.input(DASH);
        run(&mut d, 33, 3.0, 1.0);
        d.input(dodge);
        assert_eq!(d.player.pose, Move::Dash);
    }

    #[test]
    fn heavy_sweep_is_radial_slower_and_breaks_windup() {
        let heavy = Keys {
            heavy: true,
            ..Default::default()
        };
        let mut d = Duel {
            target: Action::new(Move::Windup),
            ..Default::default()
        };
        d.input(heavy);
        assert_eq!(d.stamina, 100.0);
        run(&mut d, 53, 3.10, -1.0);
        assert_eq!(d.target_hp, 96);
        run(&mut d, 10, 3.10, -1.0);
        assert_eq!(d.target_hp, 81);
        assert_eq!(d.target.pose, Move::Hit);
        assert_eq!(d.cue, Cue::Heavy(HEAVY_DAMAGE));
        run(&mut d, 43, 3.0, -1.0);
        d.input(heavy);
        assert_ne!(d.player.pose, Move::Heavy);
    }

    #[test]
    fn ground_skill_allows_both_timed_and_geometric_dodges_but_not_parry() {
        let area = || Duel {
            target: Action::new(Move::AreaWindup),
            ..Default::default()
        };
        let mut timed = area();
        run(&mut timed, 70, 2.3, 1.0);
        timed.input(Keys {
            dodge: true,
            ..Default::default()
        });
        run(&mut timed, 27, 2.3, 1.0);
        assert_eq!(timed.cue, Cue::DodgeAvoided);
        assert_eq!(timed.player_hp, 100);

        let mut outside = area();
        run(&mut outside, 96, ENEMY_AREA_RADIUS + 0.1, 1.0);
        assert_eq!(outside.cue, Cue::AreaBlast);
        assert_eq!(outside.player_hp, 100);

        let mut guarding = area();
        run(&mut guarding, 77, 2.3, 1.0);
        guarding.input(PARRY);
        run(&mut guarding, 20, 2.3, 1.0);
        assert_eq!(guarding.cue, Cue::Hurt(19));
        assert_eq!(guarding.player_hp, 81);
    }

    #[test]
    fn stalker_has_its_own_lunge_parry_sidestepping_and_retreat() {
        let start = || Duel {
            target_wait: 0.0,
            ..Duel::new(true)
        };
        let mut d = start();
        assert_eq!(d.target_hp, STALKER_HP);
        run(&mut d, 1, 2.5, 1.0);
        assert_eq!(d.cue, Cue::LungeWarning);
        run(&mut d, 51, 1.3, 1.0);
        d.input(PARRY);
        run(&mut d, 20, 1.3, 1.0);
        assert_eq!(d.cue, Cue::Parry);
        run(&mut d, 88, 2.2, 1.0);
        assert_eq!(d.target.pose, Move::Retreat);

        let mut sidestep = start();
        run(&mut sidestep, 1, 2.5, 1.0);
        sidestep.target_bearing = 0.65;
        run(&mut sidestep, 70, 1.3, 1.0);
        assert_eq!(sidestep.cue, Cue::LungeMiss);
        assert_eq!(sidestep.player_hp, 100);
        run(&mut sidestep, 16, 1.3, 1.0);
        assert_eq!(sidestep.target.pose, Move::Retreat);
        sidestep.target_hp = 14;
        sidestep.input(DASH);
        run(&mut sidestep, 28, 1.3, 1.0);
        assert!(sidestep.won);
    }

    #[test]
    fn win_and_loss_are_terminal_until_reset() {
        let mut win = Duel {
            target_hp: 10,
            ..Default::default()
        };
        win.input(LIGHT);
        run(&mut win, 30, 1.2, 1.0);
        assert!(win.won);
        assert_eq!(win.cue, Cue::Win);
        assert_eq!(win.tick(0.2, 1.0, 1.0), None);
        let mut loss = Duel {
            player_hp: 10,
            target: Action::new(Move::Windup),
            ..Default::default()
        };
        run(&mut loss, 65, 1.2, 1.0);
        assert!(loss.lost);
        assert_eq!(loss.cue, Cue::Loss);
    }
}
