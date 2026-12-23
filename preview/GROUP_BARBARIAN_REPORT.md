# Gated group-training milestone: standard Barbarian

Isolated copy from current integrated source. Only group_core.rs, group_scene.rs, one group-query condition in web.rs and a new browser test. No push, main/Pages, campaigns, inventory, rewards, talents, or production deployment.

- Same single Duel player and two independent enemy records, contact/timers/input once per frame. Standard Samurai unchanged; explicit standard Barbarian only, other two classes rejected. Restart preserves class. Base 120 HP, Axe and ordinary shared class rules. X22 and Q27 target one actual eligible foe. E18 per eligible foe within actual radius 3.5m; if rage >=60, shared Duel input spends once and E28 per eligible foe. X landed adds15 rage once, miss none; incoming damage adds10.
- Only a directional Guard thrust can be blocked via C (same 0.05..0.40 window and facing >0.05 used by Duel). Partial damage 35% rounded down, here 6 of18, +25 rage; no free parry, no stagger/extra recovery, and a radial attack cannot block. Geometry remains the existing isolated group rules. This adapts the class-only defense branch from Duel, not full production gear effects or boss math.
- Player standard Barbarian axe/armor tint uses same skeleton hand socket/asset construction as normal arena, AxeSlash1/2/3, AxeSlam, AxeRoll and AxeGuard authored clips, existing CombatDash on Q; HUD shows class/HP/rage; group telemetry adds rage. Full default Samurai route unchanged. Browser launch requires gated --features group-core, direct top-level ?group-training&class=barbarian with no run/visit/lease; native --group-training --class=barbarian. No production artifact was built.
- Native Rust 149/149 PASS (two new class/rage/area/defense tests). Gated offline wasm32 cargo check PASS, existing Metal warning only. Browser acceptance script tests actual X/Q/E contacts and rage, timed partial block, reset, no campaign-save mutation, no asset/page errors; syntax checked, **not actually run against this new binary**. Earlier exact Samurai browser tests remain separate and don't prove this Barbarian variant.

Copy sources and tests/group-barbarian-browser.cjs; web.rs patch is a single line. Candidate exact SHA256 recorded in parent message. Do not copy native test binaries or local build logs.


## Exact CI browser verification

Commit `6c2644d6254df386118cbc1c67ecc14f0fb8a4a8`; [workflow 51231222927](https://github.com/virtman05/ashes-of-abyss/actions/runs/51231222927), gated artifact 17620422773, SHA256 `47c8210b49e28f941ee02296123edfd75e9ba9194d392c5145de1849698549fd`. Normal artifact compiled separately, no public deployment. Chromium, unmodified binary, 720×540 real keyboard events:
- Three rigs ready, HP 120/96/112.
- X 22 on guard only; Q 27 on one actual target, cooldown 4.75s.
- E 18+18 distinctly on two living enemies, cooldown 7.3855s.
- Independent incoming guard 18 / executioner 14 on same player.
- Timed C direction block: 6 damage, HP 114, rage 25.
- Training did not mutate campaign save/checkpoint; no page/asset errors. This proves these contacts, not a full Barbarian victory or campaign implementation.
