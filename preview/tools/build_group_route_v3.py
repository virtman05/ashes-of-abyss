#!/usr/bin/env python3
"""Generate a source-only gated V3 map preparation page from canonical UI.
No renderer mount or production packaging. Each anchor must match once, so a
future changed canonical UI fails generation instead of quietly diverging.
"""
import argparse
from pathlib import Path

def replace_once(s, old, new):
    if s.count(old) != 1:
        raise ValueError(f'canonical anchor count {s.count(old)}: {old[:90]}')
    return s.replace(old, new, 1)

def block(s, start, end, new):
    if s.count(start) != 1 or s.count(end) != 1:
        raise ValueError(f'canonical block anchors changed: {start}, {end}')
    a=s.index(start); b=s.index(end,a+len(start))
    return s[:a]+new+'\n'+s[b:]

def generate(s):
    s=replace_once(s,'<script>','''<script type="module">
import {devRunKey,groupRouteNode,devRouteAuthority,newDevRun,enterDevGroup} from './group-route-v3.mjs';''')
    s=replace_once(s,'const v1="ashes-harness-run-v1",v2="ashes-harness-run-v2",v3="ashes-harness-run-v3",v4="ashes-harness-run-v4";','const v4=devRunKey;')
    s=replace_once(s,'const combatCheckpointKey="ashes-harness-combat-v1";','const combatCheckpointKey=devRunKey+":unused-legacy-checkpoint";')
    s=replace_once(s,'const modern=r=>r.routeVersion===2;','const modern=r=>r.routeVersion===2||r.routeVersion===3;')
    s=replace_once(s,'function normalize(raw){','function normalizeCanonical(raw){')
    s=replace_once(s,'const r={...emptyRun(),routeSeed:newRouteSeed(),fighter,weapon:defaultWeapon(fighter),cycle,best,inherited:baseline};','const r={...emptyRun(),routeVersion:3,routeSeed:newRouteSeed(),fighter,weapon:defaultWeapon(fighter),cycle,best,inherited:baseline};')
    s=block(s,'let practicePhase=1;','const owns=id=>', '''// Only this generated gated page uses the explicit v3 adapter and key.
const devBase={emptyRun,normalize:normalizeCanonical,nextChoices,hp,maxHp,rankOf,enemyHpFor};
const devAuthority=devRouteAuthority(devBase);
const normalize=raw=>devAuthority.normalize(raw);
let practicePhase=1,devReadOnly=false,devBasis=null;
let run=newDevRun(newRouteSeed(),devBase),screen="map",frame=null,abandonBack=null,storageBlocked=false,loadingRecovery=false;
function save(candidate=run){
 if(devReadOnly||!normalize(candidate))return false;
 try{if(localStorage.getItem(v4)!==devBasis){devReadOnly=true;storageBlocked=true;return false;}const next=JSON.stringify(candidate);localStorage.setItem(v4,next);devBasis=next;storageBlocked=false;return true;}
 catch{storageBlocked=true;return false;}
}
try{
 const raw=localStorage.getItem(v4);devBasis=raw;
 if(raw!==null){const restored=normalize(JSON.parse(raw));if(!restored)throw Error("Несовместимый DEV V3 забег");run=restored;}
 else if(!save())devReadOnly=true;
}catch{devReadOnly=true;storageBlocked=true;}
// Do not run V1 checkpoint startup or fallback migration on this page. A
// started V3 requires real V7 decoder/lease transport; preserve its raw data.
''')
    s=replace_once(s,'const available=id=>!run.outcome&&!run.visit&&screen==="map"&&nextChoices(run).includes(id);','const available=id=>!devReadOnly&&!run.outcome&&!run.visit&&screen==="map"&&nextChoices(run).includes(id)&&!Object.hasOwn(run,"qSkill")&&run.technique!=="snare-star"&&!!groupRouteNode(run,id);')
    # Choices are constructed before page('map', ...) sets screen. Mark the
    # actual map transition first, otherwise every returning route button is
    # disabled while available() still sees the preceding shop/reward screen.
    s=replace_once(s,' const choices=nextChoices(run).map(id=>{',' screen="map";\n const choices=nextChoices(run).map(id=>{')
    s=replace_once(s,'const b=action(stops[id].name,()=>enter(id),{detail}),[risk,label]=routeRisk(stops[id]),counter=countermeasure(id);','''const group=groupRouteNode(run,id),name=group?.label||stops[id].name;
  const b=action(name,()=>enter(id),{detail:group?"Guard + Sweeper · подготовка без запуска":detail,disabled:!available(id)}),[risk,label]=group?["high","Два противника · DEV, запуск выключен"]:routeRisk(stops[id]),counter=group?"Подготовь точный комплект и здоровье; реальный V7 вход ещё не подключён.":countermeasure(id);''')
    s=replace_once(s,'b.setAttribute("aria-label",stops[id].name+" · "+detail+" · "+label+" · "+counter);','b.setAttribute("aria-label",name+" · "+(group?"Guard + Sweeper · подготовка без запуска":detail)+" · "+label+" · "+counter);')
    s=replace_once(s,'(stops[id]?.name||"Старт")','(groupRouteNode(run,id)?.label||stops[id]?.name||"Старт")')
    s=replace_once(s,'page("map","Карта забега",','page("map","Карта забега · V3 DEV (без запуска)",')
    s=block(s,'function enter(id){','function clearVisit(draft=run){','''function enter(id){
 if(!available(id))return;
 const draft=enterDevGroup(run,id,combatToken(),devAuthority);
 if(!draft||!save(draft)){notice("Подготовка V3 не сохранена. Бой не начат.");return;}
 run=draft;resumeVisit();focus();
}
function resumeVisit(){
 const entry=run.visit?.groupEntry;
 if(!entry||!groupRouteNode(run,run.visit.id)){page("map","DEV V3 · только просмотр","<p>Запись сохранена без изменений. Обычная арена не запускается из отдельного DEV забега.</p>");return;}
 const fields=document.createElement("pre");fields.id="group-entry-preview";fields.textContent=JSON.stringify(entry,null,2);fields.style.whiteSpace="pre-wrap";fields.style.overflowWrap="anywhere";
 const ready=!run.visit.started&&run.groupPendingLease==null;
 page("map","Подготовка группового боя · DEV V3","<p>Два противника: Guard и Sweeper. Точный вход сохранён. V7 транспорт/рендерер не подключён, бой и награды недоступны.</p>",ready?[action("Отменить подготовку",()=>{
  if(devReadOnly||run.visit?.started||run.groupPendingLease!=null)return;
  const draft={...run,visit:null};if(save(draft)){run=draft;map();focus();}
 },{primary:true})]:[]);view.append(fields);
 if(!ready)notice("Начатый/перепривязываемый бой оставлен неизменным до настоящего V7 восстановления.");
}
''')
    s=block(s,'function combat(){','function confirmAbandon(){','function combat(){notice("DEV V3: V7 транспорт не подключён, арена не запускается.");}')
    s=block(s,'function training(boss){','function gearInfo(target,name,effect){','function training(boss){notice("Тренировки выключены на отдельной странице подготовки V3.");}')
    s=replace_once(s,'const canEquip=()=>!loadout.hidden&&!run.outcome&&','const canEquip=()=>!devReadOnly&&!run.visit&&!loadout.hidden&&!run.outcome&&')
    # No normal terminal bridge on the generated page until actual V7 adapter.
    s=block(s,'window.addEventListener("message",e=>{','map();\nif(loadingRecovery)', '// V7 codec/transport/settlement bridge intentionally absent. No rewards.')
    s=replace_once(s,'if(loadingRecovery)notice("Загрузка арены прервана. Можно выбрать тот же узел, прогресс сохранён.");','if(devReadOnly)notice("DEV V3 запись недействительна или недоступна. Она не изменена; бой отключён.");')
    return s

