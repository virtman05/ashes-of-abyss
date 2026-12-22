const assert=require("node:assert/strict"),vm=require("node:vm"),fs=require("node:fs"),path=require("node:path");
const src=fs.readFileSync(path.join(__dirname,"../web-run/index.html"),"utf8").match(/<script>([\s\S]*)<\/script>/)[1];
const origin="https://test.invalid";
const V1="ashes-harness-run-v1",V2="ashes-harness-run-v2",V3="ashes-harness-run-v3";
const json=x=>JSON.parse(JSON.stringify(x));
function setup(initial=[],protocol="https:"){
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
  localStorage:{getItem:k=>storage.get(k)??null,setItem:(k,v)=>storage.set(k,v)}
 });
 vm.runInContext(src,ctx);
 const value=x=>vm.runInContext(x,ctx);
 return {value,store:storage,el:mounted,selectors,publish:e=>listeners.message(e)};
}
const state=a=>json(a.value("run"));
const call=(a,name,...args)=>a.value(name+"("+args.map(JSON.stringify).join(",")+")");
const active=a=>a.value("frame");
const send=(a,data,options={})=>a.publish({origin,source:active(a)?.contentWindow,data,...options});
const win=(a,hp,attrs={})=>send(a,{type:"ashes-samurai-win",stalker:false,elite:false,boss:false,hp,...attrs});
const button=(root,text)=>{
 if(root.textContent===text)return root;
 for(const child of root.children??[]){const result=button(child,text);if(result)return result;}
};
const reload=a=>setup(a.store);
const ready=(a,attrs={},opts={})=>send(a,{type:"ashes-samurai-ready",stalker:false,elite:false,boss:false,...attrs},opts);
const open=(a,id)=>{
 call(a,"enter",id);
 if(!active(a))return;
 const query=active(a).src;
 ready(a,{stalker:query.includes("&stalker"),elite:query.includes("&elite"),boss:query.includes("&boss")});
};
const visibleChoices=a=>a.el["#view"].children[0].children.map(x=>x.dataset.node);

