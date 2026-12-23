# First real group campaign encounter: prerequisites, not shipped

Current normal campaign owns one target. The optional group training proves a
separate two-target scene; it has no campaign entry or reward. Do not expose it
by changing the iframe query alone.

## 1. Player setup

`Duel::configured(PlayerLoadout, EncounterConfig)` moves the normal arena's
initial construction into a pure helper. `samurai::player_loadout_from_web`
collects the existing query fields without changing their meaning or the
builder order. The group scene remains standard training. Later it can reuse
the configured player with an inert ordinary target. NG and chapter-specific
enemy HP/damage must be explicit per real group enemy; the inert target is
never damaged or used to decide the result.

## 2. One contact transaction

Extract from `duel.rs::tick` the real confirmed-hit logic, not the entire
single-target Duel per enemy. `take_player_contact` still consumes one attack
contact. First determine actual qualified targets and each target's stance,
defense or reflection. For confirmed leading contacts calculate the player
transaction once (forge, crit, Execution, Mirror, Bastion, Crown/Eclipse,
card cooldowns, technique/rage/mana/talent, combo, charge consumption). Apply
its actual resulting damage to each qualified enemy with its local armor,
guard/open and status effects. A miss or fully blocked cast must not proc.
Subsequent arrow volley waves retain the single-target rule: no additional
leading proc; each wave may hit/miss independently and one nearest actual body
across its siblings receives damage. A group E may legitimately hurt two
opponents, but cannot spend or refund its resources twice.

Extract enemy-local rune stacks/ticks/timers, target marks, armor and recovery
rather than letting `rune_hit`/`armored_contact_damage` read the sentinel
Duel target. Each target has stable ID and independent effects. Ember can
detonate one target's own burn without consuming another's; periodic damage
must cease on that target's death, not jump to the remaining target.
`advance_active` must use production defensive triggers (talent, gear,
technique, stamina/mana/rage, typed damage and unblocked damage) once per
actual enemy contact. Reuse shared movement amounts (normal and group have
matching base rates today, but normal has Samurai F motion); retain stable
body spacing and real warnings. Distinguish NG scaling from player setup.

## 3. F and checkpoint

Split `ultimate_tick` into one timed impact-bit consumption and target
geometry checks. F uses one activation and one locked center/facing per cast.
Once spent, even a miss or interrupt persists until the existing campaign
cooldown rule clears it. Add actual F input/anim/hit evidence for each class
before using loaded player gear. Never set the sentinel's `won` flag.

Group snapshot version distinct from normal v1 (e.g. version 2 plus
`encounterKind:"group"`). Include an immutable initial encounter descriptor,
the one configured player, both stable enemy IDs/kinds/current and maximum
HP/poses/locked headings/timers/attack token, next attacker and handoff grace,
one shared facing/direction, locked spell and F centers/contact bits, and
started/terminal state. Current `GroupTraining::validates_training_snapshot`
intentionally accepts melee only; `flights` and `next_wave` are skipped by
serde. Persist bounded flight waves with stable unique wave ID and original
arrow index, shot, position and unit heading, remaining range, actual release
socket Y (render-only), linked/followup/leading contact budget and any
reflection identity. Persist next monotonically increasing wave ID. No Bevy
Entity IDs. Rebuild visuals from saved waves by (wave,index), with the actual
saved height, not `GroupArena.release_position.y` (which currently belongs to
the newest launch). Validate count/range/IDs/bounds/finiteness, supported class,
player and enemy immutable configuration versus initial, HP bounds and all
contact/terminal invariants. Derive group victory from both enemies dead and
player alive, defeat from player HP zero; sentinel target remains inert.

Share existing child bridge functions:
`duel_checkpoint_active/read/write/pause/can_run/entry_ready`,
`duel_ultimate_used`, and `duel_result`. Before acknowledging initial ready,
write validated snapshot; wait for parent start ack after all three rigs and
canvas load. Force checkpoint at F activation, incoming/landed contact or
terminal; ordinary frames use existing throttle. Terminal snapshot must
persist before result post; emit exactly one result per live iframe. On
resume verify base+spent F, freeze until Continue, restore active flight
positions/timers, rebuild VFX and hide/reset transient presentation as needed.
The training R reset remains only for direct training; hide/disable restart
and R in campaign. Honor hidden-tab pause and storage/lease failure.

