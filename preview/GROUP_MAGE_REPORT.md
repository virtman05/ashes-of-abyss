# Gated Mage renderer candidate (browser verification pending)

Built from f3ebc53 group integration + tested Mage core. Group selector adds
Mage only in explicit --features group-core artifact, direct top-level
?group-training&class=mage, no run/visit/lease. Does not expose campaign,
inventory, run rewards, gear or F. Existing Archer/Samurai/Barbarian paths unchanged.

- Standard Mage HP85/RuneStaff, actual mana 100 meter and existing class
  buttons. Reuses normal avatar purple materials, hood/robe geometry from
  visual.rs (only shared helper visibility changed), actual staff/gem mesh
  mounted on animated hand_r. Native normal Mage authored MageQuick,
  MagePower, MageArea, MageWard, MageRoll clips with contact-clock mapping.
- Actual previous-frame animated staff gem GlobalTransform supplies muzzle
  at timed release; no character-center fallback. Existing normal magic orb
  material, lance scale, stable wave/arrow IDs follow sole authoritative
  core XY positions and actual muzzle height. Fixed cast heading, 13m/s
  swept .52 circle, no second renderer collision or damage. Actual source
  can deviate from centerline and misses remain real; browser test required.
- Mage E uses actual accepted cast center and 3.2m radius, visible purple
  locked ring during charge, bounded violet disk for .32s on actual event.
  Core emits spellHit0/1 independent of projectile impacts. Ward visual
  translucent shell only in the actual 0.05..0.40 window; no fake parry or
  invulnerability. Sounds use existing sound graph; no new assets.
- Mana costs/Q,E,C cooldown authority in one Duel, X13/Q34 actual projectiles,
  E17 per actual eligible target, C halves actual Guard/Sweeper damage.
  Read-only telemetry includes mana, actual muzzle, flight/render count,
  locked spell center/radius, per-target damage and exact contact bool.
- Browser test real keyboard X/Q hits after release and exact socket/rendered
  count, real locked E center/both hits, mana, C partial direct damage,
  reset and no campaign mutation/error. Expected results derive from native
  tests; JS syntax only, not a passed browser run yet.

Proof: 158/158 native tests PASS, gated WASM check PASS in 11.90s (only known
Metal warning), new JS syntax PASS. No exact group Mage artifact runtime
tested yet. Keep gate off public builds. Next run browser tests and inspect
all visuals; if real staff origin causes misses, adjust aim at cast release
without homing or assumed hit, never weaken test to count fake projectile.

## Exact browser acceptance

Commit 1c4f6c8f8a4d45d2d58fb91953bb4b41460395e7, CI 51233367843 gated
artifact 17620323131 SHA256 9d1f1cee3f87415ab4aa575ec4722410796e7d82f58545072250f77c923728b6.
Real Chromium input after frame-paced training reset. Actual staff nock:
X release .400, contact .569, damage13, mana100; Q release .600, contact .750,
damage34, mana77.20 after cost/regeneration; E locked center (-1.2,-.5),
actual contact .627, each enemy received17, mana65.53. C Guard Block(9),
HP85→76, mana83 after cost/regeneration, CD4.75. No missing socket, HTTP or
page errors; all separate saves unchanged. Initial test reset at already-zero
clock swallowed X in the same frame; test pacing corrected, no game change.
Full group campaign, gear and F still not enabled.

## 35b4b90 V2 browser regression and targeted fix

Real browser launch from actual animated staff sampled a lateral muzzle
(-1.014, 1.458, 2.946) and the old parallel root-facing direction missed both
opponents; projectile expired without fake damage. Earlier actual frame
cadence had sampled a different muzzle and hit. The isolated gated-group
fix aims once from real muzzle to nearest living enemy in committed facing
cone (dot >0.25, stable index tie), falls back to original heading if none,
then uses unchanged swept projectile collision/range. No homing, no instant
damage, no new snapshot field, no shared changes to ordinary Duel. New test
reproduces lateral socket, validates the live V2 wave, checks real contact13
and separate rear-target fallback miss/expiry. Native/WASM pass; exact
browser recheck of the fixed binary is still needed. E locked center and C
remain unchanged.
