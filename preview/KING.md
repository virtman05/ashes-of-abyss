# King of Rot: three recognizable patterns (0.63 development)

- I, **Roots of the Throne**: the king commits in place to a rooted slam, without
  moving the center while the 0.93-second tell runs. The pre-existing circular hit
  radius stays 2.65m; expanding green ground cracks and the normal enclosing
  danger ring mark the real footprint. Escape the circle or time dodge i-frames.
  The heavy attack uses an existing authored axe slam clip rather than the
  shared light sword sweep. No hidden real-world physics.
- II, **Plague of the Earth**: three individually locked yellow circles give
  1.15s warning, then turn green for 5.2s. Radius 1.45m, shared 0.65-second damage
  pulses (6 base magical damage; overlapping pools do not multiply damage).
  Standing in corruption deals damage but does not impose movement stun.
  A real sidestep or roll leaves the patch; dodge i-frames evade a pulse but
  do not eliminate later contact while standing inside. Pools remain during the
  king's next action and expire naturally. Phase transition clears stale pools.
- III, **Heart of Rot**: the previously implemented rectangular rifts are
  independently locked and visible. Narrow sides are real safe exits. After the
  rift sequence, a 2.45s exposed core window is a distinct recovery, with 150%
  incoming damage (generic king recovery 115%, barbarian 110%).
  The core is shown by a glowing ring on the animated chest, a ground beacon,
  the lowered stance, and an explicit on-screen cue. Circular waves remain
  separate attacks. This is not a guaranteed victory: exit the warning area.
- The king uses a wider silhouette, slower heavy walk animation, and actual
  existing axe strike clips. These are low-poly procedural rig attachments,
  not a new artist-authored boss model or a claim of AAA graphics.
- New audio cues identify the root slam, corruption, rifts and exposed core.
- The checkpoint includes every active pool's position, remaining time, shared
  pulse timer, and core state, validates bounds and immutable encounter, and
  clears the core flag before terminal result if the finishing blow lands there.
  Old snapshots without the new fields deserialize to empty pools/no core.
- No changes to campaign map/rewards or to the Queen/miniboss movesets. King
  practice phases remain isolated from campaign progress.

## Validation

- Native rules/JSON codec: 137 tests passing, including new root warning,
  overlap, no movement stun, dodge/exit, core recovery and terminal checkpoint
  tests. Node campaign map tests and 26 authored animation-curve checks pass.
- Existing sustained-damage synthetic benchmark (heals incoming damage and
  assumes released projectile hits) preserves the 600s ordinary boss floor:
  Samurai 632.3s, Barbarian 601.7s, Archer 699.8s, Mage 609.2s.
  This simulation is not a human survival or a played 10-minute campaign fight.
- Browser practice phase fixture: `tests/king-browser.cjs` uses real user input
  and read-only game telemetry, no injected HP or fake campaign victory.

Real Chromium low-quality desktop practice (720×540) on the first runnable
candidate passed the gameplay assertions for all phases:
- I: rooted tell began at 0.8576s, real contact 1.8287s, Eirin HP 90→71;
  boss coordinates remained fixed through the tell.
- II: corruption pulse at 2.4196s lowered HP to 84, and persistent damage
  after the cast at 3.7624s lowered HP to 72, without a Hit movement action.
  A real keyboard step over 2m left the pool without further HP loss.
- III: cast at 0.581s, three actual rift contacts left HP39/90; the exposed
  heart began at 3.3381s, ended at 5.8340s, duration 2.4959s including frame
  granularity. Screenshots show the visible chest ring and ground beacon.
The later presentation-only phase III motion refinement uses the existing
UltimateQuake clip, synchronized to first rift impact (1.15s). Shorter cues
avoid overlapping the sound button. Exact final source WASM typecheck passed.
The second WASM release additionally includes the root cracks, stage-specific
stride and clearing the exposed-core flag before terminal serialization; the
full three-phase browser run above was on the first binary, not a claim that
every later rendering refinement or a complete campaign run was played.

Second compiled candidate phase I browser run also exited successfully:
t1.0804s→2.0345s, HP90→71, fixed boss position, expanding ground indicator.
Visual review replaced straight indicator spokes with three tapered branching
root silhouettes without adding draw calls. The final branching mesh, shorter
warnings and phase III UltimateQuake timing passed exact-source WASM check
(only the pre-existing unused Surface::Metal warning), but require a new
combined release to be photographed in their final form.
Optional second-binary real phase III safe-path assertion also passed:
Eirin moved transversely from x0.95082 to x2.01082 before the first locked
rift hit and remained at 90 HP, as opposed to the stationary three-hit case.
This optional real run exited 0 (asset/JS error checks passed), reached the
exposed heart with HP56/90 (one fewer real 17-damage rift contact than the
stationary run), and measured 2.4777 seconds of exposed core.
