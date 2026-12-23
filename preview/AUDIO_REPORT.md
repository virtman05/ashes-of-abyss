# Combat Audio — source-only improvement

Changes in web.rs restricted to the inline WebAudio section; no Rust duel logic, movement, controls, visual settings or game balance edited. Original source SHA256 93b54ea89936902069d6c3ff6dd0b301eb2b1d1045e74ced77fd059d4a7c7e78. Use audio.patch against latest combined web.rs to preserve concurrent controls changes. File tests/combat-audio.cjs exercises exact source section via deterministic graph instrumentation; run with Node.

## Design

Existing audio included synthesized noise/sine tones, shared settings and per-cue cooldown. Improved 51 cue graphs into intentional, original layered sounds using transient, body and decaying inharmonic resonance: flesh vs armor vs sharp parry/dull block, thin blade and heavy axe inertia, bow string snap vs pierce/volley, electrical/glass arcane, fabric/ground skid roll, individually recognizable boss tells (root/rot/rift/cleave/Queen Nova and echo), class ultimate charge/contact/release. All sources are one-shot and no continuous music, loops, external files or copied tracks. Modest master volume 0.44 through existing dynamics compressor. No visual flash or reduced-motion dependence; mechanical cues remain audible if visuals are reduced.

Explicit voice cleanup at end: source, gain and filters are disconnected. Maximum 24 active source voices desktop or 16 coarse-pointer mobile; higher priority threat/contact voices can replace least-priority oldest-ending voices, steps cannot crowd out threats. Deterministic bounded noise buffer windows, per known-event cooldown and fixed cue registry. Never queues unbounded events (one fresh pending within 190ms only). Consent/shared toggle storage key retained, synchronized storage events, clears pending/live tails on mute or hidden page and closes context on non-BFCache exit. User-gesture activation required, no retry loop, unsupported/denied autoplay remains silent.

## Optional routing for newly differentiated cue names
All preexisting cue IDs remain valid with improved graphs. The new IDs are defined but require the following localized Rust audio-only selectors in update_duel if desired:
- Move::Dash when Barbarian => axe-dash, otherwise dash.
- Move::Heavy initiation => magic (Mage), axe-sweep (Barbarian), sweep (Samurai).
- Real released Mage Pierce => magic-lance, Mage Normal => magic. Arrow IDs unchanged.
- Heavy local action crosses actual contact clock => spell-impact (Mage), ground-impact (Barbarian), blade-contact (Samurai). These area/contact sounds are not enemy-hit confirmations; actual HP damage branch should retain its existing flesh/armor/spell selectors. Avoid heavy-impact at a missed sword sweep.
- Bastion actual anchor impact => ground-impact. Actual meteor/rift/orbit contact => ground-impact for physical, spell-impact for magic (can retain existing general cue if preferred).
- Cue::ShieldRaise => bastion-guard; CastWarning => cast-warning; ElitePhase => boss-phase; LungeWarning stays lunge-warning. Cue::Block(_) / ShieldBlock => block; successful Parry / ShieldBreak => parry.
- Ultimate sword contact is a sharp air cut even when misses; actual enemy-impact armor/flesh remains conditional on HP damage. No gameplay changes.

## Evidence and limits

Node syntax check of extracted inline JS passes. Node test fixture evaluates all 51 exact cue graphs, verifies each produces finite bounded sources, pairwise distinguishable graph envelopes/frequencies, deterministic noise start offsets, duplicate throttling, active cap and explicit disconnections, critical cues admitted under saturation, no synthetic gesture unlock, pending resume, denied resume silence, mute preference shared storage and cleanup, hidden cleanup/close, and reduced visual effects never muting mechanics. This is graph/lifecycle instrumentation only, not a human listening review or real browser/device playback. Verify actual WebAudio and subjective loudness after integration with real PC/mobile browser recording. No WASM build or push done here.
