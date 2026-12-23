# Alpha 0.64 group-combat migration prototype — NOT a shipped encounter

**Do not expose a group campaign node or award group rewards from this code.**

Historical core milestone: the later gated playable separate scene is documented in GROUP_SCENE.md. Normal campaign remains single-target.
The existing Bevy arena, map, public game and checkpoint plumbing still render
and run exactly one enemy. The new `group-core` feature is a pure developmental
fixture for the first two-enemy encounter, not a finished visible fight.

## What is actually implemented

- The production Duel's actual player timer, action advancement, one-time
  contact consumption and finishing helpers were extracted, without changing
  the single-target hit/AI operations. `PlayerContact` carries the one consumed
  X/Q/E contact's real damage, radius, facing threshold and cue. Tests compare
  cooldown, action, stamina and damage against the current single-target Duel.
- `group_core::GroupTraining` executes **one** existing default Samurai
  `Duel` player adapter per frame. Its legacy target stays an inert compatibility
  sentinel and is never advanced, damaged or presented as a third enemy.
  No second player HP, stamina, cooldown, timer or input loop exists.
- Two independent enemies own HP (96 and 112), positions, headings, action
  clocks, actual contact geometry and recovery. Their warning kinds differ:
  narrow directional guard thrust (0.62 s warning, range 1.92 m, parryable)
  and radial sweeper (0.93 s warning, radius 2.65 m, only movement/dodge).
  The core advances enemy approach independently with body separation
  and chooses one attack token at a time; a round-robin preference and
  ≥0.60 s handoff grace after recovery prevent untelegraphed simultaneous damage.
- X chooses the nearest actual eligible target in its forward arc (1.72m).
  Q has its original wider angle and longer 1.95m reach and chooses only one
  eligible target. E uses its real 3.2m circular hit radius; both may be hit,
  but each receives damage only when independently inside geometry. All
  contacts are consumed once; there is no second cast, duplicated proc or
  reset cooldown. Victory is both enemy HP zero, not the sentinel Duel's
  intended single-target result.
- One shared player dodge/parry action can evade actual enemy contacts; E can
  interrupt the one outstanding telegraph and still preserves the handoff.
  The pure fixture receives the post-movement player position/facing from a
  hypothetical existing controller; it intentionally does not implement a
  second movement model. Facing is locked for the committed player action.
- A training-only JSON structural fixture includes both HP/pose/geometry,
  attack token, grace, shared player clock and contact flags. It uses the
  previous single-player structural validator plus explicit two-target
  consistency checks. It is not connected to localStorage, run.visit,
  campaign reward, reload or lease code. No new public save key or route.

Intentional limits: standard Samurai only, no equipment/gear/runes/cards,
projectile attacks, F, or NG+; the base adapter is read-only except the
existing input/clock/contact pipeline. Its dummy target is temporary
migration scaffolding and must be removed when extracting the standalone
PlayerCombat state. This avoids pretending target-specific procs or
projectiles are already correctly multi-target.

## Audit: why not just spawn a second visible model

- `samurai/mod.rs::update_duel` currently fetches exactly two actors by
  `list.next()`; moves one target, computes one target delta, one hit recipient,
  one reflected projectile, one cue, one victory and two flinch slots.
  `Arena` owns one Duel, two model readiness slots, one cast center and one
  target facing. Creating a second Duel would make two players, drain/refund
  resources twice, duplicate actions and potentially award two victories.
- `duel.rs` currently mixes target-local data (HP, action, rune/mark state,
  boss/mini phase, telegraphs, counter/guard flags, periodic damage, target
  wait) with the actual player action/cooldowns and with once-per-contact
  bonuses. An AoE loop calling the whole Duel twice is not correct.
- `stage.rs` spawns exactly Player + Target and renders one target HP, one
  warning ring, one lunge strip and one target status. `visual.rs` and
  `effects.rs` use Actor::Target, two flinch/ready/ribbon arrays, one target
  pose and one selected model. Simply spawning a third ECS actor would make
  an arbitrary actor pair be processed by the existing update loop and could
  leave the visual model unbound to gameplay.
- `checkpoint.rs` currently serializes one target transform/Duel state and
  projectile groups. The parent iframe bridge accepts a single encounter
  identity and terminal result. Extra enemy cannot be silently ignored on
  reload or awarded victory based on a single target.

## Concrete migration to the first real rendered group encounter