## 4. Map integration only after previous stages pass

Create one development `kind:"group"` encounter, e.g.
`risk-gate-pair` on first risk lane replacing the initial north-gate only in
new routeVersion 3. Preserve v1 and v2 paths, active visits and existing
four-miniboss risk guarantee (new node is an ordinary group, not a fake
mini-boss). Fresh routes may load version 3 after its tests; existing routes
retain their original graph and checkpoints. Extend `emptyRun`,
`normalize`, `modern/mapGraph/mapLayers`, `isCombat`, `routeRisk`,
`countermeasure`, `combat/resumeVisit` and any graph/reward validation
accordingly. Set expected encounter kind from node/graph, not arbitrary URL.

Enable a group scene in a campaign iframe only when explicitly built with
campaign support and same-origin run/group/node/visit/lease match active
visit/fighter/NG; direct top-level `group-training` remains isolated.
Add stable encounter kind/node to `web::context()` and parent message
validation. `readCombatCheckpoint` currently V1 assumes
`duel.won==(target_hp===0)`; discriminate normal vs group schema based on
expected visit and derive group terminal from both recognized enemy HPs plus
player state. Never fabricate target HP/won on sentinel to satisfy it.
Reconcile spent F and carried wounds with the accepted terminal snapshot.
Use existing `clearVisit`, reward, card and +30 gold transaction once only
after actual terminal success; defeat yields no rewards; duplicate/stale
messages do not advance. Before accepted start, back/startup failure can
return safely; after start, abandon ends run (no repeat/reward).

Local storage is structural recovery, not server anti-cheat. Existing bridge
checks lease before writes, but multiple-tab check-then-set isn't atomic;
if strengthening the group path, scope snapshot storage by lease (retain the
prior snapshot until new lease has successfully claimed it), or use an
explicit per-run lock where available. Always reject old lease messages.
Don't claim security against malicious local scripts.

## Test gate (separate test artifact, no Pages publication)

- Native single-target parity: all four classes, normal and proc-heavy
  builds, same real hits/resources/timers as Duel; prior single-target tests
  unchanged. Two-target E both/one/neither in geometry, first death only not
  terminal, one cost and regen clock, stable nearest tie-break. Leading volley
  and followup independently contact/expire. Check all player-side procs once
  and none on miss/blocked: Focus/Aftershock/Echo, Resonance/AshCircle, rage,
  Execution, Mirror, Bastion, Crown/Eclipse, crit, talents/sets. Test enemy-local
  Frost/Ember/death and simultaneous DOT death/reward once.
- F all classes/bits/center/facing; miss/interrupt commits one charge. Snapshot
  before/after each impact, active projectile, windup and recovery, dodge/C,
  only one target dead, both-dead terminal. Restore frame-by-frame versus
  uninterrupted simulation. Reject duplicate/unknown IDs, out-of-bounds or
  non-finite flight data, overlong range, invalid action/contact or F bitmask,
  inconsistent attack token, class/build/HP and terminal mismatch.
- Exact gated browser with three real rigs, real inputs/contacts, reload
  during active arrow/spell/one dead/partial HP/F spent, pause-resume and no
  reward, desktop + mobile portrait/landscape (no physical FPS claim).
- Finally real map browser: new v3 run → risk group → both dead → one reward →
  next node carried HP/F rest. Wrong source/origin/encounter/schema/lease/class/
  NG, first kill only, duplicate result, terminal reload, old v1/v2 active
  visit, new lease stale write, startup error, pre-start exit vs started
  abandon, unavailable storage. Keep old route exhaustive checks passing.

## 23.12 progress update: extracted confirmed player-only transaction

A behavior-preserving helper `Duel::apply_confirmed_player_contact` now
isolates the ordered post-contact technique/card/gear/cooldown/rage/talent
mutations. Normal Duel still calls it after confirmed leading contact; enemy
Crimson/mark/rune/armor and pre-damage calculations remain in the original path.
No group call yet. 161 native and 167 serde tests, paired 108 four-class cases,
and independent before/after 600-case serialized full-state comparison
(byte-identical) passed. This is a prerequisite, not arbitrary equipped group
combat; later use one shared player contact transaction, not both existing
group rage/archer procs and the normal helper.

