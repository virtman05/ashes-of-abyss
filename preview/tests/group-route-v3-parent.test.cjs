const assert=require("node:assert/strict"),vm=require("node:vm"),fs=require("node:fs"),path=require("node:path");
const src=fs.readFileSync(path.join(__dirname,"../web-run/group-route-v3-dev.generated.html"),"utf8").match(/<script type="module">([\s\S]*)<\/script>/)[1].replace(/^\s*import [^\n]+\n/,"");
const origin="https://test.invalid";
let tokenSequence=0;
const CHECKPOINT="ashes-harness-combat-v1";
const V1="ashes-harness-run-v1",V2="ashes-harness-run-v2",V3="ashes-harness-run-v3";
const json=x=>JSON.parse(JSON.stringify(x));
function setup(api,initial=null,protocol="https:"){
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
 const ctx=vm.createContext({...api,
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
const api=await import('../web-run/group-route-v3.mjs'),key=api.devRunKey,main='ashes-harness-run-v4',mainRaw=JSON.stringify({routeVersion:2,path:['north-gate'],gold:30,inventory:['seal']});
const a=setup(api,[[main,mainRaw]]);assert.equal(state(a).routeVersion,3);assert.equal(state(a).path.length,0);assert.equal(a.store.get(main),mainRaw);assert.equal(a.value('screen'),'map');assert.equal(a.value('frame'),null);assert.equal(a.value('available("north-gate")'),true);assert.equal(a.value('available("forest-track")'),false);assert.equal(a.value('available("ash-grove")'),false);
a.value('chooseClass("archer")');assert.equal(state(a).fighter,'archer');a.value('enter("forest-track")');assert.equal(state(a).visit,null);a.value('enter("north-gate")');const pending=state(a);assert.equal(pending.visit.groupEntry.routeVersion,3);assert.equal(pending.visit.groupEntry.node,'north-gate');assert.equal(pending.visit.groupEntry.entryHp,90);assert.equal(pending.visit.started,false);assert.equal(pending.visit.lease,null);assert.equal(a.value('frame'),null);assert.equal(a.value('canEquip()'),false);assert.equal(a.store.get(main),mainRaw);assert.equal(state(a).gold,0);
const b=setup(api,a.store);assert.deepEqual(state(b),pending);assert.equal(b.value('frame'),null);assert.equal(b.value('canEquip()'),false);assert.equal(b.value('screen'),'map');
// Actual canonical map page button closure cancels a never-started preparation.
const find=(x,t)=>x.textContent===t?x:x.children.map(c=>find(c,t)).find(Boolean);const cancel=find(b.el['#view'],'Отменить подготовку');assert(cancel);cancel.events.click();assert.equal(state(b).visit,null);assert.equal(state(b).gold,0);assert.equal(b.store.get(main),mainRaw);assert.equal(b.value('frame'),null);
// Corrupt active descriptor, wrong profile/version or started pending lease
// must not be overwritten by boot recovery. No fallback to main or V1.
const bad=JSON.stringify({...pending,visit:{...pending.visit,groupEntry:null}});const c=setup(api,[[main,mainRaw],[key,bad]]);assert.equal(c.value('devReadOnly'),true);assert.equal(c.store.get(key),bad);assert.equal(c.value('available("north-gate")'),false);c.value('enter("north-gate")');assert.equal(c.store.get(key),bad);assert.equal(c.store.get(main),mainRaw);
const started=json(pending);started.visit.started=true;started.visit.lease='b'.repeat(32);started.groupPendingLease='c'.repeat(32);const d=setup(api,[[main,mainRaw],[key,JSON.stringify(started)]]);assert.equal(d.value('devReadOnly'),false);assert.deepEqual(state(d),started);assert.equal(d.value('frame'),null);assert.equal(!!find(d.el['#view'],'Отменить подготовку'),false);assert.equal(d.store.get(main),mainRaw);
console.log('PASS generated canonical V3 map preparation, dedicated key, exact reload/cancel, corrupt/pending records preserved, all mounts disabled');
})().catch(err=>{console.error(err);process.exitCode=1;});
