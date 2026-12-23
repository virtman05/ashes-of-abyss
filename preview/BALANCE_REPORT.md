# Native defensive responsiveness / endurance diagnostic
Source snapshot: a12af01b (integrated 0.63-dev), original Duel SHA256 0a6bdfd5d8d018e074744cfaf8eec4e16005b0287bfa0b9ef131999737beeea5. This is a private working copy, not a deployment. Source changes: preview/src/samurai/duel.rs and samurai/mod.rs, with updated HUD readiness. No class HP, enemy HP, armor, move speed, roll distance, roll cooldown, stamina cost or iframe values changed. No injected damage; no guaranteed projectile hit; no artificial HP restoration. Existing legal talents/gear can heal as designed.
 
## Mechanism
Roll cancels a regular attack or bow draw into its existing cooldown, cost and timed immunity; pending pre-contact strikes cannot hit; paid cooldown/mana/rage never resets. Already-released projectiles remain. Regular attack cancellation into C is immediate for all classes: Samurai/Barbarian pay 12 stamina (regeneration delay >= 0.35s), Mage 20 mana, Archer retains old 4s C recharge. No cancel from ultimate, hit, parry, backstep or roll. Neutral emergency C faces a nearby enemy (same as ordinary free parry); explicit movement direction wins; canceled attack's stale heading no longer causes valid-timing parry to fail. The can_cancel_parry() query checks resources, action, cooldown and alive state; UI should use it in readiness indicators.
 
## Reproducibility and limits
Native harness directly includes actual Duel rules, swept projectile collision, arena bounds, dodge heading, pursuit and King stride scale. Bevy update movement is transliterated in 2D; bow origin approximated, no meshes, renderer, actual input event pipeline, frame pacing, or actual mobile hardware. A diagnostic controller reads threat timings and active pool geometry visible in game; it avoids pools before entering (0.8m forward check, alternate 45°/90° dirs, skip dash through pools, dodge out when locked). Both baseline and candidate use identical revised movement/tactics, including pool routing; flags only expose legal new C options and reproduce changed C facing. Basic strategy uses ordinary attacks and defense; Rotation rotates legal Q/E/F when safe. The same movement policy is used per class for both tactics. Controller timings are not human acceptance or difficulty proof. Baseline originally reported different figures under earlier controller; use paired baseline-final.csv vs final.csv here.
 
Build tiers Starter/ Synergy/ Forged; 4 classes × 3 builds × 2 bosses × 2 tactics. Results below trace actual collisions and no revival. Endurance beyond 900s shown separately at 1800s; these are not frame-rate acceptance runs.
 
Reproduce final, from preview/: bash tests/run-combat-matrix.sh /tmp/result 900 (rustc available).
Reproduce paired baseline in a separate baseline source copy with the exact same tests/combat-matrix.rs but original duel-baseline.rs installed as src/samurai/duel.rs: rustc --edition 2021 -O tests/combat-matrix.rs -o /tmp/baseline && /tmp/baseline 900 revised > /tmp/baseline.csv. Do not compile baseline with balance flags. Repeat candidate with 1800s for endurance extension. 

## Counts
- Baseline, 900s: 12 wins, 32 deaths, 4 timeouts.
- Candidate, 900s: 25 wins, 6 deaths, 17 timeouts.
- Candidate, 1800s: 37 wins, 10 deaths, 1 timeouts.

## Rotation cases (each has same matching Basic case in raw CSV)

