# Group training snapshot V2 (local development, not campaign)

A bounded versioned native codec now records both opponents, the shared
configured player, active target token/pose, next wave ID, full active wave
geometry and indices/positions/unit directions/remaining range, release
position and actual socket height, shot/link/followup and the single remaining
contact budget per wave. Mage locked E center and contact bits restore.
Visual arrows/orbs use per-wave stored height, not whichever release was newest.
Version 1 was never publicly shipped; omitted V2 fields fail closed.

The structural validator checks supported standard training class, finite and
bounded geometry, stable Guard/Sweeper slots, health, pose/token, consistent
IDs/indices and remaining range along original wave, and terminal exclusivity.
All standard four-class roundtrips and frame-equivalence tests before/after
real projectile impacts passed: 165 native codec tests (159 plain native
tests in the combined prerequisite). Malformed states reject; no replay of
consumed wave ID after restore. Full validator is development only; existing
training runtime is still no-save, no reward. This is not authentication against
malicious client data or a campaign-compatible DTO for arbitrary gear.

See GROUP_CAMPAIGN_PLAN.md for separate remaining steps before real route
entry, per-target effects, F, full equipped-player semantics and lease/reward.
