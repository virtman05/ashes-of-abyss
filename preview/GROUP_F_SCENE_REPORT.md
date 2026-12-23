# Explicit DEV group F renderer candidate
Based on integrated pure F core (four class real pulse geometry, one charge, 181 native/190 serde previously). Only isolated group_core and group_scene changed + new browser test. No production Pages or campaign, no gear/NG/rewards. Core patch exposes exactly two existing test bridge methods under group-core; no gameplay value, pulse, source, snapshot, or damage changes. Normal group has no charge. Explicit top-level ?group-training&class=samurai|barbarian|archer|mage&ultimate (no run/visit/lease) selects DEV F, native --group-training --class=<class> --ultimate. Non-group build cannot expose gated module; standard group removes F button and ignores input.

One shared GroupTraining/Duel remains sole authority: F only when accepted free player and actual ready, activation chooses existing nearest and locked center, charge spent even if interrupted. F touch/keyboard uses original button/key bridge. Existing charged button displays ready/performing/spent state; reset restores only explicit training. No parent campaign message. Existing X/Q/E/C/roll untouched. Actual UltimateMoon/Quake/Rain/Star clips bound only explicit mode, normal group animation bindings unchanged. Archer still uses actual bow IK during UltimateRain.

Visible honest preview: during real committed ultimate windup, faint exact sector (Samurai facing >=.18) or circle preview at actual player / locked ranged center, next pulse radius. On actual core pulse bit only, colored contact-area mesh appears .32s (fixed center, class-specific radius, facing from same authority) and plays class pulse sound. No simulated duplicate projectile, damage, or contact before pulse. Bounded one preview plus up to four meshes, no new assets or normal effect-system dependency. Visuals are diagnostic geometry rather than final production cinematic effects. On reset generation discards old flashes; terminal pulse can display briefly and expire. Read-only telemetry includes charge/dev/used, real pulse bits + actual per-target damage and locked center/action elapsed.

181/181 native rules tests PASS; gated WASM check PASS in8.83s (known Metal warning), new browser test JS syntax PASS. Runtime not yet verified because no separate gated artifact built. Test script uses ordinary X, approach via keys for melee, actual F, verifies commitment before damage, unique real pulses at timings, actual impact counts across both foes, locked ranged center, one charge and reset, optional real Barb interruption. No state injection or campaign save mutation. A route can genuinely be interrupted or miss; if actual browser test fails, diagnose and report rather than treating it as success.

## Exact gated runtime
CI 51239370358, commit 099173d5, artifact 17623327553, SHA-256
bf7d81f62c96a54abfa4bc3e1164273753f46406b48927050115b25928ef014f.
All four actual Chromium keyboard runs passed the explicit group-F test:
- Samurai X16, F contact pulses 42+42 then 52+52 (2/18 HP remain).
- Barbarian X22, one F contact 96+112 (both actual enemies down).
- Archer X9, F contact 40+40, 40+40, 16+32 (both down before final pulse).
- Mage X13, F 35+0 then 61+112 (both down).
Actual pulse bits never replayed, no early hit, ranged ground center locked,
spent charge could not activate again, training reset restored charge, and
campaign saves unchanged. No page/HTTP errors. Visual screenshots were
omitted from this regression to avoid rendering timeout, so this is not
final cinematic or hardware performance proof. No public deployment.
