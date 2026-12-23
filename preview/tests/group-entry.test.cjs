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
const {freezeGroupEntry,validateGroupEntry,checkpointFamilyMatches}=await import('../web-run/group-entry.mjs');
const a=setup(),author={normalize:r=>json(a.value('normalize('+JSON.stringify(r)+')')),nextChoices:r=>json(a.value('nextChoices('+JSON.stringify(r)+')')),hp:r=>a.value('hp('+JSON.stringify(r)+')'),maxHp:r=>a.value('maxHp('+JSON.stringify(r)+')'),rankOf:(r,k)=>a.value('rankOf('+JSON.stringify(r)+','+JSON.stringify(k)+')')};
const t='a'.repeat(32),lease='b'.repeat(32);let count=0;
function make(fighter,cycle,wounds,custom={}){
 const raw={...state(a),routeVersion:2,routeSeed:'deadbeef',fighter,cycle,best:cycle-1,wounds,...custom};
 let run=author.normalize(raw);const id=author.nextChoices(run)[0];
 run.visit={id,hp:author.hp(run),started:false,checkpointToken:t,lease:null,ultimateBlocked:run.ultimateRest,ultimateUsed:false};
 return {run,route:{kind:'ordinary-group',id}};
}
function yes(x){assert(x);count++;}function equal(x,y){assert.deepEqual(x,y);count++;}function no(x){assert(!x);count++;}
for(const fighter of ['samurai','barbarian','archer','mage'])for(const cycle of [0,1,2,3,4]){
 const {run,route}=make(fighter,cycle,19),entry=freezeGroupEntry(run,run.visit,route,author);
 yes(entry);equal(entry.cycle,cycle);equal(entry.entryHp,author.maxHp(run)-19);equal(entry.loadout.fighter,fighter);yes(Object.isFrozen(entry)&&Object.isFrozen(entry.loadout)&&Object.isFrozen(entry.loadout.kit)&&Object.isFrozen(entry.path));
 const resume={...run,visit:{...run.visit,lease,started:true}};
 yes(validateGroupEntry(json(entry),resume,resume.visit,route,author));
 const used={...resume,ultimateRest:true,visit:{...resume.visit,ultimateUsed:true}};
 yes(validateGroupEntry(json(entry),used,used.visit,route,author));
 const preuse={...used,visit:{...used.visit,started:false}};no(validateGroupEntry(entry,preuse,preuse.visit,route,author));
 const badLease={...resume,visit:{...resume.visit,lease:null}};no(validateGroupEntry(entry,badLease,badLease.visit,route,author));
}
const {run,route}=make('archer',3,29,{weapon:'longbow',armor:'guard',head:'wind',hands:'guard',feet:'wind',inventory:['seal','mirror'],equipped:'seal',rune:'frost',technique:'arrow-chain',forge:{weapon:{longbow:2,recurve:1},armor:{guard:3}},ultimateRest:true,inherited:{fighter:'archer',talentEarned:5},talents:3});
const entry=freezeGroupEntry(run,run.visit,route,author);yes(entry);equal(entry.entryHp,81);equal(entry.loadout.weapon,'longbow');equal(entry.loadout.forgeWeapon,2);equal(entry.loadout.forgeArmor,3);equal(entry.loadout.talents,3);equal(entry.loadout.kit,{head:'wind',hands:'guard',feet:'wind'});equal(entry.ultimateAvailable,false);
// A legal first route battle supplies one card; actual normalize rejects a
// second one until another non-boss fight is recorded. No synthetic combat
// victory claim: this is a parent-normalization fixture only.
const first=author.nextChoices(author.normalize({...state(a),routeVersion:2,routeSeed:'deadbeef'}))[0];
const cardCase=make('samurai',0,10,{path:[first],cards:['edge']});
const cardEntry=freezeGroupEntry(cardCase.run,cardCase.run.visit,cardCase.route,author);yes(cardEntry);
const newQ={...cardCase.run,qSkill:"moon-crescent"};no(freezeGroupEntry(newQ,newQ.visit,cardCase.route,author));no(validateGroupEntry(cardEntry,newQ,newQ.visit,cardCase.route,author));equal(cardEntry.loadout.cards,['edge']);
// The exact normal parent now admits independent Q variants for all four
// classes. The older group transport must not silently project them away.
for(const [fighter,qSkill] of [["mage","star-charges"],["archer","moon-thread"],["barbarian","ground-smash"]]){
 const k=make(fighter,0,10,{}),base=freezeGroupEntry(k.run,k.run.visit,k.route,author);yes(base);
 const alternate={...k.run,qSkill};no(freezeGroupEntry(alternate,alternate.visit,k.route,author));no(validateGroupEntry(base,alternate,alternate.visit,k.route,author));
 no(Object.hasOwn(base.loadout,"qSkill"));
}
const snareCase=make("archer",0,10,{}),snareEntry=freezeGroupEntry(snareCase.run,snareCase.run.visit,snareCase.route,author);yes(snareEntry);
const snareRun={...snareCase.run,technique:"snare-star"};no(freezeGroupEntry(snareRun,snareRun.visit,snareCase.route,author));no(validateGroupEntry(snareEntry,snareRun,snareRun.visit,snareCase.route,author));
const illegalCard={...cardCase.run,cards:['edge','echo']};no(validateGroupEntry(cardEntry,illegalCard,illegalCard.visit,cardCase.route,author));
const swappedCard={...cardCase.run,cards:['echo']};no(validateGroupEntry(cardEntry,swappedCard,swappedCard.visit,cardCase.route,author));
const save=json(run); const frozen=json(entry);run.forge.weapon.longbow=3;run.cards.push('echo');equal(entry,frozen);no(validateGroupEntry(entry,run,run.visit,route,author));
for(const [field,value] of [['routeVersion',1],['routeVersion',3],['routeSeed','bad'],['cycle',5],['fighter','mage'],['path',['unreachable']],['ultimateRest',false]]){const changed={...save,[field]:value};no(validateGroupEntry(entry,changed,changed.visit,route,author));}
for(const [field,value] of [['checkpointToken','c'.repeat(32)],['hp',82],['id','wrong'],['ultimateBlocked',false],['ultimateUsed',true]]){const changed={...save,visit:{...save.visit,[field]:value}};no(validateGroupEntry(entry,changed,changed.visit,route,author));}
for(const field of Object.keys(entry.loadout)){const forged=json(entry);forged.loadout[field]=entry.loadout[field]===null?'unexpected':null;no(validateGroupEntry(forged,save,save.visit,route,author));}
no(validateGroupEntry({...entry,routeVersion:1},save,save.visit,route,author));no(validateGroupEntry({...entry,extra:1},save,save.visit,route,author));
no(freezeGroupEntry(save,save.visit,{...route,kind:'guard'},author));no(freezeGroupEntry(save,save.visit,{...route,id:'wrong'},author));no(freezeGroupEntry(save,{...save.visit,hp:82},route,author));
for(const [kind,v] of [['duel-v1',1],['group-v4-ordinary',4],['group-v5-armored',5],['group-v6-ng2',6]]){yes(checkpointFamilyMatches(kind,v));for(const other of [1,4,5,6,7].filter(n=>n!==v))no(checkpointFamilyMatches(kind,other));}
for(const v of [1,4,5,6,7])no(checkpointFamilyMatches('ordinary-group',v));
console.log('PASS',count,'assertions real map normalize/route/HP/rank functions; no production activation');
})().catch(e=>{console.error(e);process.exitCode=1;});