Further small pre-offense boundary: pure `forged_leading_damage`, once
consumed `take_critical_multiplier(cue)` and pure
`scale_critical_damage(damage, result)`; legacy wrapper preserves exact normal
call order. Target Oath/rune/mark/armor/counter still in place. Native162/168
serde passed and another 600 complete old/new serialized results identical,
including crit talents, forge ranks, Crown, Ember ticks, and mini stance.
No group call or route enabled.

Further target-local prerequisite: `RuneTargetState` (stacks, ticks, timer,
flash) runs independent Bleed/Blood, Ember detonation, Frost shatter and Venom
periodic state, with explicit Rune and open-target condition. Normal Duel
copies its existing flat serialized fields in/out, no schema change and no
group wiring. Native164/serde170 pass; full 1,920 old/new serialized frames
byte-identical through all class/rune/skill/stance combinations. Marks remain
untouched because Crimson combo and Archer Focus/Bastion share player state;
extract narrowly before multi-target application.

Crimson-only `TargetMarks` adapter: old flat mark_left remains serialized
unchanged; shared combo progress still increments once, target-local mark
timer/consume and `heavy_contact_damage(crimson_marked)` keep the original
ordering before ECHO/Mirror/forge. Pure test with separate marks demonstrates
no cross-target consumption. Old/new 1,152 complete serialized contact cases
byte-identical; 167 native /173 serde before final integration passed.
Archer shared Focus/Bastion and per-target mark remain the next explicit split.

Archer mark adapter: `archer_combo_hit_on` takes the real victim's target
context while Focus/Bastion counter remain global to the player. Legacy Duel
keeps flat serializable archer_mark_left via wrapper. 1,296 actual old/new
serialized outcomes bit-identical (including reflection, followup, expiry,
shared Bastion priority and linked/unlinked focus). The gated group now
stores marks per Enemy ID and advances each live timer once; leading swept
contact passes only the chosen victim's context, followup unchanged, death
clears it. Version 3 rejects earlier unshipped training schema and invalid
sentinel/non-Archer/dead-target marks. Native fixture real X/X/Q impacts
(9+9+57) mark A; E on marked A kills 21HP (unmarked 14 would not), cloned
branch moves normally to B and actual E deals14, two 14 followup waves, A
retains its own mark. Roundtrip produces identical actual E and state.
170 native /177 gated serde pass, no group campaign route/reward enabled.

V4 developmental group runes: per-victim RuneTargetState with real
confirmed leading contact and independent timed DOT; due ticks collected
after player clocks, applied after direct impacts and before enemy attacks.
Death clears state and drops due tick; periodic damage does not stagger,
proc player effects or jump to surviving opponent. Frost slows only that
victim, and interrupted/parried Recovery is the open condition. In native
real-action fixtures E Frost on both spends one cast; Ember Q on A then E
does [33,15] (baseline [15,15]), Venom X and DOT kills only A, Archer
followup on B does not apply Frost. Visible group remains Rune::None; V4
codec supports expected-rune test constructor only, rejects old unshipped
V3, no production save or gear selector. No false campaign reward.

One shared leading player transaction in group core: actual selected E checks
geometry first, captures forge and critical multiplier once, then applies
victim Rune and scales each victim, shared post-contact effects once. Replaces
old extra Barbarian rage path. Leading ranged forge→rune→selected Archer mark
→crit→shared procs; followup retains original standard behavior. Limited
test-only whitelist for supported build effects, no visible gear selector or
general equipped group validation. Tests actual E [36,36] exact standalone
parity and one cooldown/rage/critical/barrier mutation, miss no proc, local
Ember [64,28], Mirror [27,27] consumed once, 3 X charge Execution once and
Q miss does not consume, Q hit does; Archer [34,11,11] demonstrates only
leading effect. Critical flash decays at the normal timing slot. Native
178/178 passed; group outgoing shield block remains not implemented
(Guard is a thrust enemy), normal blocked tests remain. No F/campaign/reward.

Ultimate pulse boundary: lazy `take_ultimate_pulse(index)` consumes one
due bit at a time (normal early victory leaves subsequent bits unconsumed),
pure explicit spatial geometry and talent damage, normal target guard/open
and enemy-contact-before-player-F order unchanged. 4,320 actual old/new
frames including all four classes, capstone, shield/mini, early win,
interrupt and multiple due pulse times serialized identically.
Group F core test-only activates one real charge and locks nearest target
center/facing; each actual timed pulse after enemy contact independently
tests both alive bodies, no stagger/duplicate proc, misses consume bits.
Samurai uses actual lunge distance; actual all four F sequences can kill
both standard targets, rear/far/moving-out misses, same-frame incoming
thrust interrupts before first pulse without charge refund. V4 structural
test restore after first Archer pulse yields identical subsequent hits and
serialized full state, no replay; invalid pulse prefix/availability/config
reject. 181 native/190 gated serde pass; no visible F input or renderer
yet, no campaign/localStorage/reward.

