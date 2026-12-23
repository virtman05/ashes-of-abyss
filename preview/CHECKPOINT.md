# Campaign combat checkpoint (0.63 candidate)

- The map persists a unique combat visit token and new iframe lease. An older
  iframe cannot process a result or overwrite the active visit after reload.
- The arena stores checkpoint version 1 after the entire authoritative combat
  frame. HP changes, action changes, projectile releases/contacts and terminal
  outcomes are synchronously persisted. Other frames are cached and written at
  most every 250 ms, and the most recent frame is flushed on pagehide,
  beforeunload and hidden visibility. No offline combat time elapses.
- Snapshot includes the full Duel mutable state (HP of both actors, phase, timer,
  action elapsed/contact flags, cooldowns, resources, cards/relic/rune/talent
  state, queued links, meteor/ultimate impact masks, ground attack anchors),
  both actor positions and rotations, scene attack centers and in-flight arrow
  groups/remaining range/directions/delays. Geometry is respawned, not Bevy
  entity IDs. Cosmetic particle/audio history is intentionally not replayed.
- The immutable encounter and loadout must match; JS checks schema/token and
  terminal validity, Rust validates phase, bounded numeric values, allowed
  poses, resource limits, projectile count and transforms. Missing/corrupt
  active combat saves fail closed with no reward or free heal. Older in-flight
  saves have no snapshot and retain their conservative fail-closed behavior.
- Resume shows a frozen arena and explicit Continue button; no timers advance
  while waiting. The original timing and already-landed hit flags are retained,
  not restarted or granted free immunity. A player already standing in an
  imminent hit at the saved instant can still take that real hit on continuation.
- Terminal checkpoint is durable before the result message. If the tab closes
  before the parent commits the result, reopening replays it exactly once.
  A completed run visit is removed and its checkpoint discarded only after the
  updated run is persisted. Abandon remains a distinct deliberate action.
- This is locally validated single-device storage, not server anti-cheat.
  Abrupt process termination without lifecycle events may leave the preceding
  batched frame (up to 250 ms of wall time); critical combat transitions are
  written immediately. Storage-disabled sessions are stopped, not advertised as
  resumable. No physical phone performance claims.

## Tests
- `rustc --test src/samurai/duel.rs -o /tmp/duel-tests && /tmp/duel-tests`:
  standalone rules, including saved phase, ultimate and hazard contact tests.
- `cargo test --locked --manifest-path tests/checkpoint-codec/Cargo.toml`:
  the exact same Duel source with serde activated on the host; tests real JSON
  serialization/deserialization and resumed cooldown, HP and contact masks.
- `node tests/run-map.cjs`: visit/lease, terminal idempotency, worn state and
  consumed ultimate, legacy/corrupt saves, explicit abandonment.
- `cargo check --locked --tests --target wasm32-unknown-unknown`.
- Actual browser test: serve a packaged candidate at `/preview/` and run
  `NODE_PATH=/path/to/node_modules CHECKPOINT_URL=http://127.0.0.1:8248/preview/ node tests/checkpoint-browser.cjs`.
  It earns the route by playing, never fabricates HP or a victory. Unlike the
  preceding unit/bridge checks, this test requires a runnable WASM artifact.

Local candidate verification: 132 native codec/rules tests passed, Node map
suite passed (4059 legal paths), WASM check and production release build passed,
and all 26 authored animation clips validated. The actual Chromium campaign
reload test passed: real damage from 90 to 78, then F committed at combat time
2.3641992s; the exact saved wounded HP 54, enemy HP 7207, phase 1, both combat
positions, and spent F survived reload and remained fixed at the Continue
screen. Continue resumed the fight; explicit abandonment yielded no reward.
The real browser run did not play later boss phases or restore an in-flight
projectile; their state is represented in the snapshot and checked by codec
and rules tests where applicable. Mobile hardware and abrupt process-kill
persistence are not claimed as browser-verified.
