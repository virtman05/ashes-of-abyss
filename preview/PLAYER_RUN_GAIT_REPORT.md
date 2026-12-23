# Player Run distance clock — isolated quality correction

## Concrete issue and evidence
Old `visual.rs::animate` played player Run at fixed 1.15x Bevy animation speed, while `mod.rs::update_duel` moved Samurai/Barbarian/Mage at 4.65m/s and Eirin 5.3m/s using simulation delta capped at 0.05s. Running at collisions/arena bounds still selected Run even when actual root travel was zero. Bevy's independent animation clock can advance more during slow renderer frames than gameplay moves. This produces an analytically identifiable foot-slide/stride-rate mismatch, not a physical-phone measurement.

Read-only FK audit `audit_run_clip.py` over full animated rig chains, 241 time samples; linearly interpolated translations and quaternion slerp; measured ball_l/r +Z backward velocity while near ground (within 0.045m of each foot minimum). Both exact models share these curves: Run duration0.933333s; median planted velocity5.9125/5.9128m/s; pelvis +Z span0.0001m (in-place). Walk1.333333s and median0.9834/0.9918m/s. GLB SHA in `gait-audit.log`. Nominal old Run 1.15*5.91≈6.80m/s backward foot sweep, vs actual 4.65/5.3; approximate residual slip 2.15/1.50m/s before low-FPS mismatch. Nominal distance-derived clip rates 0.79x/0.90x at those actual movement values. These are estimated planted-stance speeds, not a full foot-lock IK solution; art retains the authored run and actual movement speed remains unchanged.

## Isolated correction
`run_gait.rs` per-animation-instance position tracker and phase clock, `visual.rs` integration. Existing chained order calculates actual root transform in `update_duel`, then `animate` reads the player Actor root after collision and bounds. Only ordinary player `Move::Run` with actual named `Run` clip uses speed0 and seek by actual planar displacement/5.9m per clip second (wrap duration). No wall clock. Zero root movement visually blends to Idle, without changing simulation pose/input/position. Nonrun and teleports clear clock; max expected ordinary movement per update0.265m, >0.75m reset threshold prevents restart/checkpoint scrub. Old attack/dodge/hit/contact phase code and enemy animation paths remain unchanged. No added per-frame asset allocation. One-time actual seek and zero-travel diagnostics are emitted only if existing read-only telemetry was enabled before scene-ready; production has no new logging.

## Verification
3 native pure unit tests pass: same 4.65m travel at 60/20 updates produces same seek time, clipped step/zero/attack/restart reset, duration wrapping and invalid coordinate handling. `cargo check --locked --target wasm32-unknown-unknown` passed final isolated source (only preexisting Surface::Metal warning). Browser test `preview/tests/player-gait-browser.cjs` prepared for next exact compiled CI artifact: actual key movement/telemetry, seek log matches measured first step, wall zero-travel visual Idle, actual normal release and dodge cancel. It has NOT yet run on compiled candidate; no pretend actual animation visual proof/phone FPS. No game rules, assets, root or group branch changes, no publication.

Exact actual Chromium: acc8d38, CI51240255390, normal archive17623288896,
SHA256 5b3a70feb455eb5ea537397b12750ed53b09915d82d637f87b14115b6f80e269.
Actual arrow-class Run step0.2454m /5.9 = seek0.0416s, play speed0.0;
actual clamped wall with zero travel triggered visual Idle, actual ordinary
release and held-attack dodge cancellation passed. No page/HTTP errors.
This verifies source/runtime displacement clock, not a subjective human
animation acceptance or physical-device performance measurement.