| Class | Build | Encounter | Baseline 900 | Final 900 | Final 1800 |
|---|---|---|---|---|---|
| Samurai | Starter | Bastion | death 39.5s (HP 0/100; enemy remaining 6510) | win 469.9s (HP 100/100; enemy remaining 0) | win 469.9s (HP 100/100; enemy remaining 0) |
| Samurai | Starter | King | death 36.4s (HP 0/100; enemy remaining 13703) | timeout 899.8s (HP 66/100; enemy remaining 419) | win 917.6s (HP 66/100; enemy remaining 0) |
| Samurai | Synergy | Bastion | death 67.7s (HP 0/120; enemy remaining 5831) | win 407.7s (HP 120/120; enemy remaining 0) | win 407.7s (HP 120/120; enemy remaining 0) |
| Samurai | Synergy | King | death 81.6s (HP 0/120; enemy remaining 12747) | win 815.4s (HP 86/120; enemy remaining 0) | win 815.4s (HP 86/120; enemy remaining 0) |
| Samurai | Forged | Bastion | death 67.7s (HP 0/120; enemy remaining 5710) | win 373.4s (HP 120/120; enemy remaining 0) | win 373.4s (HP 120/120; enemy remaining 0) |
| Samurai | Forged | King | death 84.2s (HP 0/120; enemy remaining 12550) | win 757.4s (HP 120/120; enemy remaining 0) | win 757.4s (HP 120/120; enemy remaining 0) |
| Barbarian | Starter | Bastion | death 37.5s (HP 0/120; enemy remaining 6622) | win 454.6s (HP 63/120; enemy remaining 0) | win 454.6s (HP 63/120; enemy remaining 0) |
| Barbarian | Starter | King | death 36.8s (HP 0/120; enemy remaining 13693) | timeout 899.8s (HP 114/120; enemy remaining 6300) | win 1335.7s (HP 82/120; enemy remaining 0) |
| Barbarian | Synergy | Bastion | death 224.9s (HP 0/140; enemy remaining 3169) | win 398.2s (HP 125/140; enemy remaining 0) | win 398.2s (HP 125/140; enemy remaining 0) |
| Barbarian | Synergy | King | death 101.5s (HP 0/140; enemy remaining 12653) | timeout 899.8s (HP 133/140; enemy remaining 5178) | win 1178.5s (HP 121/140; enemy remaining 0) |
| Barbarian | Forged | Bastion | death 218.9s (HP 0/140; enemy remaining 3086) | win 366.3s (HP 49/140; enemy remaining 0) | win 366.3s (HP 49/140; enemy remaining 0) |
| Barbarian | Forged | King | death 104.2s (HP 0/140; enemy remaining 12540) | timeout 899.8s (HP 140/140; enemy remaining 4749) | win 1100.3s (HP 123/140; enemy remaining 0) |
| Archer | Starter | Bastion | death 169.0s (HP 0/90; enemy remaining 3846) | death 169.0s (HP 0/90; enemy remaining 3846) | death 169.0s (HP 0/90; enemy remaining 3846) |
| Archer | Starter | King | win 685.2s (HP 90/90; enemy remaining 0) | win 685.2s (HP 90/90; enemy remaining 0) | win 685.2s (HP 90/90; enemy remaining 0) |
| Archer | Synergy | Bastion | win 201.8s (HP 110/110; enemy remaining 0) | win 201.8s (HP 110/110; enemy remaining 0) | win 201.8s (HP 110/110; enemy remaining 0) |
| Archer | Synergy | King | win 406.2s (HP 76/110; enemy remaining 0) | win 406.2s (HP 76/110; enemy remaining 0) | win 406.2s (HP 76/110; enemy remaining 0) |
| Archer | Forged | Bastion | win 198.3s (HP 20/110; enemy remaining 0) | win 198.3s (HP 20/110; enemy remaining 0) | win 198.3s (HP 20/110; enemy remaining 0) |
| Archer | Forged | King | win 372.1s (HP 110/110; enemy remaining 0) | win 372.1s (HP 110/110; enemy remaining 0) | win 372.1s (HP 110/110; enemy remaining 0) |
| Mage | Starter | Bastion | death 198.1s (HP 0/85; enemy remaining 3717) | win 433.2s (HP 85/85; enemy remaining 0) | win 433.2s (HP 85/85; enemy remaining 0) |
| Mage | Starter | King | death 264.0s (HP 0/85; enemy remaining 9707) | death 870.0s (HP 0/85; enemy remaining 1035) | death 870.0s (HP 0/85; enemy remaining 1035) |
| Mage | Synergy | Bastion | win 348.9s (HP 6/105; enemy remaining 0) | win 358.6s (HP 105/105; enemy remaining 0) | win 358.6s (HP 105/105; enemy remaining 0) |
| Mage | Synergy | King | death 315.4s (HP 0/105; enemy remaining 7949) | death 818.3s (HP 0/105; enemy remaining 498) | death 818.3s (HP 0/105; enemy remaining 498) |
| Mage | Forged | Bastion | win 306.2s (HP 38/105; enemy remaining 0) | win 319.3s (HP 105/105; enemy remaining 0) | win 319.3s (HP 105/105; enemy remaining 0) |
| Mage | Forged | King | death 335.8s (HP 0/105; enemy remaining 7034) | win 750.1s (HP 20/105; enemy remaining 0) | win 750.1s (HP 20/105; enemy remaining 0) |

## Remaining acceptance gaps
Starter Eirin Bastion still dies to returned arrows; upgraded Eirin wins mini in ~198–202s and King in ~372–406s, violating 300s/600s target. Base Eirin King wins ~685s. All Barbarian King rotations now can win (extended 1100–1336s), but too long for intended feel. Samurai King starter ~918s; upgraded 757–815s. Mage Starter and Synergy die late in phase III, Forged wins ~750s. Do not weaken telegraphs or multiply HP merely to meet stopwatch. Next: per-attack-type closed/open vulnerability grounded in readable stance; reward actively broken guard/phase mechanics, not merely arbitrary class multipliers. Actual browser/phone control and animation acceptance required before asserting balanced release.
 
## Regression evidence
140 native tests passed including held shooting Normal/Pierce/Volley into roll (same stamina/CD; no phantom arrow; no reset on repeated hold), independent C backstep cooldown; both C class cost and roll cancel tests; real dodge timing/immunity; no cooldown spam; death terminal with actual reflected Archer damage. Two 48-case control policies repeat byte-identically at 900s. Native regression log final-tests.log. Raw paired baseline-final.csv, final.csv, extended.csv; replay CSV in repro/. No actual browser claimed for this candidate.

Raw CSV: tests/combat-matrix-data/baseline-final.csv, final.csv, extended.csv. Earlier checkpoint-only cases are retained with the e1a54adce prefix.

**Later tactical pass:** see TACTICAL_BALANCE.md; new paired results use a
reflect-aware controller and actual counter/weapon adjustments. Values
above are retained as historical evidence, not the current combat numbers.
