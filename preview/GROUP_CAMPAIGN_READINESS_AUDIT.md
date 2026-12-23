# Group campaign readiness, after real four-class gated harness

This is a read-only audit plus an isolated native-only construction/codec
increment. The actual gated standalone two-enemy harness works with all four
standard classes, including real Archer terminal/reward and real Mage
pre-contact restore + area hits. It is not the ordinary map or a complete
campaign group system. No new map, production route, renderer exposure or
publication is included.

## What is already real and reusable

- One authoritative player: `GroupTraining::new_class`, one `Duel` input,
  `tick_player_timers`, actual controller collision against both living
  bodies, one action/contact budget. `Enemy` stores its own HP, pose, heading,
  marks, rune state, guard/open. Independent death; victory needs both Down
  and player alive. `advance_active` has one live enemy attack token; real
  geometry and i-frame/block/parry/ward contexts before any player rewards.
- `Duel::configured(PlayerLoadout, EncounterConfig)` in
  `configured.rs` preserves the normal initialization order exactly.
  Existing test-only `CuratedGroupBuild::player` uses that factory for Amber,
  Execution/Focus/Echo/Aftershock/forge2 and Archer element variants, with
  positive exact entry HP. This is native evidence only; not a public loadout
  gate. Standard/full group core and V4/V5 codec have actual native + browser
  contact/restore evidence.
- `resolve_after_move_with_socket` / `advance_flights` resolve real eligible
  victims first, one shared leading forge / critical opportunity and
  `apply_confirmed_player_contact` (card/technique/gear/cooldowns,
  Barbarian rage, talent_hit) once per accepted cast; each victim owns rune and
  Archer mark. Followup volley, blocked contact, miss, periodic damage and F
  pulses do not duplicate leading resources. `advance_approach` applies
  per-target frost; `damage_enemy_hp` drops dead target-local statuses; DOT does
  not stagger. Current shared player methods cover standard and specific
  tested curated interactions, not every combination.

## Exact blockers, by boundary