def live_adapter(s, adapter):
    # Canonical arena iframe covers the whole viewport. Only the gated V3
    # page needs its own parent controls above it; do not alter normal CSS.
    s=replace_once(s,'</style></head>','''</style><style id="group-v3-parent-controls">
main.arena #group-v3-overlay{position:absolute;z-index:8;left:50%;top:50%;transform:translate(-50%,-50%);width:min(350px,calc(100% - 24px));padding:14px;border:1px solid #978568;border-radius:12px;background:#171c1eed;color:#f4ead5;box-shadow:0 12px 48px #000b;text-align:center}
main.arena #group-v3-overlay[hidden],main.arena #group-v3-continue[hidden]{display:none!important}
main.arena #group-v3-message{margin:0 0 10px;font:600 14px/1.4 system-ui;overflow-wrap:anywhere}
main.arena #group-v3-continue{width:100%;min-height:44px;padding:.55rem .75rem;touch-action:manipulation}
main.arena #group-v3-abandon{position:absolute;z-index:5;right:calc(max(0px,env(safe-area-inset-right)) + 9px);top:calc(max(0px,env(safe-area-inset-top)) + 72px);min-height:44px;padding:.4rem .65rem;background:#15191dde;border:1px solid #978568;color:#f4ead5;font:600 12px system-ui;touch-action:manipulation}
@media(pointer:coarse),(max-width:780px){main.arena #group-v3-abandon{top:calc(max(0px,env(safe-area-inset-top)) + 112px)}}
@media(max-width:559px){main.arena #group-v3-abandon{top:calc(max(0px,env(safe-area-inset-top)) + 132px)}}
</style></head>''')
    s=replace_once(s,"import {devRunKey,groupRouteNode,devRouteAuthority,newDevRun,enterDevGroup} from './group-route-v3.mjs';", "import {devRunKey,devCheckpointKey,groupRouteNode,devRouteAuthority,newDevRun,enterDevGroup} from './group-route-v3.mjs';\nimport {freshV3Lease,proposeV3Rotation,completeV3Rotation,readyV3,finishV3,commitV3Plan} from './group-v3-parent-state.mjs';\nimport {duelRouteNode,enterDevDuel,devDuelUrl,devDuelCheckpointKey,freshDuelLease,proposeDuelRotation,completeDuelRotation,readyDuel,finishDuel} from './group-route-v3-duel.mjs';")
    s=replace_once(s,'let practicePhase=1,devReadOnly=false,devBasis=null;','let practicePhase=1,devReadOnly=false,devBasis=null;')
    s=replace_once(s,'if(devReadOnly||!normalize(candidate))return false;','if(!devLocked||devReadOnly||!normalize(candidate))return false;')
    s=block(s,'try{\n const raw=localStorage.getItem(v4);devBasis=raw;','const owns=id=>','// Live bootstrap below acquires exclusive parent Web Lock before any write.')
    s=replace_once(s,'const available=id=>!devReadOnly&&!run.outcome&&!run.visit&&screen==="map"&&nextChoices(run).includes(id)&&!Object.hasOwn(run,"qSkill")&&run.technique!=="snare-star"&&!!groupRouteNode(run,id);','const available=id=>devLocked&&!devReadOnly&&!run.outcome&&!run.visit&&screen==="map"&&nextChoices(run).includes(id)&&(devMarketNode(run,id)||!Object.hasOwn(run,"qSkill")&&run.technique!=="snare-star"&&(!!groupRouteNode(run,id)||!!duelRouteNode(run,id))&&supportedVisual({loadout:{fighter:run.fighter,weapon:run.weapon,armor:run.armor,kit:{head:run.head,hands:run.hands,feet:run.feet}}}));')
    s=replace_once(s,'page("map","Карта забега · V3 DEV (без запуска)",','page("map","Карта забега · V3 DEV",')
    s=s.replace('Guard + Sweeper · подготовка без запуска','Guard + Sweeper · настоящий DEV бой').replace('Два противника · DEV, запуск выключен','Два противника · DEV').replace('Подготовь точный комплект и здоровье; реальный V7 вход ещё не подключён.','Точный комплект и здоровье сохраняются; после победы доступна цепочка Торговец → Бастион → Лесная лавка → Дозор. Остальные бои пока отключены.')
    s=block(s,'function enter(id){','function clearVisit(draft=run){','''function enter(id){
 if(!available(id))return;
 if(devMarketNode(run,id)){
  const draft=JSON.parse(JSON.stringify(run));draft.pendingCard=null;draft.visit=merchantVisit(draft,id);
  if(!save(draft)){notice("Вход к торговцу не сохранён.");return;}
  run=draft;resumeVisit();focus();return;
 }
 const family=duelRouteNode(run,id)?duelFamily:groupFamily;
 const draft=(family===duelFamily?enterDevDuel:enterDevGroup)(run,id,combatToken(),devAuthority);
 if(!draft||!supportedVisual(draft.visit[family.entry])){notice("Точный комплект пока не поддерживается V3.");return;}
 const leased=family.fresh(draft,combatToken(),devAuthority);
 if(!leased||!save(leased.next)){notice("Вход V3 не сохранён. Бой не начат.");return;}
 run=leased.next;v3Mount('fresh');focus();
}
function resumeVisit(){if(devMarketNode(run,run.visit?.id)){shop();return;}v3Resume();}
''')
    s=replace_once(s,'const canEquip=()=>!devReadOnly&&!run.visit&&!loadout.hidden&&!run.outcome&&','const canEquip=()=>devLocked&&!devReadOnly&&(!run.visit||devMarketNode(run,run.visit.id))&&!loadout.hidden&&!run.outcome&&')
    # Reachable noncombat continuation reuses canonical merchant UI, prices,
    # stock and accounting. Save detached state before the visible receipt.
    s=replace_once(s,'clearVisit();save();returned();','const draft=JSON.parse(JSON.stringify(run));clearVisit(draft);if(!save(draft)){notice("Выход от торговца не сохранён.");return;}run=draft;returned();')
    # Canonical purchase now saves its detached draft first; no separate V3 mutation.
    s=replace_once(s,'const before=hp(run);run.gold-=15;run.wounds=Math.max(0,run.wounds-35);visit.healed=true;save();shop();','const before=hp(run),draft=JSON.parse(JSON.stringify(run));draft.gold-=15;draft.wounds=Math.max(0,draft.wounds-35);draft.visit.healed=true;if(!save(draft)){notice("Лечение не сохранено.");return;}run=draft;shop();')
    s=block(s,'// V7 codec/transport/settlement bridge intentionally absent. No rewards.','</script></body></html>',adapter)
    return s

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('source',type=Path);p.add_argument('output',type=Path);p.add_argument('--live',action='store_true');a=p.parse_args()
    if a.source.resolve()==a.output.resolve(): raise SystemExit('refuse to overwrite canonical source')
    result=generate(a.source.read_text())
    if a.live: result=live_adapter(result,(a.source.parent/'group-route-v3-live-adapter.js').read_text())
    a.output.parent.mkdir(parents=True,exist_ok=True);a.output.write_text(result)
