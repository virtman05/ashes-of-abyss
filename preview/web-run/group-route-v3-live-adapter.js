// Inserted only into generated gated V3 module, never normal index.html.
// Holds an exclusive Web Lock for this page's entire writable lifetime because
// canonical camp controls save synchronously. A second tab remains read-only.
let devLocked=false,v3SceneReady=false,v3Ready=false,v3Accepted=false,v3Mode=null;
// First gated group has one reachable canonical noncombat continuation.
const devMarketNode=(r,id)=>r?.routeVersion===3&&r.path.length===1&&r.path[0]==='north-gate'&&id==='road-market'&&stops[id]?.kind==='shop'&&nextChoices(r).includes(id);
const supportedVisual=entry=>{
 const l=entry?.loadout;if(!l||!['samurai','barbarian','archer','mage'].includes(l.fighter)||l.armor!=='ronin'||!l.kit)return false;
 const weapon=l.weapon===defaultWeapon(l.fighter)||l.fighter==='archer'&&l.weapon==='longbow';
 const kit=['head','hands','feet'].every(k=>l.kit[k]==='plain')||['archer','samurai'].includes(l.fighter)&&['head','hands','feet'].every(k=>['plain','guard','wind'].includes(l.kit[k]));
 return weapon&&kit;
};
function currentV3(){try{return devLocked&&!devReadOnly&&localStorage.getItem(v4)===devBasis&&run.visit?.groupEntry?run.visit:null;}catch{return null;}}
const canonicalEqual=(a,b)=>a===b||!!a&&!!b&&typeof a==='object'&&typeof b==='object'&&Array.isArray(a)===Array.isArray(b)&&Object.keys(a).length===Object.keys(b).length&&Object.keys(a).every(k=>Object.hasOwn(b,k)&&canonicalEqual(a[k],b[k]));
function v3Notice(message,show=false){
 notice(message);const label=document.querySelector('#group-v3-message'),panel=document.querySelector('#group-v3-overlay');
 if(label)label.textContent=message;if(panel&&show)panel.hidden=false;
}
function v3Apply(plan){
 if(!devLocked||devReadOnly||!plan||!commitV3Plan(localStorage,plan)){v3Notice('DEV V3: запись не сохранена; перезагрузи страницу для восстановления боя.',true);return false;}
 run=plan.next;devBasis=JSON.stringify(run);return true;
}
function v3Stop(message){if(frame){frame.remove();frame=null;}v3SceneReady=v3Ready=v3Accepted=false;v3Notice(message,true);const b=document.querySelector('#group-v3-continue');if(b)b.disabled=true;}
function v3Raw(){const v=currentV3();return v?.lease?localStorage.getItem(devCheckpointKey(v.checkpointToken,v.lease)):null;}
function v3Codec(){try{return frame?.contentWindow?.__ashesV7Codec||null;}catch{return null;}}
function v3Mount(mode){
 const v=currentV3();if(!v?.lease||!supportedVisual(v.groupEntry)){v3Stop('Точный комплект ещё не поддерживается V3 рендерером.');return;}
 v3Mode=mode;v3SceneReady=v3Ready=v3Accepted=false;
 page('combat','Схватка у каменных ворот · V3 DEV','<p>Guard + Sweeper · отдельный тестовый забег. Продолжение только после проверки сохранения Rust. Основной забег не изменяется.</p>');
 const panel=document.createElement('section');panel.id='group-v3-overlay';panel.setAttribute('aria-label','Вход в групповой бой');
 const label=document.createElement('p');label.id='group-v3-message';label.setAttribute('role','status');label.setAttribute('aria-live','polite');panel.append(label);
 const cont=action('Продолжить бой',()=>{
  const active=currentV3();if(!active?.started||run.groupPendingLease!=null||!v3Ready||v3Accepted||!frame)return;
  v3Accepted=true;cont.disabled=true;cont.hidden=true;panel.hidden=true;frame.contentWindow.postMessage({type:'ashes-group-v7-start',visit:active.checkpointToken,lease:active.lease},location.origin);notice('Бой активен · X/Q/E, F, C/Space');frame.contentWindow?.focus();
 },{primary:true,disabled:true});cont.id='group-v3-continue';panel.append(cont);view.append(panel);
 const exit=action('Покинуть бой…',()=>{
  const active=currentV3();if(!active||run.groupPendingLease!=null)return;
  if(active.started&&!v3Ready)return;
  const raw=v3Raw(),recovered=active.started?readyV3(run,raw,v3Codec(),devAuthority):null;
  if(active.started&&!recovered){v3Stop('Не удалось проверить сохранение перед выходом. Перезагрузи страницу.');return;}
  const draft=recovered?.next||JSON.parse(JSON.stringify(run));draft.visit=null;draft.groupPendingLease=null;if(active.started)draft.outcome='abandoned';
  const plan={basis:JSON.stringify(run),next:draft,oldKey:raw?devCheckpointKey(active.checkpointToken,active.lease):null,oldRaw:raw,cleanup:devCheckpointKey(active.checkpointToken,active.lease)};
  if(v3Apply(plan)){if(active.started)finish();else map();focus();}
 });exit.id='group-v3-abandon';view.append(exit);arenaFullscreenControl();
 const child=document.createElement('iframe');frame=child;child.title='3D групповая арена V3 DEV';child.allow='fullscreen; autoplay';
 child.src='../arena/index.html?'+new URLSearchParams({'group-route-v3-dev':'',visit:v.checkpointToken,lease:v.lease});view.append(child);
 v3Notice(mode==='rotation'?'Проверка старого снимка Rust…':'Загрузка настоящей арены V3…',true);
}
function v3Resume(){
 const v=currentV3();if(!v||!supportedVisual(v.groupEntry)){v3Stop('Несовместимый вход V3; сохранение не изменено.');return;}
 if(!v.started){const plan=freshV3Lease(run,combatToken(),devAuthority);if(v3Apply(plan))v3Mount('fresh');return;}
 const raw=v3Raw();if(!raw){v3Stop('Начатый V3 бой не имеет сохранения. Состояние оставлено неизменным.');return;}
 const plan=proposeV3Rotation(run,run.groupPendingLease||combatToken(),raw,devAuthority);
 if(v3Apply(plan))v3Mount('rotation');
}
function v3HandleReady(){
 if(!v3SceneReady||v3Ready||v3Accepted||!v3Codec())return;
 const v=currentV3(),raw=v3Raw(),codec=v3Codec();if(!v||!raw)return;
 if(v3Mode==='rotation'){
  const plan=completeV3Rotation(run,raw,codec,devAuthority);
  if(!plan){v3Stop('Rust отклонил перепривязку V3. Старое сохранение не изменено.');return;}
  if(v3Apply(plan))v3Mount('resume');return;
 }
 const plan=readyV3(run,raw,codec,devAuthority);
 if(!plan){v3Stop('Rust отклонил начальный/восстановленный снимок.');return;}
 if(!v3Apply(plan))return;v3Ready=true;
 const b=document.querySelector('#group-v3-continue');if(b)b.disabled=false;
 v3Notice('Восстановлено/готово без лечения · нажми Продолжить бой',true);
}
window.addEventListener('message',e=>{
 const v=currentV3();if(!v||!frame||e.origin!==location.origin||e.source!==frame.contentWindow||e.data?.visit!==v.checkpointToken||e.data?.lease!==v.lease)return;
 const type=e.data.type;
 if(type==='ashes-group-v7-invalid'){v3Stop('Несовместимый снимок Rust. Сохранение не изменено.');return;}
 if(type==='ashes-group-v7-ready'){v3SceneReady=true;v3HandleReady();return;}
 if(type==='ashes-group-v7-codec-ready'){v3HandleReady();return;}
 if(!v3Accepted||run.groupPendingLease!=null||!['ashes-group-v7-f','ashes-group-v7-terminal'].includes(type))return;
 const adapter={...devAuthority,origin:location.origin,frameSource:frame.contentWindow,readPersistedRecord:()=>localStorage.getItem(v4),prepareCombatDraft:plan=>prepareCombatDraft(run,plan)};
 const plan=finishV3(run,e,v3Raw(),v3Codec(),adapter);if(!plan||!v3Apply(plan))return;
 const p=plan.presentation;if(p.view==='status'){status();notice('Ульта потрачена · сохранено');return;}
 if(p.slot)selectedSlot=p.slot;
 if(p.view==='finish'){finish(...p.args);focus();}else reward(...p.args);
});
window.addEventListener('storage',e=>{if(e.key===v4&&devLocked&&localStorage.getItem(v4)!==devBasis){devReadOnly=true;v3Stop('Запись V3 изменена другой вкладкой. Перезагрузи страницу.');}});
function bootLiveV3(){
 if(!navigator.locks?.request){devReadOnly=true;map();notice('DEV V3 требует Web Locks (HTTPS/localhost). Бой выключен.');return;}
 navigator.locks.request(devRunKey+'-lock',{ifAvailable:true},async lock=>{
  if(!lock){devReadOnly=true;map();notice('DEV V3 открыт в другой вкладке. Закрой её и обнови страницу.');return;}
  devLocked=true;
  try{const raw=localStorage.getItem(v4);devBasis=raw;if(raw!==null){const parsed=JSON.parse(raw),restored=normalize(parsed);if(!restored||!canonicalEqual(parsed,restored))throw Error('Несовместимый DEV V3 забег');run=parsed;}else if(!save())throw Error('Сохранение недоступно');}
  catch{devReadOnly=true;storageBlocked=true;}
  map();if(devReadOnly)notice('DEV V3 запись недействительна или недоступна. Она не изменена; бой выключен.');
  await new Promise(resolve=>window.addEventListener('pagehide',resolve,{once:true}));devLocked=false;
 }).catch(()=>{devReadOnly=true;v3Stop('Не удалось получить блокировку DEV V3.');});
}
window.addEventListener('pageshow',e=>{if(e.persisted)location.reload();});
bootLiveV3();
