# Original Ash Queen visual candidate

Observed actual bbdef reference: stock purple segmented cylinders, spherical
robot-like head, three spikes and flat orb ring. New Queen-only original art
changes boss_model.rs in isolation, current integrated Bone changes retained.
Other seven forms keep their existing branches/assets/materials/attachments
(including Ash Eater's original hood/halo and normal generic robes).
No attack code, timings, hitboxes, player/boss scale, AI, balance, animation,
external art/license, or publication changes.

- Regal silhouette: scalloped hollow, tapered antique-gold crown circlet with
  taller central crest and shoulder-side points, purple crown crystal; genuine
  open faceted silk hood, dark veiled face and distinct luminous forehead
  crystal instead of a robot sphere. Small draped veil folds.
- Fitted velvet bodice and open layered shoulder mantle (silk upper, shadowed
  lower fold), gilt throat collar, chest diamond with exposed faceted magic
  focus, mantle clasps. Removes Queen's stock segmented breast/chest silhouette.
- Pelvis-mounted long split pleated outer robe, shorter reversed satin
  underdress, overlapping upper overskirt and gold sash. Each is a genuine
  folded open shell with flared/scalloped hem, not blocks. Short articulated
  silk undersleeves/leg cloth, fitted glove and gold wrist/boot bands follow
  existing joints; no physical cloth simulation, no interference with input.
  Deep plum/black velvet/inner violet silk shades use existing procedural
  enemy-cloth texture; gold uses existing enemy-iron texture.
- Open starburst-shaped regal sceptre with a bright faceted purple floating
  crystal and gilt ferrule/pommel. Existing weapon shaft along hand_r +Z and
  original exact focal center (0,.04,1.02*.88) preserved. Frame is genuinely
  hollow (inner radius .135, outer pointed .245), not an opaque circular shield;
  front/back/side orientation explicit. No fake magic focal point or new
  emissive lights. Crown, face and chest accents remain readable.
- Bounded low-poly authored shells (84–108 triangles each; 160 crown, 128
  starburst, 8 gem, shared mesh handles). Approx 1,200 authored decorative
  triangles across repeated garment instances plus small existing jewelry
  primitives; no new particle systems or large assets, no texture licenses.
  Queen-only mesh/material resources are allocated only for her form.

Actual analytic FK on existing authored rig verified outer robe hem absolute
lowest y >=.0627m at QueenEcho .81 normalized across all sampled QueenSeal,
Echo, Nova, Meteor, Lunge, Open clips. Minimum by clip .112/.063/.063/.063/
.169/.063m. Existing scale positive, so no grounded hem penetration in those
actual authored attacks (not a runtime render, death/collision not evaluated).
Original staff socket exact center retained: QueenNova .64 focal world
(-1.388,1.670,.139), shaft approximately (-.994,.080,.080). Gold frame and
crystal are attached directly to that focal center. 49 authored rig/clip
validation PASS, gated WASM check PASS in 6.07s, existing Metal warning only.
No heavy production build.

Next actual browser candidate screenshots in normal Queen idle, Seal, Nova,
Meteor and Lunge; inspect silhouette/frame, robe around animated legs and
staff ornament under real camera/lighting. No visual acceptance claimed
until rendered artifact. Queen is original procedural art, not final AAA.

Actual acc8d38 archive17623288896 rendered redesigned Ash Queen at 960×720:
layered purple robe, gold crown and faceted open scepter distinguish her
from the old armored humanoid. Rig and textures loaded with no errors.
Idle screenshot proof; actual active movement follow-up pending.

Follow-up exact acc8d38: actual phase-I QueenSeal clip observed at game
0.935s, player HP90; genuine screenshot still Cast at1.824s, scepter
raised, robe follows skeleton and red lock-circle visible. Actual phase-II
QueenMeteor authored clip also logged, but optional screenshot timed out
at 30s in software rendering. No page/asset errors; mark the second capture
partial, not a meteor screenshot or complete boss fight.