const fresh=setup();
assert.deepEqual(visibleChoices(fresh),["north-gate","forest-track","ash-grove"]);
const graph=json(fresh.value("paths")),layers=json(fresh.value("layers")),stops=json(fresh.value("stops"));
const visit=(ids,current)=>current==="rot-king"?(assert.equal(ids.length,6),[ids]):graph[current].flatMap(next=>visit([...ids,next],next));
const routes=visit([],"start");
assert(routes.length>=6);
assert.equal(new Set(routes.map(r=>r.join(","))).size,routes.length);
assert.deepEqual(new Set(routes.flat()),new Set(Object.keys(stops)));
for(const r of routes)r.forEach((id,i)=>assert(layers[i].includes(id),id+" in wrong layer"));
assert.match(fresh.el["#view"].html,/доступные переходы/);
assert.match(fresh.el["#view"].html,/#eac085/);
open(fresh,"ruin-elite");assert.equal(active(fresh),null);
open(fresh,"north-gate");
assert.equal(active(fresh).src,"arena/index.html?quality=low&samurai&run&hp=100");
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
assert.match(active(a).src,/&stalker&run&hp=120&gear=seal&technique=riposte$/);
win(a,80,{stalker:true});assert.equal(state(a).gold,45);
assert.equal(a.value("hp(run)"),80);
assert.deepEqual(state(a).inventory,["seal","fang"]);
call(a,"map");assert.deepEqual(visibleChoices(a),["wood-market","final-cache"]);
open(a,"wood-market");call(a,"purchase","scout");assert.equal(state(a).gold,20);
call(a,"purchase","fang");assert.equal(state(a).gold,20);
a=reload(a);assert.equal(state(a).visit.bought,true);
call(a,"heal");assert.equal(a.value("hp(run)"),115);assert.equal(state(a).gold,5);
call(a,"leaveShop");assert.deepEqual(visibleChoices(a),["ruin-elite"]);
open(a,"ruin-elite");assert.match(active(a).src,/&samurai&elite&run&hp=115&gear=seal&technique=riposte$/);
win(a,73);
assert.equal(state(a).outcome,null);
win(a,73,{elite:true});assert.equal(state(a).outcome,null);assert.equal(state(a).gold,35);
assert.equal(state(a).path.length,5);assert.equal(a.value("hp(run)"),98);
call(a,"map");assert.deepEqual(visibleChoices(a),["rot-king"]);
open(a,"rot-king");assert.match(active(a).src,/&elite&boss&run&hp=98/);
win(a,66,{elite:true});assert.equal(state(a).outcome,null);
win(a,66,{elite:true,boss:true});assert.equal(state(a).outcome,"won");assert.equal(state(a).gold,65);
assert.equal(state(a).path.length,6);assert.equal(a.value("screen"),"finish");
assert.equal(reload(a).value("screen"),"finish");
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
assert.equal(state(chest).gold,80);assert.deepEqual(state(chest).inventory,["fang","scout","seal"]);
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
assert.equal(state(reload(recovered)).outcome,"abandoned");
win(recovered,60,{elite:true,boss:true});win(recovered,60,{elite:true,boss:true});
assert.equal(state(recovered).outcome,"won");assert.equal(state(recovered).gold,105);
const beforeReady=setup();
call(beforeReady,"enter","north-gate");call(beforeReady,"confirmAbandon");
assert.equal(state(beforeReady).outcome,null);assert.equal(state(beforeReady).visit,null);
const oldRunning=setup([[initialV4,JSON.stringify({...JSON.parse(kingCheckpoint),visit:{id:"rot-king",hp:86}})]]);
assert.equal(state(oldRunning).outcome,"abandoned","legacy in-flight saves stay conservative");
console.log("PASS: readiness handshake blocks premature results; loading failure/reload preserves 5/6; stale ready ignored, post-ready reload abandons, victory once.");
const interrupted=setup();
open(interrupted,"forest-track");
assert.equal(state(reload(interrupted)).outcome,"abandoned");
assert.equal(state(interrupted).gold,0);
const manual=setup();
open(manual,"north-gate");
call(manual,"confirmAbandon");
button(manual.el["#view"],"Завершить забег без награды").events.click();
assert.equal(state(manual).outcome,"abandoned");assert.equal(state(manual).gold,0);
const tutorial=setup();
call(tutorial,"training");assert.equal(active(tutorial).src,"arena/index.html?quality=low");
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
assert.match(active(build).src,/&gear=amber&technique=follow-through&weapon=storm&armor=guard$/);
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
assert.equal(doll.value("selectedSlot"),"talisman");
console.log("PASS: visual equipment slots filter choices, reflect equip/remove and saved loadout");

const baseWin={path:["forest-track","scout-cache","old-bridge","final-cache","ruin-elite","rot-king"],inventory:["amber","seal"],equipped:"seal",weapon:"storm",armor:"guard",technique:"follow-through",wounds:55,gold:100};
let ng=setup([[initialV4,JSON.stringify(baseWin)]]);
assert.equal(state(ng).best,0);assert.equal(state(ng).outcome,"won");
call(ng,"advanceCycle");assert.equal(state(ng).cycle,1);assert.equal(state(ng).best,0);assert.deepEqual(state(ng).path,[]);assert.equal(state(ng).gold,0);assert.equal(ng.value("hp(run)"),120);
assert.equal(state(ng).weapon,"storm");assert.equal(state(ng).armor,"guard");assert.equal(state(ng).technique,"follow-through");
ng=reload(ng);assert.equal(state(ng).weapon,"storm");assert.equal(state(ng).armor,"guard");assert.equal(state(ng).cycle,1);
call(ng,"advanceCycle");assert.equal(state(ng).cycle,1);
call(ng,"enter","north-gate");assert.match(active(ng).src,/&ng=1$/);
ready(ng);assert.equal(state(ng).visit.started,false,"wrong NG handshake ignored");
ready(ng,{ng:1});assert.equal(state(ng).visit.started,true);
win(ng,90);assert.equal(state(ng).gold,0,"wrong cycle win ignored");
win(ng,90,{ng:1});assert.equal(state(ng).gold,30);call(ng,"map");call(ng,"enter","road-market");call(ng,"leaveShop");call(ng,"enter","marsh-ambush");ready(ng,{ng:1,stalker:true});win(ng,80,{ng:1,stalker:true});assert(state(ng).inventory.includes("fang"));
call(ng,"map");call(ng,"enter","final-cache");call(ng,"collectChest");call(ng,"map");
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
open(buildsReload,"old-bridge");assert.match(active(buildsReload).src,/&technique=crimson-mark&weapon=storm&armor=guard$/);
call(buildsReload,"chooseTechnique","wind-step");assert.equal(state(buildsReload).technique,"crimson-mark");
console.log("PASS: new techniques, visible synergies, persistence and combat lock.");

const shieldRun=setup([[initialV4,JSON.stringify({path:["forest-track","scout-cache"],inventory:["scout"],wounds:20,gold:40})]]);
call(shieldRun,"enter","shield-watch");assert.match(active(shieldRun).src,/&shield&run/);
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
call(mage,"enter","ash-grove");assert.match(active(mage).src,/&mage&run/);
ready(mage);assert.equal(state(mage).visit.started,false);
ready(mage,{mage:true});assert.equal(state(mage).visit.started,true);
win(mage,80,{shield:true});assert.equal(state(mage).gold,0);
win(mage,80,{mage:true});assert.deepEqual(state(mage).path,["ash-grove"]);assert(state(mage).inventory.includes("scout"));
call(mage,"map");assert.deepEqual(visibleChoices(mage),["amber-cache","scout-cache"]);
console.log("PASS: new mage path and context-specific results");
