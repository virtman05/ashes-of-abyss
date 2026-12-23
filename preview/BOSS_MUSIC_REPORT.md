# Original boss ambience, isolated candidate

- Two authored 16-second mono PCM loops (12 kHz, 192,000 samples each; 1,536,000 raw bytes total per audio context). Base D-minor-like drone/sparse low motif and second heartbeat/resonance layer. No licensed assets or fetch, timers, continuously generated sources, or per-frame graph work.
- Only normal boss and miniboss fights, after actual arena input starts the duel. Real phase field from authoritative Rust combat state; phase I gains .185/0, II .20/.12, III .215/.19 into shared master .44 and limiter. Phases do not recreate buffers/sources. Clear fight-end and training restart. Ordinary duels/group unchanged.
- Boss-only music check under Effects, independent persisted preference, default on. Master sound remains authoritative. Trusted gesture unlock only; hidden, paused/restored checkpoint, failed checkpoint, master/music off, win/loss/restart and pagehide stop and disconnect loops. Restore on visible/live+allowed. Two sources and two gains max; no SFX voice pool competition; generated PCM cached in context until page close. No new gameplay state or network.
- Deterministic inline Node test: original 51 cue graphs all pass. New music PCM peaks .395/.260, RMS .139/.044; all finite, smooth loop seam derivative; phase gain changes, 1000 identical state calls no source allocations, 24 voice cap independent, master/music toggle, hidden, paused/failed checkpoint, denied autoplay, persisted off, pagehide/disconnect.
- Isolated WASM cargo check --locked --target wasm32-unknown-unknown pass, only existing Surface::Metal warning.
- Exact compiled artifact browser test staged at preview/tests/boss-music-browser.cjs; uses legitimate phase-II practice and actual input, observes native AudioBufferSourceNode start/stop and native gain calls, checks music/master toggle. NOT run yet; no live sound review, physical phone performance, real campaign phase transition or subjective music quality claim. Short generated motif is intentionally restrained ambience, not orchestral composition.

Exact compiled Chromium: acc8d38, CI51240255390, normal archive17623288896,
SHA256 5b3a70feb455eb5ea537397b12750ed53b09915d82d637f87b14115b6f80e269.
Direct legitimate phase-II practice, real user-event input. Actual two
16s native AudioBufferSourceNode loops at 12000Hz, gains .20/.12,
10 actual SFX sources alongside music. Independent music toggle stopped
loops, persisted off/on and started two updated loops, master sound stopped
all. No page/asset errors. Actual graph/lifecycle verified, not a live
subjective listening review or physical phone benchmark.

Actual WebAudio audio capture (same acc8 exact archive) via parallel native
MediaStreamDestination after genuine compressor/limiter: WebM Opus stereo
48kHz 18.759s, unnormalized MP3 SHA256
3e82dc9513ffc5d7ffe2cc25eca6b83675d6026fe81ecbf42b9c01df13a2d978.
Two native phase-II loops and six native SFX sources during actual
Idle→Shoot(Normal)→Dodge. Software rendering only .1578→.7015 in-game
seconds; no actual shot release or Q/E in this excerpt. Mean -30.7dBFS,
integrated -29.8LUFS, peak -16.3dBFS, no clipping. No page/asset errors.
Actual capture is available to listen; subjective device review pending.
