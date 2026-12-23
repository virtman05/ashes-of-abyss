// Inserted only into generated gated V3 module, never normal index.html.
// Holds an exclusive Web Lock for this page's entire writable lifetime because
// canonical camp controls save synchronously. A second tab remains read-only.
let devLocked=false,v3SceneReady=false,v3Ready=false,v3Accepted=false,v3Mode=null;
// Reuse canonical merchant accounting along the explicitly admitted V3 spine.
const devMarketNode=(r,id)=>r?.routeVersion===3&&stops[id]?.kind==='shop'&&nextChoices(r).includes(id)&&(
 id==='road-market'&&JSON.stringify(r.path)==='["north-gate"]'||
 id==='wood-market'&&JSON.stringify(r.path)==='["north-gate","road-market","shield-watch"]');

const supportedVisual=entry=>{
 const l=entry?.loadout;if(!l||!['samurai','barbarian','archer','mage'].includes(l.fighter)||l.armor!=='ronin'||!l.kit)return false;
 const weapon=l.weapon===defaultWeapon(l.fighter)||l.fighter==='archer'&&l.weapon==='longbow'||l.fighter==='barbarian'&&l.weapon==='maul';
 const kit=['head','hands','feet'].every(k=>l.kit[k]==='plain')||['archer','samurai'].includes(l.fighter)&&['head','hands','feet'].every(k=>['plain','guard','wind'].includes(l.kit[k]));
 return weapon&&kit;
};
function currentV3(){try{return devLocked&&!devReadOnly&&localStorage.getItem(v4)===devBasis&&v3Family(run.visit)?run.visit:null;}catch{return null;}}
// Both configured families share transport controls, never packet keys or codecs.
const groupFamily={entry:'groupEntry',pending:'groupPendingLease',key:devCheckpointKey,codec:'__ashesV7Codec',prefix:'ashes-group-v7-',fresh:freshV3Lease,propose:proposeV3Rotation,rotate:completeV3Rotation,ready:readyV3,finish:finishV3,url:v=>'../arena/index.html?'+new URLSearchParams({'group-route-v3-dev':'',visit:v.checkpointToken,lease:v.lease})};
const duelFamily={entry:'duelEntry',pending:'duelPendingLease',key:devDuelCheckpointKey,codec:'__ashesV1DuelCodec',prefix:'ashes-v3-duel-',fresh:freshDuelLease,propose:proposeDuelRotation,rotate:completeDuelRotation,ready:readyDuel,finish:finishDuel,url:()=>devDuelUrl(run,devAuthority)};
const v3Family=v=>v?.groupEntry&&!v.duelEntry?groupFamily:v?.duelEntry&&!v.groupEntry?duelFamily:null;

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
function v3Raw(){const v=currentV3(),family=v3Family(v);return v?.lease?localStorage.getItem(family.key(v.checkpointToken,v.lease)):null;}
function v3Codec(){try{return frame?.contentWindow?.[v3Family(currentV3())?.codec]||null;}catch{return null;}}
function v3Mount(mode){
 const v=currentV3(),family=v3Family(v);if(!v?.lease||!family||!supportedVisual(v[family.entry])){v3Stop('Точный комплект ещё не поддерживается V3 рендерером.');return;}
 v3Mode=mode;v3SceneReady=v3Ready=v3Accepted=false;
 const title=family===duelFamily?duelRouteNode(run,v.id).label+' · V3 DEV':'Схватка у каменных ворот · V3 DEV';
 const url=family.url(v);if(!url){v3Stop('Несовместимый адрес арены.');return;}
 page('combat',title,'<p>'+(family===duelFamily?'Один противник · дуэль':'Guard + Sweeper · групповой бой')+' · отдельный тестовый забег. Продолжение только после проверки сохранения Rust. Основной забег не изменяется.</p>');
 const panel=document.createElement('section');panel.id='group-v3-overlay';panel.setAttribute('aria-label',family===duelFamily?'Вход в дуэль':'Вход в групповой бой');
 const label=document.createElement('p');label.id='group-v3-message';label.setAttribute('role','status');label.setAttribute('aria-live','polite');panel.append(label);
 const cont=action('Продолжить бой',()=>{
  const active=currentV3();if(!active?.started||v3Family(active)!==family||run[family.pending]!=null||!v3Ready||v3Accepted||!frame)return;
  v3Accepted=true;cont.disabled=true;cont.hidden=true;panel.hidden=true;frame.contentWindow.postMessage({type:family.prefix+'start',visit:active.checkpointToken,lease:active.lease},location.origin);notice('Бой активен · X/Q/E, F, C/Space');frame.contentWindow?.focus();
 },{primary:true,disabled:true});cont.id='group-v3-continue';panel.append(cont);view.append(panel);
 const exit=action('Покинуть бой…',()=>{
  const active=currentV3();if(!active||v3Family(active)!==family||run[family.pending]!=null)return;
  if(active.started&&!v3Ready)return;
  const raw=v3Raw(),recovered=active.started?family.ready(run,raw,v3Codec(),devAuthority):null;
  if(active.started&&!recovered){v3Stop('Не удалось проверить сохранение перед выходом. Перезагрузи страницу.');return;}
  const draft=recovered?.next||JSON.parse(JSON.stringify(run));draft.visit=null;draft[family.pending]=null;if(active.started)draft.outcome='abandoned';
  const key=family.key(active.checkpointToken,active.lease);const plan={...(family===duelFamily?{checkpointFamily:'duel-v1'}:{}),basis:JSON.stringify(run),next:draft,oldKey:raw?key:null,oldRaw:raw,cleanup:key};
  if(v3Apply(plan)){if(active.started)finish();else map();focus();}
 });exit.id='group-v3-abandon';view.append(exit);arenaFullscreenControl();
 const child=document.createElement('iframe');frame=child;child.title=family===duelFamily?'3D дуэль V3 DEV':'3D групповая арена V3 DEV';child.allow='fullscreen; autoplay';
 child.src=url;view.append(child);
 v3Notice(mode==='rotation'?'Проверка старого снимка Rust…':'Загрузка настоящей арены V3…',true);
}
function v3Resume(){
 const v=currentV3(),family=v3Family(v);if(!v||!family||!supportedVisual(v[family.entry])){v3Stop('Несовместимый вход V3; сохранение не изменено.');return;}
 if(!v.started){const plan=family.fresh(run,combatToken(),devAuthority);if(v3Apply(plan))v3Mount('fresh');return;}
 const raw=v3Raw();if(!raw){v3Stop('Начатый V3 бой не имеет сохранения. Состояние оставлено неизменным.');return;}
 const plan=family.propose(run,run[family.pending]||combatToken(),raw,devAuthority);
 if(v3Apply(plan))v3Mount('rotation');
}
function v3HandleReady(){
 if(!v3SceneReady||v3Ready||v3Accepted||!v3Codec())return;
 const v=currentV3(),family=v3Family(v),raw=v3Raw(),codec=v3Codec();if(!family||!raw)return;
 if(v3Mode==='rotation'){
  const plan=family.rotate(run,raw,codec,devAuthority);
  if(!plan){v3Stop('Rust отклонил перепривязку V3. Старое сохранение не изменено.');return;}
  if(v3Apply(plan))v3Mount('resume');return;
 }
 const plan=family.ready(run,raw,codec,devAuthority);
 if(!plan){v3Stop('Rust отклонил начальный/восстановленный снимок.');return;}
 if(!v3Apply(plan))return;v3Ready=true;
 const b=document.querySelector('#group-v3-continue');if(b)b.disabled=false;
 v3Notice('Восстановлено/готово без лечения · нажми Продолжить бой',true);
}
window.addEventListener('message',e=>{
 const v=currentV3();if(!v||!frame||e.origin!==location.origin||e.source!==frame.contentWindow||e.data?.visit!==v.checkpointToken||e.data?.lease!==v.lease)return;
 const family=v3Family(v),type=e.data.type;
 if(type===family.prefix+'invalid'){v3Stop('Несовместимый снимок Rust. Сохранение не изменено.');return;}
 if(type===family.prefix+'ready'){v3SceneReady=true;v3HandleReady();return;}
 if(type===family.prefix+'codec-ready'){v3HandleReady();return;}
 if(!v3Accepted||run[family.pending]!=null||![family.prefix+'f',family.prefix+'terminal'].includes(type))return;
 const adapter={...devAuthority,origin:location.origin,frameSource:frame.contentWindow,readPersistedRecord:()=>localStorage.getItem(v4),prepareCombatDraft:plan=>prepareCombatDraft(run,plan)};
 const plan=family.finish(run,e,v3Raw(),v3Codec(),adapter);if(!plan||!v3Apply(plan))return;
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