### Curated setup and explicit group-F milestone
The isolated typed test whitelist uses the same configured Duel factory:
Amber for every class; Execution/Focus/Echo/Aftershock + forge2 for the
two melee classes; Archer Recurve + one non-None elemental rune.
The validator compares a trusted expected Duel, including exact entry HP
and immutable loadout fields, rather than deriving them from the snapshot.
Native and codec tests cover one E transaction affecting both targets,
single refund, exact midcast restoration, Archer marks and active volley
wave, separate DOT, and immutable field tampering.
No arbitrary build URL or campaign entry is enabled.
The separate explicit top-level DEV training `&ultimate` uses existing
group F pulse authority; the standard training mode remains F-disabled.
See GROUP_F_SCENE_REPORT.md. Browser verification still required.

### Confirmed incoming actions
The shared confirmed-evade, Samurai parry and Barbarian partial-block
transactions now drive ordinary group contacts (not mere geometric
misses), with actual-context boss defense false for the ordinary Guard
and Sweeper. No additional reward on late or wrong-facing defense, and
lethal partial block remains loss. Normal Duel exact serialized
frame/outcome comparisons: 1024 evade frames and 1536 parry/block
frames byte-identical. Group still excludes boss armor, reflection,
arbitrary loadout and campaign reward/resume integration.

Shared real incoming/ward transaction now also handles the ordinary group
Guard/Sweeper actual direct and area contacts, including typed reduction,
Bastion consumption, Guard reward only on direct, mage ward/talent resources,
and loss. Normal direct/spell/area order preserved, meteor/reflection/rot
remain distinct. 4032 old/new full normal frames and cues byte-identical;
193 native/205 gated serde. Target armor/context and actual shield/reflect
archetypes remain the next gate, not implemented as ordinary enemies.

### Isolated armored V5 core
Pure actual-target armor context extracted, 2880 old/new complete normal
frames identical (including true King and Queen, Oath/crit/forge and rune
followups). Test-only explicit ShieldBearer profile is distinct from the
ordinary Guard. V5 has local Neutral / timed Guard / Open, locked guard
heading and validated snapshot; old ordinary V4 absent fields still
round-trip byte-shape identical. Front X/volley block without awarding
procs, actual E/Pierce or qualifying Barb Q breaks guard, rear X can hit.
Actual E [7 armored,16 ordinary] one echo refund, only shield target opens;
actual Archer Pierce27 marks only its victim. Legacy ordinary standard and
curated group 1280 complete frames/events old/new identical. Real Guard
and Open V5 restore exactly, malformed profile/timer/token rejected.
201 native/215 gated serde tests. No renderer/query/F/campaign exposure for
this profile yet, no reflection or true boss group integration.

V5 armored core legacy ordinary parity: independent 1280 complete normal
standard/curated group frames plus real movement/contacts/projectile and
incoming events byte-identical. The next gated renderer, if prepared,
will be an explicit separate training mode, never a campaign node.

Separate explicit DEV armored flag now has a narrow single-class standard
Samurai renderer: IronBastion sculpt, mounted shield, actual local Guard/Open
pose (authored BladeGuard/HeavyRecoil), exact front-sector presentation;
actual block/break telemetry and sound. `armored` + `ultimate` disallowed,
standard group unchanged, no campaign or arbitrary loadout query. 202 native,
216 codec and both WASM checks passed; exact keyboard/visible rig test
prepared, still pending artifact. No published multiplayer or ranked builds.

Exact actual gated 4ad925c0, CI51241511268 artifact17624376560 SHA256
42c3c22681a7e42a7a3e40baea6b36f821d86dbc3671be0ee108311ea4de1d9a:
real X blocked at t0.9935, shield HP124 unchanged, zero hit; real E after
training restart at t1.1667 dealt6 shield and15 Sweeper simultaneously,
shield Open .6, single E cooldown7.3833. Final screenshot and reset/save
assertions passed, no assets or page errors. Two inspected actual captures
show shield mounted on real left-hand socket and open recoil, color-coded
front guard and counters. No campaign or F combination exposure.