| Boundary | Current code and actual gap | Required narrow tests / next protection |
|---|---|---|
| Trusted entry config | `group_core::CuratedGroupBuild` and `curated` are cfg(test); `encode_dev_checkpoint` assumes exact full standard class, cycle0, no F. `PlayerLoadout` normal adapter uses arbitrary strings for forge/HP and clamps; a trusted visit must reject inconsistencies, not silently clamp. | Wounded-standard typed entry first (patch below); then only individually validated build profiles, using real `Duel::configured`, immutable expected fields from persisted visit, never from snapshot or URL alone. |
| Actual target stance modifiers | `Duel::tick` after forge applies Oath open/closed scaling, `boss_hit_bonus` (Crown/Eclipse), rune, Archer mark, critical, Barbarian counter +25 and armor, consumes counter, then actual Crimson/contact procs. Group melee/ranged apply forge/rune/mark/critical/armor/shared-contact but **omit Oath, Crown/Eclipse bonus/consumption and Barbarian counter addition/consumption**. Existing `armored_contact_damage_for` may read `riposte_left`, so a future granted counter cannot be left unconsumed. | Pure capture of one leading shared relic/counter result only after actual accepted geometry; apply per-victim target stance in original order; consume once, no blocked/missed proc; two-body E and mixed open/closed cases, ordinary Duel serialized parity. Crown/Eclipse remain excluded until tested. Boss-like counter trigger belongs to actual attacker, not ordinary or inert sentinel. |
| Crimson mark | Existing `TargetMarks::crimson_left`, `heavy_contact_damage(crimson_marked)` and `confirmed_crimson_contact_on` extracted. Group only ticks Archer marks, heavy base still from inert Duel mark (always zero), no actual per-target Crimson placement/consumption; blocked X resets combo but ordinary X miss currently does not reset group Crimson combo. Validator requires every enemy Crimson left = 0. | Advance Crimson timer once per alive enemy; X hit A/B/C sequence one shared combo and only actual finishing victim marked; misses/blocks reset; E base computed per marked victim before forge/Oath/rune/crit, consume only accepted victims; unhit marks stay; V4/V5 standard byte parity; explicit trusted Crimson profile validation. |
| Projectile fan / snapshot | `Action::projectile_angles` supports backstep/talent X fan3 and E fan5, Mirror charged E fan5; `launch_wave` already spawns actual pattern but `ArrowWave` records only shot and directions, `validates_flights` hardcodes Normal/Pierce1 and Volley3. Talent/Mirror fan snapshots would fail after valid release; partial surviving sibling set cannot reliably infer release pattern. | Serialize explicit immutable release pattern (versioned/default omitted for legacy standard); validate allowed pattern against exact trusted build/action rules, index, angle, direction, one shared wave budget and ID; X3/E5 roundtrip with removed siblings; blocked/wave miss and no duplicated resources. Test MAX_FLIGHTS/high-water bounds with actual rapid releases/Longbow range. |
| Gear / cards / talents subset | `Duel::normal_bonus`, `dodge_cost`, `regen`, Q/E/card damage/cost, `apply_confirmed_player_contact`, `apply_confirmed_evade`, incoming/ward/block already shared. That makes several equipment/card/forge effects promising, but no broad whitelist: Mirror Archer fan issue, Crimson/Oath/boss relic/counter issues, F, gear interaction order. `GroupTraining::with_test_offense` intentionally limited. | Introduce typed profiles one at a time: Seal/Fang/Amber/Scout and known Execution+Focus bundle, then armor/kit/rune/effect combinations only where actual input/contacts/defense/roundtrip prove parity. Confirm all card refunds once per cast; weapon stats and actual displayed mesh/socket correspond. |
| Local armor/reflect/F | V5 ShieldBearer has genuine frontal block/open and distinct renderer, but one initial guard only. No reflected hostile group projectile or telekinetic target, no phase cycling. `advance_ultimate` uses actual victims/timed pulse bits but bypasses local armor/guard and explicit pose-only geometry; F currently separate standard training, not campaign harness. | Real shield refresh cycle/pose with local timer, hostile reflected wave from actual swept hit point separate ID and contact budget; F per actual target armor/guard/eligibility and no duplicate cast resource, restore pulse bits, interrupted cast still spends charge. Do not pretend ShieldBearer is a boss flag or copy normal target state into sentinel. |
| Visual and controller parity | `group_scene::rig_ready` intentionally uses standard class rig and simple attachments (e.g. Maul branch false, Mage focus false); not actual alternate kit/weapon renderer. Normal/group base movement speeds currently agree, but dash-step clipping differs at the .24 boundary; don't invent a gear speed benefit. Actual group `controller_position` handles separate living bodies, no clone player. | Standard movement regression exact; alternate gear visuals and real socket release/weapon pose must match actual configured stats before user-facing loadout. Shared pure controller extraction only if preserving old exact timing. |
| NG/chapter scaling | `Duel::with_cycle` scales normal target via `enemy_hp_max` and normal incoming +2*cycle (+2 chapter2). Group validator expects sentinel target HP96, `EnemyKind::max_hp` fixed 96/112/124, `advance_active` fixed base18/14, local approach/warning/recovery fixed. Passing EncounterConfig.cycle>0 into sentinel would reject or lie about group actual enemy scaling. | Explicit trusted **group encounter scaling descriptor**, separate from inert player target. Decide group-specific max HP and per-actual-enemy attack increments; cycle0 exact old timings/HP/damage, cycles1..4 actual spawn/contacts/restore and immutable descriptor; chapter/rank/elite/mini flags only once actual modeled. Do not give ordinary pair boss-phase/reward semantics. |

## Minimal reusable extraction delivered

`PlayerLoadout::standard(class,start_hp)`, `StandardGroupEntry::new` and
`GroupTraining::from_standard_entry` build a real configured standard player
with exact positive entry HP, same ordinary pair and inert sentinel.
The typed entry can vary class and HP only, cannot introduce arbitrary gear,
shield, NG, F, route or reward. No existing renderer calls it. Shared private
`encode_profile`/`decode_profile` use the complete existing Rust validation
against explicit expected Duel and actual ordered enemy kinds. The existing
full-health DEV V4/V5 codec uses the same legacy expected profile and unchanged
serialized fields. Wounded V4 snapshot is accepted only with its exact
trusted class+entryHP descriptor, rejected by the old full-health decoder.
Do not infer `start_hp` from JSON.

