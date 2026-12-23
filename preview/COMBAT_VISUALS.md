# Combat and inventory quality candidate · 0.63-dev

An intermediate integration, not the finished first chapter or an AAA claim.
Primary owner acceptance: issue #1, comment 7974900311. No public deployment.

- King: rooted charge, persistent non-staggering corruption and rift lanes,
  exposed core; see KING.md for actual three-phase practice results and caveats.
- Arena: original 16-variant deterministic weathered-stone atlas, batched
  bevelled slab mesh at the unchanged gameplay plane. No extra collider or
  procedural hazard. The forest floor remains as before.
- Class presentation: 32 authored rig-compatible clips; distinct class rolls,
  blade/axe defensive stances, heavy recoil, preserved Eirin draw cancel,
  dense strafe legs, grounded backstep. Actual contact clocks unchanged.
  Hit intensity is derived from real HP delta; committed boss poses retained.
- Real HP damage drives armor/flesh/heavy hit audio. One non-shadowing
  ultimate light, Eirin falling-arrow shadow marks, optional short camera shake
  and hit flashes, with dangerous telegraphs retained. Reduced-motion starts
  with both optional effects off; toggles stored locally.
- Equipment: map/equipment/talents/smith screens, class-specific SVG try-on and
  six slots, real compare and explicit equip/back, locked separate, item
  icons/filter/sort and set counts. In independent Chromium checks on 1366×900,
  360×800, 800×360, preview did not mutate the save; natural North Gate victory
  yielded second bow and actual equip persisted through reload (no fake win).
- Combat checkpoint (CHECKPOINT.md): CI 51220031492 exact-archive browser
  passed wounded-state resume, timer, spent ultimate and explicit abandonment.
- Diagnostic balance matrix uses actual Duel rules and planar collision port;
  96 baseline cases reproduced. See tests/combat-matrix.md and data directory:
  melee survival and upgraded archer minimum duration fail several scenarios.
  This is not a browser or human completion proof. Follow-up tuning isolated.
- Run tests/vertical-slice-browser.cjs for natural inventory-to-combat
  evidence with optional actual browser screencast and WebAudio recording.
  The evidence script does not claim a full campaign phase transition unless
  actual telemetry shows it. tests/loadout-natural.cjs exercises earned gear.

## Integrated follow-up

- Actual CI artifact a12af01b, run 51222336234: natural North Gate victory
  at 90 HP, obtained the second bow, compared then equipped, entered Bastion
  through campaign. A real reflected ordinary arrow was observed; normal,
  volley, pierce releases and a real ultimate impact were recorded, no injected
  HP or victory. Final player 54 HP, enemy 7116 HP, phase I only. Browser
  screencast and genuine WebAudio captured; software rendering was slow,
  so this is not physical-device performance or a full boss win.
- Defensive cancellation is immediate for non-ultimate attacks using real
  stamina, mana and cooldown; directional facing follows current input.
  See BALANCE_REPORT.md for paired endurance results and unresolved gaps.
- Camera follows the player/nearby opponent with a smooth side blend near the
  arena wall; floor tint darkened for visual readability. Further live
  visual acceptance is pending.
- Camp feedback: distinct original WebAudio cues for select/equip, forge,
  dismantle, rarity, victory and defeat, sharing the persistent sound toggle.
  Correct loot receipts, no duplicate reward on reload, explicit forge preview
  and reset actions; browser fixture at 1366x900, 360x800 and 800x360 plus
  real forest-track victory and scout-cache loot path.

## Boss motion pass
49 authored clips (32 prior streams unchanged, 17 new enemy motions).
Bastion braces with actual shield socket forward, leads charge with shield,
drives the maul into the floor, then recovers; Queen ash ritual, sideways nova,
three staggered meteor gestures; Eater ritual and meteor, Hunter claw pounce,
Coffin chop, Obsidian cleave and Executioner sweep. Offline world-space
rig/socket geometry and normalized clip checks passed; no timing, damage,
animation event or encounter rule changes. Runtime acceptance pending.
- Equipment geometry now distinguishes an actual longer bow (24% longer
  limbs along its rigid local Y axis) and a longer alternate sword blade
  (15% along local Z), retaining hand socket/grip and game rules. 
