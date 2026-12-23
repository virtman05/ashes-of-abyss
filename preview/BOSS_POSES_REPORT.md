# Boss poses visual implementation
Integrated 0.63-dev snapshot; isolated implementation, no publication. Changes only to visual.rs, two clip tools, animation-only GLB, and optional new browser smoke script.

49 authored clips total; previous 32 input and output accessor binary streams identical to prior asset. Added 17 boss/miniboss-specific clips:
- Bastion brace (frontal forearm shield, grounded stance with breathing shift), shield-leading charge, maul overhead slam, sweep, and maul stuck in floor held across the real 2.8s opening. Shield radius .4m vs .31m, 8 brass rim rivets, visual zero gameplay impact. Guard animation now remains visible even when arrows are received; committed attack animation remains active across real strikes. Base non-mini shield treatment keeps old radius.
- Queen seal, echo, radial nova, three separate meteor/orbit gestures, forward lunge and low vulnerable recovery. Her staff explicitly points along the actual hand socket; open left hand and planted legs.
- Ash Eater crouched ritual and 3-contact ritual gesture rather than Queen's regal posture.
- Hunter low claw pounce with both hands pointing toward player.
- Coffin Guard overhead chop, Obsidian Knight broad greatblade cleave, skeletal Executioner long axe sweep. King existing specific moves retained and its cleave uses the correct AxeSlash3 authored contact fraction.

Rust maps normalized impact frames to the existing action contacts; three Queen/Eater contacts at 1.15, 1.75, 2.35 over 2.73s use exact authored fractions. No combat timings, inputs, damage, HP, progression, pathing or collision changed. No additional mesh data in GLB; size 1,269,176 bytes.

Verification: existing and new standard library clip checker passed, including exported bone world-space FK, shield normal toward +Z and center in front, grounded maul/stuck head, Queen meteor staff direction and Nova, Hunter claw sockets. Old curves bit-identical. Cargo check offline wasm32 wasm-release passed (one pre-existing Surface::Metal dead-code warning). tests/boss-pose-browser.cjs has syntax check and is intended for final integrated build; no local actual browser run / screenshot because root requested no separate production rebuild. Actual browser and physical mobile visual acceptance not claimed.

Combined local build (49 clips, preceding later contact FX changes) real
Chromium training smoke passed: BastionBrace phase II at t=.991s,
BastionCharge phase III at .820s, QueenSeal phase I at .956s,
QueenMeteor phase II at 1.459s. All were actual selected enemy clips
with the real practice loop; no damage or phase injection. Browser screen
capture latency means several screenshots present a subsequent pose;
QueenMeteor screenshot remained in MeteorRain. This proves clip selection
and actual rendering, not full campaign phase transitions or phone FPS.