A separate test-only local checkpoint gate now supports explicit standard
class or armored Samurai, incompatible with F mode. Manual K/save freezes
before next tick, validated V4/V5 snapshot restored before rigs, actual
existing flight IDs/locked actions rebuild; Continue is explicit and not
an attack. Invalid/oversized/wrong class/kinds/F data rejected, invalid
slot freezes until explicit reset; local DEV slot only, no campaign
save/lease/rewards. Native/codec source tests 202/217 including live
Archer/Mage flights and armored Open restore parity, actual browser pending.

Exact 2218f41 gated CI51242779889 artifact17624813729 SHA256
5601ba09820ae933796313f4095131352c1bff258079cb0f48a1b684fff608c8:
all three real browser profiles PASS (original controller, no retry/state writes).
Armored E real6+15, K saves t1.1551 Open.6/CD7.3999, reload freezes entire
vector, Continue t1.2051 Open.55. Archer real Q arrow still in flight at
.665/CD5.835; reload exactly same, actual rendered count matches flight
count, Continue .715 and same wave resolves ≤1 contact (could miss).
Mage real E pre-contact saved mana59.4304 t.1192/CD8.8808, locked center
(-1.2,-.5), reload exactly, Continue .1692 mana60.0304 and same Heavy/cast
center. Mage browser does not claim full hit parity, native tests do.
No page/resource errors, campaign saves unchanged. Manual isolated DEV
checkpoint only, no campaign exposure/rewards.

Next isolated DEV harness is a separate gated artifact-only HTML path
`group-campaign-dev/index.html`, fixed standard Archer with genuine
embedded GroupTraining (exact expected parent path/origin and token/lease).
Parent uses separate run key and Web Locks transaction, child per-lease
checkpoint and actual validated Rust snapshot + terminal `won/lost`.
Fresh Ready requires genuine t0/HP90/96+112/no flights; resumed Ready
requires validated saved snapshot, empty restored state invalid. Explicit
Continue after reload, stale/duplicate reject, local one-time fixture
reward or abandon/no payout. Existing normal map/store and production
package remain untouched. Node unit tests actual Rust win/loss/one-dead
fixtures pass, actual full browser harness test prepared but not yet
verified. This is purely local/test and not server anti-cheat or actual
player inventory, does not enable any real campaign route.

Actual standalone harness acceptance on exact 50712b8, CI 51245976788,
gated artifact17625939809 verified SHA256
55a89d9786d16ca2617ec4b0436b9537bb72f12d8a5cc5a4743b40683a730be0.
Real input Q: t0.65680003166, one live arrow, Q CD5.8431978. Parent reload
preserved visit and rotated lease; exact f32 clock/HP90/96/112/flight1
restored and stayed frozen before Continue. Then genuine inputs led to
both-dead terminal t7.627810955, HP90, one-dead intermediate observed with
reward0, terminal reward1; old checkpoint cleaned; reload preserved
terminal bytes and did not add reward. Main campaign bytes unchanged,
no page/asset errors. Test corrected first assertion to compare f32
serialized shortest representation via Math.fround and wait live flight.
This proves fixed-class local DEV transaction only; no real campaign,
no actual multiplayer, no arbitrary build validation or balance claim.

Follow-up: gate now offers all four STANDARD fighters, default Archer
(backward-compatible v1 record). Native reproducible full-health contacts
produce wins for Samurai t11.65 HP100, Barbarian t8.60 HP120, Archer t7.50
HP90, Mage t8.90 HP85; both bodies zero and exactly 208 actual damage.
Actual one-dead/loss fixtures for each, old bytes unchanged and wrong-class
decode rejected. Parent class locked while active, checked across query,
record, Ready/Start/restore/terminal, independent expected Rust class captured
before restore; class cannot be inferred from checkpoint. Node cross-class,
old lease, duplicate checks pass. These are isolated standard DEV fixtures,
not real campaign balance, arbitrary builds, class-specific gear or server
anti-cheat. Existing actual Archer browser proof predates this extension;
new four-class browser evidence pending.

