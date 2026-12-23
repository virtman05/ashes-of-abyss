# Exact gated Mage browser acceptance PASS

Commit 1c4f6c8; GitHub Actions run 51233367843; gated artifact 17620323131; digest verified by root. Exact WASM, Chromium software rendering, top-level ?group-training&class=mage, no public deployment, no map/reward and no state injection. Real keyboard input and read-only event observations.

First attempt loaded all three models correctly and rendered the mana HUD, but test timed out because it allowed R and just_pressed X in the same Bevy update (R reset consumed X; clock stayed 0). Corrected only test pacing, waiting three observed render frames after R keyup before new input. Same exact artifact retest succeeded with exit 0. No gameplay or aim changes.

| Action | Sim release/impact | Actual result |
|---|---|---|
| X | Release .400, contact .569 | Guard13 (96→83); mana100 |
| Q | Release .600, contact .750 | Guard34 (96→62); mana77.20 after actual 30 cost and regen |
| E | Locked center (-1.20,-.50), contact .627 | Guard17 (96→79), Sweeper17 (112→95); mana65.53 after actual 42 cost and regen; radius3.2 |
| C | Real directional Guard contact during ward | Block(9), Mage85→76, mana83.00 after actual 20 cost/regeneration, CD4.75 |

X/Q release had no instant damage; actual staff gem coordinates X(-.600,1.162,2.530), Q(-.746,1.238,2.626), one real flight and one rendered mesh at release; each actual collision separate from release, no missing socket. E center unchanged through charge despite enemy movement, both distinct foes contacted independently, no duplicate mana. E screenshot shows violet contact disk away from caster actual center. Ward screenshot shows 9 partial damage, visible active mana and CD. No HTTP/page errors or campaign save mutation; reset restores HP85/96/112, mana100, cooldowns and empty projectile list. The four classes now have separate exact gated browser acceptance from their runs, but this is Mage-specific only; no physical phone, campaign, boss endurance, online, gear or saved ranged-flight claim. Current V2 snapshot changes require separate verification (not this artifact).

Evidence: verified-browser.cjs, browser2.log, http2.log, five real PNGs in shots/ inspected personally. mage-three-rigs.png shows actual Mage hand_r-mounted staff and different enemies, Normal/Pierce-after-real-flight.png show actual contacted HP and mana, locked-E-actual-impact.png visibly shows both HP losses and purple grounded area, ward-real-partial-hit.png shows partial block and mana/CD. Post-impact screenshots do not prove midflight visuals; actual flight/mesh counts and source are measured through telemetry. Initial failed test archived browser.log. Browser closed and temporary server stopped.
