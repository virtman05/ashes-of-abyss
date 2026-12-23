# Gated canonical V3 map parent (source and transport fixture proof)

## Build and copy

Copy only these new files into the repo: `preview/tools/build_group_route_v3.py`, `preview/web-run/group-route-v3-live-adapter.js`, `preview/web-run/group-v3-parent-state.mjs`, `preview/tests/group-route-v3-parent.test.cjs`, `preview/tests/group-v3-parent-state.test.cjs`, `preview/tests/group-route-v3-live.test.cjs`. Apply `group-route-v3.patch` and `group-entry.patch` narrowly. Do not copy isolated canonical `index.html` or generated output into the normal source/deployment. No shared source edits or push from this assignment.

Generate test files before running new VM tests (not tracked generated sources):

```
python preview/tools/build_group_route_v3.py preview/web-run/index.html preview/web-run/group-route-v3-dev.generated.html
python preview/tools/build_group_route_v3.py preview/web-run/index.html preview/web-run/group-route-v3-dev.live.generated.html --live
node preview/tests/group-route-v3-parent.test.cjs
node preview/tests/group-v3-parent-state.test.cjs
node preview/tests/group-route-v3-live.test.cjs
```

Only gated artifact packaging (normal/public unchanged):

```
mkdir -p group-dist/group-route-v3-dev
python preview/tools/build_group_route_v3.py preview/web-run/index.html group-dist/group-route-v3-dev/index.html --live
cp preview/web-run/{group-route-v3.mjs,group-entry.mjs,group-settlement.mjs,group-v3-parent-state.mjs} group-dist/group-route-v3-dev/
```

Generator consumes actual current canonical map UI/graph/equipment/reward accounting through strict exact anchors; no maintained second map. If source anchors change generation fails. Default no `--live` remains read-only preparation fixture. Live source adapter embedded in emitted module, not separately delivered as runtime file. Normal `index.html`, storage keys, V1 handlers, Pages workflow untouched.

## Live contract and ownership

Separate parent `/group-route-v3-dev/index.html` only, canonical `ashes-group-route-dev-v3`, per-lease V7 packet key `...:cp:<visit>:<lease>`, `run.visit.groupEntry` exact immutable V3 descriptor, mutable top-level `groupPendingLease` null/optional or valid distinct token only for started group. New seed/fresh run only; no fallback to main saves. Parent obtains one **exclusive page-lifetime Web Lock** because canonical camp functions write synchronously. All normal UI writes, entry, lease rotation, F and settlement occur under that held lock. Second tab is read-only and can retry after owner closes/reloads. `pagehide` releases; BFCache pageshow reloads to reacquire. Unsupported Web Locks fail closed. Exact stored basis checks remain as defense in depth, not CAS. Normal/public save keys never read or write.

Only existing first `north-gate` node is enabled, changes label to «Схватка у каменных ворот», two physical enemy kinds Guard/Sweeper. Only actual admitted visual subset: class default weapon, Ronin, plain head/hands/feet. Exact selected rune/technique/relic/talents/cards/forge, HP/cycle/F retained by Rust descriptor, no silent Standard substitution. Other nodes disabled; no complete chapter claimed. Class selection/gear UI is canonical. After real group win same canonical reward and card UI available; next combat nodes deliberately disabled in this narrow gate. Map version3 projects through actual modern v2 graph, no legacy downgrade.

Entry saves detached draft containing descriptor and random lease before iframe mount; child URL `../arena/index.html?group-route-v3-dev=&visit=...&lease=...` (no arbitrary class/HP query), strict renderer path and own descriptor. `#group-v3-continue` remains disabled until actual `ashes-group-v7-ready` AND codec available (`codec-ready` handles reverse order). Initial and restored scenes both frozen pending explicit Continue. `#group-v3-abandon` exits with no reward, started exits require real snapshot verification and preserve F; pending rotation cannot abandon. Normal training/ordinary arena/V1 message handlers deliberately absent in this gated page.

Reload: read original raw record, require semantic normalized equivalence, preserve raw property order for exact basis. Started visit requires old packet, propose/reuse pending lease under held lock; old iframe validation-only, never overwrite old packet. Actual `__ashesV7Codec.validate/rebind` must validate old exact descriptor and return physically identical V7 packet except lease. Recheck old raw and record, write new lease packet FIRST, then new parent record, only then delete old packet. Failed parent write leaves old pending record and old packet; orphan new packet can be replaced on retry. Mount new child and wait true Ready+explicit Continue. No missing/invalid packet becomes fresh HP. Stale/wrong frame/origin/token/lease ignored.

Actual F/terminal messages are wake hints only; read current durable packet and perform actual configured Rust decode. Summary must bind exact full entry, version7, stable two body IDs/HP/Down, exact surviving HP and F. Existing `prepareGroupSettlement` then canonical `prepareCombatDraft` (no duplicate loot accounting) yields exact wound/gold/path/Seal/card/F result; parent record save first, then cleanup and display. One-down cannot finish; simultaneous both-down/player-dead rejected; save failure leaves visit/checkpoint and no award UI. Reload after consumed visit cannot award again. No ranked security claim.

## Verified source tests / not verified runtime

- V3 preparation generated script in VM: canonical class selection, dedicated key, frozen descriptor/reload/cancel, other nodes disabled, corrupt/pending records preserved, all mounts disabled.
- 57 state-plan assertions: explicit fake codec only, exact fresh/ready/rotation old→new, old packet before record cleanup, quota failure/retry, F durable, one-down/stale terminal rejected, canonical draft one reward and original main bytes unchanged.
- Live generated script VM executed actual map+adapter with explicit fake child transport/codec: lock owner and second tab read-only, real generated controls and iframe query, initial Ready frozen, Continue message, F durable, reload old lease pending and new child frozen, old frame ignored, one-down/no reward, terminal parent quota failure no award, retry one Seal/30 gold/wound19/card/F/path, reload same bytes. This is intentionally a transport fixture, NOT actual Rust/WASM/browser or played fight. Existing V3 535, entry248, settlement521 assertions PASS.
- Actual V3 renderer/codec peer integrated separately. Exact gated CI package and real browser acceptance still REQUIRED: physical North Gate map entry, two visible actors, actual projectiles/contacts/one-down, F spent and old lease rotate with exact full packet/Continue, win and one canonical reward, reload same state, main saves untouched. No public activation or whole-campaign claim.