Actual non-default class browser on exact9cd2c053, gated artifact
17627660355 SHA2563d5272629ff05e96935a5fd2c6e7fc4cf7dd7d964a3f6cfb406524ed03aeb2b9:
Mage selected, default Archer checked, selector locked throughout active
and restored record, initial HP85/standard staff. Genuine E t0.0145,
mana58.174 CD8.9855 center(-1.2,-0.5). Real parent reload rotates lease
and exact f32 precontact state t0.0985000 mana59.182 CD8.9015 same
center and contact_done=false; frozen1.2 wall seconds, Continue leads to
actual t0.598500073 E contact dealing17+17, target HP79/95. Actual
Abandon persists Mage/0 reward and clears checkpoint, reload unchanged,
production campaign bytes unchanged and no page/resource errors. Exit0.
No claim of a full Mage victory; earlier actual Archer victory and native
all four wins separate. Reproduction tests/group-dev-mage-harness-browser.cjs.

Gated DEV entry fixture follow-up: default Full (old record/envelope/query
shape exactly unchanged) or clearly labeled Wounded=maxHP−19. Parent
and child bind class+fixed profile through token/lease/Ready/Start/restore/
terminal; arbitrary query HP/duplicate/missing profile rejected. Actual
StandardGroupEntry + trusted profile strict V4 codec. Native real
wounded incoming: Samurai81→67, Barbarian101→87, Archer71→57, Mage66→52;
all four actual contact controllers then win with those HP, both targets
zero and 208 total damage. Per-class genuine separate initial, hurt,
one-dead/loss/win 20 fixtures, old fixture bytes unchanged. Node harness
and 148 direct validator checks pass. This is a fixed DEV fixture, not
actual earned campaign wounds; browser proof pending. Main route, real
rewards, arbitrary builds and NG scaling remain unconnected.

Real exact734d5264 wounded fixture on gated artifact17627047708
SHA256aab03cac7c7ef8fefef6ef7963d9139f69e76bd455787a87ea2879ab6cff0afc:
default Full90 visible; select Wounded, true Rust entry71/96/112,
class/profile locked. Actual Sweeper Hurt(14) t1.66319954395 HP57;
real reload rotates lease and exact same t/57/96/112 frozen1.2s.
Continue real X contact t2.285799 HP57/87/112; actual abandon reward0,
checkpoint removed and reload persistent wound record, main campaign save
bytes untouched, no errors, exit0. Browser/server closed. No ordinary
campaign actual wounds or reward claim. Repro
`tests/group-dev-wounded-harness-browser.cjs`; raw log digest
 db2866776b7ee377692883acb6821d69f53e1a066860953d16b94bc68c16d5f2.

Native-only next build parity: typed test-only CrimsonSamurai profile
Execution+Focus/Echo/Aftershock forge2. Three actual buffered X contacts:
A40 total, B receives34 finishing hit; only B marks6s. Real E confirms
A16/B24, B mark clears, one shared Echo Q refund1.5. Real miss and real
shield block X2 reset shared combo; out-of-range E on B preserves mark
until expiry; marked snapshot restores then actual E gives byte-equal
frame, invalid profile/timer reject. Per-target Heavy base then pure
forge, shared crit once, no sentinel mark. 205 native/223 codec passed;
all 38 prior generated full/wounded V4/V5 fixtures byte-identical. No
renderer/campaign exposure, remaining Oath/counter/NG/F and gear gates.

Native-only next Oath target-local melee: shared exact normal formula
`Duel::oath_contact_damage(damage, open)` (after forge, before rune/crit/
armor), applies per actual accepted victim. Test-only OathSamurai profile,
actual shield Open or distinct genuine sword-parry Recovery1.15 counts,
ordinary recovery/interruption does not. Actual Guard parry + E A24/B12,
one Echo refund; actual frontal X block no Focus; miss E no refund;
real E shield break closed A5/B12 and linked X against open A33.
Parried snapshot exact restore then E/full state byte-equal, wrong profile
and impossible recovery rejected. 207 native/226 codec, all38 old fixture
bytes unchanged. Oath ranged/F, boss relics and Barbarian counter cannot
be silently enabled for ordinary groups; require actual attacker/target
semantics and validation, next milestones. No campaign or query exposure.

