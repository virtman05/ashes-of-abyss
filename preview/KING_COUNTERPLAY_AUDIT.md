# Rot King phase III: readable but dangerous two-step combination (source-only)

Evidence: real loss in `king-run/REPORT.md` at 1019.6343 game seconds after repeated CloseSlash→Cleave hits. No further renderer or source edits.

## What already works
- `preview/src/samurai/duel.rs` `enemy_action_rate` phase III 1.4×; CloseSlash(1) contact .31/1.4≈.221s; forced delayed Cleave contact1.22/1.4≈.871s. King unconditionally chains first CloseSlash to Cleave, then has real recovery. Damage and timing are authoritative.
- `stage.rs` lunge_mark renders the real Cleave lane using actor rotation and exact REACH=3.65, HALF_WIDTH=1.10 (2.20m full width). `visual.rs` selects distinct AxeSlash1 and AxeSlash3 authored animation clips with contact retiming. Keep this.
- `stage.rs` pre-contact heavy caption already says “Тяжёлый замах · уходи вбок, не парируй”; `mod.rs`/web.rs provide distinct king-cleave warning sound.

## Concrete readability gap
- `stage.rs` `ongoing` selection emits CloseWarning(1) only until CLOSE_CONTACT_1; phase III text “Ложная связка · следом тяжёлый замах” can vanish after 0.22s. Between that contact and actual forced Cleave at ~0.41s, generic `duel.cue=LungeMiss` can surface “Король гнили промахнулся.” That suggests the attack ended while the dangerous second attack is still committed. Existing cue can be also replaced by player contact/damage.
- `mod.rs` sounds are based on returned Cue; `duel.rs` uses outcome.get_or_insert(Cue::CleaveWarning), so another same-frame event can suppress this warning sound. CloseWarning currently shares generic warning sound with other bosses/actions.

## Minimal source-only recommendations
1. Keep CloseWarning(1) authoritative for the entire King phase III CloseSlash(1) pose, before the existing elapsed-gated branch, except Win/Loss (their priority stays first). Compact caption “Связка 1/2 · следом тяжёлый клинок” before contact; after contact “Связка 1/2 · не подходи!” if using elapsed-dependent text. Do not expose a false recovery status mid-combination. Continue actual Cleave pose-driven warning until contact. Use “Тяжёлый клинок · уходи поперёк полосы” for phase III Cleave; not “2/2” globally, because standalone phase III Cleave also exists.
2. Trigger distinct `king-feint` (short double-tone/metal rattle) on observed enemy phaseIII CloseSlash(1) pose transition, and existing `king-cleave` on actual transition into Cleave, using already recorded `previous_target_pose` in mod.rs. Avoid duplicated cue-match sound if transition sound played. Add sound key to priority group and its short synthesis switch case in web.rs. No new asset needed.
3. No change to HP, damage, armor, action rate/duration, recovery or cooldown. Existing lane and animation remain intact. Source-only regression for warning selector: before/after CloseSlash contact, even if Cue::LungeMiss or Hurt, return chain warning; then CleaveWarning before its contact, terminal outcome dominates. No claim of visual improvement until a new real browser observation.

Controller trace shows early Space committed to first hit, then movement direction reversals returned it to the delayed lane while roll on cooldown. Fixing warning clarity may help a player but does not guarantee success or demonstrate unavoidable damage. The genuine difficulty evidence remains valid.

## Exact f7b browser acceptance (short phase III practice)
Actual input approach and Space; CloseSlash(1) t5.9610, LungeMiss t6.2110
with retained post-contact “Связка 1/2 · не подходи!” (DOM), Cleave t6.3610
“Тяжёлый клинок · уходи поперёк полосы” (visible red lane), Open t7.6042,
player90/90, boss4800 unchanged, no errors. Not a full fight/victory.
