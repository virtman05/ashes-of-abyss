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
const call=(a,name,...args)=>a.value(name+"("+args.map(JSON.stringify).join(",")+")");
const active=a=>a.value("frame");
const baseSrc=a=>active(a).src.replace(/&visit=[a-f0-9]{32}&lease=[a-f0-9]{32}(?:&resume=1)?$/,"");
function fixtureCheckpoint(a,changes={}){
 const visit=state(a).visit;if(!visit?.checkpointToken)return;
 const prior=JSON.parse(a.store.get(CHECKPOINT)||"null");
 const duel=prior?.token===visit.checkpointToken?JSON.parse(prior.state).duel:
  {player_hp:visit.hp,target_hp:96,combat_time:0,ultimate_used:false,won:false,lost:false};
 const fixture={version:1,duel:{...duel,...changes}};
 a.store.set(CHECKPOINT,JSON.stringify({token:visit.checkpointToken,state:JSON.stringify(fixture)}));
}
// Simulate the real engine durable-write-before-message protocol. These are
// bridge/route tests, not actual combat simulation; Rust validates the rest.
const send=(a,raw,options={})=>{
 const visit=state(a).visit,frame=active(a);
 const data={mini:!!frame?.src?.includes("&mini"),visit:visit?.checkpointToken,lease:visit?.lease,...raw};
 const q=new URL(frame?.src||"/",origin).searchParams;
 const correct=visit&&q.has("run")&&(!Object.hasOwn(options,"origin")||options.origin===origin)
  &&(!Object.hasOwn(options,"source")||options.source===frame.contentWindow)
  &&data.visit===visit.checkpointToken&&data.lease===visit.lease
  &&["stalker","elite","boss","shield","mage","chapter2","queen","mini"].every(k=>(data[k]??false)===q.has(k))
  &&(data.fighter??"samurai")===(q.get("class")||"samurai")&&(data.ng??0)===Number(q.get("ng")||0);
 if(correct&&!options.skipCheckpoint){
  if(data.type==="ashes-samurai-ready"&&!a.store.has(CHECKPOINT))fixtureCheckpoint(a);
  if(data.type==="ashes-samurai-ultimate"&&!visit.ultimateBlocked)fixtureCheckpoint(a,{ultimate_used:true});
  if(data.type==="ashes-samurai-win")fixtureCheckpoint(a,{player_hp:data.hp,target_hp:0,won:true,lost:false,ultimate_used:!visit.ultimateBlocked&&(visit.ultimateUsed||data.ultimateUsed===true)});
  if(data.type==="ashes-samurai-loss")fixtureCheckpoint(a,{player_hp:0,target_hp:96,won:false,lost:true});
 }
 a.publish({origin,source:frame?.contentWindow,data,...options});
};
const win=(a,hp,attrs={})=>send(a,{type:"ashes-samurai-win",stalker:false,elite:false,boss:false,mini:!!active(a)?.src?.includes("&mini"),hp,...attrs});
const button=(root,text)=>{
 if(root.textContent===text)return root;
 for(const child of root.children??[]){const result=button(child,text);if(result)return result;}
};
const reload=a=>setup(a.store);
const ready=(a,attrs={},opts={})=>send(a,{type:"ashes-samurai-ready",stalker:false,elite:false,boss:false,mini:!!active(a)?.src?.includes("&mini"),...attrs},opts);
const open=(a,id)=>{
 call(a,"enter",id);
 if(!active(a))return;
 const query=active(a).src;
 ready(a,{stalker:query.includes("&stalker"),elite:query.includes("&elite"),boss:new URL(query,origin+"/").searchParams.has("boss"),chapter2:query.includes("&chapter2"),queen:query.includes("&queen")});
};
const visibleChoices=a=>a.el["#view"].children[0].children.map(x=>x.dataset.node);

