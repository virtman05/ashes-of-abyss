# Frozen ordinary group-entry contract (source-only)

## Files

Copy only `preview/web-run/group-entry.mjs` and `preview/tests/group-entry.test.cjs` from this isolated directory. The copied `index.html` is an unchanged test reference; do not copy it over active work. Run `node tests/group-entry.test.cjs` from `preview` (248 assertions passed). No package/dependency changes, browser, build, page activation, or reward changes.

## What the real parent does today

- `web-run/index.html`: `enter()` saves `visit.id`, entry `hp`, `started:false`, `ultimateBlocked`, `ultimateUsed:false`, random checkpoint token, `lease:null`; `combat()` assigns lease and builds the iframe query from **live** `run` via `loadoutQuery()`. Camp mutation locks are useful but not a persisted immutable combat-loadout contract.
- `normalize()` rebuilds routeVersion1/2, path via real `nextChoices`, class-compatible gear/weapon/armor/kit, earned card/talent budget and forged rank bounds. Unknown route versions can currently normalize to route1; a future group schema must be dispatched **before** this downgrade. Existing route1/2 maps must remain intact.
- `loadoutSnapshot()` is an NG inheritance helper, not a combat-entry descriptor: notably cards expire on NG and are absent from this helper. It cannot safely replace a combat snapshot.
- `readCombatCheckpoint()` is V1 single Duel; existing standalone DEV `group-dev-state.mjs` deliberately allows only fixed full/wounded/NG2 profiles and uses separate keys/leases. V4 ordinary, V5 armored, V6 fixed NG2 must never be treated as arbitrary campaign snapshots.
- Group Rust `ConfiguredGroupEntry` exists internally; it constructs and compares exact normalized `Duel` config and a separate `GroupCycle`, without putting actual NG/boss flags into the compatibility sentinel Duel. This JS contract is a future parent-side equivalent, not the Rust validator or a gate.

## Contract

`freezeGroupEntry(run, visit, route, authority)` accepts a validated normalized parent run and its actual unsent visit only, with an explicit caller-owned route descriptor `{kind:'ordinary-group', id}`. It uses actual map callbacks `normalize`, `nextChoices`, `hp`, `maxHp`, `rankOf`. It rejects invalid/missing seeded routeVersion2, unreachable node, nonexact current normalized combat fields, entry HP different from current wounded HP, invalid token, pre-used F or blocked F mismatch. `route` **must** come from future authoritative route-definition metadata, never iframe query, checkpoint, or message. No production route currently defines this kind; tests use synthetic route metadata against valid actual map node IDs solely to exercise the contract. RouteVersion3 is deliberately rejected today until the main route parser supports it explicitly.

The returned deeply frozen descriptor includes a version, kind, routeVersion/seed, campaign/path/node, original visit token, exact cycle/entry HP/maxHP/F availability and complete selected combat build: class, weapon, armor, head/hands/feet, equipped relic, boss relic, rune, technique, talents, cards in order, and both selected forge ranks. It excludes unrelated inventory/gold/dust and mutable lease, ready flag, current combat HP and F consumption. Recursive copy prevents aliasing with live run mutable structures.

`validateGroupEntry(entry, run, visit, route, authority)` reconstructs expected immutable fields from the authoritative current normalized parent and compares strictly, including exact token/path/class/kit and no extra/dropped fields. Parent `ultimateRest` may turn true after genuine F use; original `ultimateBlocked` determines frozen availability. Requires started before F use and a valid lease on started visit, but the live parent still must check persisted lease ownership/current frame source independently. Stored descriptor must be persisted atomically with the original visit; never regenerate it as recovery when missing/corrupt, and compare before using any shape-specific parser. The helper is not a cryptographic signature, account or anti-cheat mechanism.

`checkpointFamilyMatches` only accepts explicitly selected historical parser families: exact Duel V1, DEV ordinary V4, DEV armored V5, DEV NG2 V6. A configured ordinary-group is intentionally not accepted, even version7, pending the real Rust encoding/bridge. This is a safe admission boundary, not a full future snapshot parser.

## Fixture results and next gates

248 assertions run with real map normalizer/route/HP/rank functions in a lightweight VM (not real combat or played rewards): all four classes × cycles0–4 wounded entry; full immutable class config, NG3 Longbow/Guard mixed kit, Seal maxHP110 with entry81, Frost, technique, talents, forge +2/+3 and blocked F; valid one-card path, illegal excess and swapped cards; independent persisted descriptor, route seed/version/path/class/HP/token tampering; F use/lease rotation; extra or missing immutable fields; mismatched historical parser versions. No game code changed.

Next smallest real integration:
1. Add explicit new route kind and version in route registry and normalization, preserving old routes; require raw persisted descriptor before falling back to legacy parsing. Have enter freeze and atomically save original descriptor, then construct group-specific child bridge from it, not query loadout. If renderer/core cannot support exact selected build, keep node unavailable with reason.
2. Define exact versioned Rust configured group encoding (next unused version after V6), convert whitelisted IDs/cards masks to exact `PlayerLoadout` and compare every immutable field on each restore. Use separate group cycle, ordinary sentinel remains 0/96. Reject incompatible/unsupported equipment and missing descriptor, never silently downgrade to standard or legacy snapshots.
3. Parent group packet parser must bind descriptor/version/token/current lease, two stable enemy IDs and real HP maxima; child performs full Rust state/geometry validation, current-frame origin/source checks. Persist F-used transition immediately and preserve original F availability through reload. No fixed DEV profile or arbitrary query admission into ordinary campaign.
4. Only then route one actual group encounter and atomically apply terminal state once (both dead and player alive, exact wounds, reward/path/ultimate rest); preserve old normal routes/checkpoint semantics and test one-dead/loss/stale/duplicate, genuine browser route/return/next fight/reload on PC+touch.
