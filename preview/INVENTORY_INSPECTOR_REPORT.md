# Inventory inspector refinement

The prior desktop full-page screenshot at 1366×900 showed the comparison
panel mid-way down the list (y1328), separated from confirm buttons near y596.
The new desktop grid aligns silhouette, available gear and inspector, with
the figure and inspector sticky during normal document scrolling; no nested
scroll regions. Mobile and tablet 800×360 (both coarse and fine pointers)
scroll the comparison into view and retain one fixed 48px Back/Equip bar.
Nothing selected/empty talisman and genuinely locked items use distinct labels.
Comparison is read-only, cancel restores focus to the selected card, and only
explicit Equip persists. Class change, stock rules, and rewards unchanged.

Isolated UI specimens: 1366×900 desktop, 360×800 touch, 800×360 touch and fine,
all four passed existing loadout, Node map, and new inspector regression.
Desktop list/inspector both start y510, compare y584 and actions y510–576;
when selecting the last of nine items with keyboard at scroll1609, sticky
figure/inspector top y12 and both buttons remain visible, no horizontal overflow.
Mobile inspector scrolls to y0, fixed bar y734/294 and 48px buttons. Cancel
keeps save bytes identical and restores card focus; equip survives reload.
Not played victories, fixture-only UI data; exact artifact acceptance pending.
Test: tests/equipment-inspector-browser.cjs.

Exact normal artifact 1c4f6c8 CI 51233367843 / 17621406647 verified
all four configurations again, unmodified published-candidate HTML, identical
geometry and save/focus behavior. Engine gzip SHA256
2432ebb820b755fe794774795933310de7268bf703ec00ebabfe955890c72b8a.
Not a deployed Pages artifact.