- Skill FX are tied to real attack contacts/actual projectile release;
  see SKILL_FX_REPORT.md. New ground fractures, glyphs and bow wake are
  bounded effects with low/mobile budgets. Combined WASM typecheck passed.

## Browser acceptance for the defensive follow-up
Exact CI 04a1087f, run 51223486093, artifact 17616652788 SHA-256
d40a8a43984c8f734e3cd3aa62d83591d2a92cca168c8651f41277219299dd4d:
real Chromium keyboard attack → roll → next attack → C for every class,
Eirin X held throughout the roll. All four spent 26 stamina, displaced
over 1.9m, and activated their own authored roll and defense clips.
Attack-to-roll delay in game time 0.020–0.099s, then next attack-to-C 0.050s.
Samurai, Barbarian, Eirin, Mage preserved full HP in this brief practice.
This is real input/animation evidence, not boss endurance or device FPS.

## Environment refinement
Two original small architecture textures (masonry and cloth sigil) replace
plain wall/banner faces, using no external artwork. Shared chamfered armor
block gives boss plates and weapons beveled edges with 44 triangles rather
than adding per-part meshes/entities; original rig and collision unchanged.

Second exact candidate (03cfcbc, CI 51224721249) repeated natural first
victory with 90 HP, earned and equipped longbow, real reflection, roll,
Pierce and Volley. The held-X automated controller ran out of wall time
at game t=19.11 with 35 HP, phase I, before F; do not claim a complete
repeat. Earlier exact a12af did record an F impact. Test controller now
releases held X after initial roll and prioritizes deliberate skill input
with game-clock cooldown, not wall-clock spam. Further actual tests pending.
Exact 03cfcbc direct practice, six real class-skill observations: Eirin Q
released and dealt damage; E three distinct releases and damage; F three
real impact bits before interruption. Mage Q released and hit; E area
contact hit; F two actual impact bits. All six expected authored clips
loaded and played, no response/JS errors. Practice only, no campaign win.

Further unpublished refinement: Mage's plain gear now has an open-front
hood on the real Head joint and split robe panels on its animated thighs;
the original face, weapon and equipment rules stay independent. A lower
decorative stone apron prevents black void beside the low walls, without
changing the collision. New layered audio uses the exact contact/actual
HP branches; see AUDIO_REPORT.md for bounded 51-cue graph tests.

Mobile overlay pass: the old exact layout overlapped F with resources on
portrait and C/E on landscape; the FX menu overlapped the joystick.
New F occupies its own touch-grid cell; training R is separated, both
resource meters and technique text fit the available gaps; FX summary
and options have ≥44px targets, pointer IDs stay independent. The parent
offers an explicit full-screen retry/button without resetting combat.
Exact-inline-snippet DOM fixture passes all four classes, campaign and
training, 360×800 and 800×360, including simultaneous CDP stick, held X,
dodge and F. Actual integrated WASM/browser test still required; not
physical-phone acceptance.

Melee skill follow-up on exact 667dbd: Samurai Q/E each caused real HP
damage, F played UltimateMoon and recorded three impact bits. Barbarian
Q/E each hit, F played UltimateQuake and recorded its actual impact.
One earlier software Chromium pass crashed during concurrent WASM
link/browser work; retest in separate contexts passed. Together with
Eirin/Mage prior exact 03cfcbc, actual class Q/E/F clip selection and
damage/release are observed for all four. This is not a claim that every
cast hits or cannot be interrupted. 
Real browser follow-up: previous exact 03cfcbc engine plus patched
inline UI, emulated DPR3 portrait Mage 360×800 and landscape Eirin
800×360, canvas backing dimensions equal viewport CSS dimensions in both,
same as DPR1. No need for speculative DPR override. Actual Eirin
simultaneous joystick+held X released a shot, rolled while held, and
activated F; controls remained disjoint and at least 44px. This is
Chromium emulation and JS integration, not yet the latest compiled
candidate or physical phone.
Exact 667dbd actual normal practice received 24 HP damage for all four
classes independently; each entered Hit, played HeavyRecoil and recovered
while alive. Direct enemy reaction smoke pending. On exact compiled
64d3b32, mobile DPR3 portrait controls also passed; landscape verification
in progress. Parent wrapper's compact exit fix passed isolated fullscreen
and overlap checks, staged for next commit (not in 64d3b32).
Exact compiled 64d3b32 normal CI artifact 17618574736 (digest
a657b657cba726e1bf8e2b2b162a25849226c84c4879542084a916fd94e1d9e0):
actual Chromium Mage portrait 360×800 DPR3, Eirin landscape 800×360
DPR3 and DPR1 passed; backing dimensions match CSS, controls disjoint,
simultaneous movement+held X, real shot release, dodge and F activation.
No missing assets/page errors. Physical phone not tested. Parent
compact exit patch remains staged and isolated fullscreen fixture passed.

