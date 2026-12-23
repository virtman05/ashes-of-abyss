# Exact 3ca871b normal checkpoint regression

CI 51235657036, unmodified normal artifact, engine-gzip.bin SHA-256 `7d9c8a158f12fa710a6e1624745dcc1b5bd3c9e5b5368b142950502097b68470`. Actual Chromium input from fresh isolated campaign; no HP injection, training jump, or synthetic victory. Existing checkpoint test copied with only wall clock timeout increases and progress logging, no game input/time changes.

## Attempt 1: actual reload/frozen state passed, optional screenshot infrastructure timeout
North Gate naturally won, Eirin HP90, gold30, F unspent. Actual market exit path [north-gate,road-market]. Bastion entry HP90; actual damage 90→78 at t1.3172, F committed at t1.9796, enemy HP7209. Reload with same visit token/new lease; checkpoint restored wounded HP54 (no healing), enemy HP7209, F spent/unavailable, clock1.9796 and phase1. All lease, path/gold, no-reset and 1500ms frozen state assertions passed. Optional Playwright screenshot timed out in renderer (30s after fonts loaded); no screenshot produced. Continue/abandon not reached in this attempt. `checkpoint.log`, `checkpoint-browser.cjs`, `http.log` retain exact trace. This was not a checkpoint failure.

## Attempt 2: complete successful retry, no optional screenshot
Fresh campaign, same actual keyboard inputs. North Gate enemy HP96→82→54→11→0, Eirin HP90, gold30, F unspent. Actual market exit. Bastion entry HP90; actual damage 90→78 at t1.2413999, F committed at t1.9571992, enemy HP7209, landed mask0. Actual page reload: same visit token, changed lease, HP66, enemy HP7209, t1.9571992, phase1, spent=true, available=false. Position [0,0,3.8] vs [0,0,1.26904], ultLanded0, flights0. All path/gold/no-heal/no-reset/lease/frozen pause checks passed. Clicked actual Continue, combat clock advanced and F remained spent. Clicked explicit abandon and confirmed without reward; outcome=abandoned, visit=null, gold still30, checkpoint deleted; outcome persisted after reload. No HTTP 4xx/page errors. Exit0. `retry.log`, `checkpoint-retry.cjs`, `retry-http.log` contain exact evidence. No screenshot claimed; browser closed.

No production publication or source edits performed.
