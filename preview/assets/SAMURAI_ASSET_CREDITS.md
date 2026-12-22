# Samurai game character (Alpha 0.32)

- **Samurai costume:** original game-only kasa hat, face guard, lacquered armor, cord details and stylized katana modeled for Ashes of Abyss. The clothing/body and 65-joint humanoid rig are derived from the project's `Eirin` glTF at source commit `bad0f1515c86e4b037ec37e1c47f23fa50c5d596`, with its hood, bow, quiver, harness and ranger pauldron removed.
- **Base art and rig:** Quaternius, [Universal Base Characters](https://quaternius.com/packs/universalbasecharacters.html) and [Modular Character Outfits – Fantasy](https://quaternius.com/packs/modularcharacteroutfitsfantasy.html), [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). Existing named locomotion, dodge and reaction tracks retain original Eirin provenance; see [Universal Animation Library](https://quaternius.com/packs/universalanimationlibrary.html).
- **Authored attack, guard, dash and reaction motion:** Quaternius, [Universal Animation Library 2, Standard in-place](https://quaternius.com/packs/universalanimationlibrary2.html), [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). Retargeted onto the original project rig, with gameplay-owned root movement. The license text included in the downloaded animation archive also states CC0. Source archive SHA-256 `4008ea208a604773a2b2177d965f0f5d3195498b5bf838c3f5785d68e95f2a68`; [archive index](https://github.com/MightyBubble/Ludots-Assets/blob/main/manifest.animations.json).
- **Not included:** the LOWPO Samurai download. Its archive's terms conflict with the store listing, so none of its files or derivatives are used.
- **Export:** `samurai.glb`, 3,907,304 bytes, 20,174 triangles. Scene 0, meters, +Y up, +Z forward; character height about 1.83 m, original floor alignment. Katana mesh follows the right-hand joint. Khronos validator: 0 errors; 17 warnings on the inherited tangent/skin-root layout.

| Exported track | UAL2 original |
| -- | -- |
| Light1 | Sword_Regular_A_Rec |
| Light2 | Sword_Regular_B_Rec |
| Light3 | Sword_Regular_C |
| Parry | Sword_Block |
| Dash | Sword_Dash |
| Hit | Hit_Knockback |
| HeavyCombo | Sword_Heavy_Combo |
| LightCombo | Sword_Regular_Combo |

Alpha 0.52: combat-clips.glb — анимации, переработанные из текущих совместимых CC0 клипов и дополненные авторскими ключевыми позами; не содержит геометрии, сторонних текстур или звуков. Скрипт воспроизведения: tools/author_combat_clips.py.
