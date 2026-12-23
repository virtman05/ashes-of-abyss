# Quaternius monster asset fit audit — do not integrate these candidates

## Provenance and download

- Official Ultimate Monsters pack: https://quaternius.com/packs/ultimatemonsters.html — CC0, October 2022.
- Creator announcement: https://www.patreon.com/quaternius/posts/ultimate-50-73633148 — CC0, describes animations and confirms public Google Drive folder https://drive.google.com/drive/folders/18m4KpzpEzhC9wl7jzr6dUc0N8Jozr79C?usp=sharing.
- Drive public listing was accessible. Big/glTF folder https://drive.google.com/drive/folders/1sOXLt5U3ofaujPlQRL11s4ub2UsqN8V8?usp=sharing contains Demon.gltf (1XhBLnR6tjqIrFy0AUfRlqKf-hYmVwIR4), Orc_Skull.gltf (13wbbztVj_2eYyF5lavumLvK9JyCfQEhI), BlueDemon.gltf and other models. The direct downloads of both glTFs and License.txt returned an explicit quota-exceeded HTML response. No bypass or login attempted.
- Creator-attributed Poly Pizza pack: https://poly.pizza/bundle/x-5oyGWAmOB6 — public domain CC0, October 2022. Both candidate individual pages and pack identify Quaternius and CC0. Used each individual page's publicly linked GLB source, not a bulk archive. No payment, account or sign-in.
  - Demon: https://poly.pizza/m/LnfIziKv4o ; GLB https://static.poly.pizza/46b52ba4-5d2a-4fc8-85cc-3e980f199141.glb
  - Orc Enemy: https://poly.pizza/m/Q3z8ZX4kUy ; GLB https://static.poly.pizza/3076c5f7-9bdf-4c27-8083-f280ee6cd64b.glb
  - The inaccessible Drive originals could not be byte-compared with these creator-attributed GLBs. Orc Enemy is not asserted byte-equivalent to Orc_Skull.gltf.
- Do not use the separately licensed Sketchfab listing as source: its license metadata says CC BY and NoAI rather than relying on CC0 description. This audit used independent creator-attributed CC0 source.

## Actual asset data and fit

| Model | GLB bytes | Triangles | Skin joint paths | Animations | Static accessor bounds Y |
|---|---:|---:|---:|---|---|
| Demon | 485516 | 6712 | 43 unique, two skins | 14 including Idle, Run, Walk, Punch, Weapon, HitReact, Death | −0.015 to 3.105 |
| Orc Enemy | 146420 | 2296 | 4, one skin | 9 including Bite_Front, Walk, HitRecieve, Death | −0.006 to 2.341 |
| Existing Samurai | 3907304 | 20174 | 65, one skin | source rig's 14 (separate authored asset additional) | 0 to 1.826 |

Demon has 2 meshes and 4 materials, Orc Enemy 1 mesh and 7 materials. Both are self-contained valid glTF 2.0 containers, no external buffers/images, animation channel paths in scene. Both have **zero exact full joint path matches** with current humanoid graph. Static accessor AABB is not a skinned swept-envelope test; Demon x extent ≈4.656m, Orc Enemy ≈2.638m, both unlike the current root-centric combat hit geometry. No imported animation playback/retarget, scale alignment, collision or weapon socket compatibility was proved. If any future use, select an isolated enemy visual adapter with its own model/clip graph, exact author animation contact inspection, +Z facing/floor alignment, independent attachment mapping, verify actor capsule/arrow intersections and hit area consistency at every action through real browser practice and campaign; never plug the current 65-joint authored GLB onto these rigs.

Demon SHA256 7da854e1d43428b89b1afca0feca3f323b869b1d8ed7df74d17354260b607262. Orc Enemy SHA256 7cd4898ef9f64c65bc6f84b718e723550a42709f40e0b38487f976bfc47e893b. Raw GLBs and public preview thumbnails were downloaded only into isolated audit directory; total GLB bytes 631936. Actual published model thumbnails inspected: red cartoon Demon has huge bulging eyes, short limbs and toy proportions; Orc Enemy is a floating exaggerated green head. Neither matches dark-fantasy Soulslike bosses. Reject both.

Alternatives:
- Official Pirate Kit 2023 https://quaternius.com/packs/piratekit.html CC0. Individual skeleton pages https://poly.pizza/m/1XZD9GK6Kj (headless axe skeleton) and https://poly.pizza/m/yq5ATpujSt (sword skeleton). Thumbnails inspected: both bulky chibi skeletons, large gloves/boots or cartoon oversized skull. Not a credible visual improvement over existing sculpted executioner; did not download their GLB.
- Official Animated Monster Pack 2018 https://quaternius.com/packs/animatedmonster.html CC0. Official preview https://quaternius.com/assets/images/fullres/animatedmonster.jpg inspected: older simplistic faceted/chibi skeleton and cute creatures. Not preferable; did not download model.
- Strongest future candidate: https://quaternius.com/packs/bestiarydungeonmonsterskit.html (August 2026), official description indicates seven monsters, humanoid retargetable, UAL-compatible, free portion. **QAL** not CC0; official terms https://quaternius.com/license.html allow distributing a finished product using assets but prohibit independent asset redistribution. Raw models in public source distribution are not treated here as CC0-compatible. No download or purchase. Only evaluate a legally licensed free model with agreed distribution approach in future, and verify exact skeleton paths and weapon animation compatibility.

Reproduction: inspect-glb.py REFERENCE.glb demon.glb orc.glb (numpy/scipy installed); inspection.json contains static metadata and exact joint path comparison. Source licenses linked above, no user data. No code change, no game asset replacement, no deployment. Existing original sculpted bosses and 49 authored action clips are a better match until a credible dark CC0 asset is independently verified.