Native tests for all four classes: invalid zero and >max reject, exact
wounded start, actual incoming hit from real group attack reduces HP without
changing entry health, old full decoder rejects, exact typed restore, wrong
class/HP and forged healed HP reject, subsequent actual frames match. Full
standard factory serializes byte-equal to original, existing generated V4/V5
group parent fixtures byte-identical. Full native/serde suite rerun.
**Next gated step**: optional explicit wounded standard entry in existing
standalone DEV harness, persisted new immutable entry HP field derived from
a bounded selected profile; legacy Archer/four-class full records retain full
HP semantics and old bytes. Parent header should use trusted entryHP in
`group-dev-state.mjs` / `group-parent-validator.cjs`; Rust scene captures the
same typed entry and never reads it from CP data. Actual wounded E/arrow or
melee hit, reload/freeze, further damage and terminal result matching remaining
HP, zero/no over-heal, wrong HP/class/lease and stale/duplicate reject. Still
no real map route or arbitrary gear.

## Eventual real map/one-shot reward, not included here

`web-run/index.html` currently `emptyRun` routeVersion2 and `normalize`
maps old versions to1/2; `enter` freezes visit.hp, token, lease,
ultimateBlocked/Used; `loadoutQuery` derives mutable run selections and
`combat` currently mounts only normal duel iframe. `readCombatCheckpoint`
accepts only V1 `snap.duel`. Keep that legacy route and V1 reader unchanged;
introduce explicit new route version, with trusted ordered group descriptor
and immutable full configured loadout tied to selected node/visit. Validate
against same trusted descriptor before child boot, every checkpoint and
restore, not just class. No unsupported item silently unequipped, no fallback
from invalid group save to new full-health fight. No route until all permitted
loadout effects and NG/F are implemented or honest compatibility gating is
chosen (not a hidden nerf).

Proven DEV `group-dev-state.mjs` and child bridge are same-origin local
fixture. The parent owns record/reward under Web Locks, child writes
lease-specific checkpoint and emits actual Ready/terminal only after Rust
validation/persistence; stale lease cannot overwrite current state. Future
campaign adaptor should reuse this protocol, not inject simulated wins or
read sentinel. Map's existing `ownsCombatLease`, Ready/Start/result handlers,
`clearVisit`, reward decision and startup recovery require typed summary for
both formats. Atomic-ish client persistence must save consumed visit/path,
remaining HP-derived wounds, reward, cycle and ultimateRest before removing
checkpoint. For win, actual two enemy HP=0/Down and player alive; claimed HP =
actual decoded Rust remaining HP (<=original entry), add wounds exactly
`entryHp - remainingHp` once. For loss/abandon/invalid state no payout.
Persisted terminal result/lease checks must survive reload and duplicate/stale
messages; existing normal V1 behavior regression. Ultimate charge: F spends
on actual activation even miss/interruption, next real fight lock, following
completed victory restores; neither group nor legacy duel can skip/refund
charge via map reload, chest, shop or old lease. NG scaling/wounds preserved
across risk-route progression. Client-only state is not an anti-cheat system;
ranked player echoes will need server-side validation in later work.

## Armored ultimate parity (native-only)

Existing actual front Guard plus heading dot >=.25 now reaches
`ultimate_pulse_hits`; no invented boss/armor multiplier. Actual Samurai
front A0/B42, side/rear/open A42/B42, piercing talent29, Barb124 capped,
Archer40/Mage35; incoming before first pulse still spends charge. V5
serialized continuation identical across a genuinely blocked pulse,
wrong profile/talent/pulse mask rejects. 216 native/240 codec, all prior
58 fixtures byte-identical. No renderer profile or campaign entry.
