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
