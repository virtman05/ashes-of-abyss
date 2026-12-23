# Rot King authored art upgrade (source-only)

Reference: exact bbdef screenshot king.png, inspected before work. The green cylinder/sphere armor, regular crown teeth and generic block blade read as a toy knight rather than an ancient corrupted king. No new asset downloads or third-party licenses.

Only boss_model.rs changes; current BoneExecutioner and AshQueen art retained and all other forms keep their existing branches. A King-specific RotGear adds:
- Gnarled branching crown: five asymmetric tapered roots using the existing organic mantle mesh builder, reaching .57m in joint space; hollowed skull, separate eyes and fractured cheek guards.
- Broad trunk with dark cavity, split bark rib plates around (not over) the exposed faceted green heart. Heart stays anchored to the prior chest seal location (0,.04,.248). The existing KingCoreVisual visibility system drives a larger, forward-positioned vulnerability ring at the same socket, never permanently visible.
- Asymmetric overlapping shoulder bark, hip shards, ragged rear plates, forearm, thigh and shin splinters, each attached to the existing moving joints. Leaves leg/weapon silhouette distinguishable; no extra rocks, translucent screens, particles or lights.
- Chipped two-edged rootblade mesh with bright bevel and green longitudinal fissure, thorn crossguard and faceted pommel; +Z authored socket retained. Tip reaches 1.43m vs prior tip 1.437m. No hitbox/attack/radius/phase changes.

Geometry: crown 245 triangles; new bark mesh 48 triangles reused on 20 attachments (plus two small cheek pieces, chest rib/claw pieces, crossguard; total low-poly budget under ~1700 additional triangles even conservatively counting 28 instances); blade 78 triangles, heart 8. Uses existing original rot texture and one plain new steel material; no external assets, no per-frame mesh rebuild. Existing root mantle retained.

Offline gated cargo check wasm32-unknown-unknown --profile wasm-release --features group-core PASS (8.63s; existing dead-code warning only). Existing 49 authored clips/rig paths and socket checks PASS. No release/LTO build or browser runtime conducted for this isolated patch. Actual idle/third-phase core opening/attack readability and mobile render performance await exact combined artifact. Geometry is joint-local and decorative; no ground hazard, collider, gameplay, or animation curves changed.
