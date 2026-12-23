# Пепел Бездны — направление игры

Целевой жанр: динамичный 3D action roguelite со сборкой билдов,
развилками как в Slay the Spire и взаимодействием экипировки/навыков
как в Path of Exile. Не бесшовный открытый мир. Игровые арены — отдельные
3D-сцены. Бег по умолчанию быстрый и не расходует выносливость; уворот
стоит выносливость и имеет собственный откат. Управление и интерфейс
работают с клавиатуры/мыши и сенсорного экрана.

## Последовательность развития

1. **0.35** — две техники самурая и отдельный слот талисмана; разные
   действия запускают разные эффекты. Карточки не обязательны: сундуки и
   события могут выдавать временные бафы, а основу билда составят вещи
   и навыки.
2. **0.36** — несколько связанных этапов маршрута, риск/награда,
   бой, сундук, торговец, ресурсы между боями и финальный элитный враг.
   Пока это вертикальный срез, а не все главы.
3. **0.37** — полноценный многофазный босс («Король гнили»), честные окна
   атаки, уклонения и контратаки; звуковые и визуальные подсказки.
4. **Экипировка и навыки** — отдельные слоты брони и оружия, осмысленные
   сочетания модификаторов, типы урона/состояния, совместимые скелеты и
   видимые модели вещей. Не добавлять десятки практически одинаковых
   процентных бонусов. Сначала проверить несколько различимых билдов
   на одинаковом противнике, затем расширять сочетания.
5. **Главы и NG+** — завершение глав и финального босса, повышение
   сложности следующего прохождения, сохранение прогресса. Введение NG+
   требует завершённых правил попадания, награды, смерти и восстановления,
   прежде чем считать режим полноценным.
6. **После завершения NG+3** — отдельные рейтинговые встречи с «эхом»
   реального завершённого билда другого игрока. Снимок экипировки,
   характеристик, навыков и версии баланса хранится отдельно от имени
   игрока; эхо управляется ИИ, не ждёт второго онлайн-игрока.
   Для честного рейтинга потребуется серверная валидация результатов
   и устойчивое хранилище; симуляции на GitHub Pages не являются
   настоящим глобальным рейтингом.

## Границы публикаций

- Alpha 0.20 оставлена в истории Git, но больше не публикуется.
- Разработка на ветке alpha-0.32-samurai; единственный Pages workflow
  собирает точный одобренный коммит в /preview/, корень ведёт туда.
- Никаких независимых Pages deployment или force push.
- Самостоятельно тестировать промежуточные кандидаты; пользователь
  может играть после крупного этапа. Не называть проверенным то,
  что не запускалось. Сохранять текущий работоспособный выпуск.

## Приоритеты после независимого аудита (23.12.2026)

Состояние: опубликована 0.62.1; разрабатывается 0.63-dev, три дороги в каждой из двух глав, до четырёх
разных мини-боссов на рискованной дороге; кузница, разбор, 14 талантов
на класс, 4 уникальных ульты и 8 процедурных обликов противников уже есть.
По решению владельца Alpha 0.20 снята с публикации: корень Pages
перенаправляет на актуальную 0.62 в /preview/. Новые кандидаты
публиковать только после отдельного разрешения.

Длительность 5+/10+ мин — целевой баланс, не принудительное ожидание.
Ускоренный тест базовых билдов засчитывает выпущенные снаряды и
восстанавливает HP для измерения урона; он НЕ доказывает полноценное
прохождение босса человеком. Реальная мобильная производительность не
подтверждается эмуляцией Chromium.

