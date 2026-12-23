const assert=require("node:assert/strict"),vm=require("node:vm"),fs=require("node:fs"),path=require("node:path");
const src=fs.readFileSync(path.join(__dirname,"../web-run/index.html"),"utf8").match(/<script>([\s\S]*)<\/script>/)[1];
const origin="https://test.invalid";
let tokenSequence=0;
const CHECKPOINT="ashes-harness-combat-v1";
const V1="ashes-harness-run-v1",V2="ashes-harness-run-v2",V3="ashes-harness-run-v3";
const json=x=>JSON.parse(JSON.stringify(x));
function setup(initial=null,protocol="https:"){
 if(initial===null)initial=[["ashes-harness-run-v4",JSON.stringify({campaign:2,routeVersion:1})]];
 const storage=new Map(initial), mounted={}, listeners={}, selectors={};
 function el(){
  return {
   style:{},dataset:{},children:[],events:{},attributes:{},classList:{add(){},toggle(){}},
   append(...args){this.children.push(...args);},replaceChildren(){this.children=[];},
   focus(){},setAttribute(k,v){this.attributes[k]=v;},remove(){this.removed=true;},
   contentWindow:{focus(){},postMessage(){}},addEventListener(k,f){this.events[k]=f;},
   querySelector(k){return selectors[k]??=el();},
   set innerHTML(v){this.html=v;this.children=[];}
  };
 }
 const ctx=vm.createContext({
  matchMedia:()=>({matches:true,addEventListener(){}}),
  document:{querySelector(k){if(k==="#abort-panel")return null;return mounted[k]??=el();},createElement:el},
  window:{addEventListener(k,f){listeners[k]=f;}},
  location:{origin,protocol},
  crypto:{getRandomValues:b=>{b.fill(0);const n=++tokenSequence;new DataView(b.buffer).setUint32(12,n);return b;}},
  localStorage:{getItem:k=>storage.get(k)??null,setItem:(k,v)=>storage.set(k,v),removeItem:k=>storage.delete(k)}
 });
 vm.runInContext(src,ctx);
 const value=x=>vm.runInContext(x,ctx);
 return {value,store:storage,el:mounted,selectors,publish:e=>listeners.message(e)};
}
const state=a=>json(a.value("run"));
(async()=>{
const {devRunKey,devRouteAuthority,newDevRun}=await import('../web-run/group-route-v3.mjs');
const {duelRouteNode,devDuelCheckpointKey,enterDevDuel,exactDevDuel,devDuelUrl,freshDuelLease,proposeDuelRotation,completeDuelRotation,readyDuel,finishDuel}=await import('../web-run/group-route-v3-duel.mjs');
const {commitV3Plan}=await import('../web-run/group-v3-parent-state.mjs');
const a=setup(),base={emptyRun:()=>json(a.value('emptyRun()')),normalize:r=>json(a.value('normalize('+JSON.stringify(r)+')')),nextChoices:r=>json(a.value('nextChoices('+JSON.stringify(r)+')')),hp:r=>a.value('hp('+JSON.stringify(r)+')'),maxHp:r=>a.value('maxHp('+JSON.stringify(r)+')'),rankOf:(r,k)=>a.value('rankOf('+JSON.stringify(r)+','+JSON.stringify(k)+')'),enemyHpFor:(id,r)=>a.value('enemyHpFor('+JSON.stringify(id)+','+JSON.stringify(r)+')')};
let count=0;const yes=x=>{assert(x);count++;},no=x=>{assert(!x);count++;},eq=(x,y)=>{assert.deepEqual(x,y);count++;};
const t='a'.repeat(32),l='b'.repeat(32),l2='c'.repeat(32),main='ashes-harness-run-v4',mainRaw='production unchanged';
const authority=devRouteAuthority(base),r=authority.normalize({...newDevRun('deadbeef',base),path:['north-gate','road-market'],fighter:'archer',wounds:19,inventory:['seal','amber'],equipped:'amber',cards:['edge'],gold:5,ultimateRest:true});
yes(r);eq(authority.nextChoices(r),['marsh-ambush','shield-watch','old-bridge']);yes(duelRouteNode(r,'shield-watch'));no(duelRouteNode(r,'old-bridge'));no(enterDevDuel(r,'old-bridge',t,authority));no(enterDevDuel({...r,path:['north-gate']},'shield-watch',t,authority));
const draft=enterDevDuel(r,'shield-watch',t,authority);yes(draft);eq(draft.visit.duelEntry.kind,'duel-v1');eq(draft.visit.duelEntry.entryHp,71);eq(draft.visit.duelEntry.ultimateAvailable,false);eq(draft.visit.duelEntry.loadout.gear,'amber');eq(draft.visit.duelEntry.loadout.cards,['edge']);no(draft.visit.groupEntry);no(devDuelUrl(draft,authority));eq(authority.normalize(draft),draft);
const fresh=freshDuelLease(draft,l,authority);yes(fresh);const run=fresh.next;yes(exactDevDuel(run,authority));eq(devDuelUrl(run,authority),'../arena/index.html?route-v3-duel=&visit='+t+'&lease='+l);yes(devDuelCheckpointKey(t,l).includes(':duel-cp:'));no(devDuelCheckpointKey('bad',l));
for(const change of [x=>delete x.visit.duelEntry,x=>x.visit.duelEntry.kind='ordinary-group',x=>x.visit.groupEntry={},x=>x.visit.duelEntry.entryHp++,x=>x.visit.hp++,x=>x.visit.duelEntry.routeVersion=2,x=>x.visit.duelEntry.loadout.weapon='orb']){const c=json(run);change(c);no(authority.normalize(c));}
// Actual inline JS gate, extracted from source, with read-only storage spy.
const web=fs.readFileSync(path.join(__dirname,'../src/samurai/web.rs'),'utf8'),gate=web.slice(web.indexOf('export function route_v3_duel_descriptor_read'),web.indexOf('export function route_v3_duel_requested')).replace('export function','function');
function probe(query,parentPath,record,visit=t,lease=l,pending=''){
 const reads=[],parent={location:{origin,pathname:parentPath}},ctx=vm.createContext({self:{},top:parent,parent,location:{origin},URLSearchParams,visitParams:new URLSearchParams(query),validToken:s=>/^[a-f0-9]{32}$/.test(s),localStorage:{getItem:k=>{reads.push(k);return JSON.stringify(record);}}});vm.runInContext(gate,ctx);const result=vm.runInContext('route_v3_duel_descriptor_read('+JSON.stringify(visit)+','+JSON.stringify(lease)+','+JSON.stringify(pending)+')',ctx);assert(reads.every(k=>k===devRunKey),'gate never reads main');return result;
}
const query='route-v3-duel=&visit='+t+'&lease='+l;yes(probe(query,'/preview/group-route-v3-dev/index.html',run));no(probe(query,'/preview/',run));no(probe(query+'&hp=99','/preview/group-route-v3-dev/',run));no(probe(query+'&visit='+t,'/preview/group-route-v3-dev/',run));no(probe(query.replace('route-v3-duel','group-route-v3-dev'),'/preview/group-route-v3-dev/',run));no(probe(query,'/preview/group-route-v3-dev/',run,t,l,l2));
// Explicit synthetic codec summaries test parent ordering only, not Rust
// Snapshot validator execution. Actual full V1 validator is in checkpoint.rs.
const store=new Map([[main,mainRaw],[devRunKey,JSON.stringify(run)]]),storage={getItem:k=>store.get(k)??null,setItem:(k,v)=>store.set(k,v),removeItem:k=>store.delete(k)},current=()=>JSON.parse(store.get(devRunKey)),frameSource={};Object.assign(authority,{origin,frameSource,readPersistedRecord:()=>store.get(devRunKey),prepareCombatDraft:plan=>json(a.value('prepareCombatDraft('+JSON.stringify(current())+','+JSON.stringify(plan)+')'))});
const max=base.enemyHpFor('shield-watch',run),packet=(run,hp,target,time)=>JSON.stringify({kind:'duel-v1-dev',version:1,visit:t,lease:run.visit.lease,entry:run.visit.duelEntry,state:JSON.stringify({duel:{player_hp:hp,target_hp:target,combat_time:time,ultimate_used:false,won:target===0,lost:hp===0}})});
const codec={validate:(raw,v,l)=>{const x=JSON.parse(raw),d=JSON.parse(x.state).duel;if(x.visit!==v||x.lease!==l||x.kind!=='duel-v1-dev')throw Error('wrong id');return JSON.stringify({kind:x.kind,version:1,visit:v,lease:l,entry:x.entry,playerHp:d.player_hp,targetHp:d.target_hp,ultimateUsed:d.ultimate_used,won:d.won,lost:d.lost,combatTime:d.combat_time});},rebind:(raw,v,old,next)=>{codec.validate(raw,v,old);const x=JSON.parse(raw);x.lease=next;x.entry=Object.fromEntries(Object.entries(x.entry).reverse());const encoded=JSON.stringify(x);return JSON.stringify({raw:encoded,summary:JSON.parse(codec.validate(encoded,v,next))});}};
let raw=packet(run,71,max,0);store.set(devDuelCheckpointKey(t,l),raw);no(readyDuel(run,raw,null,authority));const ready=readyDuel(run,raw,codec,authority);yes(ready);yes(commitV3Plan(storage,ready));yes(current().visit.started);
raw=packet(current(),60,max-25,2);store.set(devDuelCheckpointKey(t,l),raw);const proposed=proposeDuelRotation(current(),l2,raw,authority);yes(proposed);yes(commitV3Plan(storage,proposed));eq(current().duelPendingLease,l2);yes(authority.normalize(current()));yes(probe(query,'/preview/group-route-v3-dev/',current(),t,l,l2));const rebound=completeDuelRotation(current(),raw,codec,authority);yes(rebound);yes(commitV3Plan(storage,rebound));eq(current().visit.lease,l2);eq(store.has(devDuelCheckpointKey(t,l)),false);eq(JSON.parse(rebound.packetRaw).state,JSON.parse(raw).state);
const event={origin,source:frameSource,data:{type:'ashes-v3-duel-terminal',visit:t,lease:l2}};raw=packet(current(),60,1,3);store.set(devDuelCheckpointKey(t,l2),raw);no(finishDuel(current(),event,raw,codec,authority));
raw=packet(current(),60,0,500);store.set(devDuelCheckpointKey(t,l2),raw);const result=finishDuel(current(),event,raw,codec,authority);yes(result);eq(result.next.path,['north-gate','road-market','shield-watch']);eq(result.next.gold,35);eq(result.next.wounds,30);eq(result.next.ultimateRest,false);yes(result.next.inventory.includes('bastion'));eq(result.next.visit,null);yes(commitV3Plan(storage,result));no(commitV3Plan(storage,result));eq(store.has(devDuelCheckpointKey(t,l2)),false);eq(store.get(main),mainRaw);
console.log('PASS',count,'assertions real V3 map descriptor + actual source gate + synthetic codec transport, no renderer activation or real victory');
})().catch(err=>{console.error(err);process.exitCode=1;});
