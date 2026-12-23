# Alpha 0.64 gated Bevy group-training vertical slice

This follows GROUPS.md's pure shared-core milestone. It is an actual separate
Bevy scene implementation, but **not a published or browser-verified build**.
The feature remains opt-in, no normal Pages workflow enables it, and there is
no campaign entry or reward path.

## Entry and scope

- Compile with Cargo feature `group-core` only for an isolated development artifact.
- Native: `cargo run --features group-core -- --group-training` (from preview).
- Web: open the artifact's arena HTML directly as a **top-level** page:
  `/preview/arena/index.html?group-training&samurai`.
  It rejects embedded pages and requests containing `run`, `visit`, `lease`,
  or another class. Without the feature the new plugin and query are not
  compiled/selected. Do not deploy the opt-in build via normal Pages.
- Standard Samurai only. No F, gear, equipment, artifacts, class progression,
  ranged projectile, boss/mini, NG+, map entry, campaign save or rewards.
  R (or touch restart) resets this local training exercise.

## Implemented scenes and interactions

- Separate GroupScenePlugin, not the normal SamuraiPlugin. It owns exactly
  one GroupTraining resource, not two copies of Duel. The old Duel's
  single-player engine is reused through the group core; its inert target
  sentinel cannot act or be damaged. All three live actor entities carry
  stable IDs (player 0, guard 1, sweeper 2), independent positions, and
  independent animation players instead of iteration order.
- Instantiates the actual existing Samurai GLB skeleton and authored combat
  clips three times. Player uses normal armor and blade; guard is the
  existing CoffinGuard sculpture, sweeper the BoneExecutioner sculpture,
  each mounted independently on its own animated rig. Asset failure is a
  blocking visible message, not hidden behind fake playable silhouettes.
- One controller selects input once, calculates the authoritative movement
  before contact resolution, checks both independent enemy body capsules,
  and advances shared action/cooldown clocks once per frame. WASD/arrow keys
  and the existing mobile joystick, X/LMB, Q, E, C/RMB and Space are connected
  to real input. Q-dash and roll use the existing metric curve/cost. No new
  damage is inferred from animation.
- X and Q choose one nearest real eligible target inside their respective
  facing/range geometry. E consumes one real contact and checks each enemy
  position independently; cyan sweep preview marks its actual radius.
  Enemy warnings use the group core's locked geometry: guard sector
  (range 1.92m, threshold cos(angle)≥0.35), sweeper disc (2.65m).
  One rotating attack token and existing shared dodge/parry action prevent
  simultaneous committed threats; parried or interrupted warning transitions
  to a visible recovery animation instead of an imaginary attack contact.
- Both enemy HP and player HP visible separately; orange and violet enemy
  world markers match the corresponding stat cards. Real input contacts,
  actual damage amounts, hit flashes, warning sound and injury/defense cues
  derive from FrameEvents. Terminal victory requires **both** enemies dead;
  death plays the actual Death clip. Restart works without changing campaign
  storage. Existing mobile controls reused with F button removed; native
  keyboard reminder and one set of cooldowns shown.
- Uses the existing weathered stone slab mesh/texture and shared fighter
  assets; no new assets or changes to normal animation, stage, checkpoint,
  map, deployment workflow or published build.

## Verification so far

- Fresh independent native codec/rules suite: **147/147 passing** (138
  pre-prototype integrated tests + 9 group tests). New controller test
  commits Q before movement, advances the one actual player position into
  contact, checks independent target HP and both collision capsules, and
  verifies no timer advancement during input itself. Prior tests cover
  exact X/Q/E contact parity, single cooldown, wider Q, independent damage,
  directional/radial exits, token alternation, real dodge windows,
  interrupt/parry and training-only structural snapshot.
- Cargo fmt check; feature-gated and ordinary production WASM typechecks
  pass. Actual existing GLB animation names and stone texture were checked.
- No feature-enabled release binary generated in this task, therefore no
  screenshot, Chromium runtime/system scheduling verification, physically
  played group victory or smartphone test is claimed.
- Real-input Chromium fixture `tests/group-scene-browser.cjs` is prepared
  and syntax-checked, not run. It waits for all three actual rig readiness
  flags; uses only keyboard/mouse actions; checks X/Q hit only one enemy,
  one E contacts both, both enemy kinds damage the same player, restart
  and unchanged campaign storage. Optional GROUP_WIN=1 tries complete
  ordinary victory. Read-only telemetry requires opt-in
  `window.__ashesGroupTelemetry=true`; no game-state write hook exists.

Suggested separate artifact test:
1. Build `cargo build --locked --profile wasm-release --target wasm32-unknown-unknown --features group-core` into an explicitly separate warm target (do not publish).
2. Package wasm-bindgen output and assets using the existing local arena artifact layout; serve via localhost. Open the direct top-level URL above.
3. Run:
   `NODE_PATH=/path/to/node_modules CHROMIUM_SPARTICUZ=1 GROUP_URL='http://127.0.0.1:8260/preview/arena/index.html?group-training&samurai' node tests/group-scene-browser.cjs`
   Optionally set GROUP_SCREENSHOTS=/tmp/group-shots and GROUP_WIN=1.
4. Only after actual renderer, input, independent contact, second-alive no
   victory, full victory and mobile touch checks pass, consider an exposed
   training-map entry, more classes/statuses/gear, then proper campaign
   checkpoint schema v2 as planned in GROUPS.md. The prototype JSON
   serialization remains unwired to actual saves.

Local full feature build hit a cloud process SIGKILL during WASM linking
while multiple software browser runs were active; no binary or runtime
success claimed. Candidate workflow includes an explicitly requested
`[group-test]` job for a separate, non-LTO development artifact. The
normal candidate job remains feature-off; neither job deploys Pages.

Exact gated CI 64d3b32, run 51227981777, separate artifact 17620000111,
SHA-256 a59ee0d4120cc5c15d33ec07640147573930bbcbb961e0d4de4903520489e2d1:
real Chromium showed all three actual rigs (HP 100/96/112), X hit only
Guard for 16, Q hit only Guard for 31 and one shared cooldown, E hit both
independently for 15 each. Both enemies caused genuine damage to the
same player (18/14). No injected HP or state. This is separate training,
not an exposed campaign encounter, and no Pages deployment.
The complete normal smoke exited PASS, including restart and unchanged
campaign storage. Full two-enemy ordinary victory is an additional
optional runtime test, not yet claimed. 
Optional actual win replay on the same exact gated artifact also passed:
first Sweeper died at game t=9.8318 with Guard 50 HP and player 100 HP,
without victory; both enemies reached zero at t=13.3192, player 100,
status "Победа над обоими · без наград · R заново", both Down, no save
mutation or HTTP errors. Ordinary two low-HP opponents and an automated
real-input controller; not campaign balance.
