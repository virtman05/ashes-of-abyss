# Original Bone Executioner silhouette / weapon art candidate

Observed actual bbdef screenshot: pale skeletal toy-thin silhouette and dark
oval axe reading as shield. Isolated boss_model.rs only; no gameplay,
animation, hitbox, scale, timing, AI, balance, assets, dependencies, licenses,
UI or publication changes. Other seven forms preserve original mesh selection,
material values and mounted parts. Existing procedural CC0-free original
enemy-iron/cloth/bone grayscale textures reused (no imported art).

- Bone body a little wider (.72→.84 silhouette width factor), broadened pale
  ribs left visible, open battered skull cap/bright brow retaining exposed
  sockets and jaw. Oxidized asymmetric executioner pauldrons with layered
  broken edges and one shoulder spur; blackened spinal collar/harness clasp.
- Dark iron girdle, buckle and two hip plates; genuinely irregular pleated
  dark oxblood apron (short uneven front strips and ragged rear mantle).
  Bracers and shin guards articulate with existing original skeleton joints.
  Bone remains recognizable, not a helmeted Samurai copy.
- Rebuilt actual bearded axe mesh in local metres. Narrow neck wraps haft,
  curved outer cutting arc with bright flat-shaded steel bevel and contrasting
  dark hammered cheek; vertex tint and planar UV, distinct hooked beard.
  Existing +Z haft joint axis preserved. Quarter-turn only blade about haft
  so it projects outboard rather than nearly edge-on oval; new visible ferrule,
  neck band, grip and heel cap articulate on hand_r. Old axial tip max1.1153m,
  new1.1262m (1.1cm difference), so no arbitrary weapon length inflation.
- Offline FK of existing authored ExecutionerSweep at t0: old blade world-X
  span .11m (-.29..-.18); new span .61m (-.82..-.21), extends outboard, not
  through torso. At contact t.63 original span .41m, new .52m; new world-Z
  bound .59..1.24 vs old .61..1.21; no ground intersection in checked frames.
  This is actual rig analytic geometry, NOT rendered visual acceptance.
  Axe fan all polygon signed wedges same orientation, finite UV/normal and
  88 triangles. Rag mesh12 triangles reused three times, bone-only texture
  handles and new gear: bounded about thirty decorative low-poly attached
  entities (<1.6k extra triangles by construction, no particles/lights).
- Exact existing 49 clip rig/animation check PASS. Gated WASM typecheck PASS
  5.13s, only known Metal warning. New mesh architecture typed successfully;
  no heavy release build, no public site or runtime visual claim.

Next: build candidate and compare actual frontal idle, windup and contact
screenshots on normal Bone Executioner and gated Sweeper; inspect shoulder
clipping and weapon silhouette in real camera. If geometry visually clips,
adjust art attachments only, never hitboxes/attacks. This is grounded
procedural art, not final AAA guarantee.

Actual acc8d38 archive17623288896 rendered redesigned Bone Executioner at
960×720: broad asymmetric black plates, visible skull/ribs, ragged skirt,
recognizable horizontal broad blade/haft. Asset rigs loaded, no errors.
Idle screenshot is not an attack-contact or hardware proof.
