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
const {devRunKey,devCheckpointKey,devRouteAuthority,newDevRun,enterDevGroup,groupRouteNode}=await import('../web-run/group-route-v3.mjs');
const {validateGroupEntry,freezeGroupEntry}=await import('../web-run/group-entry.mjs');
const {prepareGroupSettlement}=await import('../web-run/group-settlement.mjs');
const a=setup(),base={emptyRun:()=>json(a.value('emptyRun()')),normalize:r=>json(a.value('normalize('+JSON.stringify(r)+')')),nextChoices:r=>json(a.value('nextChoices('+JSON.stringify(r)+')')),hp:r=>a.value('hp('+JSON.stringify(r)+')'),maxHp:r=>a.value('maxHp('+JSON.stringify(r)+')'),rankOf:(r,k)=>a.value('rankOf('+JSON.stringify(r)+','+JSON.stringify(k)+')')};
const authority=devRouteAuthority(base),t='a'.repeat(32),lease='b'.repeat(32);let count=0;
const yes=x=>{assert(x);count++;},no=x=>{assert.equal(x,null);count++;},eq=(x,y)=>{assert.deepEqual(x,y);count++;};
// Existing production record stays byte-for-byte unchanged; no DEV helper
// accesses storage at all. These are canonical parent normalization fixtures.
const before=[...a.store.entries()];
for(const v of [1,2]){const raw={...base.emptyRun(),routeVersion:v,routeSeed:'deadbeef'};eq(base.normalize(raw).routeVersion,v);no(authority.normalize(raw));no(groupRouteNode(raw,'north-gate'));}
for(const v of [0,4,99])no(authority.normalize({...base.emptyRun(),routeVersion:v,routeSeed:'deadbeef'}));
no(newDevRun('wrong',base));const fresh=newDevRun('deadbeef',base);yes(fresh);eq(fresh.routeVersion,3);eq(fresh.routeSeed,'deadbeef');eq(authority.nextChoices(fresh),base.nextChoices({...fresh,routeVersion:2}));eq(groupRouteNode(fresh,'north-gate'),{id:'north-gate',kind:'ordinary-group',label:'Схватка у каменных ворот',enemyKinds:['Guard','Sweeper']});no(groupRouteNode(fresh,'forest-track'));no(groupRouteNode(fresh,'ash-grove'));
no(enterDevGroup(fresh,'forest-track',t,authority));no(enterDevGroup(fresh,'north-gate','bad',authority));no(enterDevGroup({...fresh,routeVersion:2},'north-gate',t,authority));
for(const fighter of ['samurai','barbarian','archer','mage'])for(const cycle of [0,1,2,3,4]){
 const raw={...fresh,fighter,cycle,best:cycle-1,wounds:19,ultimateRest:cycle%2===1},run=authority.normalize(raw);yes(run);
 const original=JSON.stringify(run),next=enterDevGroup(run,'north-gate',t,authority);yes(next);eq(JSON.stringify(run),original);eq(next.visit.hp,base.maxHp(run)-19);eq(next.visit.groupEntry.routeVersion,3);eq(next.visit.groupEntry.node,'north-gate');eq(next.visit.groupEntry.loadout.fighter,fighter);eq(next.visit.groupEntry.ultimateAvailable,!run.ultimateRest);
 yes(validateGroupEntry(next.visit.groupEntry,next,next.visit,groupRouteNode(next,'north-gate'),authority));eq(validateGroupEntry(next.visit.groupEntry,next,next.visit,groupRouteNode(next,'north-gate'),base),false);
 eq(authority.normalize(json(next)),json(next));
 next.visit.started=true;next.visit.lease=lease;eq(authority.normalize(json(next)),json(next));
 if(!next.visit.ultimateBlocked){next.visit.ultimateUsed=true;next.ultimateRest=true;eq(authority.normalize(json(next)),json(next));}
 no(enterDevGroup(next,'north-gate',t,authority));
 for(const mod of [x=>delete x.visit.groupEntry,x=>x.visit.groupEntry.routeVersion=2,x=>x.visit.groupEntry.loadout.weapon='broken',x=>x.visit.groupEntry.entryHp++,x=>x.visit.hp++,x=>x.visit.checkpointToken='c'.repeat(32),x=>x.visit.lease=null,x=>x.visit.id='forest-track',x=>x.routeSeed='bad',x=>x.path=['north-gate'],x=>x.visit.ultimateBlocked=!x.visit.ultimateBlocked]){const copy=json(next);mod(copy);no(authority.normalize(copy));}
}
const other={...fresh,visit:{id:'forest-track',hp:base.hp(fresh),started:false,checkpointToken:t,lease:null,ultimateBlocked:false,ultimateUsed:false}};yes(authority.normalize(other));no(freezeGroupEntry(other,other.visit,{id:'forest-track',kind:'ordinary-group'},authority));no(authority.normalize({...other,visit:{...other.visit,groupEntry:{}}}));
const after=authority.normalize({...fresh,path:['north-gate']});yes(after);eq(authority.nextChoices(after),base.nextChoices({...after,routeVersion:2}));no(enterDevGroup(after,'north-gate',t,authority));
eq(devRunKey,'ashes-group-route-dev-v3');yes(devCheckpointKey(t,lease).startsWith(devRunKey+':cp:'));no(devCheckpointKey('bad',lease));yes(devCheckpointKey(t,lease)!==devCheckpointKey(t,'c'.repeat(32)));eq([...a.store.entries()],before);
// Strict future V7 decoder fixture (NOT actual Rust combat): same frozen v3
// route entry feeds exact settlement, then actual canonical parent draft.
const run=enterDevGroup(fresh,'north-gate',t,authority);run.visit.started=true;run.visit.lease=lease;
const entry=run.visit.groupEntry,frameSource={},basis=JSON.stringify(run),route=groupRouteNode(run,'north-gate');
const decoded={kind:'ordinary-group',version:7,visit:t,lease,entry:json(entry),playerHp:71,ultimateUsed:true,enemies:[{id:0,kind:'Guard',hp:0,pose:'Down'},{id:1,kind:'Sweeper',hp:0,pose:'Down'}]};
const decoder={...authority,origin,frameSource,configuredCheckpointVersion:7,readPersistedRecord:()=>basis,readValidatedGroupCheckpoint:()=>decoded};
const event={origin,source:frameSource,data:{type:'ashes-group-terminal',visit:t,lease,outcome:'win',hp:71,ultimateUsed:true}};
const plan=prepareGroupSettlement(event,run,route,decoder);yes(plan);
const prepared=json(a.value('prepareCombatDraft('+JSON.stringify(run)+','+JSON.stringify(plan)+')'));yes(prepared);eq(prepared.draft.routeVersion,3);eq(prepared.draft.path,['north-gate']);eq(prepared.draft.gold,30);eq(prepared.draft.inventory,['seal']);eq(prepared.draft.wounds,29);eq(prepared.draft.ultimateRest,true);eq(prepared.draft.visit,null);eq(authority.normalize(prepared.draft),prepared.draft);eq(JSON.stringify(run),basis);
decoded.enemies[1].hp=1;decoded.enemies[1].pose='Approach';no(prepareGroupSettlement(event,run,route,decoder));
console.log('PASS',count,'assertions real canonical map graph/normalize/draft; isolated source-only v3 contract, no actual renderer or reward writes');
})().catch(err=>{console.error(err);process.exitCode=1;});
