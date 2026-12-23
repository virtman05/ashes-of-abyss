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
const {devRunKey,devCheckpointKey,devRouteAuthority,newDevRun,enterDevGroup}=await import('../web-run/group-route-v3.mjs');
const {freshV3Lease,proposeV3Rotation,completeV3Rotation,readyV3,finishV3,withV3Lock,commitV3Plan}=await import('../web-run/group-v3-parent-state.mjs');
const a=setup(),base={emptyRun:()=>json(a.value('emptyRun()')),normalize:r=>json(a.value('normalize('+JSON.stringify(r)+')')),nextChoices:r=>json(a.value('nextChoices('+JSON.stringify(r)+')')),hp:r=>a.value('hp('+JSON.stringify(r)+')'),maxHp:r=>a.value('maxHp('+JSON.stringify(r)+')'),rankOf:(r,k)=>a.value('rankOf('+JSON.stringify(r)+','+JSON.stringify(k)+')')};
let count=0;const yes=x=>{assert(x);count++;},no=x=>{assert(!x);count++;},eq=(x,y)=>{assert.deepEqual(x,y);count++;};
const t='a'.repeat(32),l='b'.repeat(32),l2='c'.repeat(32),main='ashes-harness-run-v4',mainRaw='production unchanged';
const records=new Map([[main,mainRaw]]);let refuseRecord=false;
const storage={getItem:k=>records.get(k)??null,setItem:(k,v)=>{if(refuseRecord&&k===devRunKey)throw Error('quota');records.set(k,v);},removeItem:k=>records.delete(k)};
const current=()=>JSON.parse(storage.getItem(devRunKey));const authority=devRouteAuthority(base),frameSource={};Object.assign(authority,{origin,frameSource,readPersistedRecord:()=>storage.getItem(devRunKey),prepareCombatDraft:plan=>json(a.value('prepareCombatDraft('+JSON.stringify(current())+','+JSON.stringify(plan)+')'))});
// Explicitly fake codec fixture for transaction ordering, not real Rust validation.
// Real generated preparation page never installs this fixture or any codec.
const fakeCodec={validate:(raw,visit,lease)=>{const x=JSON.parse(raw);if(x.visit!==visit||x.lease!==lease)throw Error('identity');return JSON.stringify({kind:x.kind,version:x.version,visit,lease,entry:x.entry,playerHp:x.state.player.player_hp,ultimateUsed:x.state.player.ultimate_used,enemies:x.state.enemies});},rebind:(raw,visit,old,next)=>{fakeCodec.validate(raw,visit,old);const x=JSON.parse(raw);x.lease=next;const encoded=JSON.stringify(x);return JSON.stringify({raw:encoded,summary:JSON.parse(fakeCodec.validate(encoded,visit,next))});}};
const packet=(run,hp=run.visit.hp,enemyHp=[96,112],used=false,time=0)=>JSON.stringify({kind:'ordinary-group',version:7,visit:run.visit.checkpointToken,lease:run.visit.lease,entry:run.visit.groupEntry,state:{player:{player_hp:hp,ultimate_used:used,combat_time:time},enemies:enemyHp.map((hp,i)=>({id:i,kind:i?'Sweeper':'Guard',hp,pose:hp?'Approach':'Down'})),flights:[]}});
const locks={request:(key,fn)=>{eq(key,devRunKey+'-lock');return fn();}};assert.throws(()=>withV3Lock(null,()=>{}));
const draft=enterDevGroup(newDevRun('deadbeef',base),'north-gate',t,authority);storage.setItem(devRunKey,JSON.stringify(draft));
const fresh=freshV3Lease(current(),l,authority);yes(fresh);yes(withV3Lock(locks,()=>commitV3Plan(storage,fresh)));eq(current().visit.lease,l);no(commitV3Plan(storage,fresh));
let raw=packet(current());storage.setItem(devCheckpointKey(t,l),raw);no(readyV3(current(),raw,null,authority));
const notFresh=packet(current(),99);no(readyV3(current(),notFresh,fakeCodec,authority));const ready=readyV3(current(),raw,fakeCodec,authority);yes(ready);yes(commitV3Plan(storage,ready));yes(current().visit.started);
// Actual code would write one durable real packet before F hint; fixture just
// checks parent sequencing and restoration/one-shot accounting.
raw=packet(current(),81,[56,112],true,.8);storage.setItem(devCheckpointKey(t,l),raw);
const fEvent={origin,source:frameSource,data:{type:'ashes-group-v7-f',visit:t,lease:l}};
const f=finishV3(current(),fEvent,raw,fakeCodec,authority);yes(f);yes(commitV3Plan(storage,f));yes(current().visit.ultimateUsed);eq(current().ultimateRest,true);no(finishV3(current(),fEvent,raw,fakeCodec,authority));eq(storage.getItem(devCheckpointKey(t,l)),raw);
const rotation=proposeV3Rotation(current(),l2,raw,authority);yes(rotation);yes(commitV3Plan(storage,rotation));eq(current().groupPendingLease,l2);eq(current().visit.lease,l);yes(authority.normalize(current()));no(finishV3(current(),fEvent,raw,fakeCodec,authority));no(completeV3Rotation(current(),raw,null,authority));
const changedCodec={...fakeCodec,rebind:(r,v,o,n)=>{const b=JSON.parse(fakeCodec.rebind(r,v,o,n)),x=JSON.parse(b.raw);x.state.player.combat_time+=1;b.raw=JSON.stringify(x);return JSON.stringify(b);}};
no(completeV3Rotation(current(),raw,changedCodec,authority));const rebound=completeV3Rotation(current(),raw,fakeCodec,authority);yes(rebound);eq(rebound.next.visit.lease,l2);eq(rebound.next.groupPendingLease,null);eq(rebound.next.visit.ultimateUsed,true);
refuseRecord=true;no(commitV3Plan(storage,rebound));eq(current().visit.lease,l);eq(storage.getItem(devCheckpointKey(t,l)),raw);yes(storage.getItem(devCheckpointKey(t,l2)));refuseRecord=false;yes(commitV3Plan(storage,rebound));eq(current().visit.lease,l2);eq(storage.getItem(devCheckpointKey(t,l)),null);yes(readyV3(current(),rebound.packetRaw,fakeCodec,authority));no(commitV3Plan(storage,rebound));no(finishV3(current(),fEvent,raw,fakeCodec,authority));
const terminalEvent={origin,source:frameSource,data:{type:'ashes-group-v7-terminal',visit:t,lease:l2}};
const one=packet(current(),71,[0,1],true,2);storage.setItem(devCheckpointKey(t,l2),one);no(finishV3(current(),terminalEvent,one,fakeCodec,authority));
const both=packet(current(),71,[0,0],true,3);storage.setItem(devCheckpointKey(t,l2),both);const win=finishV3(current(),terminalEvent,both,fakeCodec,authority);yes(win);eq(win.next.gold,30);eq(win.next.wounds,29);eq(win.next.inventory,['seal']);eq(win.next.path,['north-gate']);eq(win.next.visit,null);eq(win.next.ultimateRest,true);
refuseRecord=true;no(commitV3Plan(storage,win));eq(current().visit.lease,l2);eq(storage.getItem(devCheckpointKey(t,l2)),both);refuseRecord=false;yes(commitV3Plan(storage,win));eq(current().gold,30);eq(storage.getItem(devCheckpointKey(t,l2)),null);no(commitV3Plan(storage,win));no(finishV3(current(),terminalEvent,both,fakeCodec,authority));eq(storage.getItem(main),mainRaw);
no(commitV3Plan(storage,{...win,cleanup:main}));eq(storage.getItem(main),mainRaw);
console.log('PASS',count,'assertions source-only V3 ready/rotation/F/terminal transactional ordering; explicit codec fixture, no real Rust or browser');
})().catch(err=>{console.error(err);process.exitCode=1;});
