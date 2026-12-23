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

## Стартовый лагерь «Дыхание леса» (Alpha 0.31.1)

| Файл в `models/environment/` | Источник | Лицензия | Изменения |
|---|---|---|---|
| `lean_to.glb` | [Tent — Quaternius](https://poly.pizza/m/5Q7qIrfDxA) | CC0 1.0 | Нормализованы опора, пропорции при размещении и приглушена палитра материалов. |
| `pack.glb` | [Bags — Quaternius](https://poly.pizza/m/gzvyAQ797z) | CC0 1.0 | Нормализованы опора, габариты, шероховатость и палитра. |
| `chest.glb` | [Wood Chest — Quaternius](https://poly.pizza/m/YyAS0OHd4i) | CC0 1.0 | Нормализованы опора и габариты, атлас сохранён. |
| `camp-logs.glb` | [Bonfire — Quaternius](https://poly.pizza/m/Azj9hJwwwG) | CC0 1.0 | Тёмные камни и обугленное дерево, убраны светящиеся грани исходной модели. |

`textures/forest031/camp-flame.png`, `camp-smoke.png` и `spark.png` — оригинальные процедурные карты проекта, без сторонних изображений; градиент неба рассчитан в движке.
## Рельеф «Дыхание леса» (Alpha 0.31.1)

В `textures/terrain031/ground-0-0.jpg` … `ground-3-3.jpg` запечено непрерывное смешение шести карт Base Color из каталога Poly Haven, [CC0 1.0](https://polyhaven.com/license). Текст CC0: `licenses/CC0-1.0.txt`.

| Карта-источник | Авторы по каталогу |
|---|---|
| [Brown Mud Rocks 01](https://polyhaven.com/a/brown_mud_rocks_01) | Rob Tuytel |
| [Forest Ground 05](https://polyhaven.com/a/forest_ground_05) | Charlotte Baglioni |
| [Forest Leaves 02](https://polyhaven.com/a/forest_leaves_02) | Rob Tuytel |
| [Forest Ground 01](https://polyhaven.com/a/forrest_ground_01) | Rob Tuytel |
| [Mossy Cobblestone](https://polyhaven.com/a/mossy_cobblestone) | Sơn Nguyễn |
| [Mud Forest](https://polyhaven.com/a/mud_forest) | eye-candy.xyz |

Исходные 1024 px JPEG проверены по контрольным суммам Poly Haven; они не добавлены в репозиторий. Применены предварительная фильтрация, вариативный масштаб и ориентация, разметка природных зон и старой дороги, мягкие цветовые и ландшафтные маски. Сшитые фрагменты 1024×1024 px включают поля 12 px с каждой стороны (общая область сравнения шва 24 px); фильтрация и гамма-корректные mip-уровни строятся в игре. Меш рельефа и маршрутные маски созданы для проекта. 
## Растительность «Дыхание леса» (Alpha 0.31.1)

Модели **Quaternius**, [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) (текст в `licenses/CC0-1.0.txt`). Основные источники: [Stylized Nature MegaKit](https://quaternius.com/packs/stylizednaturemegakit.html) и [публикация автора на Poly Pizza](https://poly.pizza/bundle/Stylized-Nature-MegaKit-T34GZFA0fm); исключения — пень и бревно, для которых приведены отдельные CC0-карточки. Все GLB нормализованы по высоте с сохранением пропорций и оригинальных UV, для деревьев опорная точка уточнена по нижней части ствола; PBR-слои уменьшены до 128–512 px, цвета приглушены и материалы сделаны матовыми, полупрозрачная листва переведена на alpha mask.

| Файл в `models/forest/` | Оригинал Quaternius | Треугольники | Изменения сверх общей подготовки |
|---|---|---:|---|
| `spruce.glb` | [Pine](https://poly.pizza/m/igSu0cPoBz) | 1646 | Геометрия сохранена. |
| `pine_wild.glb` | [Pine](https://poly.pizza/m/Zt62gceKXZ) | 2662 | Снижена детализация сетки с сохранением характерного силуэта. |
| `pine_swept.glb` | [Pine](https://poly.pizza/m/699sFuLCN2) | 2978 | Снижена детализация сетки с сохранением характерного силуэта. |
| `twisted.glb` | [Twisted Tree](https://poly.pizza/m/edSPJNECM7) | 5254 | Снижена детализация сетки с сохранением характерного силуэта. Приглушённый медный цвет кроны. |
| `snag.glb` | [Dead Tree](https://poly.pizza/m/oM95bD8buf) | 3539 | Снижена детализация сетки с сохранением характерного силуэта. |
| `shrub.glb` | [Bush](https://poly.pizza/m/EoTERLq3z2) | 900 | Геометрия сохранена. |
| `sedge.glb` | [Grass Wispy](https://poly.pizza/m/6EzB7VA6vb) | 622 | Геометрия сохранена. |
| `thatch.glb` | [Grass](https://poly.pizza/m/vUJjrRsFp4) | 155 | Геометрия сохранена. |
| `mushroom.glb` | [Mushroom](https://poly.pizza/m/aOW08oSrd4) | 880 | Геометрия сохранена. |
| `stump.glb` | [Tree Stump with Moss](https://poly.pizza/m/nFvEbUX6LE) | 232 | Геометрия сохранена. |
| `log.glb` | [Wood Log with Moss](https://poly.pizza/m/nwsYvcI0bC) | 614 | Геометрия сохранена. Длинная ось выровнена по X. |
| `pebble.glb` | [Pebble Round](https://poly.pizza/m/kAMfq1uJUY) | 126 | Геометрия сохранена. |
| `fern.glb` | [Fern](https://poly.pizza/m/jqcanvH7D6) | 288 | Геометрия сохранена. |
| `oak_broad.glb` | [Tree](https://poly.pizza/m/t9KbsfYdXz) | 2703 | Снижена детализация сетки с сохранением характерного силуэта. |

## Зоны Эльдрайна: Alpha 0.31.1, расширение

Кладка двора, створки ворот, балки, полотнища, лагерные заграждения и инкрустация межевых камней построены процедурно в проекте (`src/ruins.rs`), без дополнительных сторонних моделей или текстур. Новые композиции башни, брода и лагеря используют уже атрибутированные модели Quaternius; скачанных моделей с новой лицензией нет.

- `textures/arena/stone-slabs.jpg`: original procedural stone atlas authored
  for Ashes of the Abyss by `tools/author_arena_floor.py`; no external image sources.
