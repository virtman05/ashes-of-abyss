# Источники и лицензии ассетов Alpha 0.30

Все перечисленные производные ресурсы находятся внутри `models/characters/archer/eirin.glb`. Внешних ссылок на изображения или исполняемый код в GLB нет.

| Ресурс | Автор и оригинальный набор | Лицензия | Использование и изменения |
|---|---|---|---|
| Female Ranger: капюшон, наплечник, рукава, наручи, доспех, ремни, брюки, сапоги, текстуры | Quaternius — [Modular Character Outfits — Fantasy, Standard](https://quaternius.com/packs/modularcharacteroutfitsfantasy.html) | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) | Взяты части Ranger из [сборки the-lost-storm](https://github.com/marginsystems/the-lost-storm/blob/main/public/models/wear/woman/ranger.glb); элементы других нарядов не включены. Сохранены UV, веса, геометрия, общий скелет. Приглушены зелёные оттенки ткани; атлас и слои материалов переведены в стандартные JPEG/PNG. |
| Женские лицо, шея, глаза, брови, текстуры | Quaternius — [Universal Base Characters, Standard](https://quaternius.com/packs/universalbasecharacters.html) | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) | Взяты из [сборки the-lost-storm](https://github.com/marginsystems/the-lost-storm/blob/main/public/models/characters/woman.glb), оставлены сетки головы, бровей и глаз; интегрированы в скелет Ranger. |
| `Idle`, `Walk`, `Run`, `Dodge`, `HitReaction`, `Death` | Quaternius — [Universal Animation Library, Standard](https://quaternius.com/packs/universalanimationlibrary.html), [Universal Animation Library 2, Standard](https://quaternius.com/packs/universalanimationlibrary2.html) | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) | Взяты только клипы `Idle_Loop`, `Walk_Loop`, `Jog_Fwd_Loop`, `Roll`, `Hit_Chest`, `Death01` из [сборки the-lost-storm](https://github.com/marginsystems/the-lost-storm/tree/main/public/models/animations/universal), без анимаций сторонних авторов. Кривые перенесены на совместимый скелет Ranger, переименованы, нормализованы; из основных циклов убран дрейф по оси движения. Дополнительные клипы хранятся как ассеты, а не утверждение, что для них реализовано управление. |
| Модели лука, колчана, декоративных стрел и перевязи | Оригинальные визуальные игровые ассеты проекта «Пепел Бездны» | Не содержат сторонних материалов | Объекты `Eirin_Recurve_Bow`, `Eirin_Quiver`, `Eirin_Quiver_Harness` встроены в GLB и привязаны к костям руки и корпуса. |

Промежуточная сборка [The Lost Storm / ASSETS.md](https://github.com/marginsystems/the-lost-storm/blob/main/ASSETS.md) указывает CC0 для использованных частей. Копии уведомлений и официальный текст CC0 лежат в `licenses/`. Приведённое авторство не означает одобрение проекта авторами ресурсов.

## Интерфейс Alpha 0.31

- Cormorant Garamond Bold, [Catharsis Fonts](https://github.com/CatharsisFonts/Cormorant), SIL Open Font License 1.1. Копия лицензии: `fonts/OFL-Cormorant.txt`.
- Carlito Regular, [Google](https://github.com/googlefonts/carlito), SIL Open Font License 1.1. Копия лицензии: `fonts/OFL-Carlito.txt`.
- Деревянные мишени и эффекты попаданий созданы средствами движка для проекта.

## Окружение «Забытые руины» (Alpha 0.31)

Все перечисленные модели опубликованы Quaternius под [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). Проверены карточки конкретных моделей у распространителя, включая указание автора и лицензии. Текст лицензии: `licenses/CC0-1.0.txt`.

| Файл в `models/environment/` | Оригинал Quaternius | Треугольники | Изменения |
|---|---|---:|---|
| `pine.glb` | [Pine Tree](https://poly.pizza/m/gX8WmgkeEm) | 1681 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. |
| `oak.glb` | [Tree](https://poly.pizza/m/t9KbsfYdXz) | 3182 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. Крупные текстуры уменьшены до 512 px. |
| `dead.glb` | [Dead Tree](https://poly.pizza/m/Mcd2zYqyww) | 6557 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. Крупные текстуры уменьшены до 512 px. |
| `fern.glb` | [Fern](https://poly.pizza/m/jqcanvH7D6) | 288 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. Крупные текстуры уменьшены до 512 px. |
| `rock.glb` | [Rock](https://poly.pizza/m/RtLRqYjfMs) | 632 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. Приглушены оттенки камня и повышена шероховатость. |
| `wall.glb` | [Stone Wall](https://poly.pizza/m/tdeAOh3LQV) | 216 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. Приглушены оттенки камня и повышена шероховатость. |
| `arch.glb` | [Arch](https://poly.pizza/m/QwWdOcNIMh) | 4484 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. Приглушены оттенки камня и повышена шероховатость. |
| `pillar.glb` | [Column](https://poly.pizza/m/wLubNpOTX4) | 548 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. Приглушены оттенки камня и повышена шероховатость. |
| `fence.glb` | [Fence](https://poly.pizza/m/UXmKfG81fG) | 208 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. |
| `cart.glb` | [Cart](https://poly.pizza/m/l7bDe7ak6j) | 2659 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. |
| `barrel.glb` | [Barrel](https://poly.pizza/m/zjCQP1TAci) | 1312 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. |
| `fire.glb` | [Bonfire](https://poly.pizza/m/Azj9hJwwwG) | 602 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. |
| `crate.glb` | [Crate](https://poly.pizza/m/3OEFd1AWfa) | 784 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. |
| `bridge.glb` | [Dock](https://poly.pizza/m/XViKoBh2UN) | 388 | Нормализованы оси, масштаб и опорная точка; сохранены UV и материалы; переэкспортировано в единый GLB. Исходный причал использован как деревянная переправа. |

`models/environment/forest-ground.jpg`, сетка рельефа, раскладка окружения, освещение и искры созданы для игры без сторонних текстур. Авторство исходных моделей не означает одобрения проекта их автором.
