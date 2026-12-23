# Tactical balance pass · 0.63-dev

This is a deterministic native diagnostic using real Duel and swept collision, with approximate planar renderer movement and arrow origin. Not a real-time human win, full mobile test or guaranteed minimum fight time. No enemy/player HP changes, no forced wait, no heal injection. Prior stationary sustained-DPS test still passes 300/600s, but that test intentionally restores HP and assumes arrow hits, so it is only an offensive lower-bound diagnostic. The full matrix below does not restore HP.

## Changes

- Archer: boss armor distinguishes normal X (35% closed damage), Q (45%; 65% during actual shield/telekinetic stance where Q can break), E (42%); open recovery unchanged. Normal enemies retain original damage. No reflection behavior was removed. Longbow has real additional 0.10s draw and 0.04s recovery; Recurve keeps faster responsive timing. Inventory shows this disadvantage while keeping 7→9m, X9→12, Q43→48, E14. New Action field defaults false when older serialized checkpoints lack it.
- Barbarian: actual successful block/dodge against boss/miniboss charges a single 4s Q/E counter; +25 pre-armor damage, bypass ordinary closed stance on actual eligible contact, consumed only on hit (not on miss or block). Full HP/stamina/CD unchanged, no free reset. UI shows the counter timer. Samurai normal Riposte unaffected.
- Diagnostic policy now stops ordinary/volley shots at visible frontal guard and uses real returned-arrow lane geometry to steer or defend. Base and candidate are paired with the same new control policy, so better decision-making is not misattributed to armor changes. Initial policy remains unchanged. Death regression now lets an unguarded close-range player actually die rather than asserting that a smarter controller must lose.

## Paired rotation results (seconds)

| Class | Build | Encounter | Before | Candidate | HP left |
|---|---|---|---:|---:|---:|
| Samurai | Starter | Bastion | win 469.9 | win 469.9 | 100 |
| Samurai | Starter | King | win 917.6 | win 917.6 | 66 |
| Samurai | Synergy | Bastion | win 407.7 | win 407.7 | 120 |
| Samurai | Synergy | King | win 815.4 | win 815.4 | 86 |
| Samurai | Forged | Bastion | win 373.4 | win 373.4 | 120 |
| Samurai | Forged | King | win 757.4 | win 757.4 | 120 |
| Barbarian | Starter | Bastion | win 454.6 | win 358.7 | 83 |
| Barbarian | Starter | King | win 1335.7 | win 992.0 | 120 |
| Barbarian | Synergy | Bastion | win 398.2 | win 323.5 | 140 |
| Barbarian | Synergy | King | win 1178.5 | win 796.3 | 140 |
| Barbarian | Forged | Bastion | win 366.3 | win 303.2 | 68 |
| Barbarian | Forged | King | win 1100.3 | win 777.6 | 89 |
| Archer | Starter | Bastion | win 370.9 | win 457.8 | 81 |
| Archer | Starter | King | win 685.2 | win 1089.2 | 73 |
| Archer | Synergy | Bastion | win 202.3 | win 391.2 | 110 |
| Archer | Synergy | King | win 406.2 | win 820.0 | 110 |
| Archer | Forged | Bastion | win 189.6 | win 341.8 | 110 |
| Archer | Forged | King | win 372.1 | win 753.0 | 110 |
| Mage | Starter | Bastion | win 433.2 | win 433.2 | 85 |
| Mage | Starter | King | death 870.0 | death 870.0 | 0 |
| Mage | Synergy | Bastion | win 358.6 | win 358.6 | 105 |
| Mage | Synergy | King | death 818.3 | death 818.3 | 0 |
| Mage | Forged | Bastion | win 319.3 | win 319.3 | 105 |
| Mage | Forged | King | win 750.1 | win 750.1 | 20 |

- 48 revised-policy cases: {'win': 41, 'death': 6, 'timeout': 1} (same outcome count as paired base). 22 successful rotation cases; 0 below 300s mini / 600s main target. Every 19 paired win using Q/E/F rotation finished faster than its same-build X-only control.
- Eirin starter Bastion now survives with tactical counterplay; strong Eirin mini 342–391s, King 753–820s. The extra range/impact is traded for real draw time.
- Barbarian King 778–992s instead of 1100–1336s in this policy; strong mini 303–324s. Starter still long.
- Remaining: Mage starter/synergy King lose late; Eirin starter King ~1089s and Samurai starter ~918s, still long. No change to HP to artificially meet duration. Need real long browser/human fights and device performance. No claim that all players take 5/10min. More sophisticated class-neutral armor design still open.

## Reproduction

