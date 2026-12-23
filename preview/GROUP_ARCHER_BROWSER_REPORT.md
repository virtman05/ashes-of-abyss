# Exact gated Eirin browser acceptance PASS

Commit f3ebc53; CI run 51232160787, gated artifact 17620987077, digest verified by root. Direct top-level group-training&class=archer, existing exact WASM, Chromium software rendering. No public Pages, save, map, reward, artificial HP/positions or injected damage. Real keyboard input and read-only event observations.

First attempt caught an overly strict test assumption: held X for .07 sim seconds intentionally buffers a linked second normal attack. Both were valid separately released real arrows. Adjusted test to require 1–2 unique release waves for X, never multiply per-wave damage, and captured more screenshots; no game source altered. Second run exit 0, PASS.

| Action | Sim release(s) seconds | Actual impact(s) | Result |
|---|---|---|---|
| X | .288 / .608 | .438 / .758 | Guard9+9, 96→78 |
| Q | .657 | .807 | Guard43, 96→53 |
| E | .562 / .829 / 1.077 | .712 / .964 / 1.189 | Guard14+14 (96→68), Sweeper14 (112→98) |
| C | — | — | 2.100m actual backstep, remaining CD3.6 at sample |
| Held X + Space + A | — | — | actual Dodge, stamina74, cooldown1.75 |

Every release was separate from hit; no instant hit on first release. Actual sampled Eirin socket Y1.179–1.229 in successful run, model/rig ready, no missing socket. Every sampled real release had flight count exactly matching rendered arrow mesh count (1 each X/Q, 3 each E wave), one real target per wave. E hits both foes across separate waves. X/E/Q no misses this run (miss and expiration unit tests separate). No asset/page errors, 15 HTTP responses all 200, campaign/save untouched, resets restore HP90/96/112 and counters. No mobile input, boss difficulty/long battle, equipment, campaign or online claim.

Screenshots visually inspected: eirin-three-rigs.png shows actual Eirin and both different opponents, correct HP and classes; Normal-after-real-flight.png and Pierce-after-real-flight.png show actual contacted HP and cooldown; Volley-after-real-flight.png shows independent HP drops and approaching radial attack; held-X-real-roll.png shows Eirin visibly horizontal during authored roll and stamina/CD. These are post-flight/result screenshots, not proof of mid-flight visual shape; actual rendered mesh counts and socket are observed from real frame telemetry. Full log browser2.log, HTTP http2.log, corrected test verified-browser.cjs. First failed assertion archived browser.log. Browser closed and temporary server stopped.
