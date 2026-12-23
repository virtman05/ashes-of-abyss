# Gated V3 ordinary V1 duel contract (source-only, renderer disabled)

## Files

Apply `contract.patch` and add `preview/web-run/group-route-v3-duel.mjs`, `preview/tests/group-route-v3-duel.test.cjs` from this isolated directory. Existing copied files are reference only. `group-route-v3.mjs` now imports the new module, so include `group-route-v3-duel.mjs` beside gated generated V3 page in group artifact copy step, even while second combat is disabled. Normal/public package not changed. `node tests/group-route-v3-duel.test.cjs`: 59 PASS. Existing V3 535 + group-entry248 + settlement521 + V3 parent-state57 PASS. Rust native tests authored, Rustfmt parse/format passed; no Rust compile/test claimed (disk low; root warm check needed). No browser, no actual mount, no reward/publication.

## Exact admitted next encounter

`duelRouteNode` only routeVersion3, path exactly `['north-gate','road-market']`, node `shield-watch` (actual canonical legal next with `marsh-ambush` and `old-bridge`; others remain disabled). Shield-watch is actual Bastion mini: `EncounterConfig{shield:true,mini:true,cycle,... default}`. No fake easier guard, invented graph edge, arbitrary encounter bool or query HP/class. Same immutable descriptor fields as group, distinct `kind:'duel-v1'`, stored only as `visit.duelEntry`; groupEntry presence on this visit rejects. Exact original current HP/F entitlement, class/kit/relic/rune/technique/cards/talents/forge, token, node/path/seed retained. `duelPendingLease` separate top-level mutable proposal, valid only started exact duel, cannot coexist with nonnull groupPendingLease. Both immutable projections remove mutable lease proposals before reconstructing canonical build. `normalizeDevRun` must keep exact original descriptor and visit fields; wrong type/HP/path cannot downgrade to normal or group. Current gated UI still disables this node; `enterDevDuel` helper returns detached draft only.

`devDuelUrl` generates `../arena/index.html?route-v3-duel=&visit=<32hex>&lease=<32hex>`, no arbitrary query. `web.rs` new strict `route_v3_duel_descriptor_read` gate only exact same-origin parent `/group-route-v3-dev/`, exactly those keys once, current V3 path/visit/lease/descriptor/loadout/F, optional pending rebind token. Reads dedicated `ashes-group-route-dev-v3` only; no production key reads. Existing `is_samurai`, `is_campaign`, normal V1 read/write/ready/result functions unchanged. Thus ordinary renderer not activated by this new query, fail-closed until separately reviewed actual adapter. New packet namespace `ashes-group-route-dev-v3:duel-cp:<visit>:<lease>` disjoint from group V7 and normal main.

## Actual Rust validator contract

Extract existing strict frozen loadout parsing into shared `FrozenDescriptor::parse_loadout` (V7 group calls same exact body as before). New `FrozenDuelBridge::parse_route_v3` requires exact kind/version/node/path/seed/token, uses existing ConfiguredGroupEntry strict loadout check only to validate build (never uses sentinel as actual duel), constructs actual `Duel::configured` shield+mini+NG and exact HP/F/flags. Native tests exercise four classes × cycles0–4 and actual `Duel::validates_checkpoint` for valid full config, mismatched player HP/target terminal/flags/descriptor reject. Existing group parser rejects V1 family.

New actual `checkpoint.rs` gated `validate_route_v3_duel` and `rebind_route_v3_duel` WASM exports call strict JS authority and actual `FrozenDuelBridge` expected. Packet envelope `{kind:'duel-v1-dev',version:1,visit,lease,entry,state:<exact V1 Snapshot JSON string>}`. Full existing `Snapshot::validates(expected)` used without duplication or numeric changes (real Duel validation, geometry, positions, rotations, projectile flights, timers etc.). Validate original parent F-used monotonicity. Return actual Rust summary only: exact entry/visit/lease, playerHp/targetHp, F, won/lost, combatTime. Rebind validates old with authorized pending lease from exact parent and changes only wrapper lease, preserves entire physical V1 state string. No packet write or reward inside decoder. Full snapshot exports require exact WASM check and real browser proof later; current source tests do NOT claim execution of these new exports.

## Parent adapter tests and next integration

Source-only `freshDuelLease/proposeDuelRotation/completeDuelRotation/readyDuel/finishDuel` plans require exact persisted descriptor, actual decoder callback, packet bound to current lease, original F gate and monotonicity, old→new physical payload string identical, real target/player HP and terminal status. Parent wake hints future names `ashes-v3-duel-f` / `ashes-v3-duel-terminal`, exact source/origin/token/lease; derive outcome/HP only from decoded summary (not event claims). `finishDuel` feeds existing canonical `prepareCombatDraft`, not duplicate accounting. `commitV3Plan` now accepts explicitly disjoint duel-cp prefix only for `checkpointFamily:'duel-v1'`, group prefix unchanged. Write new lease packet before parent record under owner lock, delete old after durable success; main and V7 slots cannot be used for ordinary duel plans. VM uses actual map functions and actual extracted strict inline JS gate, plus explicit fake decoder summaries to verify ordering (not earned fight). Legal next fixture: previous Gate + market with wounded Archer71/90, Amber/edge, F blocked, exact Bastion HP; reload rotation old→new exact state string; terminal rule actual canonical draft grants Bastion/Amber/30 gold, wounds30, one path, F cooldown refreshed; no duplicate, main untouched. Version/path/key/descriptor/query extra param/wrong parent rejected.

Next smallest actual adapter after code checks: separate V3-specific ordinary query transport in `web.rs`/normal arena. Activate only exact typed gate and descriptor, derive every existing query getter from admitted persisted descriptor and canonical node config, never arbitrary HP/class/flags. Use dedicated per-lease packet writer/reader with real Snapshot bytes, old pending validation-only child (no simulation/writes), current lease rebind before Continue, durable F snapshot before hint and terminal actual Rust decoder. Expose actual codec to parent gated child and integrate parent `duelEntry` mount alongside groupEntry using disjoint keys/event guards; no public V1 function changes outside strict special gate. Only then enable shield-watch after market and test real F blocked/HP/build/checkpoint/reload/terminal, once-only reward and next route. Actual Bastion HP large; long fight test is expensive, verify phase/return honestly. No other nodes/new chapter or public activation yet.

Integrated gated parent adapter and actual child source. Generated VM tests
exercise canonical Gate→market→shield-watch admission, one family-specific
lease/key/codec per visit, exact frozen/Continue rebind, failure/stale-event
rejection and canonical durable settlement. Decoder/physical packet fixtures
are not browser evidence. Gated exact artifact browser run remains pending.

Exact 914c genuine group and merchant accepted; shield-watch Rust authority
startup rejected because JS supplies started and pendingLease, which the
strict Rust struct omitted. Added those required fields, typed null/exact
proposal and monotonic started/F checks, preserved deny_unknown_fields and
old lease validation; gated WASM tests compile. Actual next exact rerun needed.

Exact b2a9075 real Chromium gated route PASS after strict authority fix:
actual starting group Q flight and V7 rebind, real both-down at t2.3488, +30 Seal
once, merchant Amber25 →5/reload/leave. ShieldWatch HP90/7212 real Rust decode,
F unavailable by actual key, genuine Q t.7726 hits27 at .87260014. Exact old
state string rebind pre-init, full physical restore (quaternion equivalent),
fresh lease and removal of old key, frozen1.2s; Continue real KeyD movement at1.003,
abandon no payout, CP cleared, reload exact. Main and previous DEV saves unaffected.
No JS/network errors. Not a complete V1 victory or production group feature.
