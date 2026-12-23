/* Actual inline JS child transport executed in VM, explicit stub for typed
 * Rust admission and physical snapshot. No renderer/actual Rust claim. */
'use strict';const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),path=require('node:path');
const web=fs.readFileSync(path.join(__dirname,'../src/samurai/web.rs'),'utf8'),code=web.slice(web.indexOf('let down = 0'),web.indexOf('const AUDIO_PREF')).replace(/export function/g,'function')+'\nfunction syncMusic(){}';
const origin='https://test.invalid',t='a'.repeat(32),l='b'.repeat(32),l2='c'.repeat(32),key='ashes-group-route-dev-v3',cp=key+':duel-cp:'+t+':'+l,main='ashes-harness-run-v4',mainCP='ashes-harness-combat-v1';
let count=0;const eq=(a,b)=>{assert.deepEqual(a,b);count++;},yes=x=>{assert(x);count++;},no=x=>{assert(!x);count++;};
const entry={descriptorVersion:1,kind:'duel-v1',routeVersion:3,routeSeed:'deadbeef',campaign:2,path:['north-gate','road-market'],node:'shield-watch',visitToken:t,cycle:0,entryHp:71,maxHp:90,ultimateAvailable:true,loadout:{fighter:'archer',gear:'amber',bossRelic:null,rune:'frost',technique:'arrow-chain',weapon:'longbow',armor:'ronin',kit:{head:'plain',hands:'plain',feet:'plain'},talents:3,cards:['edge'],forgeWeapon:2,forgeArmor:0}};
function record(lease=l,started=false,pending=null,used=false){return {routeVersion:3,routeSeed:'deadbeef',campaign:2,path:['north-gate','road-market'],cycle:0,outcome:null,fighter:'archer',equipped:'amber',bossRelic:null,rune:'frost',technique:'arrow-chain',weapon:'longbow',armor:'ronin',head:'plain',hands:'plain',feet:'plain',talents:3,cards:['edge'],forge:{weapon:{longbow:2},armor:{}},ultimateRest:used,groupPendingLease:null,duelPendingLease:pending,visit:{id:'shield-watch',checkpointToken:t,lease,started,hp:71,ultimateBlocked:false,ultimateUsed:used,duelEntry:entry}};}
function state(used=false,won=false){return JSON.stringify({version:1,duel:{ultimate_used:used,won,lost:false,player_hp:71}});}
function setup(query,records,parentPath='/preview/group-route-v3-dev/index.html'){
 const reads=[],writes=[],posts=[],events={},parent={location:{origin,pathname:parentPath,reload(){}},postMessage:(d,o)=>posts.push({d,o})};
 const canvas={focus(){}},nodes=new Map();const ctx=vm.createContext({URLSearchParams,self:{},top:parent,parent,location:{origin,search:'?'+query},performance:{now:()=>1000},requestAnimationFrame:f=>f(),window:{addEventListener:(k,f)=>(events[k]??=[]).push(f)},document:{hidden:false,querySelector:()=>canvas,addEventListener(){},getElementById:k=>nodes.get(k)||null,body:{append:x=>nodes.set(x.id,x)},createElement:()=>({style:{},setAttribute(){},replaceChildren(){}})},localStorage:{getItem:k=>{reads.push(k);return records.get(k)??null;},setItem:(k,v)=>{writes.push(k);records.set(k,v);}}});vm.runInContext(code,ctx);
 const value=x=>vm.runInContext(x,ctx);return {value,records,reads,writes,posts,parent,emit:(k,d)=>{for(const f of events[k]||[])f(d);}};
}
const query='route-v3-duel=&visit='+t+'&lease='+l,records=new Map([[key,JSON.stringify(record())],[main,'main bytes'],[mainCP,'main cp bytes']]);const a=setup(query,records);
no(a.value('is_samurai()'));no(a.value('is_campaign()'));yes(a.value('route_v3_duel_bootstrap()'));
// In real engine, Rust FrozenDuelBridge exact parse is mandatory before this
// private import is called. Here explicitly simulate its enable call.
yes(a.value('route_v3_duel_enable(route_v3_duel_bootstrap())'));yes(a.value('is_samurai()'));yes(a.value('is_campaign()'));eq(a.value('duel_class()'),'archer');eq(a.value('duel_weapon()'),'longbow');eq(a.value('duel_hp()'),'71');eq(a.value('duel_piece("forgeWeapon")'),'2');eq(a.value('duel_piece("rune")'),'frost');eq(a.value('duel_cards()'),'edge');yes(a.value('is_shield()'));yes(a.value('is_mini()'));no(a.value('is_boss()'));no(a.value('duel_checkpoint_resume()'));
yes(a.value('duel_checkpoint_write('+JSON.stringify(state())+',true)'));eq(JSON.parse(records.get(cp)).kind,'duel-v1-dev');eq(JSON.parse(records.get(cp)).state,state());eq(records.get(main),'main bytes');eq(records.get(mainCP),'main cp bytes');
a.value('ui={};duel_entry_ready()');eq(a.posts.at(-1).d.type,'ashes-v3-duel-ready');no(a.value('duel_checkpoint_can_run()'));
a.emit('message',{origin,source:a.parent,data:{type:'ashes-v3-duel-start',visit:t,lease:l}});no(a.value('duel_checkpoint_can_run()'));// parent not yet durable started
records.set(key,JSON.stringify(record(l,true)));a.emit('message',{origin,source:a.parent,data:{type:'ashes-v3-duel-start',visit:t,lease:l}});yes(a.value('duel_checkpoint_can_run()'));
const postCount=a.posts.length;a.value('duel_ultimate_used()');eq(a.posts.length,postCount);yes(a.value('duel_checkpoint_write('+JSON.stringify(state(true))+',true)'));eq(a.posts.at(-1).d.type,'ashes-v3-duel-f');eq(JSON.parse(JSON.parse(records.get(cp)).state).duel.ultimate_used,true);
records.set(key,JSON.stringify(record(l,true,null,true)));const terminalState=state(true,true);yes(a.value('duel_checkpoint_write('+JSON.stringify(terminalState)+',true)'));a.value('duel_result(true,71,true)');eq(a.posts.at(-1).d.type,'ashes-v3-duel-terminal');eq(JSON.parse(records.get(cp)).state,terminalState);eq(records.get(main),'main bytes');eq(records.get(mainCP),'main cp bytes');yes(a.reads.every(k=>k!==main&&k!==mainCP));
// Proposed rotation child must be frozen and never write old packet, even
// checkpoint::initialize's canonical write-at-end path or stale pagehide.
records.set(key,JSON.stringify(record(l,true,l2,true)));const probe=setup(query,records);yes(probe.value('route_v3_duel_enable(route_v3_duel_bootstrap())'));yes(probe.value('duel_checkpoint_resume()'));eq(probe.value('duel_checkpoint_read()'),terminalState);const oldRaw=records.get(cp);yes(probe.value('duel_checkpoint_write('+JSON.stringify(state(true))+',true)'));eq(records.get(cp),oldRaw);eq(probe.writes.length,0);probe.value('ui={};duel_entry_ready()');eq(probe.posts.at(-1).d.type,'ashes-v3-duel-ready');probe.emit('message',{origin,source:probe.parent,data:{type:'ashes-v3-duel-start',visit:t,lease:l}});no(probe.value('duel_checkpoint_can_run()'));probe.emit('pagehide',{});eq(records.get(cp),oldRaw);
// Rebound wrapper may serialize entry keys in different order. Actual state
// bytes exact, current lease changed; route pause is parent-only.
const rebound={...JSON.parse(oldRaw),lease:l2,entry:Object.fromEntries(Object.entries(entry).reverse())};const cp2=key+':duel-cp:'+t+':'+l2;records.set(cp2,JSON.stringify(rebound));records.set(key,JSON.stringify(record(l2,true,null,true)));
const restored=setup(query.replace(l,l2),records);yes(restored.value('route_v3_duel_enable(route_v3_duel_bootstrap())'));eq(restored.value('duel_checkpoint_read()'),terminalState);restored.value('duel_checkpoint_pause()');no(restored.value('duel_checkpoint_can_run()'));restored.value('ui={};duel_entry_ready()');restored.emit('message',{origin,source:restored.parent,data:{type:'ashes-v3-duel-start',visit:t,lease:l2}});yes(restored.value('duel_checkpoint_can_run()'));
// Wrong parent/extra query never fall through to ordinary even with &samurai&run.
for(const q of [query+'&samurai&run',query+'&hp=99',query+'&visit='+t]){const bad=setup(q,records);no(bad.value('route_v3_duel_bootstrap()'));no(bad.value('is_samurai()'));no(bad.value('is_campaign()'));eq(bad.writes.length,0);}
const wrong=setup(query.replace(l,l2),records,'/preview/');no(wrong.value('route_v3_duel_bootstrap()'));no(wrong.value('is_samurai()'));eq(wrong.writes.length,0);
// The later canonical supply-watch has ordinary Guard flags, not Bastion.
const later=record();later.path=['north-gate','road-market','shield-watch','wood-market'];
later.visit.id='supply-watch';later.visit.duelEntry={...entry,node:'supply-watch',path:later.path};
const laterRecords=new Map([[key,JSON.stringify(later)],[main,'main bytes']]);
const guard=setup(query,laterRecords);yes(guard.value('route_v3_duel_bootstrap()'));yes(guard.value('route_v3_duel_enable(route_v3_duel_bootstrap())'));no(guard.value('is_shield()'));no(guard.value('is_mini()'));no(guard.value('is_boss()'));no(guard.value('is_elite()'));
yes(guard.value('duel_checkpoint_write('+JSON.stringify(state())+',true)'));eq(JSON.parse(laterRecords.get(cp)).entry.node,'supply-watch');eq(laterRecords.get(main),'main bytes');
for(const change of [
 r=>r.visit.duelEntry.node='shield-watch',
 r=>r.path=r.visit.duelEntry.path=['north-gate','road-market','shield-watch','ash-altar'],
 r=>r.path=r.visit.duelEntry.path=['north-gate','road-market'],
 r=>r.visit.id='ruin-elite',
]){
 const bad=JSON.parse(JSON.stringify(later));change(bad);
 const probe=setup(query,new Map([[key,JSON.stringify(bad)]]));no(probe.value('route_v3_duel_bootstrap()'));no(probe.value('is_samurai()'));eq(probe.writes.length,0);
}
// Existing normal mode still writes only original normal checkpoint shape.
const normalRecords=new Map([[main,JSON.stringify({visit:{checkpointToken:t,lease:l}})],[key,'V3 bytes']]);const normal=setup('samurai&run&visit='+t+'&lease='+l,normalRecords,'/preview/');yes(normal.value('is_samurai()'));yes(normal.value('is_campaign()'));yes(normal.value('duel_checkpoint_write('+JSON.stringify(state())+',true)'));eq(JSON.parse(normalRecords.get(mainCP)),{token:t,state:state()});eq(normalRecords.get(key),'V3 bytes');
console.log('PASS',count,'assertions actual inline JS V3 ordinary child transport with typed-admission/physical fixture; no real WASM renderer');