Latest 64d3b32 exact normal artifact actual recorded natural win, earned
longbow, reflection, dodge, Q release and all three E volley releases;
F actually entered Ultimate(Archer) at t11.44 but wall-time cutoff
happened before its first impact with player 78 HP, phase I. Not a full
F impact/campaign victory. Real WebAudio stream capture yielded nonzero
peak −11.5 dB in battle, −14.5 dB in first encounter; one earlier partial
stream ended on arena navigation, retained only observed samples. No
missing assets/JS errors. Exact practice F impact proof remains above.

Eleven unique original artifact silhouette glyphs now accompany rarity
labels, including ordinary, epic and boss relics, both inventory and
loot. All IDs have unique glyphs; no change to item stats or economy.
Optional FPS / frame-time readout uses actual uncapped Bevy update
intervals (off by default, stored locally, no network). 


### Реакция противника на попадание
В обычной точной сборке 6c2644d (CI 51231222927) реальная стрела Эйрин нанесла обычному стражу 9 урона; отрисован HitReaction (enemy), а боевая поза оставалась Walk. Это визуальная реакция без ложного оглушения; лог затем подтвердил возвращение к CombatSlash1. У тяжёлых противников во время опасной атаки сохраняется её читаемый силуэт и локальное визуальное отклонение. Смерть больше не перекрывается реакцией на удар.

### Дополнительная художественная итерация

- Неравномерная каменная кладка: 127 плит (ряды 11/12); визуально разная ширина и смещение швов, узкая затирка; прежний один батч, без изменения коллайдера.
- Мягкие контактные тени без карты теней: общий меш 96 треугольников, два размещения под бойцами. Опорная точка остаётся в том же метре мира, кольца и зоны предупреждения выше тени. Лёгкая правка ключевого/фонового света.
- Оригинальный гранёный череп для скелета и охотника, носовая полость и щель челюсти у палача. У палача отдельная фигурная широкая секира вместо прямоугольной пластины; прежняя зона атаки и скелет. Не заменяем модели игрока и не добавляем игровые механики.
- В точной сборке f3ebc53, CI 51232160787, реально отрисованы маг и Костяной палач на обновлённом полу, а также Король гнили: узкие неравномерные швы, гранёный череп, новая секира и более мягкий свет заметны в скриншотах. Добавлена отдельная декоративная корневая мантия Короля (сборка Rust/WASM проверена; пока не отрисована).


### Оптимизация обновлений интерфейса и эффектов

Мобильный путь не отключает визуальные телеграфы, а перестаёт пересчитывать скрытые элементы: до 48 объектов пула лучницы не вызывают archer_spectacle каждый idle-кадр, неактивные корни, сердце и лужи Короля не меняют трансформации, неизменные атрибуты ульты и мана не обновляют DOM. Активные состояния и прежние правила контакта остаются. В тесте MutationObserver 60 одинаковых вызовов не дали ни одной записи, переходы состояния обновились; тесты ECS с переходами Q/E/F и королевских угроз компилируются для WASM. Это устранение конкретной лишней работы, а не утверждение роста FPS на телефоне. Доступный счётчик кадров не обрезается в 82px.


### Последующая проверка и арт

В точной сборке f3ebc53 проверены все три сцены BoneExecutioner / RotKing / AshQueen, настоящие скелеты и кадры 960×720. После оптимизации Q/E/F Эйрин реально проиграли BowPierce/BowVolley/UltimateRain: Q выпустила одну стрелу и нанесла урон; E три отдельные волны с контактом; F три реальные отметки попадания до остановки атакой. Фаза II Короля показывает предупреждение и реально уменьшает HP 90→84→78, но следующий снимок превысил 30с при параллельной эмуляции, поэтому повторная полная проверка II/III не засчитана (ранние кандидаты прошли её).

