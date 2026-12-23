# Gated Eirin group training candidate (browser verification pending)

Changes limited to group_core.rs, group_scene.rs, one group-query condition in
web.rs, new tests/group-archer-browser.cjs. Normal game and standard melee
training code paths not intentionally changed. No deployment, no map/reward,
no active ranged save support. Requires separately compiled group-core
artifact, top-level ?group-training&class=archer, no run/visit/lease.

- Real Eirin GLB and existing normal BowVisualPlugin with existing exact
  hand/rig/cord binding, same normal archer_bow input and previous-frame
  actual nock sample (no character-center fallback). Separate animation graph
  for Eirin; other two actors retain original humanoid graphs. Real
  BowFocus/Pierce/Volley/Strafe variants, CombatRoll, CombatBackstep, recoil.
  Actual animation contact mapping 0.74 or 3 release fractions .422/.625/.828.
- One GroupTraining/Duel, unchanged real class movement/cooldowns,
  X held, Q/E normal release scheduling, C directional away from nearest
  foe, roll movement independent of aim. Standard 90 HP, no sword parry.
  Pure planar swept collision 22m/s with actual per-wave release and shared
  arrow_intersects(.44); no duplicate projectile collision pass in renderer.
- Each visual uses stable run generation, wave ID, original arrow index.
  Existing BowVisualAssets mesh/material follows exact XZ from core; y is
  sampled actual nock height for that release (planar collision and horizontal
  rendered trajectory, not full 3D ballistic simulation). Expired/impacted
  sibling meshes despawn with wave, reset clears old generation. Missing
  actual nock signals missing and does not fabricate a projectile. Existing
  normal HUD archer buttons, no F/ultimate.
- Read-only telemetry includes actual release ID/kind/socket XYZ, flight and
  rendered mesh counts, impacts/misses/missing/defense. Browser script
  asserts no instant hit, actual socket height, visual count matches flight
  count, real X/Q hits and 3 E releases, C distance, held fire + roll,
  restart, unchanged save slots and no page/asset errors.

Proof: 154/154 native rules tests passed, gated WASM check passed (old Metal
warning only), JS test syntax passed. NO exact artifact browser run yet.
Need CI with group-core and real test, visually inspect Eirin and projectile
screenshots. Mobile physical hardware, actual campaign, reflection enemies,
Mage, gear, elemental statuses and ranged saves remain outside scope.