| Релиз | Приоритет | Приёмка |
| --- | --- | --- |
| 0.62.x | Честный баланс, читаемая кнопка УЛЬТА, геометрия фазовых атак | 4 класса × не менее 3 билдов; сравнение удержания X с осознанной серией Q/E/F, время каждой фазы, фактические попадания/промахи/увороты; видимость и нажатие УЛЬТА на ПК и 360×800/800×360. Не выдавать симуляцию за ручной бой. |
| 0.63 | Сохранение долгого боя при выгрузке вкладки; персональные анимации и контрприёмы боссов | Честный checkpoint состояния, HP обоих, расход ульты, фаза и откаты, исключить повторную награду/бесплатное лечение. Сознательное отступление отдельно. Разные подготовка, контакт и восстановление для каждого ключевого удара. |
| 0.64 | Специализации и реальные сборки, осмысленная кузница, группы врагов | Минимум 2 отличимых игровых пути на класс с преимуществом и недостатком; предварительный просмотр улучшений; одинаковый противник и измеримая смена механики, а не только +%. AoE проверять на двух целях, а при одной цели дать отдельную альтернативу. |
| 0.65 | Разнообразие забегов и NG+ | Детерминированный seed меняет опасности, награды и контрмеры, сохраняя три проходных дороги, кузницу и возможность выбора. Показывать ориентир длительности, особенно путь с 8 мини-боссами (более часа только бои). Отдельно проектировать добровольные серверные снимки билдов для AI-эхо после NG+3, версию баланса и проверку результатов; не подменять онлайн-рейтинг локальными ботами. |

Дополнительные пробелы: скрытые коэффициенты брони зависят от класса
игрока (45/30/65/100%); сделать их понятными и связанными с типом
попадания/позицией/окном стойки. Ровно одна цель на арену означает,
что преимущество веера и AoE перед одиночным выстрелом сейчас ограничено.
Восемь моделей используют общий скелет; не заявлять полностью уникальные
анимации всех боссов. Реальные рейтинговые эхо ещё не подключены.

### Seeded routes: initial implementation

New runs carry a persisted seed; deterministic chest bonuses (coins,
dust, or capped healing) and a rotating extra merchant offering are
previewed and applied exactly once. Existing in-flight saves retain their
original fixed behavior. Three complete routes, four unique minibosses
per risky chapter and smith access preserved; route cards separate target
duration (not a measured promise), actual enemy HP and counterplay.
NG+ summary shows what carries, resets and changes; no local fake leaderboard.
Node tests and real Chromium UI fixtures at 1366×900, 360×800, 800×360
passed. The variations are economy/route presentation only, not a fully
randomized combat hazard system or server-verified echoes.

### Further implemented foundations (unpublished)
- Eight class-specific build guides: two per class, actual equipment/rune/talent
  prerequisites, costs, strengths and weaknesses; read-only, no auto grants.
  Existing build choices and inventory compare remain independent.
- Tactical balance: real counter after Barbarian defense, differentiated arrow
  contacts and longbow draw tradeoff. 24/24 improved rotation
  scenarios victorious and at least 300/600s; all 22 paired wins faster than X-only.
  One actual browser loss against corrected Bastion at 38s revealed the
  danger of auto-fire into shield and being cornered, not a balance victory;
  a conservative actual-input run continues. No full human/device claim.
- `group-core` optional separate two-enemy training scene, no normal campaign
  entry/rewards; see GROUP_SCENE.md. Actual Samurai victory and Barbarian
  independent contacts, directional block and rage are verified in exact CI
  artifacts. Archer real projectile release, two-target E, C and held-fire
  dodge verified in exact gated Chromium. Mage X/Q/E and C barrier verified in actual gated Chromium too.
  All four standard classes tested; group campaign remains gated,
  configured loadout factory and V2 structural codec now prepared. Default
  release builds omit the scene.
- `echo-protocol/` strict anonymous NG+3 snapshot schema and authority boundary,
  no server, matching, rating or user data. No claim of online echoes.


### Visual and mobile acceptance

49 authored combat clips, actual four-player damage reactions and ordinary
enemy visual recoil without fake stun, two real class group test artifacts,
distinct original art pieces, new map/inventory/forge UI with 11 real icon
specimens, and 51 sound graphs. See NIGHT_REPORT_RU.md and
COMBAT_VISUALS.md. Do not equate asset/compile coverage with played
campaigns. Target physical phone remains unverified; real software renderer
FPS may be low, and conditional hidden FX and unchanged DOM updates are now
optimized without removing visible telegraphs. Art staging pending exact
browser comparison: irregular slab mesh, contact shadows, refined skull
and executioner blade. 
