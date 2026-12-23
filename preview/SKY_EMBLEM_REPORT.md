# Archer F visual identity, source-only
Actual previous Archer F screenshot inspected: luminous falling shapes read as generic pointed bars, while the central green sphere plus orbital rings does not convey archery specifically. This patch replaces the sphere in F (not the Q/E gathering spark) with an open celestial bow and downward-pointing arrow emblem, keeping center locked and source at 2.48m with modest rise/sway to remain under HUD. Reuses otherwise F-only pool slot 27, hides old sphere slot2 only during F. Falling F slots10..26 now have two crossed arrow silhouettes with real arrowhead, slim shaft, feathered tail and fading wake instead of generic convex cones. Slots3..9 retain shared streak mesh so Q/E charge visuals do not depict phantom released arrows. Existing four pulse clocks, trajectory offsets, actual hit radius, camera, physics, cue, shadows and alpha policy unchanged. No new entities/lighting, no external art; exactly same pool48. New arrow14tri vs old16, emblem41tri vs removed sphere~168tri, net lower active triangle count. Existing Mage and melee effects unchanged.

Rustfmt and source audit completed. Added mesh unit checks for exact triangle count/bounds, F-only emblem slot and unchanged Q charge slot. Full compile/test not run by this isolated agent (root warm check required). Actual visual acceptance: exact normal artifact direct Eirin F via true key input, capture charge before first pulse and near each real ultimate pulse (0.79/1.12/1.45/1.78), check emblem visible and arrows clearly read over unchanged actual rings; verify original Q/E charge/release visual and idle no dirty ECS regression. Mobile low/portrait only if time; no added particle budget.

Exact 734d5264 normal artifact17628571236 (CI51249638058): actual real F
input, authored UltimateRain, CDP live surface screenshot charge bracket
t0.210 (enemy7196)→1.039 (enemy7156, 40 first actual damage), player90.
Visible gold celestial bow/downward arrow (old sphere absent). Actual
pulse capture t1.239→2.174 shows recognizable falling arrow shafts/heads,
ground shadows and visible red enemy cleave telegraph. Actual three
40-point contacts .939/1.239/1.574, HP90→66 at1.624 interrupts fourth,
not claiming fourth pulse. Total120. Early charge top overlaps warning
partially, later pulse fully readable. Next narrow presentation shifts
only emblem center down0.45m, no hit clocks, ground/radius, camera change;
actual recheck pending.
Separate actual Q after practice reload: real charge bracket
.2548→1.0514 shows original nock-local spark/rings with no celestial
emblem, genuine Pierce release at.8014, true hit19 by1.0514 HP7196→7177,
player90. Exit0, no page/asset errors, browser/server closed. Raw proof
`sky-F-charge.png`, `sky-F-pulse.png`, `sky-Q-charge.png`, F/Q telemetry,
input/capture brackets and logs from exact artifact.

Exact fc12e5f normal CI51250664581 artifact17628483113 sha256
c2d7954e853e78ee69e07b7972c43c6257074ced662a1342d00f8e4c9cc49771:
actual F charge screenshot t0.2401→0.9978, HP90, enemy7196→7156 first
real damage40. Lowered emblem is visibly lower with curved gold bow
and arrowhead below the warning; a small upper portion/string still
shares HUD area in this scene. Warning remains readable, hero/target
visible. Exit0, no errors; not a full combat run. No further speculative
position change before a mobile/human review, as descending too far
would overlap the enemy's head. Previous exact734d actual pulse/F and
separate Q proof stand.