Новая итерация после этого: четыре оригинальных лёгких текстуры материалов (ржавый металл, пористая кость, кора гнили и ткань), UV на собственных мешах, без внешнего контента; общий объём 12,7 КБ. Лучница вместо плотных ярких прямоугольников получает сужающиеся полупрозрачные шлейфы и тонкие верхние кольца; наземная область и реальные времена попаданий не изменены. Типизация WASM прошла, точная визуальная проверка предстоит.


Новая визуальная итерация мага: гранёная шестилучевая звезда вместо сферы,
поворачивается по мере падения, нисходящие и расходящиеся шлейфы с мягким
альфа-градиентом вместо сплошных прямоугольников; прежние реальные часы
контакта, область и число объектов. WASM типизация прошла; точный кадр
предстоит. Игровой урон, расход маны и откат не менялись.


Повторная проверка Короля: точный 1c4f6c8, практика фазы II: первая лужа
нанесла 6 урона (90→84), после завершения каста сохранялся тик (72 HP),
игрок реально вышел на 2,385 м без оглушения; кнопка выхода позднее
превысила 30с из-за облачной нагрузки. Поэтому фаза III проверена отдельно
в поддерживаемом режиме практики точного 35b4b90, без записи кампании:
предупреждение t0,583; окно сердца t3,344, длительность 2,467 с, HP39,
HUD «Сердце открыто! 2,45 с · урон ×1,5». Нет ошибок страницы/ассетов,
тест phase III завершён. Это реальная проверка фазовой геометрии, не
полноценная победа над боссом в кампании.


Точная проверка 35b4b90: реальные снимки 960×720 после загрузки обоих ригов
(без подмены) показали корневую мантию Короля, пористую кость, изменённый
пол и фактуру брони. Eirin F в реальном бою: образованы тонкие
полупрозрачные шлейфы и три отметки попадания до прерывания; прежний
урон, тайминг и читаемая вражеская красная полоса сохранены. Попытка
Playwright 30с снимка дала timeout под высокой нагрузкой; повторная
фиксация настоящего кадра CDP прошла, без изменения игры.

Точная нормальная 3ca871b, CI51235657036: после новой звезды и градиентных
шлейфов мага реально Q MagePower (34), E MageArea (17) и F UltimateStar
(две реальные отметки, HP61, противник7021); без ошибок страницы.
В захваченном кадре верхушка звезды частично вышла за верх камеры, поэтому
в следующем кандидате декоративное начало падения опущено до 2,65 м,
спутники тоже ниже, зона/контакты неизменны. Повторный кадр предстоит.


Точная e978a316: пониженная «Падение звезды» мага реально дважды
попала до прерывания (HP61, противник7021), гранёная звезда видна над
ареной. Следующая художественная итерация: камера плавно чуть расширяет
кадр на воздушных F лучницы/мага и приподнимает взгляд, на телефоне
слабее; наземная угроза и управление не меняются. Видимая резная арка
перенесена перед стеной, королевский трон обрамляют две засохшие кроны
вне коллайдера, у цитадели вместо кубиков отдельные гранёные кристаллы.
Новая сцена и камера пока проверены типизацией, не реальным кадром.

### Real bbdef screenshot pass and further corrections
CI 51237783903 normal archive 17622258454 (SHA-256
68a26a06a2de3f0f40cac894be86a93bfa04aee482c41ecddea94c07c5732f58).
Real rendered Bone, King and Queen at 960×720, loaded correct rigs,
no HTTP or JS errors. Separate actual Mage F (two impact bits, interrupted
at HP61) and Eirin F (three impact bits, interrupted at HP66), expected
clips played. The software renderer reused a screencast frame around
contact; do not treat these as precise frame-timing proof. Both aerial
effects still partly cross the top HUD, and a prior actual 360×800 capture
had the warning covering the boss health bar. Next candidate lowers
star/halo formation, adds actual health phase divider notches, moves the
mobile warning into its own row and portrait controls below it. Baked
vertex colors darken slabs toward walls, one opaque draw and unchanged
geometry. Actual new candidate capture pending.

