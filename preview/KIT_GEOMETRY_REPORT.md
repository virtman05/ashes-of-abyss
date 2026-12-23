# Real visible equipment geometry

Guard and Wind are no longer only material tints for equipped hands/feet.
Both actual bundled Samurai and Eirin GLB skeletons have compatible
unit-scale `lowerarm_l/r` and `calf_l/r`; hand attachment is local +Y
0.2493m, foot +Y0.4661m. Existing bracer outer depth ~0.076–0.078m,
calf front (local -Z) depth up to ~0.099m. `tools/audit_kit_sockets.py`
reproduces bind-pose measurements (numpy/scipy). New Guard broad ridged
plates and Wind split leaf-shaped lightweight trims attach to these
actual limbs only for the corresponding equipped SetPiece; Plain
allocates none. One shared mesh per slot pair and one material per set;
max four new meshes, 12 Guard / 24 Wind triangles each, no lights, no
collision or gameplay changes or licensed assets. Existing class and
weapon meshes remain intact. Bounds and socket whitelist tests compile;
exact real animated geometry and clipping acceptance still pending.
`tests/kit-geometry-browser.cjs` uses explicit direct practice fixtures,
real equipment configuration and actual keyboard release/dodge. Not an
earned-item proof; previous natural inventory acquisition remains separate.

Real exact 50712b8 normal (CI51245976788, artifact17626655967)
Archer direct practice fixture. Plain zero actual mounts; Guard and Wind
exactly four logged actual animated lowerarm_l/r and calf_l/r mounts each.
Actual ordinary release at .250/.2646/.2779 s, actual Dodge at
.9010/.9052/.9014 s, stamina74/76/79 (existing set bonuses). No errors,
no campaign save or reward. Three same-view actual idle screenshots:
from rear, set colors and subtle silhouette changes visible, no obvious
detached parts or major clipping in that pose. Front-mounted geometry is
mostly hidden by camera, so no complete animation/clipping acceptance or
claim of independent visual variant for every item. Further angle test
pending.

Additional actual front-angle Guard/Wind Eirin on same 50712b8: genuine
KeyS turn from z3.8→4.454/4.489 then Idle, raw captures t1.3299/t1.2484,
HP90. Visible broad steel-blue shin plates/bracers vs narrow olive-green
swept leaf ridges; not just tint. No obvious detached or major clipping
in captured front idle pose. Four native mounts again, exit0, no errors
or save. Optional Samurai skipped to preserve resources; no all-animation
clipping guarantee.

Samurai Guard exact 50712b8 additional actual fixture: four matching
lowerarm_l/r and calf_l/r mounts, actual KeyS turn z3.8→4.789, HP100,
front Idle capture t1.2825 shows broad steel shin/forearm plates, sword
and hat unchanged, no detached parts obvious in that pose. Actual
Light(1) t1.3325 (no contact assertion), Dodge t1.9825 stamina76;
exit0, no errors or save. Both actual compatible rigs now verified,
not every animated frame/class/item combination.

Head-only next mesh: actual unit-scale Head joint on both rigs. Existing
spine_03 talisman mounts and asymmetric chest/hood/bow/quiver make generic
torso plate risky; torso unchanged. Rigid Samurai hat roof max localY .272,
Eirin hood .244. Exact triangle intersections at crown footprints measured;
rear hood weight .832 and sampled relative movement up to .029m Y/.042m Z,
rejected. Eirin front z+.006…+.112 exact roof contacts .924–.967 Head
influence, 650 FK samples across 26 authored idle/run/roll/attack/ulti
clips, reconstructed bind error2e-7m, restricted front max absDelta
.0057 X/.0107 Y/.0164 Z; base seated .015–.020m under measured roof.
Guard wide shallow metal crown vs Wind narrow swept leaf crest, separate
rig roof profile, one head-only draw12 triangles, shared kit material,
Plain zero, no base/face/skeleton/physics changes. Optional reproducible
`tools/audit_kit_head_roof.py`, `tools/audit_kit_head_pose.py` (numpy/scipy).
Native shape/resource tests compile; actual head-only real browser test
`tests/kit-head-browser.cjs` prepared, still required to assess appearance.