1. **Player and target boundary.** Move actual player-only fields from Duel
   into a `PlayerCombat` type, keeping the extracted clock/contact API.
   Move rune ticks/stacks, marks, shield and reflection, enemy status, phase,
   target wait, HP and actions into `EnemyCombat` per stable ID. A separate
   encounter-local resolver takes a consumed PlayerContact and immutable
   target geometry. Player-side bonuses (cooldown refund, stamina, rage,
   talent counter, gear charge, per-skill crit/relic triggers) execute **once
   per cast/contact group**, armor/open multipliers and damage/status apply
   to each individual target. Specify separate rules for once-per-volley
   leading wave vs each actual projectile; never copy final single-target
   damage with target-dependent bonuses onto another enemy.

2. **Runtime identity and controller.** Replace binary Actor selection with
   Player/Enemy(id), fixed two enemy records for the first test, and ID-based
   queries rather than iteration order. Own one authoritative PlayerCombat
   in Arena. Split group update into input/action selection then existing
   controller movement and post-movement contact resolution, matching
   production `update_duel` ordering (input determines dash/roll movement
   before damage). Avoid collision with both enemy body capsules. Use actual
   action heading and geometry, stable nearest/selected target ID for X/Q
   and explicit independent E radial geometry. Keep current ordinary duels
   on their existing path until regression tests show single-target parity.

3. **Enemy skin/telegraph.** Add second real ECS enemy with stable ID and
   different current rig/armor asset; readiness and flinch state are per ID.
   Map group Approach to walk/idle, Windup to the matching authored jab/sweep
   pose with clip contact synchronized to EnemyKind's exact warning clock,
   Recovery to visible open, Stagger to hit, Down to death. Spawn a real
   directional strip/area disc for the active enemy's locked position and
   heading and per-enemy health bars; no fake mirrored visual actor. Keep
   the existing shared player camera and mobile joystick. Retain one attack
   commitment token in the first actual arena.

4. **Ranged and F, before expanding class support.** In Flight processing,
   swept-segment test against both living target capsules, return the nearest
   real segment contact and stable target ID rather than query order. Apply
   projectile-group convention to avoid double consumption, damage every
   explicitly eligible AoE target independently, and resolve reflecting
   shield/telekinesis with the target-specific ID. Each reflected flight is
   still against the one player. Ultimate per-wave contact masks must track
   recipient IDs (and the one activation/charge), not duplicate F per enemy.

5. **Isolated practice then campaign.** Only after real two-model desktop
   and mobile touch play passes, add a training entry explicitly without
   rewards or campaign state. For campaign introduce checkpoint schema v2
   (one player, stable enemy list, per-enemy HP/action/position/phase/status/
   landed masks, target/attack-token identity, projectile groups/recipient
   IDs), with known encounter composition and bounds validation. Use visit
   lease/ID and single result commit. On reload both health/actions persist,
   ongoing attacks remain paused, and only all required enemies dead yields
   a terminal reward; retain v1 compatibility for ordinary duels and reject
   malformed group state rather than heal or reset. Do not mix the prototype
   training JSON with existing campaign checkpoint v1.

6. **Required real browser acceptance before exposure:** both independent
   skins/HUD HP visible; X/Q hit only actual forward/range recipients, E
   independently hits 0/1/2 by radius; second enemy never duplicates player
   actions or grants a second cooldown charge; each enemy can cause actual
   damage and precise dodge/parry works; no overlap of committed telegraphs;
   defeat one leaves the other active; victory only both; training grants no
   loot. Then verify campaign reload of a wounded player and both enemies
   with spent skills, attack clock and terminal once-only reward. Test mobile
   emulation separately and ask the user for physical-phone performance.

## Evidence

`cargo test --locked --manifest-path tests/checkpoint-codec/Cargo.toml`:
146/146 passing (138 existing integrated tests + 8 actual pure group tests).
Covered X/Q/E real contact/cooldown parity with single Duel, wider/longer Q
and independent radial geometry, locked heading, one hit per contact, shared
dodge priority and resource clock, independent death and terminal state,
alternating dodgeable attacks with handoff grace, directional/radial safe
exits, E interruption/parry, both-enemy JSON checkpoint consistency and
rejection of corrupted state. These tests run pure rules and supplied
movement positions, not played Chromium gameplay.

No browser exposure, no screenshot, no physical phone, no campaign multi-target
completion claim, and no new map/workflow/public deployment.

Final checks: ordinary production WASM and gated `--features group-core` both
passed `cargo check --locked --profile wasm-release --target wasm32-unknown-unknown`
(only the pre-existing unused Surface::Metal variant warning); cargo fmt check
and final native 146/146 passed. No release binary was generated for this
prototype, and no UI path can select it.
