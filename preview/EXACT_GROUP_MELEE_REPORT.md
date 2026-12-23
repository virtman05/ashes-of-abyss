# Gated V2 exact melee training verification (35b4b90)

Exact compiled gated artifact, `engine-gzip.bin` SHA-256 `71610db23753dd727a72bdabfa9c22f5ac542ae5c73887d3178e7d9be8c30dfc`. Local HTTP, direct top-level gated training, sequential Chromium 720×540 contexts. All inputs ordinary keyboard events; read-only group telemetry, no injected game state, no campaign exposure/rewards or save/checkpoint mutation. No production publication.

## Samurai contact sanity
Used isolated copy of existing group-win browser test with X/Q contact scenarios copied from existing group-scene browser test. No complete victory attempted here. All three models ready, HP 100/96/112. X independently contacts Guard only, 16 damage (80/112), Q independently contacts Guard only, 31 damage (65/112), shared Q cooldown 4.763s. Passed exit 0. `samurai.log`, `samurai-sanity-browser.cjs`, `samurai/{all-three-rigs,Q-actual-contact}.png`.

## Barbarian existing contact test
Unmodified existing `group-barbarian-browser.cjs`, HP 120/96/112. X hit Guard alone for 22 (74/112), rage15; Q hit Guard alone for 27 (69/112), shared cooldown 4.75s; E radial contact both for 18 each (78/94), shared cooldown 7.4s. Guard and Sweeper independently damaged same player for 18 and 14. Timed real C block produced `0:Block(6)`, HP114 and rage25, exact 6 HP loss and +25 rage. Passed exit0. `barbarian.log`, `barbarian/{all-three-rigs,E-both-hit,two-enemies-one-player}.png`.

Both contexts loaded actual `samurai.glb`, `combat-clips.glb`, font, slab texture, and the new `enemy-bone.jpg` and `enemy-iron.jpg` textures with HTTP 200. No HTTP 4xx/page errors. `http.log` records asset requests. Screenshots show visually distinct skeleton and armoured enemy. This verifies gated V2 melee contacts, not an actual complete victory or phone performance; ranged classes separately tested by another agent.