const fresh=setup();
assert.deepEqual(visibleChoices(fresh),["north-gate","forest-track","ash-grove"]);
const graph=json(fresh.value("paths")),layers=json(fresh.value("layers")),stops=json(fresh.value("stops"));
const visit=(ids,current)=>current==="rot-king"?(assert.equal(ids.length,6),[ids]):graph[current].flatMap(next=>visit([...ids,next],next));
const routes=visit([],"start");
assert(routes.length>=6);
assert.equal(new Set(routes.map(r=>r.join(","))).size,routes.length);
assert.deepEqual(new Set(routes.flat()),new Set(Object.keys(graph).filter(id=>id!=="start")));
for(const r of routes)r.forEach((id,i)=>assert(layers[i].includes(id),id+" in wrong layer"));
assert.match(fresh.el["#view"].html,/доступные переходы/);
assert.match(fresh.el["#view"].html,/#eac085/);
open(fresh,"ruin-elite");assert.equal(active(fresh),null);
open(fresh,"north-gate");
assert.equal(baseSrc(fresh),"arena/index.html?quality=low&samurai&run&hp=100");
assert.equal(fresh.el["#loadout"].hidden,true);
const first=active(fresh);
call(fresh,"map");assert.equal(active(fresh),first,"no reload of active combat through map render");
call(fresh,"chooseTechnique","riposte");
assert.equal(state(fresh).technique,null);
win(fresh,75,{stalker:true});win(fresh,75,{elite:true});
send(fresh,{type:"ashes-samurai-win",stalker:false,elite:false,hp:75},{origin:"https://bad.invalid"});
send(fresh,{type:"ashes-samurai-win",stalker:false,elite:false,hp:75},{source:{}});
send(fresh,{type:"ashes-samurai-win",hp:75});
for(const hp of ["75",0,-1,50.5,101])win(fresh,hp);
assert.equal(state(fresh).gold,0);
assert.deepEqual(state(fresh).path,[]);
win(fresh,75);assert.equal(state(fresh).gold,30);
assert.deepEqual(state(fresh).path,["north-gate"]);
assert.deepEqual(state(fresh).inventory,["seal"]);
assert.equal(fresh.value("hp(run)"),75);
win(fresh,75);
assert.equal(state(fresh).gold,30);
let a=reload(fresh);
assert.deepEqual(visibleChoices(a),["amber-cache","road-market"]);
open(a,"scout-cache");assert.equal(state(a).visit,null);
call(a,"equip","seal");assert.equal(a.value("hp(run)"),95);
call(a,"equip","seal");assert.equal(a.value("hp(run)"),75);
call(a,"equip","seal");assert.equal(a.value("hp(run)"),95);
call(a,"chooseTechnique","riposte");
open(a,"road-market");
assert.equal(a.value("screen"),"shop");
call(a,"heal");assert.equal(state(a).gold,15);assert.equal(a.value("hp(run)"),120);
call(a,"heal");call(a,"purchase","amber");assert.equal(state(a).gold,15);
assert.deepEqual(state(a).inventory,["seal"]);
a=reload(a);assert.equal(a.value("screen"),"shop");assert.equal(state(a).visit.healed,true);
call(a,"leaveShop");assert.deepEqual(visibleChoices(a),["marsh-ambush","old-bridge","shield-watch"]);
open(a,"marsh-ambush");
assert.match(baseSrc(a),/&stalker&run&hp=120&gear=seal&technique=riposte$/);
win(a,80,{stalker:true});assert.equal(state(a).gold,45);
assert.equal(a.value("hp(run)"),80);
assert.deepEqual(state(a).inventory,["seal","mirror","fang"]);
call(a,"map");assert.deepEqual(visibleChoices(a),["wood-market","final-cache"]);
open(a,"wood-market");call(a,"purchase","scout");assert.equal(state(a).gold,20);
call(a,"purchase","fang");assert.equal(state(a).gold,20);
a=reload(a);assert.equal(state(a).visit.bought,true);
call(a,"heal");assert.equal(a.value("hp(run)"),115);assert.equal(state(a).gold,5);
call(a,"leaveShop");assert.deepEqual(visibleChoices(a),["ruin-elite"]);
open(a,"ruin-elite");assert.match(baseSrc(a),/&samurai&mini&elite&run&hp=115&gear=seal&technique=riposte$/);
win(a,73);
assert.equal(state(a).outcome,null);
win(a,73,{elite:true});assert.equal(state(a).outcome,null);assert.equal(state(a).gold,35);
assert.equal(state(a).path.length,5);assert.equal(a.value("hp(run)"),98);
call(a,"map");assert.deepEqual(visibleChoices(a),["rot-king"]);
open(a,"rot-king");assert.match(baseSrc(a),/&elite&boss&run&hp=98/);
win(a,66,{elite:true});assert.equal(state(a).outcome,null);
win(a,66,{elite:true,boss:true});assert.equal(state(a).outcome,null);assert.equal(state(a).gold,65);
assert.equal(state(a).path.length,6);assert.equal(a.value("screen"),"reward");
assert.deepEqual(state(a).bossLoot,["crown"]);
assert.equal(state(a).equipped,"seal");
call(a,"equipBossRelic","crown");
assert.equal(state(a).bossRelic,"crown");
assert.equal(state(a).equipped,"seal");
a=reload(a);assert.equal(state(a).bossRelic,"crown");assert.deepEqual(visibleChoices(a),["glass-archive","ember-crossing","obsidian-gate"]);
assert.match(a.el["#view"].html,/Цитадель пепла/);
call(a,"enter","glass-archive");assert.match(baseSrc(a),/&mage&chapter2&run/);assert.match(baseSrc(a),/&bossrelic=crown/);call(a,"equipBossRelic","crown");assert.equal(state(a).bossRelic,"crown");
ready(a,{mage:true});assert.equal(state(a).visit.started,false);ready(a,{mage:true,chapter2:true});
win(a,70,{mage:true});assert.equal(state(a).gold,65);
win(a,70,{mage:true,chapter2:true});assert.equal(state(a).gold,95);
call(a,"map");open(a,"reliquary");call(a,"collectChest");call(a,"map");
open(a,"obsidian-warden");win(a,55,{elite:true,chapter2:true});call(a,"map");
open(a,"rest-cache");call(a,"collectChest");call(a,"map");
open(a,"ashen-queen");assert.match(baseSrc(a),/&elite&boss&chapter2&queen&run/);
win(a,50,{elite:true,boss:true,chapter2:true});assert.equal(state(a).outcome,null);
win(a,50,{elite:true,boss:true,chapter2:true,queen:true});assert.equal(state(a).outcome,"won");
assert.equal(state(a).path.length,11);assert.equal(a.value("screen"),"finish");
assert.equal(reload(a).value("screen"),"finish");
assert.deepEqual(state(a).bossLoot,["crown","eclipse"]);
call(a,"equipBossRelic","eclipse");
assert.equal(state(a).bossRelic,"eclipse");
assert.equal(state(a).equipped,"seal");
const advanced=reload(a);call(advanced,"advanceCycle");
assert.equal(state(advanced).bossRelic,"eclipse");
assert.deepEqual(state(advanced).bossLoot,["crown","eclipse"]);
assert.equal(state(advanced).equipped,"seal");
console.log("PASS: independent boss relics earned only on victory, combat lock, reload and NG+ inheritance");
call(a,"reset");assert.deepEqual(state(a).path,[]);assert.equal(state(a).gold,0);assert.equal(a.value("hp(run)"),100);

const chest=setup();
open(chest,"forest-track");win(chest,60,{stalker:true});call(chest,"map");
open(chest,"scout-cache");
assert.equal(reload(chest).value("screen"),"chest");
call(chest,"collectChest");call(chest,"collectChest");
assert.equal(state(chest).gold,40);assert.deepEqual(state(chest).inventory,["fang","scout"]);
call(chest,"map");assert.deepEqual(visibleChoices(chest),["old-bridge","shield-watch"]);
open(chest,"old-bridge");win(chest,60);call(chest,"map");
assert.deepEqual(visibleChoices(chest),["final-cache","ash-altar"]);
open(chest,"final-cache");call(chest,"collectChest");
assert.equal(state(chest).gold,80);assert.deepEqual(state(chest).inventory,["fang","scout","execution","seal"]);
call(chest,"map");assert.deepEqual(visibleChoices(chest),["ruin-elite"]);

const lost=setup();
open(lost,"forest-track");
send(lost,{type:"ashes-samurai-loss",stalker:true,elite:true,boss:false});
assert.equal(state(lost).outcome,null);
send(lost,{type:"ashes-samurai-loss",stalker:true,elite:false,boss:false});
assert.equal(state(lost).outcome,"lost");assert.equal(lost.value("hp(run)"),0);assert.equal(state(lost).gold,0);
assert.equal(reload(lost).value("screen"),"finish");

const initialV4="ashes-harness-run-v4";
const kingCheckpoint=JSON.stringify({path:["north-gate","road-market","old-bridge","final-cache","ruin-elite"],gold:75,inventory:["seal","amber","scout"],equipped:"seal",technique:"riposte",wounds:34});
const pendingKing=setup([[initialV4,kingCheckpoint]]);
call(pendingKing,"enter","rot-king");
assert.equal(state(pendingKing).visit.started,false);
assert.equal(state(pendingKing).visit.hp,86);
win(pendingKing,70,{elite:true,boss:true});assert.equal(state(pendingKing).path.length,5,"result before ready must be ignored");
ready(pendingKing,{elite:true,boss:true},{source:{}});
assert.equal(state(pendingKing).visit.started,false);
const recovered=reload(pendingKing);
assert.equal(state(recovered).outcome,null);assert.equal(state(recovered).visit,null);
assert.equal(state(recovered).gold,75);assert.equal(recovered.value("hp(run)"),86);
assert.deepEqual(visibleChoices(recovered),["rot-king"]);
call(recovered,"enter","rot-king");
const stale=active(recovered).contentWindow;
send(recovered,{type:"ashes-samurai-startup-error",stalker:false,elite:true,boss:true});
assert.equal(state(recovered).visit,null);assert.equal(state(recovered).outcome,null);
assert.equal(state(recovered).gold,75);assert.equal(recovered.value("hp(run)"),86);
call(recovered,"enter","rot-king");
ready(recovered,{elite:true,boss:true},{source:stale});assert.equal(state(recovered).visit.started,false);
ready(recovered,{elite:true,boss:true});assert.equal(state(recovered).visit.started,true);
send(recovered,{type:"ashes-samurai-startup-error",stalker:false,elite:true,boss:true});
assert.equal(state(recovered).visit.started,true,"failure after ready cannot reroll");
const resumedKing=reload(recovered);assert.equal(state(resumedKing).outcome,null);assert.equal(state(resumedKing).visit.id,"rot-king");assert.match(active(resumedKing).src,/&resume=1$/);
win(recovered,60,{elite:true,boss:true});win(recovered,60,{elite:true,boss:true});
assert.equal(state(recovered).outcome,"won");assert.equal(state(recovered).gold,105);
const beforeReady=setup();
call(beforeReady,"enter","north-gate");call(beforeReady,"confirmAbandon");
assert.equal(state(beforeReady).outcome,null);assert.equal(state(beforeReady).visit,null);
const oldRunning=setup([[initialV4,JSON.stringify({...JSON.parse(kingCheckpoint),visit:{id:"rot-king",hp:86}})]]);
assert.equal(state(oldRunning).outcome,"abandoned","legacy in-flight saves stay conservative");
console.log("PASS: readiness handshake blocks premature results; loading failure/reload preserves 5/6; stale ready ignored, post-ready reload resumes, victory once.");
const interrupted=setup();
open(interrupted,"forest-track");
assert.equal(state(reload(interrupted)).outcome,null);assert.match(active(reload(interrupted)).src,/&resume=1$/);
assert.equal(state(interrupted).gold,0);
const manual=setup();
open(manual,"north-gate");
call(manual,"confirmAbandon");
button(manual.el["#view"],"Завершить забег без награды").events.click();
assert.equal(state(manual).outcome,"abandoned");assert.equal(state(manual).gold,0);
const tutorial=setup();
call(tutorial,"training");assert.equal(baseSrc(tutorial),"arena/index.html?quality=low");
send(tutorial,{type:"ashes-harness-hit",points:50});win(tutorial,83);
assert.deepEqual(state(tutorial).path,[]);assert.equal(state(tutorial).gold,0);
assert.match(tutorial.el["#notices"].textContent,/Прогресс забега не меняется/);
const local=setup([],"file:");
open(local,"north-gate");assert.equal(state(local).visit,null);assert.match(local.el["#notices"].textContent,/HTTP-сервер/);

const prior=JSON.stringify({completed:["samurai","stalker"],equipped:"fang",technique:"follow-through",finished:true});
const migrated=setup([[V2,prior],[V1,"fight"]]);
assert.equal(migrated.store.get(V2),prior);assert.equal(migrated.store.get(V1),"fight");
assert.deepEqual(state(migrated).inventory,["seal","fang","scout"]);
assert.equal(state(migrated).equipped,"fang");assert.equal(state(migrated).technique,"follow-through");
assert.deepEqual(state(migrated).path,[]);assert.equal(state(migrated).gold,0);
const v3wins=setup([[V1,"chest"],[V2,prior],[V3,'{"path":["north-gate","final-cache","ruin-elite"],"inventory":["fang","fang","bad"],"equipped":"bad","gold":-5,"technique":"_bad"}']]);
assert.deepEqual(state(v3wins).path,["north-gate"]);
assert.deepEqual(state(v3wins).inventory,["fang"]);
assert.equal(state(v3wins).gold,0);assert.equal(state(v3wins).equipped,null);assert.equal(state(v3wins).technique,null);
const oldComplete=JSON.stringify({path:["north-gate","amber-cache","marsh-ambush","final-cache","ruin-elite"],outcome:"won",gold:30,wounds:12});
const continued=setup([[V3,oldComplete]]);
assert.equal(continued.store.get(V3),oldComplete);
assert.equal(state(continued).outcome,null);
assert.deepEqual(visibleChoices(continued),["rot-king"]);
const importedTechnique=setup([[V2,'{"completed":[],"technique":"riposte"}']]);
assert.equal(state(importedTechnique).technique,"riposte");

const severe=setup([[V3,'{"path":[],"wounds":119,"inventory":["seal"],"equipped":null}']]);
assert.equal(severe.value("hp(run)"),1);
open(severe,"north-gate");win(severe,1);call(severe,"map");call(severe,"equip","seal");
assert.equal(severe.value("hp(run)"),1,"minimum 1 HP at unequip cannot turn into a heal on reequip");
console.log("PASS: "+routes.length+" connected six-stage routes; locked paths, unique rewards, persistent merchants/HP/gear, forged combat events, mandatory elite and boss, loss/abandon, training and safe v2 migration");

let build=setup();
call(build,"equipSlot","weapon","storm");call(build,"equipSlot","armor","guard");
assert.equal(state(build).weapon,"katana");assert.equal(state(build).armor,"ronin");
open(build,"north-gate");win(build,83);call(build,"equipSlot","weapon","storm");
assert.equal(state(build).weapon,"storm");call(build,"equipSlot","armor","guard");assert.equal(state(build).armor,"ronin");
call(build,"chooseTechnique","follow-through");call(build,"map");open(build,"amber-cache");call(build,"collectChest");call(build,"equipSlot","armor","guard");
call(build,"equip","amber");build=reload(build);assert.equal(state(build).armor,"guard");assert.equal(state(build).weapon,"storm");
call(build,"map");open(build,"marsh-ambush");
assert.match(baseSrc(build),/&gear=amber&technique=follow-through&weapon=storm&armor=guard$/);
call(build,"equipSlot","weapon","katana");assert.equal(state(build).weapon,"storm");
const forged=setup([[initialV4,JSON.stringify({path:[],weapon:"storm",armor:"guard"})]]);
assert.equal(state(forged).weapon,"katana");assert.equal(state(forged).armor,"ronin");
console.log("PASS: equipment unlocks from valid route, persists across reload, independent slots, no midfight changes");

const doll=setup([[initialV4,JSON.stringify({path:["forest-track","scout-cache"],inventory:["amber"],equipped:"amber",weapon:"storm",armor:"guard"})]]);
assert.equal(doll.el["#doll-weapon"].textContent,"Клинок шквала");
assert.equal(doll.el["#doll-armor"].textContent,"Доспех стража");
assert.equal(doll.el["#doll-talisman"].textContent,"Осколок янтаря");
assert.equal(doll.el["#doll-figure"].dataset.weapon,"storm");
call(doll,"selectSlot","armor");
assert.equal(doll.value("selectedSlot"),"armor");
assert.equal(doll.el["#equipment-choice-title"].textContent,"Броня · выбор");
assert.equal(doll.el["#talisman-choices"].hidden,true);
call(doll,"selectSlot","talisman");
assert.equal(doll.el["#equipment"].hidden,true);
assert.equal(doll.el["#talisman-choices"].hidden,false);
call(doll,"equip","amber");
assert.equal(doll.el["#doll-talisman"].textContent,"Пусто");
call(doll,"selectSlot","head");
assert.equal(doll.value("selectedSlot"),"head");
console.log("PASS: visual equipment slots filter choices, reflect equip/remove and saved loadout");

const baseWin={path:["forest-track","scout-cache","old-bridge","final-cache","ruin-elite","rot-king"],inventory:["amber","seal"],equipped:"seal",weapon:"storm",armor:"guard",technique:"follow-through",wounds:55,gold:100};
let ng=setup([[initialV4,JSON.stringify(baseWin)]]);
assert.equal(state(ng).best,0);assert.equal(state(ng).outcome,"won");
call(ng,"advanceCycle");assert.equal(state(ng).cycle,1);assert.equal(state(ng).best,0);assert.deepEqual(state(ng).path,[]);assert.equal(state(ng).gold,0);assert.equal(ng.value("hp(run)"),120);
assert.equal(state(ng).weapon,"storm");assert.equal(state(ng).armor,"guard");assert.equal(state(ng).technique,"follow-through");
ng=reload(ng);assert.equal(state(ng).weapon,"storm");assert.equal(state(ng).armor,"guard");assert.equal(state(ng).cycle,1);
call(ng,"advanceCycle");assert.equal(state(ng).cycle,1);
call(ng,"enter","north-gate");assert.match(baseSrc(ng),/&ng=1$/);
ready(ng);assert.equal(state(ng).visit.started,false,"wrong NG handshake ignored");
ready(ng,{ng:1});assert.equal(state(ng).visit.started,true);
win(ng,90);assert.equal(state(ng).gold,0,"wrong cycle win ignored");
win(ng,90,{ng:1});assert.equal(state(ng).gold,30);call(ng,"map");call(ng,"enter","road-market");call(ng,"leaveShop");call(ng,"enter","marsh-ambush");ready(ng,{ng:1,stalker:true});win(ng,80,{ng:1,stalker:true});assert(state(ng).inventory.includes("fang"));
call(ng,"map");call(ng,"enter","wood-market");call(ng,"leaveShop");call(ng,"map");
call(ng,"enter","ruin-elite");ready(ng,{ng:1,elite:true});
send(ng,{type:"ashes-samurai-loss",ng:1,stalker:false,elite:true,boss:false});assert.equal(state(ng).outcome,"lost");
call(ng,"reset");assert.equal(state(ng).cycle,1);assert.equal(state(ng).best,0);assert.deepEqual(state(ng).inventory,["amber","seal"]);assert.equal(state(ng).gold,0);
const repeat=setup([[initialV4,JSON.stringify({...baseWin,cycle:3,best:2,inherited:baseWin})]]);
assert.equal(state(repeat).best,3);assert.match(repeat.el["#view"].html,/Рейтинг и сетевые эхо ещё не подключены/);
call(repeat,"advanceCycle");assert.equal(state(repeat).cycle,4);assert.equal(state(repeat).best,3);
const cap=setup([[initialV4,JSON.stringify({...baseWin,cycle:4,best:3,inherited:baseWin})]]);
call(cap,"advanceCycle");assert.equal(state(cap).cycle,4);assert.equal(state(cap).best,4);assert.equal(state(cap).outcome,"won");
const invalidNG=setup([[initialV4,JSON.stringify({cycle:4,best:-1,weapon:"storm",armor:"guard"})]]);
assert.equal(state(invalidNG).cycle,0);assert.equal(state(invalidNG).weapon,"katana");
console.log("PASS: NG+ advancement, inherited loadout, retries, wrong-cycle messages, migration, NG+3 eligibility and cap");

const builds=setup([[initialV4,JSON.stringify({path:["forest-track","scout-cache"],inventory:["amber"],equipped:"amber",weapon:"storm",armor:"guard"})]]);
call(builds,"chooseTechnique","wind-step");
assert.equal(state(builds).technique,"wind-step");assert.match(builds.el["#build-note"].textContent,/Ветер и янтарь/);
call(builds,"chooseTechnique","crimson-mark");assert.equal(state(builds).technique,"crimson-mark");
assert.match(builds.el["#build-note"].textContent,/Багровый вихрь/);
const buildsReload=reload(builds);assert.equal(state(buildsReload).technique,"crimson-mark");
open(buildsReload,"old-bridge");assert.match(baseSrc(buildsReload),/&technique=crimson-mark&weapon=storm&armor=guard$/);
call(buildsReload,"chooseTechnique","wind-step");assert.equal(state(buildsReload).technique,"crimson-mark");
console.log("PASS: new techniques, visible synergies, persistence and combat lock.");

const shieldRun=setup([[initialV4,JSON.stringify({path:["forest-track","scout-cache"],inventory:["scout"],wounds:20,gold:40})]]);
call(shieldRun,"enter","shield-watch");assert.match(baseSrc(shieldRun),/&shield&run/);
ready(shieldRun);assert.equal(state(shieldRun).visit.started,false);
ready(shieldRun,{shield:true});assert.equal(state(shieldRun).visit.started,true);
win(shieldRun,60);assert.equal(state(shieldRun).gold,40);
win(shieldRun,60,{shield:true});assert.equal(state(shieldRun).gold,70);call(shieldRun,"map");
assert.deepEqual(visibleChoices(shieldRun),["ash-altar","wood-market"]);
call(shieldRun,"enter","ash-altar");assert.equal(shieldRun.value("screen"),"event");
let altarReload=reload(shieldRun);assert.equal(altarReload.value("screen"),"event");
assert.equal(altarReload.value("hp(run)"),60);
call(altarReload,"chooseAltar","ash");assert.equal(altarReload.value("hp(run)"),45);assert(state(altarReload).inventory.includes("ash"));
call(altarReload,"chooseAltar","gold");assert.equal(state(altarReload).gold,70);
call(altarReload,"equip","ash");assert.equal(state(altarReload).equipped,"ash");
call(altarReload,"map");assert.deepEqual(visibleChoices(altarReload),["ruin-elite"]);
const altarCheckpoint={path:["forest-track","scout-cache","old-bridge"],wounds:30,gold:100};
const healed=setup([[initialV4,JSON.stringify(altarCheckpoint)]]);
call(healed,"enter","ash-altar");call(healed,"chooseAltar","heal");assert.equal(healed.value("hp(run)"),95);assert.equal(state(healed).gold,100);
const rich=setup([[initialV4,JSON.stringify({...altarCheckpoint,wounds:90})]]);
call(rich,"enter","ash-altar");call(rich,"chooseAltar","ash");assert.equal(rich.value("screen"),"event");assert.equal(rich.value("hp(run)"),10);
call(rich,"chooseAltar","gold");assert.equal(state(rich).gold,115);assert.equal(rich.value("hp(run)"),10);
console.log("PASS: shield-specific handshake, event choices, reload, no duplicated rewards, insufficient health rejected.");
const mage=setup();
call(mage,"enter","ash-grove");assert.match(baseSrc(mage),/&mage&run/);
ready(mage);assert.equal(state(mage).visit.started,false);
ready(mage,{mage:true});assert.equal(state(mage).visit.started,true);
win(mage,80,{shield:true});assert.equal(state(mage).gold,0);
win(mage,80,{mage:true});assert.deepEqual(state(mage).path,["ash-grove"]);assert(state(mage).inventory.includes("scout"));
call(mage,"map");assert.deepEqual(visibleChoices(mage),["amber-cache","scout-cache"]);
console.log("PASS: new mage path and context-specific results");
let barb=setup();
call(barb,"chooseClass","barbarian");
assert.equal(state(barb).fighter,"barbarian");assert.equal(state(barb).weapon,"axe");assert.equal(barb.value("hp(run)"),120);
call(barb,"chooseTechnique","riposte");assert.equal(state(barb).technique,null);
call(barb,"chooseTechnique","berserk");assert.equal(state(barb).technique,"berserk");
call(barb,"equipSlot","weapon","storm");assert.equal(state(barb).weapon,"axe");
barb=reload(barb);assert.equal(state(barb).fighter,"barbarian");assert.equal(state(barb).technique,"berserk");
call(barb,"enter","north-gate");assert.match(baseSrc(barb),/&class=barbarian/);
ready(barb);assert.equal(state(barb).visit.started,false);
ready(barb,{fighter:"barbarian"});assert.equal(state(barb).visit.started,true);
win(barb,100);assert.equal(state(barb).gold,0);
win(barb,100,{fighter:"barbarian"});assert.equal(state(barb).gold,30);
call(barb,"equipSlot","weapon","maul");assert.equal(state(barb).weapon,"maul");
call(barb,"equip","seal");assert.equal(barb.value("hp(run)"),120);
call(barb,"map");call(barb,"chooseClass","samurai");assert.equal(state(barb).fighter,"barbarian");
const barbWin=setup([[initialV4,JSON.stringify({...baseWin,fighter:"barbarian",weapon:"maul",technique:"berserk"})]]);
call(barbWin,"advanceCycle");assert.equal(state(barbWin).fighter,"barbarian");assert.equal(state(barbWin).weapon,"maul");assert.equal(barbWin.value("hp(run)"),140);
const malformed=setup([[initialV4,JSON.stringify({fighter:"barbarian",weapon:"storm",technique:"riposte"})]]);
assert.equal(state(malformed).weapon,"axe");assert.equal(state(malformed).technique,null);
console.log("PASS: class selection, compatibility, class-specific combat handshake, persistence and NG+ inheritance.");
let archer=setup();
call(archer,"chooseClass","archer");assert.equal(state(archer).weapon,"recurve");assert.equal(archer.value("hp(run)"),90);
call(archer,"chooseTechnique","crimson-mark");assert.equal(state(archer).technique,null);
call(archer,"chooseTechnique","eagle-eye");assert.equal(state(archer).technique,"eagle-eye");
archer=reload(archer);assert.equal(state(archer).fighter,"archer");
call(archer,"enter","north-gate");assert.match(baseSrc(archer),/&class=archer/);
ready(archer);assert.equal(state(archer).visit.started,false);
ready(archer,{fighter:"archer"});assert.equal(state(archer).visit.started,true);
win(archer,80,{fighter:"archer"});assert.equal(state(archer).gold,30);
call(archer,"equipSlot","weapon","longbow");assert.equal(state(archer).weapon,"longbow");
call(archer,"chooseTechnique","arrow-chain");assert.equal(state(archer).technique,"arrow-chain");
const archerWin=setup([[initialV4,JSON.stringify({...baseWin,fighter:"archer",weapon:"longbow",technique:"eagle-eye"})]]);
call(archerWin,"advanceCycle");assert.equal(state(archerWin).fighter,"archer");assert.equal(state(archerWin).weapon,"longbow");assert.equal(archerWin.value("hp(run)"),110);
console.log("PASS: archer loadout, health, compatibility, correct class handshake and NG+ inheritance.");
let sets=setup();
call(sets,"equipSlot","head","guard");assert.equal(state(sets).head,"plain");
call(sets,"equipSlot","hands","wind");assert.equal(state(sets).hands,"plain");
sets=setup([[initialV4,JSON.stringify({path:["forest-track","scout-cache","old-bridge"],armor:"wind",head:"wind",hands:"wind",feet:"wind"})]]);
assert.equal(sets.value('setCount(run,"wind")'),4);
call(sets,"selectSlot","hands");assert.equal(sets.el["#doll-hands"].textContent,"Наручи ветра");
assert.match(sets.el["#set-note"].textContent,/Ветер 4\/4/);
call(sets,"equipSlot","feet","guard");assert.equal(sets.value('setCount(run,"wind")'),3);
sets=reload(sets);assert.equal(state(sets).feet,"guard");
call(sets,"enter","ash-altar");call(sets,"chooseAltar","gold");call(sets,"map");call(sets,"enter","ruin-elite");
assert.match(baseSrc(sets),/&armor=wind&head=wind&hands=wind&feet=guard/);
call(sets,"equipSlot","head","guard");assert.equal(state(sets).head,"wind");
const setWin=setup([[initialV4,JSON.stringify({...baseWin,armor:"guard",head:"guard",hands:"guard",feet:"guard"})]]);
call(setWin,"advanceCycle");assert.equal(setWin.value('setCount(run,"guard")'),4);
console.log("PASS: new slots, class-compatible set counts, unlocking, combat lock, reload and NG+.");
let cards=setup();
call(cards,"enter","north-gate");ready(cards);win(cards,90);
assert.equal(state(cards).pendingCard,"north-gate");
const offer=json(cards.value("offeredCards()"));assert.equal(offer.length,3);
cards=reload(cards);assert.deepEqual(json(cards.value("offeredCards()")),offer);
call(cards,"chooseCard","not-a-card");assert.equal(state(cards).cards.length,0);
call(cards,"chooseCard",offer[0]);assert.deepEqual(state(cards).cards,[offer[0]]);
assert.equal(state(cards).pendingCard,null);
call(cards,"chooseCard",offer[1]);assert.equal(state(cards).cards.length,1);
cards=reload(cards);call(cards,"enter","road-market");call(cards,"leaveShop");call(cards,"enter","marsh-ambush");
assert.match(baseSrc(cards),new RegExp("&cards="+offer[0]));
ready(cards,{stalker:true});win(cards,70,{stalker:true});
assert.equal(state(cards).pendingCard,"marsh-ambush");assert(!json(cards.value("offeredCards()")).includes(offer[0]));
call(cards,"skipCard");assert.equal(state(cards).pendingCard,null);
cards=reload(cards);assert.deepEqual(state(cards).cards,[offer[0]]);
const cardWin=setup([[initialV4,JSON.stringify({...baseWin,cards:["edge","echo","aftershock"]})]]);
assert.equal(state(cardWin).cards.length,3);
call(cardWin,"advanceCycle");assert.deepEqual(state(cardWin).cards,[]);
console.log("PASS: card offers persist, one selection per victory, invalid picks rejected, offers skip, query propagates, NG+ resets the cards.");
let playableMage=setup();
call(playableMage,"chooseClass","mage");assert.equal(state(playableMage).weapon,"staff");assert.equal(playableMage.value("hp(run)"),85);
call(playableMage,"chooseTechnique","eagle-eye");assert.equal(state(playableMage).technique,null);
call(playableMage,"chooseTechnique","resonance");assert.equal(state(playableMage).technique,"resonance");
playableMage=reload(playableMage);call(playableMage,"enter","ash-grove");
assert.match(baseSrc(playableMage),/&mage&run.*&class=mage/);
ready(playableMage,{fighter:"mage"});assert.equal(state(playableMage).visit.started,false);
ready(playableMage,{fighter:"mage",mage:true});assert.equal(state(playableMage).visit.started,true);
win(playableMage,70,{fighter:"mage",mage:true});
assert.equal(state(playableMage).gold,30);call(playableMage,"equipSlot","weapon","orb");assert.equal(state(playableMage).weapon,"orb");
const mageWin=setup([[initialV4,JSON.stringify({...baseWin,fighter:"mage",weapon:"orb",technique:"ash-circle"})]]);
call(mageWin,"advanceCycle");assert.equal(state(mageWin).fighter,"mage");assert.equal(mageWin.value("hp(run)"),105);
console.log("PASS: fourth playable class, mage-versus-mage handshake, weapon and technique eligibility, NG+.");

const graph2=json(fresh.value("paths2")),layers2=json(fresh.value("layers2"));
const visit2=(ids,current)=>current==="ashen-queen"?(assert.equal(ids.length,5),[ids]):graph2[current].flatMap(next=>visit2([...ids,next],next));
const routes2=visit2([],"start");assert.equal(routes2.length,24);
assert.deepEqual(new Set(routes2.flat()),new Set(Object.keys(graph2).filter(id=>id!=="start")));
for(const r of routes2)r.forEach((id,i)=>assert(layers2[i].includes(id),id+" in wrong layer"));
assert.equal(routes.length*routes2.length,576);
console.log("PASS: 576 two-chapter routes, first boss opens chapter 2, second boss required for NG+, old one-chapter wins preserved.");

const bossPractice=setup(),beforePractice=state(bossPractice);
for(const boss of ["king","queen"]){
 call(bossPractice,"training",boss);
 assert.match(baseSrc(bossPractice),/&samurai&elite&boss/);
 assert.equal(active(bossPractice).src.includes("&queen"),boss==="queen");
 assert.equal(active(bossPractice).src.includes("&run"),false);
 win(bossPractice,24,{elite:true,boss:true,queen:boss==="queen"});
 send(bossPractice,{type:"ashes-samurai-loss",elite:true,boss:true});
 assert.deepEqual(state(bossPractice),beforePractice);
 call(bossPractice,"returned");
}
console.log("PASS: direct boss practice cannot modify campaign, wounds, or rewards");
const relics=setup([[initialV4,JSON.stringify({path:["forest-track","scout-cache"],inventory:["fang"],equipped:"fang",gold:50,wounds:0})]]);
call(relics,"enter","old-bridge");
assert.match(baseSrc(relics),/&mini&run/);
ready(relics,{mini:false});assert.equal(state(relics).visit.started,false);
ready(relics,{mini:true});assert.equal(state(relics).visit.started,true);
win(relics,80,{mini:false});assert(!state(relics).inventory.includes("execution"));
win(relics,80,{mini:true});assert(state(relics).inventory.includes("execution"));
const goldWithRelic=state(relics).gold;
win(relics,80,{mini:true});assert.equal(state(relics).gold,goldWithRelic);
call(relics,"selectSlot","talisman");call(relics,"equip","execution");
assert.equal(state(relics).equipped,"execution");
const relicReload=reload(relics);
assert.equal(state(relicReload).equipped,"execution");
assert.match(relicReload.value("loadoutQuery()"),/&gear=execution/);
console.log("PASS: verified miniboss result grants unique relic, rejects ordinary duel result, saves and equips relic");
const miniLab=setup(),miniBefore=state(miniLab);
for(const id of ["marsh-ambush","old-bridge","shield-watch","glass-archive","ruin-elite","obsidian-warden"]){
 call(miniLab,"training",id);
 assert.match(baseSrc(miniLab),/&mini/);
 assert.equal(active(miniLab).src.includes("&run"),false);
 win(miniLab,70,{mini:true});
 assert.deepEqual(state(miniLab),miniBefore);
 call(miniLab,"returned");
}
console.log("PASS: six isolated miniboss training encounters, no relic farming");

const runeRun=setup();
call(runeRun,"equipRune","unavailable");assert.equal(state(runeRun).rune,null);
call(runeRun,"equipRune","blood");assert.equal(state(runeRun).rune,"blood");
let runeReload=reload(runeRun);assert.equal(state(runeReload).rune,"blood");
open(runeReload,"north-gate");assert.match(baseSrc(runeReload),/&rune=blood/);
call(runeReload,"equipRune","ember");assert.equal(state(runeReload).rune,"blood");
win(runeReload,85);call(runeReload,"equipRune","frost");assert.equal(state(runeReload).rune,"frost");
assert.equal(state(reload(runeReload)).rune,"frost");
assert.equal(runeReload.value('newCycle(1,0,run).rune'),"frost");
call(runeReload,"equipRune","frost");assert.equal(state(runeReload).rune,null);
call(runeReload,"equipRune","venom");assert.equal(state(reload(runeReload)).rune,"venom");
console.log("PASS: runes selected independently, saved, locked during combat and inherited in NG+");

const tree=setup();
assert.equal(tree.value("talentBudget(run)"),0);
call(tree,"learnTalent",0);assert.equal(state(tree).talents,0);
call(tree,"training","old-bridge");win(tree,90);call(tree,"returned");
assert.equal(tree.value("talentBudget(run)"),0);
open(tree,"north-gate");call(tree,"learnTalent",0);assert.equal(state(tree).talents,0);
win(tree,90,{mini:true});assert.equal(tree.value("talentBudget(run)"),0);
win(tree,90);assert.equal(tree.value("talentBudget(run)"),1);
win(tree,90);assert.equal(tree.value("talentBudget(run)"),1);
call(tree,"learnTalent",1);assert.equal(state(tree).talents,0);
call(tree,"learnTalent",0);assert.equal(state(tree).talents,1);
call(tree,"learnTalent",2);assert.equal(state(tree).talents,1);
assert.equal(state(reload(tree)).talents,1);call(tree,"map");
open(tree,"amber-cache");call(tree,"collectChest");call(tree,"map");
assert.equal(tree.value("talentBudget(run)"),1);
open(tree,"marsh-ambush");assert.match(baseSrc(tree),/&talents=1/);
call(tree,"learnTalent",1);assert.equal(state(tree).talents,1);
win(tree,65,{mini:true,stalker:true});assert.equal(tree.value("talentBudget(run)"),2);
call(tree,"learnTalent",1);assert.equal(state(tree).talents,3);
assert.equal(tree.value("newCycle(1,0,run).talents"),3);
assert.equal(tree.value("talentBudget(newCycle(1,0,run))"),2);
assert.equal(tree.value("normalizeTalents(63,4)"),15);
assert.equal(tree.value("normalizeTalents(42,4)"),0);
assert.equal(tree.value("normalizeTalents(63,1)"),1);
assert.equal(tree.value("normalizeTalents(65536,4)"),0);
assert.equal(tree.value('Object.values(talentTrees).every(t=>t.length===8&&t.every(b=>b.nodes.length===2))'),true);
const treeNg=setup([[initialV4,JSON.stringify({campaign:2,cycle:1,best:0,fighter:"archer",inherited:{fighter:"archer",talentEarned:4,talents:3},talents:3})]]);
assert.equal(treeNg.value("talentBudget(run)"),4);
call(treeNg,"learnTalent",2);call(treeNg,"learnTalent",3);assert.equal(state(treeNg).talents,15);
call(treeNg,"learnTalent",4);assert.equal(state(treeNg).talents,15);
call(treeNg,"resetTalents");assert.equal(state(treeNg).talents,0);
call(treeNg,"learnTalent",4);call(treeNg,"learnTalent",5);assert.equal(state(treeNg).talents,48);
assert.equal(state(reload(treeNg)).talents,48);
console.log("PASS: class-specific talent tree, validated campaign points, prerequisites, cap, combat lock, reload and NG+ respec");

let ultRun=setup();open(ultRun,"north-gate");
assert(!active(ultRun).src.includes("&ult=0"));
const used=()=>send(ultRun,{type:"ashes-samurai-ultimate",stalker:false,elite:false,boss:false});
send(ultRun,{type:"ashes-samurai-ultimate",stalker:false,elite:false,boss:false},{source:{}});assert.equal(state(ultRun).ultimateRest,false);
used();used();assert.equal(state(ultRun).ultimateRest,true);assert.equal(state(ultRun).visit.ultimateUsed,true);
const resumedUlt=reload(ultRun);assert.equal(state(resumedUlt).outcome,null);assert.equal(state(resumedUlt).ultimateRest,true);assert.equal(state(resumedUlt).visit.ultimateUsed,true);
win(ultRun,100);assert.equal(state(ultRun).ultimateRest,true);call(ultRun,"map");
open(ultRun,"amber-cache");call(ultRun,"collectChest");call(ultRun,"map");assert.equal(state(ultRun).ultimateRest,true);
call(ultRun,"training","king");send(ultRun,{type:"ashes-samurai-ultimate",elite:true,boss:true});assert.equal(state(ultRun).ultimateRest,true);
call(ultRun,"returned");ultRun=reload(ultRun);assert.equal(state(ultRun).ultimateRest,true);
open(ultRun,"marsh-ambush");assert.match(baseSrc(ultRun),/&ult=0/);assert.equal(state(ultRun).visit.ultimateBlocked,true);
send(ultRun,{type:"ashes-samurai-ultimate",stalker:true,elite:false,boss:false});assert.equal(state(ultRun).visit.ultimateUsed,false);
win(ultRun,0,{mini:true,stalker:true});assert.equal(state(ultRun).ultimateRest,true);
win(ultRun,95,{mini:true,stalker:true,ultimateUsed:true});assert.equal(state(ultRun).ultimateRest,false);
call(ultRun,"map");open(ultRun,"final-cache");call(ultRun,"collectChest");call(ultRun,"map");
open(ultRun,"ruin-elite");assert(!active(ultRun).src.includes("&ult=0"));
assert.equal(ultRun.value("newCycle(1,0,{...run,ultimateRest:true}).ultimateRest"),true);
console.log("PASS: class ultimate consumed on commit, reload/training/shops cannot refresh, next completed combat victory refreshes, NG+ carries outstanding lock");

const integrated=setup();
open(integrated,"north-gate");
send(integrated,{type:"ashes-samurai-ultimate",stalker:false,elite:false,boss:false});
win(integrated,90);
assert.equal(state(integrated).ultimateRest,true);
assert.equal(integrated.value("talentBudget(run)"),1);
call(integrated,"learnTalent",0);
assert.equal(state(integrated).talents,1);
const integratedReload=reload(integrated);
assert.equal(state(integratedReload).ultimateRest,true);
assert.equal(state(integratedReload).talents,1);
assert.equal(integratedReload.value("newCycle(1,0,run).talents"),1);
assert.equal(integratedReload.value("newCycle(1,0,run).ultimateRest"),true);
call(integratedReload,"map");
open(integratedReload,"amber-cache");call(integratedReload,"collectChest");call(integratedReload,"map");
open(integratedReload,"marsh-ambush");
assert.match(baseSrc(integratedReload),/&ult=0/);
assert.match(baseSrc(integratedReload),/&talents=1/);
win(integratedReload,75,{mini:true,stalker:true});
assert.equal(state(integratedReload).ultimateRest,false);
assert.equal(integratedReload.value("talentBudget(run)"),2);
console.log("PASS: talent unlock and cross-battle ultimate cooldown coexist through save and NG+");
const expanded=setup([[initialV4,JSON.stringify({campaign:2,cycle:3,best:2,fighter:"mage",inherited:{fighter:"mage",talentEarned:10,talents:3},talents:3})]]);
assert.equal(expanded.value("talentBudget(run)"),10);
call(expanded,"learnTalent",13); assert.equal(state(expanded).talents,3);
call(expanded,"learnTalent",8); call(expanded,"learnTalent",9);
call(expanded,"learnTalent",6); assert.equal(state(expanded).talents,771);
call(expanded,"learnTalent",10); call(expanded,"learnTalent",11);
call(expanded,"learnTalent",12); call(expanded,"learnTalent",13);
assert.equal(state(expanded).talents,16131);
call(expanded,"learnTalent",2);call(expanded,"learnTalent",3);
assert.equal(expanded.value("talentCount(run.talents)"),10);
call(expanded,"learnTalent",4);assert.equal(expanded.value("talentCount(run.talents)"),10);
assert.equal(state(reload(expanded)).talents,state(expanded).talents);
assert.equal(expanded.value("normalizeTalents(16383,10)&768"),0);
console.log("PASS: widened mask persists, exclusive stances, ultimate prerequisites, ten point limit, defensive path conflict");
const legacy=setup([[initialV4,JSON.stringify({campaign:2,cycle:2,best:1,fighter:"samurai",inherited:{fighter:"samurai",talentEarned:4,talents:51},talents:51})]]);
assert.equal(state(legacy).talents,51);
assert.equal(legacy.value("talentBudget(run)"),4);
assert.equal(state(reload(legacy)).talents,51);
assert.equal(state(expanded).talents,16143);
console.log("PASS: original six-bit talent mask migrated unchanged in NG+");
// Independent optional class oath: no previous-node prerequisite, no dual oath,
// no legacy save loss, no extra point budget, exact static cost/range display.
for(const fighter of ["samurai","barbarian","archer","mage"]){
 const oath=setup([[initialV4,JSON.stringify({campaign:2,cycle:3,best:2,fighter,inherited:{fighter,talentEarned:10,talents:0},talents:0})]]);
 assert.equal(oath.value("normalizeTalents(49152,10)"),16384);
 assert.equal(oath.value("normalizeTalents(32768,10)"),32768);
 assert.equal(oath.value("normalizeTalents(65536,10)"),0);
 assert.equal(oath.value("normalizeTalents(65535,1)"),1);
 call(oath,"learnTalent",15);assert.equal(state(oath).talents,32768);
 call(oath,"learnTalent",14);assert.equal(state(oath).talents,32768);
 assert.equal(state(reload(oath)).talents,32768);
 assert.equal(oath.value("talentCount(run.talents)"),1);
 let stat=name=>oath.value("compareStats(run).find(x=>x[0]=== "+JSON.stringify(name)+")[1]");
 if(fighter==="samurai")assert.equal(stat("Откат C, с"),1.21);
 if(fighter==="archer"){assert.equal(stat("Дальность выстрела, м"),5.5);assert.equal(stat("Натяжение X, с"),.14);}
 if(fighter==="mage")assert.equal(stat("Мана C"),30);
 call(oath,"resetTalents");assert.equal(state(oath).talents,0);
 call(oath,"learnTalent",14);assert.equal(state(oath).talents,16384);
 // The actual comparison DOM must reflect the change without another slot click or reload.
 call(oath,"setCampPane","equipment");
 const rendered=oath.el["#gear-comparison"].children.find(x=>x.className==="compare-stats");
 const shown=name=>rendered.children.find(x=>x.children[0].textContent===name).children[1].textContent;
 const metric=fighter==="mage"?"Мана C":fighter==="archer"?"Откат C, с":"Расход выносливости на кувырок";
 assert.equal(shown(metric),String(stat(metric)));
 assert.match(oath.el["#locked-class-note"].textContent,/Цена:/);
 call(oath,"learnTalent",15);assert.equal(state(oath).talents,16384);
 if(fighter==="samurai")assert.equal(stat("Расход выносливости на кувырок"),34);
 if(fighter==="barbarian")assert.equal(stat("Расход выносливости на кувырок"),36);
 if(fighter==="archer")assert.equal(stat("Откат C, с"),6);
 if(fighter==="mage"){assert.equal(stat("Мана C"),10);assert.equal(stat("Базовая мана Q"),40);}
}
console.log("PASS: independent class oath choices, exclusivity, old-save compatibility and exact costs/ranges");

const smithy=setup([[initialV4,JSON.stringify({campaign:2,path:["north-gate"],gold:100,dust:0,inventory:["seal","amber","mirror","fang"],equipped:"seal"})]]);
assert.equal(state(smithy).dust,0);
call(smithy,"salvage","seal");assert.equal(state(smithy).dust,0); // worn talisman safe
call(smithy,"salvage","mirror");assert.equal(state(smithy).dust,5);
call(smithy,"salvage","mirror");assert.equal(state(smithy).dust,5); // duplicate click
call(smithy,"salvage","crown");assert.equal(state(smithy).dust,5); // boss relic never eligible
call(smithy,"upgrade","weapon");assert.equal(smithy.value('rankOf(run,"weapon")'),0); // shop-only operation
assert.deepEqual(json(smithy.value("[...run.inventory].sort(artifactSort)")),["amber","fang","seal"]);
call(smithy,"smith");assert.equal(smithy.value("screen"),"smith");
call(smithy,"upgrade","weapon");assert.equal(smithy.value('rankOf(run,"weapon")'),1);
assert.equal(state(smithy).dust,2);assert.equal(state(smithy).gold,80);
call(smithy,"upgrade","weapon");assert.equal(smithy.value('rankOf(run,"weapon")'),1);
call(smithy,"salvage","fang");assert.equal(state(smithy).dust,4);
call(smithy,"craft","fang");assert.equal(state(smithy).dust,0);assert.equal(state(smithy).gold,50);
assert(state(smithy).inventory.includes("fang"));
call(smithy,"craft","fang");assert.equal(state(smithy).gold,50);
call(smithy,"salvage","amber");assert.equal(state(smithy).dust,3);
call(smithy,"upgrade","armor");assert.equal(smithy.value('rankOf(run,"armor")'),1);
assert.equal(state(smithy).gold,30);
assert.equal(smithy.value('rankOf(run,"weapon","storm")'),0);
call(smithy,"returned"); const saved=reload(smithy);
assert.equal(saved.value('rankOf(run,"weapon")'),1);assert.equal(saved.value('rankOf(run,"armor")'),1);
assert.equal(saved.value('rankOf(newCycle(1,0,run),"weapon")'),1);
assert.equal(saved.value('rankOf(newCycle(1,0,run),"armor")'),1);
assert.equal(saved.value("newCycle(1,0,run).dust"),0);
assert.match(saved.value("loadoutQuery()"),/&forgeWeapon=1&forgeArmor=1/);
open(saved,"amber-cache");call(saved,"collectChest");call(saved,"returned");
open(saved,"marsh-ambush");assert.match(baseSrc(saved),/&forgeWeapon=1&forgeArmor=1/);
call(saved,"smith");call(saved,"salvage","seal");call(saved,"craft","fang");
assert.equal(saved.value("screen"),"combat");assert.equal(state(saved).dust,0);
win(saved,80,{stalker:true,mini:true}); // duplicate fang, already owned -> +2 dust
assert.equal(state(saved).dust,2);win(saved,80,{stalker:true,mini:true});assert.equal(state(saved).dust,2);
assert.equal(state(reload(saved)).dust,2);
const carry=saved.value("newCycle(1,0,run)");assert.equal(carry.dust,2);
const badSmith=setup([[initialV4,JSON.stringify({campaign:2,path:["north-gate"],gold:500,dust:70,forge:{weapon:{katana:4,storm:2},armor:{ronin:-2}}})]]);
assert.equal(badSmith.value('rankOf(run,"weapon")'),0);assert.equal(badSmith.value('rankOf(run,"armor")'),0);
assert.equal(badSmith.value('rankOf(run,"weapon","storm")'),2);
const maxSmith=setup([[initialV4,JSON.stringify({campaign:2,path:["north-gate"],gold:500,dust:80,forge:{weapon:{katana:3}}})]]);
call(maxSmith,"smith");call(maxSmith,"upgrade","weapon");
assert.equal(maxSmith.value('rankOf(run,"weapon")'),3);assert.equal(state(maxSmith).dust,80);
assert.equal(state(maxSmith).gold,500);
console.log("PASS: rarity sorting, safe salvage, shop recipe costs and cap, actual weapon/armor query, save/NG+, training/combat lock, duplicate loot conversion");
// New saves have three visible lanes per chapter, old route identifiers preserved
// on legacy saves until explicit new campaign/NG+ transition.
const modernRun=setup([]);
assert.equal(state(modernRun).routeVersion,2);
assert.deepEqual(visibleChoices(modernRun),["north-gate","ash-grove","forest-track"]);
assert.match(modernRun.el["#view"].html,/Три дороги/);
assert.match(modernRun.el["#view"].children.find(x=>x.className==="route-explainer").children[1].html,/До 4 мини-боссов/);
const modernStops=json(modernRun.value("stops"));
let modernCount=1;
for(const [gn,ln,boss] of [["modernPaths","modernLayers","rot-king"],["modernPaths2","modernLayers2","ashen-queen"]]){
 const graph=json(modernRun.value(gn)),ls=json(modernRun.value(ln));
 const traverse=(route,id)=>id===boss?[route]:graph[id].flatMap(next=>traverse([...route,next],next));
 const routes=traverse([],"start");modernCount*=routes.length;
 assert.equal(ls[0].length,3); assert(ls.slice(0,-1).every(row=>row.length===3));
 assert(routes.every(route=>route.length===ls.length));
 assert.deepEqual(new Set(routes.flat()),new Set(Object.keys(graph).filter(id=>id!=="start")));
 const risk=ls.map(row=>row[0]);
 assert(routes.some(route=>JSON.stringify(route)===JSON.stringify(risk)));
 const minis=risk.filter(id=>modernStops[id].mini);
 assert.equal(minis.length,4);
 assert.equal(new Set(minis.map(id=>modernStops[id].mini)).size,4);
 assert.equal(new Set(minis.map(id=>modernStops[id].kind)).size,4);
 assert.equal(Math.max(...routes.map(route=>route.filter(id=>modernStops[id].mini).length)),4);
 const supply=ls.map(row=>row[1]??row[0]),discovery=ls.map(row=>row[2]??row[0]);
 assert(supply.filter(id=>modernStops[id].kind==="shop").length>=2);
 assert(discovery.filter(id=>["chest","event"].includes(modernStops[id].kind)).length>=2);
 assert(supply.filter(id=>modernStops[id].mini).length<4);
 assert(discovery.filter(id=>modernStops[id].mini).length<4);
}
const commitCombat=(ctx,id)=>{
 call(ctx,"enter",id);const s=modernStops[id],attrs={stalker:s.kind==="stalker",elite:s.kind==="elite"||s.kind==="boss",boss:s.kind==="boss",shield:s.kind==="shield",mage:s.kind==="mage",chapter2:s.region===2,queen:!!s.queen,mini:!!s.mini};
 assert(active(ctx),"missing arena for "+id);
 ready(ctx,attrs);assert.equal(state(ctx).visit.started,true);
 win(ctx,state(ctx).visit.hp,attrs);if(!state(ctx).outcome)call(ctx,"returned");assert.equal(state(ctx).path.at(-1),id);
};
for(const id of ["north-gate","risk-ash-duelist","marsh-ambush","risk-iron-guardian","ruin-elite","rot-king","glass-archive","citadel-risk-gate","citadel-risk-duel","citadel-risk-hunt","ashen-queen"])commitCombat(modernRun,id);
assert.deepEqual(state(modernRun).inventory.filter(id=>modernRun.value("gearList["+JSON.stringify(id)+"].relic")).sort(),["bastion","execution","mirror","oath"]);
assert.equal(state(modernRun).outcome,"won");assert.deepEqual(state(modernRun).bossLoot,["crown","eclipse"]);
assert.equal(state(reload(modernRun)).path.length,11);
call(modernRun,"advanceCycle");assert.equal(state(modernRun).routeVersion,2);
assert.equal(state(modernRun).cycle,1);
const oldVisit=setup([[initialV4,JSON.stringify({campaign:2,path:["north-gate"],inventory:["seal"],visit:{id:"road-market",healed:true,bought:true}})]]);
assert.equal(state(oldVisit).routeVersion,1);assert.equal(oldVisit.value("screen"),"shop");assert.equal(state(oldVisit).visit.bought,true);
call(oldVisit,"leaveShop");assert.equal(state(oldVisit).path.at(-1),"road-market");assert.match(oldVisit.el["#view"].html,/Сохранён старый маршрут/);
call(oldVisit,"startModern");assert.equal(state(oldVisit).routeVersion,2);assert.equal(state(oldVisit).path.length,0);
const shopModern=setup([[initialV4,JSON.stringify({campaign:2,routeVersion:2,path:["north-gate","risk-ash-duelist","marsh-ambush","risk-iron-guardian","ruin-elite","rot-king","citadel-supply-entry"],gold:100,dust:10,inventory:["seal","amber"]})]]);
open(shopModern,"citadel-smith");assert.equal(shopModern.value("screen"),"shop");
call(shopModern,"smith");assert.equal(shopModern.value("screen"),"smith");call(shopModern,"upgrade","weapon");
assert.equal(state(shopModern).visit.id,"citadel-smith");assert.equal(shopModern.value('rankOf(run,"weapon")'),1);
call(shopModern,"returned");assert.equal(shopModern.value("screen"),"shop");
call(shopModern,"leaveShop");assert.equal(state(shopModern).path.at(-1),"citadel-smith");
assert.equal(state(reload(shopModern)).routeVersion,2);
console.log("PASS: "+modernCount+" connected three-road combinations, 4 distinct mini-bosses per chapter, full 11 combat risk route, loot/NG+, supply and discovery, legacy visit preservation, in-route smith");
const legacyEmpty=setup([[initialV4,JSON.stringify({campaign:2,fighter:"archer",inventory:["seal","amber"],equipped:"amber",gold:30})]]);
assert.equal(state(legacyEmpty).routeVersion,2);
assert.deepEqual(state(legacyEmpty).inventory,["seal","amber"]);
assert.equal(state(legacyEmpty).equipped,"amber");
assert.equal(state(legacyEmpty).fighter,"archer");
const legacySecond=setup([[initialV4,JSON.stringify({campaign:2,path:["north-gate","amber-cache","marsh-ambush","final-cache","ruin-elite","rot-king","glass-archive"],visit:{id:"black-market",healed:true,bought:true},gold:50})]]);
assert.equal(state(legacySecond).routeVersion,1);assert.equal(state(legacySecond).visit.id,"black-market");
assert.equal(state(legacySecond).visit.bought,true);assert.equal(legacySecond.value("screen"),"shop");
const modernSecond=setup([[initialV4,JSON.stringify({campaign:2,routeVersion:2,path:["north-gate","risk-ash-duelist","marsh-ambush","risk-iron-guardian","ruin-elite","rot-king","glass-archive"],visit:{id:"citadel-smith",healed:true,bought:true},gold:50})]]);
assert.equal(state(modernSecond).routeVersion,2);assert.equal(state(modernSecond).visit.id,"citadel-smith");
assert.equal(state(modernSecond).visit.bought,true);assert.equal(modernSecond.value("screen"),"shop");
console.log("PASS: empty old save upgraded without item/class loss, modern and legacy second-chapter active shop sessions retained");
const phaseLab=setup([]);
phaseLab.value("practicePhase=3");
call(phaseLab,"training","king");
assert.match(baseSrc(phaseLab),/&boss&phase=3/);
assert.equal(state(phaseLab).visit,null);
call(phaseLab,"returned");
phaseLab.value("practicePhase=2");
call(phaseLab,"training","queen");
assert.match(baseSrc(phaseLab),/&queen&phase=2/);
call(phaseLab,"returned");
open(phaseLab,"north-gate");
assert.ok(!active(phaseLab).src.includes("&phase="),"campaign cannot start at training phase");
console.log("PASS: phase practice is available for both boss arenas and cannot change the campaign");

{
 const a=setup();open(a,"north-gate");
 const firstLease=state(a).visit.lease;
 fixtureCheckpoint(a,{player_hp:42,target_hp:18,combat_time:75,ultimate_used:true});
 // Reload can reconcile a spent ultimate whose postMessage never reached parent.
 const resumed=reload(a);assert.equal(state(resumed).visit.ultimateUsed,true);
 assert.equal(state(resumed).ultimateRest,true);assert.notEqual(state(resumed).visit.lease,firstLease);
 assert.match(active(resumed).src,/&resume=1$/);
 assert.equal(JSON.parse(JSON.parse(resumed.store.get(CHECKPOINT)).state).duel.player_hp,42);
 ready(resumed);send(resumed,{type:"ashes-samurai-win",stalker:false,elite:false,boss:false,hp:99},{skipCheckpoint:true});
 // Wrong/forged result cannot turn the unfinished checkpoint into a victory.
 assert.equal(state(resumed).gold,0);
 fixtureCheckpoint(resumed,{player_hp:42,target_hp:0,won:true,lost:false,ultimate_used:true});
 const terminal=reload(resumed);ready(terminal);
 send(terminal,{type:"ashes-samurai-win",stalker:false,elite:false,boss:false,hp:42,ultimateUsed:true},{skipCheckpoint:true});
 assert.equal(state(terminal).gold,30);assert.equal(state(terminal).visit,null);
 assert.equal(terminal.store.has(CHECKPOINT),false);
 send(terminal,{type:"ashes-samurai-win",stalker:false,elite:false,boss:false,hp:42,ultimateUsed:true},{skipCheckpoint:true});
 assert.equal(state(terminal).gold,30);
 const corrupt=setup();open(corrupt,"north-gate");corrupt.store.set(CHECKPOINT,"{broken");
 assert.equal(state(reload(corrupt)).outcome,"abandoned");
 const stale=setup();open(stale,"north-gate");
 const claimed=reload(stale);
 stale.store.set(initialV4,claimed.store.get(initialV4));
 win(stale,90);
 assert.equal(state(stale).gold,0,"old lease cannot grant reward");
 console.log("PASS: checkpoint restores wounded HP and spent ultimate; terminal replay awards once, corrupt snapshots fail closed, stale lease cannot reward");
}

// Independent presentation state never mutates the canonical campaign save.
const ui=setup();
call(ui,"setCampPane","equipment");assert.equal(ui.value("campPane"),"equipment");
call(ui,"chooseClass","archer");assert.equal(state(ui).weapon,"recurve");
const beforePreview=state(ui);call(ui,"compareItem","longbow");
assert.deepEqual(state(ui),beforePreview);assert.equal(ui.el["#compare-equip"].disabled,true);
assert.deepEqual(json(ui.value('compareStats({...run,weapon:"longbow"}).slice(-6).map(x=>x[1])')),[9,0.34,12,48,14,14]);
assert.deepEqual(json(ui.value('compareStats(run).slice(-6).map(x=>x[1])')),[7,0.24,9,43,14,14]);
call(ui,"setCampPane","talents");assert.equal(ui.value("screen"),"map");
call(ui,"setCampPane","route");open(ui,"north-gate");assert.equal(ui.el["#camp-nav"].hidden,true);
call(ui,"setCampPane","equipment");assert.equal(ui.value("campPane"),"route");
console.log("PASS: camp navigation isolated from campaign, preview never saves, Eirin static weapon numbers match Rust, locked confirmation, combat UI lock");

// New fantasy ranged kits are available at camp start, not a cosmetic stat swap.
for(const [id,expected,qCd,eCd] of [["crossbow",[8.5,.48,17,54,23,23],8.5,10],["arcane-pistol",[4.8,.16,6,34,7,7],5,6.5]]){
 const kit=setup();call(kit,"chooseClass","archer");call(kit,"setCampPane","equipment");call(kit,"selectSlot","weapon");
 const prior=kit.store.get(initialV4);call(kit,"compareItem",id);
 assert.equal(kit.store.get(initialV4),prior);assert.equal(kit.el["#doll-figure"].dataset.weapon,id);assert.equal(kit.el["#compare-equip"].disabled,false);
 kit.el["#compare-equip"].events.click();assert.equal(state(kit).weapon,id);assert.equal(state(reload(kit)).weapon,id);
 assert.deepEqual(json(kit.value('compareStats(run).slice(-6).map(x=>x[1])')),expected);
 const stat=name=>kit.value("compareStats(run).find(x=>x[0]=== "+JSON.stringify(name)+")[1]");
 assert.equal(stat("Откат Q без сбросов, с"),qCd);assert.equal(stat("Откат E без сбросов, с"),eCd);
 assert.equal(kit.value('normalize({...run,fighter:"samurai"}).weapon'),"katana");
 call(kit,"setCampPane","route");open(kit,"north-gate");assert.equal(new URL(baseSrc(kit),origin).searchParams.get("weapon"),id);
}
console.log("PASS: distinct fantasy ranged kits start available, preview is read-only, save/reload and real arena query preserve weapon ID");

// A genuine active technique changes the E kit, can be selected before the
// first battle, and replaces the passive selection without spending points.
for(const [fighter,tech,range,damage,cooldown] of [["samurai","lunar-cleave",4.6,23,9.5],["barbarian","forward-fracture",4.85,23,9],["mage","void-nova",3.8,13,9]]){
 const ui=setup();call(ui,"chooseClass",fighter);call(ui,"setCampPane","talents");
 const buttons=()=>ui.el["#active-skill-choice"].children.at(-1).children.map(c=>c.children.find(b=>b.dataset.skill));
 assert.equal(buttons().length,2);assert.equal(buttons()[0].attributes["aria-pressed"],"true");
 buttons()[1].events.click();assert.equal(state(ui).technique,tech);assert.equal(state(reload(ui)).technique,tech);assert.equal(buttons()[1].attributes["aria-pressed"],"true");
 const stat=name=>ui.value("compareStats(run).find(x=>x[0]=== "+JSON.stringify(name)+")[1]");
 assert.equal(stat("Базовый радиус E, м"),range);assert.equal(stat("Базовый урон E"),damage);assert.equal(stat("Откат E без сбросов, с"),cooldown);
 if(fighter==="mage")assert.equal(stat("Базовая мана E"),32);
 assert.equal(state(ui).talents,0);buttons()[0].events.click();assert.equal(state(ui).technique,null);
 buttons()[1].events.click();call(ui,"setCampPane","route");open(ui,"north-gate");assert.equal(new URL(baseSrc(ui),origin).searchParams.get("technique"),tech);
}
console.log("PASS: actual active E choice UI, replacement, save/reload, class-specific stats and arena URL");
// Archer's ground E replaces only the passive slot, not the independent Q
// or kit. Display every weapon's actual placement range (not projectile Q).
{
 const ui=setup();call(ui,"chooseClass","archer");call(ui,"setCampPane","talents");
 call(ui,"chooseQSkill","moon-thread");call(ui,"chooseTechnique","eagle-eye");
 const buttons=()=>ui.el["#active-skill-choice"].children.at(-1).children.map(c=>c.children.find(b=>b.dataset.skill));
 assert.equal(buttons()[0].attributes["aria-pressed"],"true");
 buttons()[1].events.click();assert.equal(state(ui).technique,"snare-star");assert.equal(state(ui).qSkill,"moon-thread");
 assert.equal(state(ui).talents,0);assert.equal(state(reload(ui)).technique,"snare-star");
 assert.equal(ui.value('newCycle(1,0,run).technique'),"snare-star");
 assert.equal(ui.value('normalize({...run,fighter:"mage"}).technique'),null);
 for(const [weapon,range,base] of [["recurve",7,"Веер стрел"],["longbow",9,"Веер стрел"],["crossbow",8.5,"Кристальный каскад"],["arcane-pistol",4.8,"Арканная россыпь"]]){
  const r='{...run,weapon:'+JSON.stringify(weapon)+'}';
  const stat=name=>ui.value("compareStats("+r+").find(x=>x[0]=== "+JSON.stringify(name)+")[1]");
  assert.equal(stat("Базовый урон E"),32);assert.equal(stat("Базовый радиус E, м"),1.65);assert.equal(stat("Дальность закладки E, м"),range);assert.equal(stat("Откат E без сбросов, с"),9);
  assert.equal(ui.value("baseEName("+r+")"),base);
  assert.equal(ui.value("compareStats("+r+").some(x=>x[0].includes('2-й и 3-й залпы'))"),false);
 }
 buttons()[0].events.click();assert.equal(state(ui).technique,null);assert.equal(state(ui).qSkill,"moon-thread");
 buttons()[1].events.click();call(ui,"setCampPane","route");open(ui,"north-gate");
 const url=new URL(baseSrc(ui),origin);assert.equal(url.searchParams.get("technique"),"snare-star");assert.equal(url.searchParams.get("qSkill"),"moon-thread");
 call(ui,"chooseTechnique","eagle-eye");assert.equal(state(ui).technique,"snare-star");
}
console.log("PASS: Archer locked-ground E choice all kits, no wave stats, passive replacement and independent Q, actual URL");


// Independent Q selection composes with the E technique and carries through
// normalization/NG+, but the normal default omits the optional field.
for(const [fighter,qSkill,eSkill,damage,cd] of [["samurai","moon-crescent","lunar-cleave",27,6.5],["barbarian","ground-smash","forward-fracture",34,6.8]]){
 const ui=setup();call(ui,"chooseClass",fighter);call(ui,"setCampPane","talents");
 const buttons=()=>ui.el["#active-skill-choice"].children[2].children.map(c=>c.children.find(b=>b.dataset.qskill));
 assert.equal(buttons()[0].attributes["aria-pressed"],"true");assert.equal(Object.hasOwn(state(ui),"qSkill"),false);
 buttons()[1].events.click();call(ui,"chooseTechnique",eSkill);
 assert.equal(state(ui).qSkill,qSkill);assert.equal(state(ui).technique,eSkill);assert.equal(state(ui).talents,0);
 const stat=name=>ui.value("compareStats(run).find(x=>x[0]=== "+JSON.stringify(name)+")[1]");
 assert.equal(stat("Базовый урон Q"),damage);assert.equal(stat("Откат Q без сбросов, с"),cd);
 assert.equal(state(reload(ui)).qSkill,qSkill);assert.equal(ui.value('newCycle(1,0,run).qSkill'),qSkill);
 assert.equal(ui.value('normalize({...run,fighter:"mage"}).qSkill'),undefined);
 buttons()[0].events.click();assert.equal(Object.hasOwn(state(ui),"qSkill"),false);assert.equal(state(ui).technique,eSkill);
 buttons()[1].events.click();call(ui,"setCampPane","route");open(ui,"north-gate");
 assert.equal(new URL(baseSrc(ui),origin).searchParams.get("qSkill"),qSkill);assert.equal(new URL(baseSrc(ui),origin).searchParams.get("technique"),eSkill);
 call(ui,"chooseQSkill",null);assert.equal(state(ui).qSkill,qSkill);
}
console.log("PASS: independent Q selection combines with E technique, old defaults unchanged, NG+ carry, actual arena query");
// Ranged alternates share the independent Q selector, but keep the equipped
// weapon and E (including its original name) under the player's control.
for(const [fighter,qSkill,weapon,damage,follow,cd,range,waves] of [
 ["mage","star-charges","staff",18,12,9,7,3],
 ["mage","star-charges","orb",15,10,9,6,3],
 ["archer","moon-thread","recurve",28,24,7.75,6.25,2],
 ["archer","moon-thread","longbow",31,26,7.75,8.25,2],
 ["archer","moon-thread","crossbow",35,30,9.75,7.75,2],
 ["archer","moon-thread","arcane-pistol",22,19,6.25,4.05,2],
]){
 const ui=setup();call(ui,"chooseClass",fighter);call(ui,"setCampPane","talents");
 const buttons=()=>ui.el["#active-skill-choice"].children[2].children.map(c=>c.children.find(b=>b.dataset.qskill));
 assert.equal(buttons()[0].attributes["aria-pressed"],"true");
 buttons()[1].events.click();
 // Read-only comparison candidate, not an actual unlocked inventory grant.
 const profile=ui.value("qProfile({...run,weapon:"+JSON.stringify(weapon)+"})");
 assert.deepEqual(JSON.parse(JSON.stringify(profile)),{damage,follow,cd,range,waves,...(fighter==="mage"?{mana:44}:{})});
 const stat=name=>ui.value("compareStats({...run,weapon:"+JSON.stringify(weapon)+"}).find(x=>x[0]=== "+JSON.stringify(name)+")[1]");
 assert.equal(stat("Базовый урон Q"),damage);assert.equal(stat("Урон Q (каждый следующий импульс)"),follow);
 assert.equal(stat("Откат Q без сбросов, с"),cd);assert.equal(stat("Дальность Q, м"),range);
 assert.equal(stat("Число импульсов Q"),waves);
 if(fighter==="mage"){call(ui,"chooseTechnique","void-nova");assert.equal(stat("Базовая мана Q"),44);}
 assert.equal(state(reload(ui)).qSkill,qSkill);assert.equal(ui.value('newCycle(1,0,run).qSkill'),qSkill);
 assert.equal(ui.value('normalize({...run,fighter:"samurai"}).qSkill'),undefined);
 buttons()[0].events.click();assert.equal(Object.hasOwn(state(ui),"qSkill"),false);
 buttons()[1].events.click();call(ui,"setCampPane","route");open(ui,"north-gate");
 assert.equal(new URL(baseSrc(ui),origin).searchParams.get("qSkill"),qSkill);
 call(ui,"chooseQSkill",null);assert.equal(state(ui).qSkill,qSkill);
}
console.log("PASS: ranged Q choices all six weapon profiles, correct base stats and tradeoffs, save/reload and real URL");


// Skill presentation is concise by default but retains the complete rule.
// The two existing selector buttons are the only state-changing controls.
{
 const icons=new Set();
 for(const fighter of ["samurai","barbarian","archer","mage"]){
  const ui=setup();call(ui,"chooseClass",fighter);call(ui,"setCampPane","talents");
  const panel=ui.el["#active-skill-choice"],before=ui.store.get("ashes-harness-run-v4"),stateBefore=state(ui);
  for(const [key,index,ds] of [["Q",2,"qskill"],["E",5,"skill"]]){
   const cards=panel.children[index].children;assert.equal(cards.length,2);
   for(const [i,card] of cards.entries()){
    const b=card.children[0],detail=card.children[1],icon=b.children[0],copy=b.children[1],brief=copy.children[1];
    assert.equal(b.className,"active-skill-button");assert(b.dataset[ds]);assert.equal(b.attributes["aria-pressed"],String(i===0));
    assert.match(b.attributes["aria-label"],new RegExp("^Навык "+key+":"));assert.equal(b.attributes["aria-describedby"],brief.id);
    assert.equal(icon.dataset.key,key);assert.equal(icon.attributes["aria-hidden"],"true");assert.equal(icon.children[0].textContent,key);assert.match(icon.html,/<svg.*<path d="M/);icons.add(icon.html);
    assert(brief.textContent.length<=100&&brief.textContent.length>0);assert.equal(copy.children[2].textContent,i===0?"✓ Выбран":"Выбрать");
    assert.equal(detail.className,"active-skill-details");assert.equal(detail.children[0].textContent,"Подробно");assert(detail.children[1].textContent.length>=brief.textContent.length||i===0);
    detail.open=true;detail.open=false;assert.equal(ui.store.get("ashes-harness-run-v4"),before);assert.deepEqual(state(ui),stateBefore);
   }
  }
  panel.children[2].children[1].children[0].events.click();const q=state(ui).qSkill;panel.children[5].children[1].children[0].events.click();assert.equal(state(ui).qSkill,q);assert.equal(state(ui).talents,0);
 }
 assert.equal(icons.size,16,"all eight base and eight alternate skill glyphs visibly distinct");
 console.log("PASS: 16 distinct skill glyphs, concise briefs/full rules, accessible key/state labels, read-only details and independent actual choice");
}

// Visual equipment mock DOM and salvage transaction fixtures, not a played
// campaign. The game state and confirmation path are the existing ones.
{
 const key="ashes-harness-run-v4";
 for(const [fighter,base,alt] of [["barbarian","axe","maul"],["mage","staff","orb"],["archer","recurve","longbow"]]){
  const ui=setup([[key,JSON.stringify({campaign:2,path:["north-gate"],fighter})]]);
  call(ui,"setCampPane","equipment");call(ui,"selectSlot","weapon");
  const icons=json(ui.value('equipmentPanel.children[0].children.map(c=>{const b=c.children.find(x=>x.dataset.item);return [b.dataset.item,b.children[0].html]})'));
  const glyph=Object.fromEntries(icons);assert(glyph[base]&&glyph[alt]&&glyph[base]!==glyph[alt]);
  const original=ui.store.get(key);call(ui,"compareItem",alt);assert.equal(ui.el["#doll-figure"].dataset.weapon,alt);assert.equal(ui.store.get(key),original);
  ui.el["#compare-back"].events.click();assert.equal(ui.el["#doll-figure"].dataset.weapon,base);assert.equal(ui.store.get(key),original);
  call(ui,"compareItem",alt);ui.el["#compare-equip"].events.click();assert.equal(state(ui).weapon,alt);assert.equal(state(reload(ui)).weapon,alt);
 }
 const ui=setup([[key,JSON.stringify({campaign:2,path:["north-gate"],inventory:["seal","mirror"],equipped:"seal",dust:0})]]);
 call(ui,"setCampPane","equipment");call(ui,"selectSlot","talisman");ui.el["#rarity-filter"].value="3";call(ui,"renderLoadout");call(ui,"compareItem","mirror");
 const prior=ui.store.get(key);assert.equal(ui.el["#doll-figure"].dataset.charm,"mirror");assert.equal(ui.store.get(key),prior);
 call(ui,"salvage","seal");assert.equal(ui.store.get(key),prior); // currently equipped protected
 call(ui,"salvage","mirror");assert.equal(ui.value("comparison"),null);assert.equal(ui.value("selectedSlot"),"talisman");assert.equal(ui.el["#rarity-filter"].value,"3");
 assert.equal(ui.el["#doll-figure"].dataset.charm,"seal");assert.equal(ui.el["#doll-figure"].dataset.preview,"false");assert.equal(ui.el["#doll-tryon"].hidden,true);
 assert.equal(ui.el["#compare-equip"].disabled,true);assert.equal(ui.el["#loadout-items"].children[0].textContent,"Нет артефактов этого уровня.");
 assert.equal(ui.el["#salvage-choices"].children[0].textContent,"Нет лишних вещей для разбора.");
 assert.deepEqual(state(ui).inventory,["seal"]);assert.equal(state(ui).dust,5);const saved=ui.store.get(key);call(ui,"salvage","mirror");assert.equal(ui.store.get(key),saved);assert.deepEqual(state(reload(ui)),state(ui));
 console.log("PASS: per-weapon glyph identity, unsaved try-on/Back, real equip persistence, removed artifact clears comparison, empty rarity/salvage, protected/double dismantle");
}

// Damage/radius tradeoff mirrors actual Duel::heavy_damage, e_card_damage,
// take_player_contact and forged_leading_damage. Forge only applies to
// leading contact; echo reduces each Eirin wave separately.
{
 const key="ashes-harness-run-v4";
 const archer=setup([[key,JSON.stringify({campaign:2,path:["north-gate"],fighter:"archer",forge:{weapon:{recurve:3,longbow:1}},cards:["echo"]})]]);
 const before=state(archer),saved=archer.store.get(key);
 assert.deepEqual(json(archer.value('compareStats(run).slice(-6).map(x=>x[1])')),[7,0.24,15,49,17,11]);
 assert.deepEqual(json(archer.value('compareStats({...run,weapon:"longbow"}).slice(-6).map(x=>x[1])')),[9,0.34,14,50,13,11]);
 call(archer,"setCampPane","equipment");call(archer,"compareItem","longbow");
 assert.equal(archer.el["#compare-equip"].disabled,false);
 assert.deepEqual(state(archer),before);assert.equal(archer.store.get(key),saved);
 for(const [fighter,base,alt,wantBase,wantAlt,r0,r1] of [
  ["samurai","katana","storm",15,12,3.2,3.8],
  ["barbarian","axe","maul",18,16,3.5,4.1]
 ]){
  const fresh=setup([[key,JSON.stringify({campaign:2,path:["north-gate"],fighter})]]);
  assert.deepEqual(json(fresh.value('compareStats(run).slice(-2).map(x=>x[1])')),[wantBase,r0]);
  assert.deepEqual(json(fresh.value('compareStats({...run,weapon:'+JSON.stringify(alt)+'}).slice(-2).map(x=>x[1])')),[wantAlt,r1]);
  const upgraded=setup([[key,JSON.stringify({campaign:2,path:["north-gate"],fighter,forge:{weapon:{[base]:2,[alt]:1}},cards:["echo"]})]]);
  const snapshot=state(upgraded),serialized=upgraded.store.get(key);
  assert.deepEqual(json(upgraded.value('compareStats(run).slice(-2).map(x=>x[1])')),[wantBase-3+4,r0]);
  assert.deepEqual(json(upgraded.value('compareStats({...run,weapon:'+JSON.stringify(alt)+'}).slice(-2).map(x=>x[1])')),[wantAlt-3+2,r1]);
  call(upgraded,"setCampPane","equipment");call(upgraded,"compareItem",alt);
  assert.equal(upgraded.el["#compare-equip"].disabled,false);
  assert.deepEqual(state(upgraded),snapshot);assert.equal(upgraded.store.get(key),serialized);
 }
 // Both melee classes expose each real X contact, Q, and cooldowns. No
 // temporary riposte, rage, talent, mark or relic charge is assumed.
 for(const [fighter,weapon,x,q,eq] of [["samurai","katana",[16,20,32],31,15],["barbarian","axe",[22,24,38],27,18]]){
  const fresh=setup([[key,JSON.stringify({campaign:2,path:["north-gate"],fighter})]]);
  assert.deepEqual(json(fresh.value('compareStats(run).slice(-6).map(x=>x[1])')),[...x,q,eq,fighter==="samurai"?3.2:3.5]);
  const upgraded=setup([[key,JSON.stringify({campaign:2,path:["north-gate"],fighter,inventory:["fang","ash"],equipped:"fang",hands:"guard",forge:{weapon:{[weapon]:2}},cards:["focus"]})]]);
  const snapshot=state(upgraded),serialized=upgraded.store.get(key);
  // One earned card is allowed by the single reached combat node.
  assert.deepEqual(json(upgraded.value('compareStats(run).slice(-6).map(x=>x[1])')),[...x.map(n=>n+8),q+4,eq+4,fighter==="samurai"?3.2:3.5]);
  assert.deepEqual(json(upgraded.value('compareStats({...run,equipped:"ash",cards:["edge"]}).slice(6,9).map(x=>x[1])')),[8,6.5,1.8]);
  assert.deepEqual(state(upgraded),snapshot);assert.equal(upgraded.store.get(key),serialized);
 }
 for(const [fighter,q,e] of [["samurai",5,8],["barbarian",5,8],["archer",6.5,8],["mage",7,9]]){
  const f=setup([[key,JSON.stringify({campaign:2,path:["north-gate"],fighter})]]);
  assert.deepEqual(json(f.value('compareStats(run).slice(6,9).map(x=>x[1])')),[q,e,1.8]);
  assert.deepEqual(json(f.value('compareStats({...run,equipped:"ash",cards:["edge"]}).slice(6,9).map(x=>x[1])')),[q+3,6.5,1.8]);
 }
 console.log("PASS: melee X/Q and all-class cooldown values, lead/followup Eirin damage, per-weapon forge, echo, radius/damage tradeoffs and nonmutating comparisons");
}

// Presentation feedback accompanies committed results only; bridge fixture
// remains explicitly a route protocol simulation, not actual combat.
{
 const camp=setup();
 assert.equal(camp.el["#app"].dataset.campCue,"");
 open(camp,"north-gate");win(camp,85);
 assert.equal(state(camp).inventory.includes("seal"),true);
 assert.equal(camp.el["#app"].dataset.campCue,"victory");
 assert.equal(camp.selectors[".result-hero"].dataset.rarity,"1");
 assert.doesNotMatch(camp.selectors[".dim"].textContent,/Дубликат/);
 call(camp,"returned");call(camp,"enter","amber-cache");call(camp,"collectChest");
 assert.equal(state(camp).inventory.includes("amber"),true);
 assert.equal(camp.el["#app"].dataset.campCue,"rare");
 assert.equal(camp.selectors[".result-hero"].dataset.rarity,"2");
 assert.doesNotMatch(camp.selectors[".dim"].textContent,/Дубликат/);
 const prior=state(camp);call(camp,"collectChest");assert.deepEqual(state(camp),prior,"reward cannot be replayed");
 assert.equal(reload(camp).el["#app"].dataset.campCue,"","no reward cue on reload");
 call(camp,"returned");call(camp,"equip","amber");assert.equal(camp.el["#app"].dataset.campCue,"equip");
 call(camp,"smith");const noFunds=state(camp);call(camp,"upgrade","weapon");assert.deepEqual(state(camp),noFunds);assert.equal(camp.el["#app"].dataset.campCue,"");
 call(camp,"salvage","seal");assert.equal(camp.el["#app"].dataset.campCue,"dismantle");
 const protectedState=state(camp);call(camp,"salvage","amber");assert.deepEqual(state(camp),protectedState);
}
console.log("PASS: verified reward metadata and rare/equip/dismantle feedback, refused upgrade/protected salvage, reload and duplicate reward safe");

// Seeded supply variation is intentionally independent of the fixed combat graph.
{
 const fresh=setup([]),seed=state(fresh).routeSeed;
 assert.match(seed,/^[a-f0-9]{8}$/);
 assert.equal(state(reload(fresh)).routeSeed,seed,"fresh seed saved once");
 assert.equal(state(setup()).routeSeed,null,"old route has fixed supplies");
 const malformed=setup([[initialV4,JSON.stringify({routeVersion:2,routeSeed:"not-a-seed",campaign:2})]]);
 assert.equal(state(malformed).routeSeed,null);
 const bonuses=new Set(),extraLots=new Set();
 for(let i=0;i<32;i++){
  const routeSeed=i.toString(16).padStart(8,"0");
  const fixture={campaign:2,routeVersion:2,routeSeed,path:["forest-track"],inventory:["fang"],gold:100,dust:10,wounds:20};
  const a=setup([[initialV4,JSON.stringify(fixture)]]);
  const b=json(a.value('cacheBonus(run,"scout-cache")'));
  bonuses.add(b.kind);
  assert.match(a.value('difficulty("scout-cache")'),new RegExp(b.label.replace(/[+]/g,"\\+")));
  assert.deepEqual(json(a.value("nextChoices(run)")),["road-market","scout-cache"]);
  call(a,"enter","scout-cache");assert.match(a.el["#view"].html,/Дополнительный запас/);
  const resumed=reload(a);assert.deepEqual(json(resumed.value('cacheBonus(run,"scout-cache")')),b);
  call(resumed,"collectChest");
  const obtained=state(resumed);
  assert.equal(obtained.gold,110+(b.kind==="gold"?b.amount:0));
  assert.equal(obtained.dust,10+(b.kind==="dust"?b.amount:0));
  assert.equal(obtained.wounds,20-(b.kind==="heal"?b.amount:0));
  assert.deepEqual(obtained.inventory,["fang","scout"]);
  call(resumed,"collectChest");assert.deepEqual(state(resumed),obtained,"no duplicate bonus");
  assert.deepEqual(state(reload(resumed)),obtained);
  const m=setup([[initialV4,JSON.stringify(fixture)]]);
  const stock=json(m.value('shopStock(run,"road-market")'));
  assert.equal(stock.length,3);assert.equal(new Set(stock).size,3);assert(!stock.includes("fang"));extraLots.add(stock.slice().sort().join(","));
  assert.match(m.value('difficulty("road-market")'),/талисманы по 25/);
  call(m,"enter","road-market");const shop=reload(m);
  assert.deepEqual(json(shop.value('shopStock(run,"road-market")')),stock);
  call(shop,"purchase","execution");assert.equal(state(shop).gold,100,"not offered");
  call(shop,"purchase",stock[2]);assert.equal(state(shop).gold,75);
  assert(state(shop).inventory.includes(stock[2]));assert(!state(shop).visit.stock.includes(stock[2]));assert(!json(shop.value('shopStock(run,"road-market")')).includes(stock[2]));
  call(shop,"purchase","seal");assert.equal(state(shop).gold,75,"one purchase remains enforced");
  assert.equal(state(reload(shop)).visit.bought,true);
 }
 assert.equal(bonuses.size,3);assert(extraLots.size>1);
 const old=setup([[initialV4,JSON.stringify({campaign:2,routeVersion:2,path:["forest-track"],gold:30})]]);
 assert.equal(old.value('cacheBonus(run,"scout-cache")'),null);
 assert.deepEqual(json(old.value('shopStock(run,"road-market")')),["seal","amber"]);
 const next=setup([[initialV4,JSON.stringify({...baseWin,routeVersion:1,routeSeed:"76543210"})]]);
 call(next,"advanceCycle");const n=state(next);
 assert.match(n.routeSeed,/^[a-f0-9]{8}$/);assert.notEqual(n.routeSeed,"76543210");
 assert.equal(n.cycle,1);assert.equal(n.gold,0);assert.equal(n.wounds,0);assert.deepEqual(n.cards,[]);
 assert.equal(n.equipped,baseWin.equipped);
 assert.equal(state(reload(next)).routeSeed,n.routeSeed);
 open(next,"north-gate");ready(next,{ng:1});const token=state(next).visit.checkpointToken;fixtureCheckpoint(next,{player_hp:70,target_hp:25,combat_time:7,ultimate_used:false});
 const resume=reload(next);
 assert.equal(state(resume).routeSeed,n.routeSeed);assert.equal(state(resume).visit.checkpointToken,token);
 assert.match(active(resume).src,/&resume=1$/);
 assert.equal(resume.value('enemyHpFor("north-gate",run)'),108);
}
console.log("PASS: 32 seeds span all cache bonuses and rare merchant variants; preview matches actual accrual, no reroll/replay, old fixed saves and NG+/checkpoint preserve contracts");

// Merchant assortment uses actual owned artifacts and existing forge resources.
// Seed/class/depth profiles cannot be rerolled by changing purse/ownership.
{
 const a=setup([]),classes=["samurai","barbarian","archer","mage"],nodes=["road-market","wood-market","black-market","citadel-smith","citadel-supply-rest"];
 const base={campaign:2,routeVersion:2,routeSeed:"deadbeef",fighter:"samurai",cycle:0,inventory:[],gold:100,dust:10};
 for(const id of nodes){
  const variants=new Set();
  for(const fighter of classes)for(let cycle=0;cycle<5;cycle++)for(let seed=0;seed<8;seed++){
   const r={...base,fighter,cycle,routeSeed:seed.toString(16).padStart(8,"0")};
   const stock=call(a,"merchantOffers",r,id),material=stock.find(o=>o.kind==="dust");
   assert(material.amount>=2&&material.price<=30);assert.equal(new Set(stock.map(o=>o.id)).size,stock.length);
   assert(stock.every(o=>o.kind==="dust"||o.price===25||o.price===55));
   assert(!stock.some(o=>["crown","eclipse"].includes(o.id)),"boss rewards stay exclusive");
   assert.deepEqual(json(stock),json(call(a,"merchantOffers",{...r,gold:0},id)));
   const reduced=call(a,"merchantOffers",{...r,inventory:["fang","amber","oath"]},id);assert(!reduced.some(o=>["fang","amber","oath"].includes(o.id)));assert.equal(reduced.filter(o=>o.price===25&&o.kind==="artifact").length,3); // remaining common pool has exactly three
   const sealed={...r,visit:{id,stock:stock.map(o=>o.id)},inventory:[stock[0].id],gold:0,dust:999};
   assert.deepEqual(json(call(a,"merchantOffers",sealed,id)),json(stock.filter(o=>o.id!==stock[0].id&&o.kind!=="dust")));
   if(id==="road-market")assert(!stock.some(o=>o.price===55));else assert.equal(stock.filter(o=>o.price===55).length,1);
   variants.add(stock.map(o=>o.id).join(","));
  }
  assert(variants.size>1,id+" rotates across seed/class/NG");
 }
 assert.equal(new Set(nodes.map(id=>JSON.stringify(call(a,"merchantOffers",base,id)))).size,nodes.length,"merchant profiles are genuinely distinct");
 const road={...base,path:["forest-track"],wounds:20};
 const m=setup([[initialV4,JSON.stringify(road)]]);call(m,"enter","road-market");const stock=json(m.value('merchantOffers(run,"road-market")'));
 const pre=state(m);m.value('globalThis.savedSetter=localStorage.setItem;localStorage.setItem=(k,v)=>{throw Error("quota")}');call(m,"purchase","forge-materials");assert.deepEqual(state(m),pre);m.value('localStorage.setItem=savedSetter');
 call(m,"purchase","forge-materials");const bought=state(m);assert.equal(bought.gold,85);assert.equal(bought.dust,12);assert(bought.visit.bought);assert.deepEqual(bought.inventory,road.inventory);
 const resumed=reload(m);assert.deepEqual(json(resumed.value('merchantOffers(run,"road-market")')),stock.filter(o=>o.kind!=="dust"));call(resumed,"purchase","seal");assert.deepEqual(state(resumed),bought);
 call(resumed,"heal");const healed=state(resumed);assert.equal(healed.gold,70);assert.equal(healed.wounds,0);assert(healed.visit.healed);call(resumed,"heal");assert.deepEqual(state(resumed),healed);
 for(const r of [{...road,gold:14},{...road,dust:998}]){const no=setup([[initialV4,JSON.stringify(r)]]);call(no,"enter","road-market");const before=state(no);call(no,"purchase","forge-materials");assert.deepEqual(state(no),before);}
 const later={...base,path:["north-gate","road-market","marsh-ambush"],inventory:["seal"],equipped:"seal"};
 const late=setup([[initialV4,JSON.stringify(later)]]);call(late,"enter","wood-market");const epic=late.value('merchantOffers(run,"wood-market").find(o=>o.price===55).id');
 assert.match(late.value('difficulty("wood-market")'),/55 монет/);call(late,"purchase",epic);assert.equal(state(late).gold,45);assert(state(late).inventory.includes(epic));assert.equal(state(late).equipped,"seal");
 const broke=setup([[initialV4,JSON.stringify({...later,gold:54})]]);call(broke,"enter","wood-market");const before=state(broke);call(broke,"purchase",epic);assert.deepEqual(state(broke),before);
 const old=setup([[initialV4,JSON.stringify({...road,routeSeed:null})]]);call(old,"enter","road-market");assert.deepEqual(json(old.value('merchantOffers(run,"road-market")')).map(o=>o.id),["seal","amber","forge-materials"]);const legacy=state(old);call(old,"purchase","forge-materials");assert.equal(state(old).gold,legacy.gold-15);assert(state(old).visit.bought);
 // Old active visit migration commits once, preserves existing flags and wallet.
 const oldActive={...road,inventory:["seal","amber"],visit:{id:"road-market",healed:true,bought:false}};
 const migrated=setup([[initialV4,JSON.stringify(oldActive)]]),sealed=state(migrated);assert(sealed.visit.healed&&!sealed.visit.bought);assert.equal(sealed.gold,oldActive.gold);assert(!sealed.visit.stock.includes("seal")&&!sealed.visit.stock.includes("amber"));assert.equal(sealed.visit.stock.length,4);assert.deepEqual(state(reload(migrated)),sealed);
 // Owned items omitted, exactly three missing common slots when enough exist;
 // salvaging an owned item during an open shop cannot add it to sealed stock.
 const current=setup([[initialV4,JSON.stringify({...road,inventory:["seal","fang"]})]]);call(current,"enter","road-market");const ids=state(current).visit.stock;assert.equal(ids.length,4);assert(!ids.includes("seal")&&!ids.includes("fang"));
 call(current,"salvage","seal");assert(!state(current).inventory.includes("seal"));assert.deepEqual(state(current).visit.stock,ids);assert(!json(current.value('merchantOffers(run,"road-market")')).some(o=>o.id==="seal"));
 const pick=ids.find(id=>id!=="forge-materials");call(current,"purchase",pick);assert(!state(current).visit.stock.includes(pick));call(current,"salvage",pick);assert(!json(current.value('merchantOffers(run,"road-market")')).some(o=>o.id===pick));assert.deepEqual(state(reload(current)),state(current));
 const future=call(a,"drawShopStock",{...base,inventory:["fang","amber","scout","ash"]},"road-market");assert(future.includes("seal"));
 const all=call(a,"merchantOffers",{...base,inventory:["seal","fang","amber","scout","ash","execution","mirror","bastion","oath"]},"wood-market");assert.deepEqual(json(all).map(o=>o.id),["forge-materials"]);
 assert.deepEqual(json(call(a,"merchantOffers",{...base,dust:999,inventory:["seal","fang","amber","scout","ash","execution","mirror","bastion","oath"]},"wood-market")),[]);
 console.log("PASS: 800 seeded merchant profiles, class/cycle variation, resource cap/affordability, premium relic purchase, one-purchase and separate heal, legacy stock, stable save/reload");
}

// Eight build guides only preview actual gear/technique/talent identifiers.
// They never grant loot, change route or spend points; test fixtures represent
// an already-earned progression state for each class, not played victories.
{
 const fresh=setup([]);
 const plans=json(fresh.value("buildPlans"));
 assert.equal(Object.keys(plans).length,4);
 for(const fighter of Object.keys(plans)){
  call(fresh,"chooseClass",fighter);
  const original=state(fresh),persisted=fresh.store.get(initialV4);
  assert.equal(plans[fighter].length,2);
  assert.notDeepEqual(plans[fighter][0].kit,plans[fighter][1].kit);
  for(const [index,plan] of plans[fighter].entries()){
   call(fresh,"selectBuild",index);
   assert.deepEqual(state(fresh),original);
   assert.equal(fresh.store.get(initialV4),persisted);
   assert.equal(plan.rotation.length,3);assert(plan.strength.length&&plan.weakness.length);
   for(const kind of ["weapon","armor","head","hands","feet"]){
    assert.equal(fresh.value('allowedClass(run.fighter,equipment['+JSON.stringify(kind)+']['+JSON.stringify(plan.kit[kind])+'])'),true);
   }
   assert.equal(fresh.value('allowedClass(run.fighter,techniques['+JSON.stringify(plan.kit.technique)+'])'),true);
   const ids=new Set();
   for(const node of plan.talents){if(node%2)assert(ids.has(node-1));ids.add(node);}
   assert(plan.talents.length<=10);
   const fixture={campaign:2,routeVersion:2,routeSeed:"12345678",fighter,path:["north-gate","risk-ash-duelist","marsh-ambush","risk-iron-guardian","ruin-elite"],inventory:[plan.kit.equipped],...plan.kit,talents:plan.talents.reduce((mask,node)=>mask|(1<<node),0)};
   const equipped=setup([[initialV4,JSON.stringify(fixture)]]);
   const analysis=json(equipped.value('buildAnalysis(run,buildPlans[run.fighter]['+index+'])'));
   assert.equal(analysis.ready,analysis.total,"canonical normalization accepts every recommended kit");
   assert.equal(analysis.missing,0);assert.equal(analysis.blocked,0);
   assert.equal(state(equipped).equipped,plan.kit.equipped);
  }
  call(fresh,"setCampPane","equipment");call(fresh,"jumpBuild","talents");
  assert.equal(fresh.value("campPane"),"talents");assert.deepEqual(state(fresh),original);
 }
}
console.log("PASS: eight distinct read-only build plans, valid class/slot/technique and talent prerequisites, complete kit normalization, no gear/point/save mutation");
{
 const t=setup();
 const names=json(t.value('Object.keys(artifactMeta).sort()'));
 assert.deepEqual(json(t.value('Object.keys(artifactGlyphs).sort()')),names);
 assert.equal(t.value('new Set(Object.values(artifactGlyphs)).size'),names.length);
 assert.deepEqual(json(t.value('Object.keys(artifactBrief).sort()')),names);
 assert(t.value('Object.values(artifactBrief).every(x=>x.length>0&&x.length<=70)'));
 console.log("PASS: every artifact has a distinct icon and compact effect text");
}

// Detached canonical accounting: a failed parent write must not consume the
// visit, award or delete the durable terminal checkpoint. Retry really awards
// once. Bridge checkpoint fixtures only (not simulated/played combat).
{
 const tx=setup();open(tx,"north-gate");const before=state(tx),record=tx.store.get("ashes-harness-run-v4");
 tx.value('globalThis.savedSetter=localStorage.setItem;localStorage.setItem=(k,v)=>{if(k==="ashes-harness-run-v4")throw Error("quota");return savedSetter(k,v)}');
 win(tx,74,{ultimateUsed:true});
 assert.deepEqual(state(tx),before);assert.equal(tx.store.get("ashes-harness-run-v4"),record);assert.equal(tx.value("screen"),"combat");
 const cp=tx.store.get(CHECKPOINT);assert.equal(JSON.parse(JSON.parse(cp).state).duel.player_hp,74);
 tx.value('localStorage.setItem=savedSetter');
 win(tx,74,{ultimateUsed:true});const after=state(tx);assert.equal(after.visit,null);assert.equal(after.gold,30);assert.equal(after.wounds,26);assert.equal(after.ultimateRest,true);assert(after.inventory.includes("seal"));assert.equal(after.pendingCard,"north-gate");assert.equal(tx.store.has(CHECKPOINT),false);
 win(tx,74,{ultimateUsed:true});assert.deepEqual(state(tx),after);
 const replay=reload(tx);assert.deepEqual(state(replay),after);
 const failF=setup();open(failF,"north-gate");const fBefore=state(failF);
 failF.value('globalThis.savedSetter=localStorage.setItem;localStorage.setItem=(k,v)=>{if(k==="ashes-harness-run-v4")throw Error("quota");return savedSetter(k,v)}');
 send(failF,{type:"ashes-samurai-ultimate",stalker:false,elite:false,boss:false});assert.deepEqual(state(failF),fBefore);
 assert.equal(JSON.parse(JSON.parse(failF.store.get(CHECKPOINT)).state).duel.ultimate_used,true);
 failF.value('localStorage.setItem=savedSetter');win(failF,91,{ultimateUsed:true});assert.equal(state(failF).ultimateRest,true);
 const failLoss=setup();open(failLoss,"north-gate");const lostBefore=state(failLoss);
 failLoss.value('globalThis.savedSetter=localStorage.setItem;localStorage.setItem=(k,v)=>{if(k==="ashes-harness-run-v4")throw Error("quota");return savedSetter(k,v)}');
 send(failLoss,{type:"ashes-samurai-loss",stalker:false,elite:false,boss:false});assert.deepEqual(state(failLoss),lostBefore);assert(failLoss.store.has(CHECKPOINT));
 failLoss.value('localStorage.setItem=savedSetter');send(failLoss,{type:"ashes-samurai-loss",stalker:false,elite:false,boss:false});assert.equal(state(failLoss).outcome,"lost");assert.equal(state(failLoss).gold,0);assert.equal(state(failLoss).path.length,0);assert(!failLoss.store.has(CHECKPOINT));
 console.log("PASS: detached normal win/F/loss save failure retains active visit and checkpoint; retry/reload commits once, no duplicate output");
}
(async()=>{
 const {freezeGroupEntry}=await import('../web-run/group-entry.mjs');const {prepareGroupSettlement}=await import('../web-run/group-settlement.mjs');
 const a=setup(),map={normalize:r=>json(a.value('normalize('+JSON.stringify(r)+')')),nextChoices:r=>json(a.value('nextChoices('+JSON.stringify(r)+')')),hp:r=>a.value('hp('+JSON.stringify(r)+')'),maxHp:r=>a.value('maxHp('+JSON.stringify(r)+')'),rankOf:(r,k)=>a.value('rankOf('+JSON.stringify(r)+','+JSON.stringify(k)+')')};
 // Synthetic future descriptor/decoder fixture with ordinary node authority
 // from actual map. No group activation or commit invoked here.
 const r=map.normalize({...state(a),routeVersion:2,routeSeed:'deadbeef',wounds:12}),id=map.nextChoices(r)[0],route={kind:'ordinary-group',id};
 r.visit={id,hp:map.hp(r),started:false,checkpointToken:'a'.repeat(32),lease:null,ultimateBlocked:false,ultimateUsed:false};
 const entry=freezeGroupEntry(r,r.visit,route,map);assert(entry);r.visit={...r.visit,started:true,lease:'b'.repeat(32),groupEntry:entry};
 const basis=JSON.stringify(r),decoded={kind:'ordinary-group',version:7,visit:r.visit.checkpointToken,lease:r.visit.lease,entry:json(entry),playerHp:64,ultimateUsed:true,enemies:[{id:0,kind:'Guard',hp:0,pose:'Down'},{id:1,kind:'Sweeper',hp:0,pose:'Down'}]};
 const frameSource={},authority={...map,origin,frameSource,configuredCheckpointVersion:7,readPersistedRecord:()=>basis,readValidatedGroupCheckpoint:()=>decoded};
 const event={origin,source:frameSource,data:{type:'ashes-group-terminal',visit:decoded.visit,lease:decoded.lease,outcome:'win',hp:decoded.playerHp,ultimateUsed:true}};
 const plan=prepareGroupSettlement(event,r,route,authority);assert(plan);
 const prepared=call(a,"prepareCombatDraft",r,plan);assert(prepared);assert.equal(prepared.draft.visit,null);assert.equal(prepared.draft.wounds,36);assert.equal(prepared.draft.gold,30);assert.equal(prepared.draft.ultimateRest,true);assert.equal(prepared.draft.pendingCard,id);assert.deepEqual(JSON.stringify(r),basis);
 for(const mod of [{woundDelta:0},{ultimateRest:false},{remainingHp:99},{lease:'c'.repeat(32)},{visit:'c'.repeat(32)},{node:'bad'},{basis:'bad'}])assert.equal(call(a,"prepareCombatDraft",r,{...plan,...mod}),null);
 decoded.enemies[1].hp=1;decoded.enemies[1].pose='Approach';assert.equal(prepareGroupSettlement(event,r,route,authority),null);
 // No real ordinary group route or group checkpoint cleanup exists yet.
 console.log("PASS: future strict group settlement plan feeds same detached canonical accounting; one-dead and changed plan rejected; no reward written");
})().catch(err=>{console.error(err);process.exitCode=1;});