Run `bash tests/run-combat-matrix.sh /tmp/result 1800` from preview. 96 scenarios across Initial/Revised, each replay byte-identical. 150 native tests (includes gated group core); source-level 150 checkpoint codec tests. Paired CSV files in tests/combat-matrix-data/tactical-{base,candidate,initial}.csv. Paired baseline exact pre-counter Duel source 84c2fbc0ef6bcb1915f6393b9baaa5a4f3db2ffcf9c5aa8f6beec7ffbb2584d6, same controller source. Older matrix reports are historical.

## Exact candidate browser proof
667dbdf, CI 51226141990, artifact 17617522819 digest
e16927abe62788cc61bb62796bd65a1dddba96be59fa984867ee63f1a1b553c0:
actual Eirin recurve vs longbow draw was 0.250/0.350s (one 50ms frame
tolerance), damage 9/12 on actual projectile contact, only longbow logged
the changed geometry. Actual Bastion block with Barbarian consumed 8 HP
(120→112), HUD showed the next Q/E +25 and armor bypass for four seconds.
A real Q landed 52 damage (27+25 despite ordinary closed reduction),
consumed the counter immediately with over two seconds remaining.
No missing assets/JS errors, actual practice only. Reproduce with
tests/tactical-browser.cjs. This verifies the new mechanics, not a full
long fight or physical device FPS.

## Threat-aware controller follow-up — no gameplay change

The final diagnostic policy recognizes three independent hazard contacts within one MeteorRain pose, rather than mistakenly spending only one defense decision across the entire pattern. Ward can legally mitigate an area strike if dodge is unavailable; Mage now stops casting during visible multi-rift rain and uses the exposed core after. This is a strategy comparison, not a balance buff or hidden immunity.

With identical game source: {'win': 41, 'death': 6, 'timeout': 1} → {'win': 46, 'death': 1, 'timeout': 1} over 48 revised cases. All 24 rotation cases win, 0 under target 300/600s, all 22/22 same-build paired wins favor the rotation. Mage starter/synergy/forged King now win at 1020/898/792s and preserve entry HP. Earlier defeats are retained above; this does not prove a real human completion. Raw tactical-threat-aware.csv; 96 runs across two controls reproduced byte-identically.

## Real-browser finding and narrow AI fix
The long real-input practice on exact 64d3b32 found a serious range stall:
after the first Guard→Q/open, at ~3m Eirin continued releasing X/Q/E,
but Bastion walked for >25 game seconds while its next fixed Windup
could never reach. HP stayed 90, enemy lost HP. The outdated run is being
ended as actionable failure, not claimed as a successful difficult
fight. 
Fix: only Bastion versus ranged classes, if its preferred pattern entry
is outside reach, selects an existing telegraphed lunge within 4.2m or
a real locked ground mark within 7m. Sequence advances, movement/contact
geometry, damage, HP, cooldown and warning times unchanged. Leaving
the locked mark avoids damage. Broad all-boss pressure/pursuit variant
was rejected because it broke balance regressions and Archer King wins.
The targeted fix passes 151 native tests and 96 paired deterministic
scenarios (two policies, each byte-identical). All 24 revised rotation
wins still ≥300/600s, 46/48 revised wins. Strong Eirin Bastion 377–406s;
starter 472s, Mage 308–410s; King and melee results unchanged.
Raw tactical-bastion-pressure.csv. Real exact-patched browser rerun pending.
Old run was actually stopped on the found defect at game t72.28:
Bastion 7212→6324, player remained 90 HP, no further attacks after
initial Guard/Q break, continuously Walk from t1.92. 147 damage
contacts/projectile events recorded, no health/clock mutation. This
is a failed balance acceptance, not a victory; the targeted fix is
in 9006331 and its exact browser rerun is pending.

## Exact full-browser Bastion rerun — actual victory
Exact normal 9006331 pressure build, software Chromium, real held X,
real Q/E/Space and movement inputs only; no HP/clock/positions/collision
injection, no artificial damage, no timers deciding victory. Two earlier
attempt outcomes documented separately (old range stall stopped; corrected
pressure attempt1 genuine defeat). Attempt2 full-health 7212 HP Bastion
and stock Archer played continuously across all three phases. Phase II at
223.1435s (boss4798), III at504.6314s (boss2391), actual terminal `Win`
at703.993103s = 11:43.993 simulation time, boss0/player51. 7212 total
actual damage, 69 incoming damage with intended phase healing, 452
released projectile events, 423 contact events, 199 dodge events,
29 reflected arrows and zero returned-arrow hits, 365 reported input
batches, no page/asset errors. Wall6108.506s (~101m49s due software
render), not human time/physical-phone performance. The run deliberately
used a conservative automated real-input controller; it demonstrates
one sustained legitimate fight, not median human duration or proof of
all builds and bosses. Current visual polish doesn't alter those rules.
