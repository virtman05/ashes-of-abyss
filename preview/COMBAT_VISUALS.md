# Combat and inventory quality candidate · 0.63-dev

An intermediate integration, not the finished first chapter or an AAA claim.
Primary owner acceptance: issue #1, comment 7974900311. No public deployment.

- King: rooted charge, persistent non-staggering corruption and rift lanes,
  exposed core; see KING.md for actual three-phase practice results and caveats.
- Arena: original 16-variant deterministic weathered-stone atlas, batched
  bevelled slab mesh at the unchanged gameplay plane. No extra collider or
  procedural hazard. The forest floor remains as before.
- Class presentation: 32 authored rig-compatible clips; distinct class rolls,
  blade/axe defensive stances, heavy recoil, preserved Eirin draw cancel,
  dense strafe legs, grounded backstep. Actual contact clocks unchanged.
  Hit intensity is derived from real HP delta; committed boss poses retained.
- Real HP damage drives armor/flesh/heavy hit audio. One non-shadowing
  ultimate light, Eirin falling-arrow shadow marks, optional short camera shake
  and hit flashes, with dangerous telegraphs retained. Reduced-motion starts
  with both optional effects off; toggles stored locally.
- Equipment: map/equipment/talents/smith screens, class-specific SVG try-on and
  six slots, real compare and explicit equip/back, locked separate, item
  icons/filter/sort and set counts. In independent Chromium checks on 1366×900,
  360×800, 800×360, preview did not mutate the save; natural North Gate victory
  yielded second bow and actual equip persisted through reload (no fake win).
- Combat checkpoint (CHECKPOINT.md): CI 51220031492 exact-archive browser
  passed wounded-state resume, timer, spent ultimate and explicit abandonment.
- Diagnostic balance matrix uses actual Duel rules and planar collision port;
  96 baseline cases reproduced. See tests/combat-matrix.md and data directory:
  melee survival and upgraded archer minimum duration fail several scenarios.
  This is not a browser or human completion proof. Follow-up tuning isolated.
- Run tests/vertical-slice-browser.cjs for natural inventory-to-combat
  evidence with optional actual browser screencast and WebAudio recording.
  The evidence script does not claim a full campaign phase transition unless
  actual telemetry shows it. tests/loadout-natural.cjs exercises earned gear.

## Integrated follow-up

- Actual CI artifact a12af01b, run 51222336234: natural North Gate victory
  at 90 HP, obtained the second bow, compared then equipped, entered Bastion
  through campaign. A real reflected ordinary arrow was observed; normal,
  volley, pierce releases and a real ultimate impact were recorded, no injected
  HP or victory. Final player 54 HP, enemy 7116 HP, phase I only. Browser
  screencast and genuine WebAudio captured; software rendering was slow,
  so this is not physical-device performance or a full boss win.
- Defensive cancellation is immediate for non-ultimate attacks using real
  stamina, mana and cooldown; directional facing follows current input.
  See BALANCE_REPORT.md for paired endurance results and unresolved gaps.
- Camera follows the player/nearby opponent with a smooth side blend near the
  arena wall; floor tint darkened for visual readability. Further live
  visual acceptance is pending.
- Camp feedback: distinct original WebAudio cues for select/equip, forge,
  dismantle, rarity, victory and defeat, sharing the persistent sound toggle.
  Correct loot receipts, no duplicate reward on reload, explicit forge preview
  and reset actions; browser fixture at 1366x900, 360x800 and 800x360 plus
  real forest-track victory and scout-cache loot path.

## Boss motion pass
49 authored clips (32 prior streams unchanged, 17 new enemy motions).
Bastion braces with actual shield socket forward, leads charge with shield,
drives the maul into the floor, then recovers; Queen ash ritual, sideways nova,
three staggered meteor gestures; Eater ritual and meteor, Hunter claw pounce,
Coffin chop, Obsidian cleave and Executioner sweep. Offline world-space
rig/socket geometry and normalized clip checks passed; no timing, damage,
animation event or encounter rule changes. Runtime acceptance pending.
- Equipment geometry now distinguishes an actual longer bow (24% longer
  limbs along its rigid local Y axis) and a longer alternate sword blade
  (15% along local Z), retaining hand socket/grip and game rules. 
- Skill FX are tied to real attack contacts/actual projectile release;
  see SKILL_FX_REPORT.md. New ground fractures, glyphs and bow wake are
  bounded effects with low/mobile budgets. Combined WASM typecheck passed.

## Browser acceptance for the defensive follow-up
Exact CI 04a1087f, run 51223486093, artifact 17616652788 SHA-256
d40a8a43984c8f734e3cd3aa62d83591d2a92cca168c8651f41277219299dd4d:
real Chromium keyboard attack → roll → next attack → C for every class,
Eirin X held throughout the roll. All four spent 26 stamina, displaced
over 1.9m, and activated their own authored roll and defense clips.
Attack-to-roll delay in game time 0.020–0.099s, then next attack-to-C 0.050s.
Samurai, Barbarian, Eirin, Mage preserved full HP in this brief practice.
This is real input/animation evidence, not boss endurance or device FPS.

## Environment refinement
Two original small architecture textures (masonry and cloth sigil) replace
plain wall/banner faces, using no external artwork. Shared chamfered armor
block gives boss plates and weapons beveled edges with 44 triangles rather
than adding per-part meshes/entities; original rig and collision unchanged.
