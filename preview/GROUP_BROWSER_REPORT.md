# Exact gated group-training browser verification

Commit 64d3b32f098edcf750ff8896ff6db86484fc9578, GitHub Actions run https://github.com/virtman05/ashes-of-abyss/actions/runs/51227981777, separate group-training job 158234057016 SUCCESS. Separate artifact Ashes-Experimental-Group-Training https://github.com/virtman05/ashes-of-abyss/actions/runs/51227981777/artifacts/17620000111 (25353548 bytes; archive SHA256 a59ee0d4120cc5c15d33ec07640147573930bbcbb961e0d4de4903520489e2d1; parent verified downloaded digest). This is not a Pages deployment.

Served exact extracted artifact over localhost and launched desktop Chromium at 720x540 with SwiftShader. Direct top-level group-training URL, real keyboard inputs, passive group telemetry. No HP, action, target-position, timing, unlock, checkpoint or reward state writes. The prepared group-scene-browser.cjs completed with exit 0.

## Mechanical acceptance
- Genuine loaded three rigs with visual screenshot: player 100/100, Guard 96/96, Sweeper 112/112.
- X actual single contact Guard16, enemy HP80/112.
- Q actual single contact Guard31, enemy HP65/112, shared Q cooldown 4.75 at sample.
- E actual single cast hit both enemies 15+15, independent HP81/97, shared E cooldown 7.387 at sample.
- Actual incoming Guard 0:Hurt(18), Sweeper 1:Hurt(14) damaged same player HP pool; screenshot HP68/100.
- Real R resets verified initial player/enemy HP100/96/112 and Q/E cooldowns between cases.
- No campaign save/checkpoint mutation and no HTTP/page errors.

## Complete ordinary training fight
Second single Chromium instance used same exact artifact and derived win-only controller from prepared optional GROUP_WIN code (read-only telemetry chooses ordinary keyboard movement, X/Q/E/dodge; no restore mid-fight). At t5.017 player100, Guard65/Sweeper64. At t9.8318 Sweeper died; Guard still50 and player100, status "Урон: Страж 15 · Палач 1" and NOT victory. Screenshot verifies separate survivor. At t13.3192, Guard0/Sweeper0, both poses Down, player100, status "Победа над обоими · без наград · R заново". Asserted first death must precede victory and both zero required. Exit0, no campaign save/checkpoint mutation or errors.

Artifacts in proof directory: browser.log, http.log; shots/all-three-rigs.png, shots/E-both-hit.png, shots/two-enemies-one-player.png; win-browser.log, win-http.log; win-shots/first-death-not-victory.png, win-shots/victory-both-dead.png; group-win-browser.cjs.

Limitations: DEV two low-HP ordinary Samurai foes (208 combined), skilled read-only automated movement, test via desktop software renderer. This is not public/campaign group integration, other classes, checkpoint support, physical mobile acceptance, performance, long boss endurance or human difficulty validation. No publication or source edits in this proof.
