/* Test-only DEV bridge transaction tests; positive terminals are real Rust
 * native full-health combat fixtures. Browser gameplay acceptance is separate.
 */
'use strict';
const fs=require('node:fs'),path=require('node:path'),os=require('node:os'),vm=require('node:vm');
const assert=require('node:assert/strict');
const {pathToFileURL}=require('node:url');
const here=__dirname,web=path.join(here,'../web-run');
const fixture=name=>fs.readFileSync(path.join(here,'group-parent-fixtures',name+'.json'),'utf8');
const token='1234567890abcdef1234567890abcdef',lease='abcdef0123456789abcdef0123456789',newLease='aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa';
const packet=(state,l=lease,profile='full')=>JSON.stringify({token,lease:l,state,...(profile!=='full'?{entryProfile:profile}:{})});
(async()=>{
 const tmp=fs.mkdtempSync(path.join(os.tmpdir(),'ashes-group-dev-test-'));
 try{
  fs.copyFileSync(path.join(web,'group-dev-state.mjs'),path.join(tmp,'group-dev-state.mjs'));
  const validator=fs.readFileSync(path.join(here,'group-parent-validator.cjs'),'utf8').replace(/^module.exports=\{checkpointSummary,parseGroupPacket,legacyV1\};$/m,'export {checkpointSummary,parseGroupPacket,legacyV1};');
  fs.writeFileSync(path.join(tmp,'validator.mjs'),validator);
  const api=await import(pathToFileURL(path.join(tmp,'group-dev-state.mjs')));
  const r={...api.createEncounter(token,lease),started:true};
  const initial=fixture('initial-Archer'),one=fixture('actual-one-dead'),win=fixture('actual-win'),loss=fixture('actual-archer-idle-loss');
  const message={type:'ashes-group-dev-terminal',visit:token,lease,fighter:'archer',outcome:'win',hp:90};
  assert.equal(api.readSummary(packet(initial),r).outcome,'in-progress');
  assert.equal(api.resultRecord(r,message,packet(one)),null);
  assert(api.readyRecord({...r,started:false},packet(initial)));
  assert.equal(api.readyRecord({...r,started:false},packet(one)),null);
  assert.equal(api.readyRecord({...r,started:false},packet(win)),null);
  const terminal=api.resultRecord(r,message,packet(win));
  assert.equal(terminal.status,'win');assert.equal(terminal.reward,1);
  assert.equal(api.resultRecord(terminal,message,packet(win)),null,'duplicate terminal cannot consume');
  assert.equal(api.resultRecord({...r,started:false},message,packet(win)),null);
  assert.equal(api.resultRecord(r,{...message,hp:89},packet(win)),null);
  assert.equal(api.resultRecord(r,{...message,lease:newLease},packet(win)),null);
  assert.equal(api.resultRecord(r,{...message,outcome:'loss'},packet(win)),null);
  const lost=api.resultRecord(r,{...message,outcome:'loss',hp:0},packet(loss));
  assert.equal(lost.status,'loss');assert.equal(lost.reward,0);
  assert.equal(api.resultRecord(lost,message,packet(win)),null);
  assert.equal(api.rotateRecord(r,newLease,packet('broken')),null);
  const rotated=api.rotateRecord(r,newLease,packet(one));
  assert.equal(rotated.record.lease,newLease);
  assert.equal(JSON.parse(rotated.raw).state,one);
  assert.equal(api.readSummary(rotated.raw,rotated.record).outcome,'in-progress');
  assert.equal(api.resultRecord(rotated.record,message,packet(win)),null,'old lease terminal rejected');
  assert.equal(api.readSummary(packet(win),rotated.record),null,'old lease checkpoint rejected');
  assert.equal(api.resultRecord({...r,status:'abandoned'},message,packet(win)),null);

  // Execute the actual child inline bridge with disposable fake browser
  // transport/storage; it receives real fixtures, no mutable game APIs.
  const source=fs.readFileSync(path.join(here,'../src/samurai/group_scene.rs'),'utf8').split('inline_js = r#"')[1].split('"#)]')[0].replace(/export function/g,'function');
  function child(parentPath,query,embedded=true,record=r){
    const store=new Map([[api.runKey,JSON.stringify(record)]]);
    const messages=[],events=new Map(),docEvents=new Map();
    const parent={location:{origin:'http://localhost',pathname:parentPath},postMessage:(data,origin)=>messages.push({data,origin})};
    const self={},top=embedded?parent:self;
    const context=vm.createContext({URLSearchParams,self,top,parent:embedded?parent:self,
      location:{origin:'http://localhost',search:query},window:{addEventListener:(k,v)=>events.set(k,v)},
      document:{hidden:false,addEventListener:(k,v)=>docEvents.set(k,v)},
      localStorage:{getItem:k=>store.get(k)??null,setItem:(k,v)=>store.set(k,v)},
      performance:{now:()=>1000},Number});
    vm.runInContext(source,context);return {context,store,messages,events,parent};
  }
  const q='?group-campaign-dev&class=archer&visit='+token+'&lease='+lease;
  for(const [parentPath,params,embedded] of [
    ['/preview/index.html',q,true],['/preview/group-campaign-dev/index.html',q+'&run',true],
    ['/preview/group-campaign-dev/index.html',q+'&ultimate',true],
    ['/preview/group-campaign-dev/index.html',q.replace('archer','rogue'),true],
    ['/preview/group-campaign-dev/index.html',q,false],
    ['/preview/group-campaign-dev/index.html',q+'&lease='+lease,true],
  ])assert.equal(child(parentPath,params,embedded).context.requested(),false);
  assert.equal(child('/preview/index.html','?group-training&class=archer',false).context.requested(),true);
  // Fixed configured Longbow cannot enter the embedded DEV or main map,
  // accept arbitrary gear/HP/cycle, or reuse legacy Archer checkpoint slot.
  const longbow='?group-training&class=archer&longbow';
  const bow=child('/preview/index.html',longbow,false);
  assert.equal(bow.context.requested(),true);assert.equal(bow.context.group_longbow_requested(),true);
  assert.equal(bow.context.group_checkpoint_requested(),false);assert.equal(bow.context.group_campaign_requested(),false);
  assert.equal(bow.context.group_checkpoint_write('not-authorized'),false);
  const bowSave=child('/preview/index.html',longbow+'&checkpoint',false);
  bowSave.store.set('ashes-group-training-dev-v1:archer','legacy');
  assert.equal(bowSave.context.group_checkpoint_requested(),true);
  assert.equal(bowSave.context.group_checkpoint_read(),'');
  assert.equal(bowSave.context.group_checkpoint_write('isolated-transport-fixture'),true);
  assert.equal(bowSave.store.get('ashes-group-training-dev-v1:archer-longbow'),'isolated-transport-fixture');
  assert.equal(bowSave.store.get('ashes-group-training-dev-v1:archer'),'legacy');
  assert.equal(bowSave.context.group_checkpoint_read(),'isolated-transport-fixture');
  for(const query of [longbow+'&weapon=recurve',longbow+'&hp=1',longbow+'&gear=seal',longbow+'&ng=2',longbow+'&ultimate',longbow+'&armored',longbow+'&run',longbow+'&longbow',longbow+'&class=mage',longbow.replace('archer','mage'),longbow.replace('&longbow','&longbow=foo'),longbow+'&checkpoint=1']){
    const c=child('/preview/index.html',query,false);assert.equal(c.context.requested(),false);assert.equal(c.context.group_longbow_requested(),false);assert.equal(c.context.group_checkpoint_write('forbidden'),false);
  }
  assert.equal(child('/preview/group-campaign-dev/index.html',longbow,true).context.requested(),false);
  assert.equal(child('/preview/group-campaign-dev/index.html',q+'&longbow',true).context.requested(),false);

  const v7Path='/preview/group-configured-dev/index.html';
  const v7q='?group-configured-dev&class=mage&visit='+token+'&lease='+lease;
  const v7key='ashes-group-configured-dev-v7',v7entry={kind:'ordinary-group',profile:'wounded-mage-f',fighter:'mage',entryHp:66,maxHp:85,cycle:0,ultimateAvailable:true,loadout:'standard-mage'};
  const v7record={version:7,status:'active',token,lease,entry:v7entry,started:true,ultimateUsed:false,reward:0,pendingLease:newLease};
  function bridge(parentPath=v7Path,query=v7q,embedded=true,record=v7record){
    const c=child(parentPath,query,embedded);c.store.set(v7key,JSON.stringify(record));return c.context;
  }
  const v7=bridge();
  assert.equal(v7.group_v7_bridge_allowed(token,lease,''),true);
  assert.equal(v7.group_v7_bridge_allowed(token,lease,newLease),true);
  assert.equal(v7.requested(),true,'exact fixed V7 path selects embedded group renderer');
  assert.equal(v7.group_v7_can_run(),false,'pending lease freezes child');
  for(const [path,q,embedded] of [['/preview/index.html',v7q,true],['/preview/group-campaign-dev/index.html',v7q,true],[v7Path,v7q,false],[v7Path,v7q+'&hp=66',true],[v7Path,v7q+'&ultimate',true],[v7Path,v7q+'&class=mage',true],[v7Path,v7q.replace('class=mage','class=archer'),true],[v7Path,v7q+'&group-configured-dev',true]])assert.equal(bridge(path,q,embedded).group_v7_bridge_allowed(token,lease,''),false);
  for(const record of [{...v7record,version:6},{...v7record,lease:newLease},{...v7record,token:newLease},{...v7record,status:'win'},{...v7record,entry:{...v7entry,entryHp:85}},{...v7record,entry:{...v7entry,ultimateAvailable:false}},{...v7record,entry:{...v7entry,gear:'seal'}},{...v7record,pendingLease:'invalid'}])assert.equal(bridge(v7Path,v7q,true,record).group_v7_bridge_allowed(token,lease,''),false);
  assert.equal(v7.group_v7_bridge_allowed(token,lease,lease),false);
  assert.equal(bridge(v7Path,v7q,true,{...v7record,pendingLease:null}).group_v7_bridge_allowed(token,lease,newLease),false);
  assert.equal(bridge(v7Path,v7q,true,{...v7record,started:false}).group_v7_bridge_allowed(token,lease,newLease),false);

  // Actual V7 child transport only: opaque placeholders below are not valid
  // Rust snapshots; native codec tests independently prove decoded state.
  const v7cp='ashes-group-configured-dev-cp-v7:'+token+':'+lease;
  const pendingChild=child(v7Path,v7q,true);
  pendingChild.store.set(v7key,JSON.stringify(v7record));pendingChild.store.set(v7cp,'old durable packet');
  assert.equal(pendingChild.context.group_v7_read(),'old durable packet');
  assert.equal(pendingChild.context.group_v7_offer('validated normalization',false),true);
  assert.equal(pendingChild.store.get(v7cp),'old durable packet','pending validation never writes');
  assert.equal(pendingChild.context.group_v7_can_run(),false);
  assert.equal(pendingChild.context.group_v7_frame('forbidden frame',0,false),false);
  const activeChild=child(v7Path,v7q,true),active={...v7record,pendingLease:null};
  activeChild.store.set(v7key,JSON.stringify(active));
  assert.equal(activeChild.context.group_v7_offer('opaque initial',false),true);
  assert.equal(activeChild.store.get(v7cp),'opaque initial');
  assert.equal(activeChild.context.group_v7_can_run(),false);
  assert.equal(activeChild.context.group_v7_frame('premature',0,false),false);
  activeChild.events.get('message')({origin:'http://localhost',source:activeChild.parent,data:{type:'ashes-group-v7-start',visit:token,lease:newLease}});
  assert.equal(activeChild.context.group_v7_can_run(),false);
  activeChild.events.get('message')({origin:'http://localhost',source:activeChild.parent,data:{type:'ashes-group-v7-start',visit:token,lease}});
  assert.equal(activeChild.context.group_v7_can_run(),true);
  assert.equal(activeChild.context.group_v7_frame('opaque F spent',0,true),true);
  assert.equal(activeChild.store.get(v7cp),'opaque F spent','F force flush before hint');
  assert.equal(activeChild.messages.at(-1).data.type,'ashes-group-v7-f');
  assert.equal(activeChild.context.group_v7_frame('forged unspent',0,false),false);
  activeChild.store.set(v7key,JSON.stringify({...active,pendingLease:newLease,ultimateUsed:true}));
  assert.equal(activeChild.context.group_v7_can_run(),false);
  activeChild.events.get('pagehide')();
  assert.equal(activeChild.store.get(v7cp),'opaque F spent','pending owner cannot overwrite old packet');
  assert.equal(activeChild.context.group_v7_frame('blocked stale',1,true),false);
  assert.equal(activeChild.messages.filter(m=>m.data.type==='ashes-group-v7-terminal').length,0);
  const frozenPath='/preview/group-configured-descriptor-dev/index.html',frozenQ='?group-configured-descriptor-dev&visit='+token+'&lease='+lease;
  const frozenKey='ashes-group-frozen-descriptor-dev-v7',frozenEntry={visitToken:token,descriptorVersion:1,kind:'ordinary-group',loadout:{fighter:'mage'}};
  const frozenRecord={version:7,status:'active',token,lease,reward:0,started:true,ultimateUsed:false,pendingLease:newLease,entry:frozenEntry};
  function frozenChild(p=frozenPath,q=frozenQ,embedded=true,r=frozenRecord){const c=child(p,q,embedded);c.store.set(frozenKey,JSON.stringify(r));return c.context;}
  const fd=frozenChild();
  assert.equal(fd.requested(),false,'descriptor codec gate must not activate renderer');
  assert.equal(fd.group_frozen_descriptor_read(token,lease,''),JSON.stringify(frozenEntry));
  assert.equal(fd.group_frozen_descriptor_read(token,lease,newLease),JSON.stringify(frozenEntry));
  for(const [p,q,embedded] of [['/preview/index.html',frozenQ,true],['/preview/group-configured-dev/index.html',frozenQ,true],[frozenPath,frozenQ,false],[frozenPath,frozenQ+'&class=mage',true],[frozenPath,frozenQ+'&hp=66',true],[frozenPath,frozenQ+'&weapon=orb',true],[frozenPath,frozenQ+'&visit='+token,true]])assert.equal(frozenChild(p,q,embedded).group_frozen_descriptor_read(token,lease,''),'');
  for(const r of [{...frozenRecord,status:'win'},{...frozenRecord,lease:newLease},{...frozenRecord,entry:{...frozenEntry,visitToken:newLease}},{...frozenRecord,pendingLease:lease},{...frozenRecord,started:false}])assert.equal(frozenChild(frozenPath,frozenQ,true,r).group_frozen_descriptor_read(token,lease,''),'');
  assert.equal(fd.group_frozen_descriptor_read(token,lease,lease),'');
  assert.equal(frozenChild(frozenPath,frozenQ,true,{...frozenRecord,pendingLease:null}).group_frozen_descriptor_read(token,lease,newLease),'');
  const route3Path='/preview/group-route-v3-dev/index.html',route3Q='?group-route-v3-dev&visit='+token+'&lease='+lease;
  const route3Key='ashes-group-route-dev-v3',route3CP=route3Key+':cp:'+token+':'+lease;
  const route3Entry={descriptorVersion:1,kind:'ordinary-group',routeVersion:3,routeSeed:'deadbeef',campaign:2,path:[],node:'north-gate',visitToken:token,cycle:0,entryHp:85,maxHp:85,ultimateAvailable:true,loadout:{fighter:'mage',gear:null,bossRelic:null,rune:null,technique:null,weapon:'staff',armor:'ronin',kit:{head:'plain',hands:'plain',feet:'plain'},talents:0,cards:[],forgeWeapon:0,forgeArmor:0}};
  const route3={routeVersion:3,routeSeed:'deadbeef',campaign:2,path:[],cycle:0,outcome:null,ultimateRest:false,fighter:'mage',equipped:null,bossRelic:null,rune:null,technique:null,weapon:'staff',armor:'ronin',head:'plain',hands:'plain',feet:'plain',talents:0,cards:[],forge:{weapon:{},armor:{}},groupPendingLease:newLease,visit:{id:'north-gate',hp:85,checkpointToken:token,lease,started:true,ultimateBlocked:false,ultimateUsed:false,groupEntry:route3Entry}};
  function routeChild(p=route3Path,q=route3Q,embedded=true,r=route3){const c=child(p,q,embedded);c.store.set(route3Key,JSON.stringify(r));return c;}
  const route=routeChild();
  assert.equal(route.context.requested(),true);assert.equal(route.context.group_route_v3_requested(),true);
  assert.equal(route.context.group_v7_can_run(),false);
  assert.equal(route.context.group_route_v3_descriptor_read(token,lease,newLease),JSON.stringify(route3Entry));
  route.store.set(route3CP,'old raw');assert.equal(route.context.group_v7_read(),'old raw');
  assert.equal(route.context.group_v7_offer('normalized raw',false),true);assert.equal(route.store.get(route3CP),'old raw');
  for(const [p,q,embedded] of [['/preview/index.html',route3Q,true],['/preview/group-configured-dev/index.html',route3Q,true],[route3Path,route3Q,false],[route3Path,route3Q+'&class=mage',true],[route3Path,route3Q+'&hp=85',true]])assert.equal(routeChild(p,q,embedded).context.group_route_v3_requested(),false);
  for(const r of [{...route3,routeVersion:2},{...route3,path:['forest-track']},{...route3,fighter:'archer'},{...route3,weapon:'orb'},{...route3,ultimateRest:true},{...route3,visit:{...route3.visit,lease:newLease}},{...route3,visit:{...route3.visit,groupEntry:{...route3Entry,node:'forest-track'}}},{...route3,groupPendingLease:lease}])assert.equal(routeChild(route3Path,route3Q,true,r).context.group_route_v3_descriptor_read(token,lease,''),'');
  const routeActive=routeChild(route3Path,route3Q,true,{...route3,groupPendingLease:null});
  assert.equal(routeActive.context.group_v7_offer('fresh raw',false),true);assert.equal(routeActive.store.get(route3CP),'fresh raw');
  routeActive.events.get('message')({origin:'http://localhost',source:routeActive.parent,data:{type:'ashes-group-v7-start',visit:token,lease}});
  assert.equal(routeActive.context.group_v7_can_run(),true);
  assert.equal(routeActive.context.group_v7_frame('spent raw',0,true),true);assert.equal(routeActive.store.get(route3CP),'spent raw');
  assert.equal(routeActive.messages.at(-1).data.type,'ashes-group-v7-f');
  const wrongQuery=child('/preview/group-campaign-dev/index.html',q.replace('archer','mage'));
  // Syntax selects the gated renderer so it fails closed without launching
  // a normal arena; persisted Archer cannot be restored as Mage.
  assert.equal(wrongQuery.context.requested(),true);
  assert.equal(wrongQuery.context.group_campaign_read(),'!invalid');
  assert.equal(wrongQuery.context.group_campaign_offer(initial),false);
  assert.equal(wrongQuery.messages.length,0);
  const c=child('/preview/group-campaign-dev/index.html',q);
  assert.equal(c.context.requested(),true);
  c.store.set(api.cpKey(token,lease),packet(one));
  assert.equal(c.context.group_campaign_read(),one);
  c.store.set(api.cpKey(token,lease),packet(''));
  assert.equal(c.context.group_campaign_read(),'!invalid');
  c.store.set(api.cpKey(token,lease),packet(one));
  assert.equal(c.context.group_campaign_can_run(),false);
  assert.equal(c.context.group_campaign_offer(one),true);
  assert.equal(c.messages[0].data.type,'ashes-group-dev-ready');
  c.events.get('message')({origin:'http://evil',source:c.parent,data:{type:'ashes-group-dev-start',visit:token,lease,fighter:'archer'}});
  assert.equal(c.context.group_campaign_can_run(),false);
  c.events.get('message')({origin:'http://localhost',source:c.parent,data:{type:'ashes-group-dev-start',visit:token,lease,fighter:'archer'}});
  assert.equal(c.context.group_campaign_can_run(),true);
  assert.equal(c.context.group_campaign_frame(win,1,90),true);
  assert.equal(JSON.parse(c.store.get(api.cpKey(token,lease))).state,win);
  assert.equal(c.messages.at(-1).data.outcome,'win');
  assert.equal(c.context.group_campaign_frame(win,1,90),true);
  assert.equal(c.messages.filter(m=>m.data.type==='ashes-group-dev-terminal').length,1);
  c.store.set(api.runKey,JSON.stringify(rotated.record));
  c.store.set(api.cpKey(token,newLease),rotated.raw);
  assert.equal(c.context.group_campaign_can_run(),false);
  assert.equal(c.context.group_campaign_frame(win,1,90),false);
  assert.equal(c.store.get(api.cpKey(token,newLease)),rotated.raw);
  // Every standard class has fixed trusted entry HP and actual Rust
  // terminal/one-dead fixtures. No class inferred from a snapshot/message.
  for(const [fighter,Class,hp,oneName,winName,lossName] of [
    ['samurai','Samurai',100,'actual-one-dead-Samurai','actual-win-Samurai','actual-idle-loss'],
    ['barbarian','Barbarian',120,'actual-one-dead-Barbarian','actual-win-Barbarian','actual-idle-loss-Barbarian'],
    ['archer','Archer',90,'actual-one-dead','actual-win','actual-archer-idle-loss'],
    ['mage','Mage',85,'actual-one-dead-Mage','actual-win-Mage','actual-idle-loss-Mage'],
  ]){
    const fresh=api.createEncounter(token,lease,fighter),i=fixture('initial-'+Class),
      partial=fixture(oneName),victory=fixture(winName),defeat=fixture(lossName);
    assert.equal(api.descriptorFor(fighter).entryHp,hp);
    const active=api.readyRecord(fresh,packet(i));
    assert.equal(active.fighter,fighter);assert.equal(active.started,true);
    assert.equal(api.readSummary(packet(i),active).playerHp,hp);
    assert.equal(api.readyRecord(fresh,packet(partial)),null);
    assert.equal(api.readSummary(packet(partial),active).outcome,'in-progress');
    const terminalMessage={type:'ashes-group-dev-terminal',visit:token,lease,fighter,outcome:'win',hp:JSON.parse(victory).player.player_hp};
    assert.equal(api.resultRecord(active,terminalMessage,packet(partial)),null);
    const success=api.resultRecord(active,terminalMessage,packet(victory));
    assert.equal(success.fighter,fighter);assert.equal(success.status,'win');assert.equal(success.reward,1);
    assert.equal(api.resultRecord(success,terminalMessage,packet(victory)),null);
    const failure=api.resultRecord(active,{...terminalMessage,outcome:'loss',hp:0},packet(defeat));
    assert.equal(failure.fighter,fighter);assert.equal(failure.reward,0);assert.equal(failure.status,'loss');
    const rotatedClass=api.rotateRecord(active,newLease,packet(partial));
    assert.equal(rotatedClass.record.fighter,fighter);
    assert.equal(JSON.parse(rotatedClass.raw).state,partial);
    assert.equal(api.resultRecord(rotatedClass.record,terminalMessage,packet(victory)),null);
    const other=fighter==='archer'?'mage':'archer';
    const otherClass=other==='archer'?'Archer':'Mage';
    assert.equal(api.readSummary(packet(fixture('initial-'+otherClass)),active),null);
    assert.equal(api.resultRecord(active,{...terminalMessage,fighter:other},packet(victory)),null);
    assert.equal(api.readyRecord({...fresh,fighter:other},packet(i)),null);
    const cq=q.replace('archer',fighter);
    const c=child('/preview/group-campaign-dev/index.html',cq,true,active);
    c.store.set(api.cpKey(token,lease),packet(partial));
    assert.equal(c.context.requested(),true);
    assert.equal(c.context.group_campaign_read(),partial);
    assert.equal(c.context.group_campaign_offer(partial),true);
    assert.equal(c.messages[0].data.fighter,fighter);
    c.events.get('message')({origin:'http://localhost',source:c.parent,data:{type:'ashes-group-dev-start',visit:token,lease,fighter:other}});
    assert.equal(c.context.group_campaign_can_run(),false);
    c.events.get('message')({origin:'http://localhost',source:c.parent,data:{type:'ashes-group-dev-start',visit:token,lease,fighter}});
    assert.equal(c.context.group_campaign_can_run(),true);
    assert.equal(c.context.group_campaign_frame(victory,1,terminalMessage.hp),true);
    assert.equal(c.messages.at(-1).data.fighter,fighter);
    c.store.set(api.runKey,JSON.stringify({...active,fighter:other}));
    assert.equal(c.context.group_campaign_can_run(),false);
    assert.equal(c.context.group_campaign_frame(victory,1,terminalMessage.hp),false);
  }
  assert.equal(api.createEncounter(token,lease,'rogue'),null);
  assert.equal(api.createEncounter(token,lease,'__proto__'),null);
  assert.equal(api.createEncounter(token,lease,{name:'archer'}),null);
  // Explicit wounded fixture: entry HP is fixed per class, never from raw
  // snapshot/query. Old full records/envelopes remain byte-compatible.
  assert.deepEqual(api.createEncounter(token,lease,'archer','full'),api.createEncounter(token,lease));
  assert.equal(Object.hasOwn(api.createEncounter(token,lease),'entryProfile'),false);
  assert.equal(api.createEncounter(token,lease,'archer','71'),null);
  assert.equal(api.createEncounter(token,lease,'archer',null),null);
  for(const profile of ['wounded','ng2'])for(const [fighter,Class,max] of [['samurai','Samurai',100],['barbarian','Barbarian',120],['archer','Archer',90],['mage','Mage',85]]){
    const hp=profile==='wounded'?max-19:max, fresh=api.createEncounter(token,lease,fighter,profile);
    const init=fixture(profile+'-initial-'+Class),incoming=fixture(profile+'-incoming-'+Class),
      partial=fixture(profile+'-one-dead-'+Class),victory=fixture(profile+'-win-'+Class),defeat=fixture(profile+'-loss-'+Class);
    const pack=s=>packet(s,lease,profile);
    assert.equal(fresh.entryProfile,profile);assert.equal(api.descriptorFor(fighter,profile).entryHp,hp);
    if(profile==='ng2'){
      assert.equal(api.descriptorFor(fighter,profile).cycle,2);
      const forged=JSON.parse(init);forged.enemies[0].hp=96;forged.enemies[1].hp=112;
      assert.equal(api.readyRecord(fresh,pack(JSON.stringify(forged))),null);
      forged.cycle=0;assert.equal(api.readSummary(pack(JSON.stringify(forged)),fresh),null);
      forged.cycle=2;forged.enemies[0].hp=121;assert.equal(api.readSummary(pack(JSON.stringify(forged)),fresh),null);
    }
    const active=api.readyRecord(fresh,pack(init));
    assert.equal(active.fighter,fighter);assert.equal(active.entryProfile,profile);assert.equal(active.started,true);
    assert.equal(api.readSummary(pack(init),active).playerHp,hp);
    const woundedHp=api.readSummary(pack(incoming),active).playerHp;
    assert(woundedHp<hp&&woundedHp>0);
    assert.equal(api.readyRecord(fresh,pack(incoming)),null);
    assert.equal(api.readSummary(pack(partial),active).outcome,'in-progress');
    const remaining=JSON.parse(victory).player.player_hp;
    assert(remaining<=woundedHp&&remaining>0);
    const msg={type:'ashes-group-dev-terminal',visit:token,lease,fighter,entryProfile:profile,outcome:'win',hp:remaining};
    assert.equal(api.resultRecord(active,msg,pack(partial)),null);
    const won=api.resultRecord(active,msg,pack(victory));
    assert.equal(won.status,'win');assert.equal(won.reward,1);assert.equal(won.entryProfile,profile);
    assert.equal(api.resultRecord(won,msg,pack(victory)),null);
    const lost=api.resultRecord(active,{...msg,outcome:'loss',hp:0},pack(defeat));
    assert.equal(lost.status,'loss');assert.equal(lost.reward,0);
    const rotated=api.rotateRecord(active,newLease,pack(incoming));
    assert.equal(rotated.record.entryProfile,profile);assert.equal(rotated.record.fighter,fighter);
    assert.equal(JSON.parse(rotated.raw).entryProfile,profile);assert.equal(JSON.parse(rotated.raw).state,incoming);
    assert.equal(api.resultRecord(rotated.record,msg,pack(victory)),null);
    const full=api.createEncounter(token,lease,fighter);
    assert.equal(api.readyRecord(full,pack(init)),null);
    assert.equal(api.readyRecord(fresh,pack(fixture('initial-'+Class))),null);
    assert.equal(api.readSummary(packet(incoming),active),null,'missing envelope profile cannot restore wounded');
    assert.equal(api.resultRecord(active,{...msg,entryProfile:'full'},pack(victory)),null);
    assert.equal(api.resultRecord(active,{...msg,entryProfile:undefined},pack(victory)),null);
    assert.equal(api.readSummary(pack(incoming),{...active,entryProfile:'full'}),null);
    const healed=JSON.parse(incoming);healed.player.player_hp=hp+1;
    assert.equal(api.readSummary(pack(JSON.stringify(healed)),active),null);
    healed.player.start_hp=hp-1;healed.player.player_hp=hp-1;
    assert.equal(api.readSummary(pack(JSON.stringify(healed)),active),null);
    const cq=q.replace('archer',fighter)+'&entry='+profile;
    const c=child('/preview/group-campaign-dev/index.html',cq,true,active);
    c.store.set(api.cpKey(token,lease),pack(incoming));
    assert.equal(c.context.requested(),true);assert.equal(c.context.group_campaign_entry_hp(),hp);assert.equal(c.context.group_campaign_entry_cycle(),profile==='ng2'?2:0);
    assert.equal(c.context.group_campaign_read(),incoming);
    assert.equal(c.context.group_campaign_offer(incoming),true);
    assert.equal(c.messages[0].data.entryProfile,profile);
    assert.equal(JSON.parse(c.store.get(api.cpKey(token,lease))).entryProfile,profile);
    c.events.get('message')({origin:'http://localhost',source:c.parent,data:{type:'ashes-group-dev-start',visit:token,lease,fighter}});
    assert.equal(c.context.group_campaign_can_run(),false,'missing wounded profile cannot start');
    c.events.get('message')({origin:'http://localhost',source:c.parent,data:{type:'ashes-group-dev-start',visit:token,lease,fighter,entryProfile:profile}});
    assert.equal(c.context.group_campaign_can_run(),true);
    assert.equal(c.context.group_campaign_frame(victory,1,remaining),true);
    assert.equal(c.messages.at(-1).data.entryProfile,profile);
    c.store.set(api.runKey,JSON.stringify({...active,entryProfile:'full'}));
    assert.equal(c.context.group_campaign_can_run(),false);
    assert.equal(c.context.group_campaign_entry_hp(),0);
    assert.equal(c.context.group_campaign_frame(victory,1,remaining),false);
  }
  assert.equal(child('/preview/group-campaign-dev/index.html',q+'&entry=71').context.requested(),false);
  assert.equal(child('/preview/group-campaign-dev/index.html',q+'&entry=ng2&cycle=3').context.requested(),false);
  assert.equal(child('/preview/group-campaign-dev/index.html',q+'&entry=ng2&entry=wounded').context.requested(),false);
  assert.equal(child('/preview/group-campaign-dev/index.html',q+'&entry=ng3').context.requested(),false);
  assert.equal(child('/preview/group-campaign-dev/index.html',q+'&entry=wounded&hp=71').context.requested(),false);
  assert.equal(child('/preview/group-campaign-dev/index.html',q+'&entry=wounded&entry=wounded').context.requested(),false);
  const mismatch=child('/preview/group-campaign-dev/index.html',q+'&entry=wounded',true,r);
  assert.equal(mismatch.context.requested(),true);
  assert.equal(mismatch.context.group_campaign_entry_hp(),0);
  assert.equal(mismatch.context.group_campaign_read(),'!invalid');
  assert.equal(mismatch.context.group_campaign_offer(initial),false);
  console.log('PASS full, fixed wounded and NG+2 standard classes: actual Rust incoming/win/loss/one-dead, class/profile-bound token/lease/Ready/Start/restore/terminal, duplicate/stale/forged HP rejected; no campaign integration');
 }finally{fs.rmSync(tmp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
