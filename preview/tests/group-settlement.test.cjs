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
const {freezeGroupEntry}=await import('../web-run/group-entry.mjs');
const {prepareGroupSettlement}=await import('../web-run/group-settlement.mjs');
const a=setup(),map={normalize:r=>json(a.value('normalize('+JSON.stringify(r)+')')),nextChoices:r=>json(a.value('nextChoices('+JSON.stringify(r)+')')),hp:r=>a.value('hp('+JSON.stringify(r)+')'),maxHp:r=>a.value('maxHp('+JSON.stringify(r)+')'),rankOf:(r,k)=>a.value('rankOf('+JSON.stringify(r)+','+JSON.stringify(k)+')')};
let count=0;const yes=x=>{assert(x);count++;},no=x=>{assert.equal(x,null);count++;},eq=(x,y)=>{assert.deepEqual(x,y);count++;};
// Explicitly synthetic future decoder summary, NOT a valid Rust snapshot, an
// earned victory, or admission to a deployed map. Real parent authority is
// used for path/HP/gear validation. Version7 is a fixture-only next format.
function fixture(fighter,cycle,blocked=false){
 let run=map.normalize({...state(a),routeVersion:2,routeSeed:'deadbeef',fighter,cycle,best:cycle-1,wounds:19,ultimateRest:blocked});
 const id=map.nextChoices(run)[0],route={kind:'ordinary-group',id};
 run.visit={id,hp:map.hp(run),started:false,checkpointToken:'a'.repeat(32),lease:null,ultimateBlocked:blocked,ultimateUsed:false};
 const entry=freezeGroupEntry(run,run.visit,route,map);yes(entry);
 run.visit={...run.visit,started:true,lease:'b'.repeat(32),groupEntry:entry};
 let basis=JSON.stringify(run),decoded={kind:'ordinary-group',version:7,visit:run.visit.checkpointToken,lease:run.visit.lease,entry:json(entry),playerHp:entry.entryHp-8,ultimateUsed:!blocked,enemies:[{id:0,kind:'Guard',hp:0,pose:'Down'},{id:1,kind:'Sweeper',hp:0,pose:'Down'}]};
 const frameSource={},authority={...map,origin,frameSource,configuredCheckpointVersion:7,readPersistedRecord:()=>basis,readValidatedGroupCheckpoint:()=>decoded};
 const message={origin,source:frameSource,data:{type:'ashes-group-terminal',visit:decoded.visit,lease:decoded.lease,outcome:'win',hp:decoded.playerHp,ultimateUsed:decoded.ultimateUsed}};
 return {run,route,entry,decoded,message,authority,get basis(){return basis;},persist(){basis=JSON.stringify(run);},setRecord(v){basis=v;}};
}
const plan=f=>prepareGroupSettlement(f.message,f.run,f.route,f.authority);
for(const fighter of ['samurai','barbarian','archer','mage'])for(const cycle of [0,1,2,3,4])for(const blocked of [true,false]){
 const f=fixture(fighter,cycle,blocked),before=JSON.stringify(f.run),p=plan(f);
 yes(p);eq(p.kind,'win');eq(p.ultimateRest,!blocked);eq(p.woundDelta,8);eq(p.entryHp,f.entry.entryHp);eq(p.remainingHp,f.entry.entryHp-8);eq(p.basis,before);yes(Object.isFrozen(p));eq(JSON.stringify(f.run),before);
 // Simulated canonical visit-consumption marker only; no reward writer in test.
 f.run.path.push(f.run.visit.id);f.run.visit=null;f.persist();no(plan(f));
}
for(const modify of [
 f=>f.message.origin='https://wrong.invalid',f=>f.message.source={},f=>{f.message.origin=undefined;f.authority.origin=undefined;},f=>f.message.data.visit='c'.repeat(32),f=>f.message.data.lease='c'.repeat(32),
 f=>f.run.visit.started=false,f=>f.run.visit.groupEntry=null,f=>f.run.gold+=1,f=>f.setRecord('bad'),
 f=>f.decoded.lease='c'.repeat(32),f=>f.decoded.visit='c'.repeat(32),f=>f.decoded.entry.loadout.weapon='orb',
 f=>{f.authority.readValidatedGroupCheckpoint=()=>{throw Error('invalid state');};},f=>f.decoded.version=1,f=>f.decoded.version=4,f=>f.decoded.version=6,f=>f.authority.configuredCheckpointVersion=6,f=>delete f.authority.readValidatedGroupCheckpoint,
 f=>f.decoded.enemies[1].hp=1,f=>{f.decoded.enemies[1].hp=1;f.decoded.enemies[1].pose='Approach';},f=>f.decoded.enemies.reverse(),f=>f.decoded.enemies[1].id=0,f=>f.decoded.enemies[1].kind='ShieldBearer',f=>f.decoded.enemies[1].pose='Approach',
 f=>f.decoded.playerHp=f.entry.entryHp+1,f=>f.decoded.playerHp=-1,f=>f.decoded.playerHp=0,f=>f.message.data.hp+=1,f=>f.message.data.ultimateUsed=false,
 f=>{f.run.visit.ultimateUsed=true;f.run.ultimateRest=true;f.persist();f.decoded.ultimateUsed=false;},
 f=>{f.authority.readValidatedGroupCheckpoint=()=>{f.setRecord('changed during validation');return f.decoded;};}
]){const f=fixture('archer',2);modify(f);no(plan(f));}
const b=fixture('mage',0,true);b.decoded.ultimateUsed=true;b.message.data.ultimateUsed=true;no(plan(b));
// Loss is not a victory; distinct no-reward plan. Both dead rejects above.
const loss=fixture('samurai',1);loss.decoded.playerHp=0;loss.decoded.enemies[1]={id:1,kind:'Sweeper',hp:80,pose:'Recovery'};loss.message.data.hp=0;no(plan(loss));loss.message.data.outcome='loss';const l=plan(loss);eq(l.kind,'loss');eq(l.woundDelta,0);eq(l.ultimateRest,true);
const u=fixture('barbarian',4);u.decoded.enemies=[{id:0,kind:'Guard',hp:140,pose:'Approach'},{id:1,kind:'Sweeper',hp:150,pose:'Windup'}];u.message.data.type='ashes-group-ultimate';const p=plan(u);eq(p.kind,'ultimate');eq(p.ultimateRest,true);u.run.visit.ultimateUsed=true;u.run.ultimateRest=true;u.persist();no(plan(u));
const falseU=fixture('barbarian',4);falseU.message.data.type='ashes-group-ultimate';falseU.decoded.enemies[1]={id:1,kind:'Sweeper',hp:150,pose:'Windup'};falseU.decoded.ultimateUsed=false;no(plan(falseU));
// Actual HP cap for cy4 Sweeper 160. Forged 161 rejected even on F-used event.
const forged=fixture('mage',4);forged.message.data.type='ashes-group-ultimate';forged.decoded.enemies[1]={id:1,kind:'Sweeper',hp:161,pose:'Approach'};no(plan(forged));
const blockedLoss=fixture('mage',0,true);blockedLoss.decoded.playerHp=0;blockedLoss.decoded.enemies[1]={id:1,kind:'Sweeper',hp:50,pose:'Approach'};blockedLoss.message.data.hp=0;blockedLoss.message.data.outcome='loss';eq(plan(blockedLoss).ultimateRest,true);
const unspent=fixture('mage',0);unspent.decoded.ultimateUsed=false;unspent.message.data.ultimateUsed=false;eq(plan(unspent).ultimateRest,false);
console.log('PASS',count,'assertions synthetic future decoded summaries + real parent normalization; no actual combat or reward writing');
})().catch(e=>{console.error(e);process.exitCode=1;});