Native-only actual ordinary pair cycle scaling: independent trusted
GroupCycle (0..4), real Guard/Sweeper HP +12 and incoming damage +2 per
cycle before normal player's armor/ward/block; sentinel remains cycle0
HP96, no hidden strength. Nonzero explicit V6 + cycle field, old V4/V5
cycle0 bytes unchanged, strict typed class/startHP/cycle, scaled max caps,
forged/wrong/missing cycle/version/HP/sentinel rejected; no armored NG
profile. Actual both enemy contacts 18+2c/14+2c, real E15/15 against
scaled bodies, actual timed Barbarian block scales before35%, no false
boss counter. 209 native/229 codec and all38 old fixture bytes unchanged.
Next gate must use actual scaled max in renderer and trusted V6 parent;
chapter/elite/speed/NG+ campaign logic are not enabled.

Gated fixed NG+2 full-health preset: explicit `ng2` derived cycle2,
real actual enemy caps120/136 and full class HP, no arbitrary cycle/HP.
Class/profile token/lease/Ready/Start/restore/terminal bound; Full/Wounded
cycle0 old shape unchanged. Only fixed typed ScaledGroupEntry::ng2_full
exposed to child, Rust checks descriptor's entry HP against JS derived
HP; V6 validator exact trusted cycle2/full class HP/scaled caps/sentinel0.
Readout/health bars/telemetry actual scaled max; no hidden sentinel stat.
Actual native all four initial→incoming18→one-dead→win total256 damage,
remaining Samurai82/Barb102/Archer72/Mage67, actual idle loss; 20 new
NG2 fixtures, previous38 byte-identical. Node228 +230 codec pass. Root
fixed integration compile class HP accessor to use trusted descriptor,
then warm checks repeated. Browser proof pending; no real NG+ campaign,
no arbitrary class build/ranking/campaign route.

Native-only next boss relic synergy: actual accepted leading contact
captures `boss_hit_bonus` once after target-local Oath/forge, before rune,
critical/armor; apply shared result across actual victims, never blocked,
missed or follow-up arrows. Test-only CrownSamurai/EclipseSamurai/Archer,
strict timers/skill and wrong profile reject. Actual Crown Sweeper evade,
missed X preserves, landed A30 consumes +2 Q/E refund once, B20 no bonus;
real shield block preserves. Actual Eclipse Q31 then same Q31 before10s
(no refresh), E hits both29/29 (+14 same capture); miss preserves,
expiry yields E15/15. Real Archer Q43 → E different victim28/14/14,
followups base only/timer decays. Genuine earned snapshots resume actual
contact/full state byte-equal. 212 native/234 codec, prior58 full/wounded/
NG2 fixtures byte-identical. Normal Duel unchanged. Still no campaign,
arbitrary gear, boss-like counter, full F armor/reflection/talent fan.

Real exact2ef72fec gated NG2 artifact17627404850 SHA256
461d2c2ebc8007d7953728f4caae32d4fceea05dd7e6e0da1ceb40c7709ce70b:
actual V6 cycle2, sentinel0/96, core/rendered HUD max120/136 and HP90/120/136,
locked class/profile. Real Sweeper Hurt18 at1.8804992 = base14+4, player72.
Real reload rotates lease and restores exact time/72/120/136 frozen1.2s.
Continue real X t2.5342989 player72/target111/136, actual abandon reward0,
checkpoint removed, reload terminal stable and main save bytes unchanged,
no errors, exit0. Browser closed. Fixed DEV scaling proof, not actual
NG+ completion or release. Raw log sha
bf6962df30f139324ff2225dc825bef6c6d962f827d52f9eb68f0a86ab76a25d.

Native-only Mirror Archer wide-wave checkpoint: immutable WavePattern
from actual release Action, angles delegated to Duel projectile_angles,
legacy standard omitted field. WideVolley only trusted Archer Mirror with
Volley; real pre-release charge/fan5, explicit pattern/index/direction
validation including naturally lost side siblings, no deleted interior
sibling, forged pattern/shot/index/heading/profile refused. BackstepNormal
recognized but explicitly refused until real talent provenance. Actual
precise Sweeper evade arms Mirror; real E fan5 near arena edge naturally
loses side siblings before impact, partial wave restore identical actual
later wide followup after charge spent. Three real waves one body27,11,11,
other remains112, leading spends charge/Echo refund1.5 once, no extra
sibling contacts. 213 native/236 codec, prior58 V4/V5/V6 fixtures bytes
unchanged. No public gear, no campaign query, no normal Duel change.
