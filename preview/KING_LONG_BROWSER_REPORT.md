# Rot King full health, exact 9c35cfb normal CI (artifact17625129373; CI51246507447)

**Real defeat, not a victory.** Single uninterrupted standalone full-health browser practice, Eirin Longbow, no talisman, base 90 HP, full 14400 boss HP, low 480×360 SwiftShader. Real keyboard input/readonly opt-in telemetry/HUD only. No injected HP or state, no artificial phase/time jumps, no reload, no campaign reward. 
   
| Event | Actual game time | Boss HP | Eirin HP |
|---|---:|---:|---:|
| Start phase I | 0.0279 s | 14400 | 90 |
| Phase II, ordinary arrow | 434.3859 s | 9589 | 90 |
| Ten minutes reached | 600.0984 s | 7943 | 90 |
| Phase III, ordinary arrow | 935.8660 s | 4798 | 84 |
| Terminal defeat | **1019.6343 s (16:59.6)** | **3298** | **0** |

Wall time 6647.044 seconds (110m47s; cap120min; terminal before cap), software renderer only. 11102 boss HP removed, 1129 released projectiles, 1133 damage contacts including four F ultimate impacts, 349 actual roll transitions, 581 skill/defense key activations. No JS/HTTP errors, server closed (port8267 curl exit7). 17 per-minute screenshots and terminal screenshot retained.

## Actual phases

- Phase I repeated rooted circle, telegraphed heavy cleave, close slash and Lunge; actual full Phase I passed without taking damage. No simple passive-kite stall; controller approached when defensive cooldown was ready to induce the next real attack.
- Phase II 50 observed MeteorRain/rot casts; public HUD “Чума: жёлтый → зелёный. Выйди!”; real sustained 10-minute milestone at 600.0984s still 90HP, 691 actual projectile contacts, 208 rolls, then one real Lunge hit21 at638.2673. No pool pulse damage at any point in this run.
- Phase III transition automatically heals +15 HP, 69→84, intended existing game rule (not controller write). Seven observed rift casts. First confirmed visible exposed heart after rifts at t939.7597, F ordinary keyboard activated actual Ultimate(Archer) pose939.8097, then four real hits t940.5595/940.9290/941.2465/941.5520 for40+40+40+65=185. The status announced 2.45s exposed core and 1.5× damage. F base actual 185, not a claim of multiplied ultimate.
- Final real loss in phase III after close slash and delayed follow-up cleaves. No reset. Ordinary software game wall time differs from game time.

## Failure analysis from captured input

Actual incoming events:
- phase II Lunge21 at638.267 (90→69).
- phase III CloseSlash(1)10 at955.262 (84→74).
- phase III Cleave32 at969.116 (74→42).
- phase III Cleave32 at981.722 (42→10).
- phase III fatal Cleave at1019.634 (10→0).

At t967.79 Space used against first close slash and Dodge completed t968.554, but heavy follow-up Cleave was already telegraphing t968.204; controller resumed fire and direction changed repeatedly, moving back to lane before t969.116 contact. Same combination recurred at980.42–981.72 and1018.29–1019.63. This demonstrates genuine punished defensive cooldown/timing, not a boss health sponge standing still. Controller improvement should recognize the complete phaseIII close-slash→cleave sequence, preserve a lateral escape route perpendicular to the recorded visible heading/lock rather than rapidly reversing orbit direction, withhold X until both attacks resolved, and reserve enough independent defense for both. The boss itself was not edited. No second run started.

## Artifacts and integrity

- Source `../king-controller.cjs`; audit `../AUDIT.md`.
- Exact engine gzip SHA256 `31226db26197234a9e8ef3f4b4f151f9b63227899782a833781994d728f9af9a`
- JS SHA256 `cf71dad94c57b961ae2116b27addc18219910ea5c5c46f2c2810f047783cffda`
- Raw events SHA256 `fb78c18eee8c6368121ea63aad4a295b9f816cb2c0ccd57474f71063815d9758`
- Browser log SHA256 `baf2d446db9217ea68d947a9931b8e937c359dc301c8901edfe5344d4020a77e`
- Terminal screenshot SHA256 `d08a1805d1b01e55844ac08ed6d200f30b8720c0f408ce05250931b373bf30ad`

No claim of victory/full campaign, real physical phone use or device FPS. This is a genuine long fight with all phases and final defeat.