Exact 099173d5 normal CI51239370358 archive17622803201, SHA-256
98657058df65b00e776118ce74983ce289cc27349201b4062a44dce034c2c91b:
actual 360×800 training and same iframe rotated to 800×360 passed
viewport/controls: all rectangles non-overlapping, full viewport, native
fullscreen retry works without reload, fresh FPS samples and preference
persist, no save mutation/HTTP/JS errors. Actual top of portrait capture
shows health bar y12–76 and warning from y78, now separate; CDP captured
only upper 600 rows at physical window size (do not use as a complete
portrait screenshot). Landscape frame 800×360 complete, boss phase
notches visible and separated from warning. Software FPS .8/.3 with
concurrent tests is not real phone FPS. Training restart still visually
covers actor at landscape center; next candidate moves it next to right
utility buttons, no campaign effect.

### Mobile high-DPI HUD regression
Actual exact 099 artifact DPR3 emulator: WebGL drawingBuffer and canvas
360×800 then 800×360, equal to CSS sizes; devicePixelRatio=3. Actual
portrait screenshot showed Bevy HP text/width scaled 3×, enemy HP outside
viewport, huge cue; landscape similarly giant. DOM controls correctly CSS
sized and unchanged. Separate actual input survived rotation. Fix only
normal mobile UiScale=observed physical/CSS ratio divided by window scale,
cache resolution/DPI and retry temporarily mismatched aspect; no change to
render buffer/camera/input. Local exact JS math tests DPR1, actual and
native DPR3, resize/stale/invalid PASS, WASM typecheck PASS. Corrected
compiled DPR screenshots pending; do not claim physical phone FPS.

Exact 08e7 mobile retest passed on DPR1 and DPR3. DPR1 scale1 and DPR3
.333 at both portrait360×800/landscape800×360 with actual GL buffers 1×.
All four screenshots show both health cards, cue and controls correctly.
Actual trusted portrait/rotated touch movement DPR1 1.275/.416m; DPR3
1.334/1.060m after real incoming hit HP90→66 and free Idle. First short
DPR3 rotated sample was insufficient; retry held through legal game time.
No page/asset errors. Not a real phone performance benchmark.

Exact 4ad925c normal artifact17625080794 (CI51241511268) re-tested lowered
aerial visuals in actual practice: Mage UltimateStar two real impact bits
(HP61), Eirin UltimateRain three bits before interruption (HP66), no
page/asset errors. Actual 720×540 screencast frames show star/halo below
previous high crop and the warning remains readable above ground hazards;
software screencast reused frames, so not precise contact-frame proof.
New Bone Executioner axe silhouette renders clearly during window/windup.

Exact 2218 normal King DPR3 portrait and rotated landscape passed actual
GL/UiScale and movement; boss and player health, phase dividers, warning
and utility rows visible. Real new Ash Eater idle and MeteorRain cast
shown in exact rendered screenshots; the old opaque-orange meteor looked
flat, so next candidate reuses one faceted stone mesh and a tapered
alpha wake (same 15 meteor drawables, untouched actual warning radii and
contact clock). Ash woodland sanctuary gains three existing ruin props
and two unlit ritual crystals entirely outside the movement clamp,
no extra dynamic lights or colliders. Both WASM typechecks pass,
exact updated art/runtime pending.

Exact 2218 actual AshEater phase-II test PASS for new model, mechanics and
real authored EaterMeteor/EaterRitual. Two ordinary projectiles were
actually reflected during the natural Cast (t6.406/6.756), both real
returned contacts hurt player12 each at t7.256/7.606, not claimed evaded.
Meteor avoidance maintained HP90. The cast capture at distant arena edge
showed a large foreground enemy partly obscured by camera; next visual
pass uses smooth foreground-aware elevation and focuses more on hero
without changing fixed world-facing input or combat. Exact retest pending.

Exact 2218 normal actual melee skill run: all six Q/E/F observations landed
real damage and expected clips, Samurai CombatDash/CombatSweep/UltimateMoon
(3 actual F pulse bits), Barbarian CombatDash/AxeSlam/UltimateQuake
(1 actual F pulse bit), no HTTP/page errors. Software screencast repeated
frames; do not claim precise contact screenshots or human performance.

- Meteor: replaced only the meteor circle's double-sided volume with
  a flat single layer and exact 1.0-radius continuous decorated rim,
  inner dashed band and inward ticks. Same 15 entities, same radius and
  timings, smaller hot core. Source test checks planar bound and winding;
  browser verification pending. Camera offscreen locator uses true view
  projection, eight directional sectors, and horizontal world metres.
  No changes to camera, targeting, collision, or controls.
