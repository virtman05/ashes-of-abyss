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
const packet=(state,l=lease)=>JSON.stringify({token,lease:l,state});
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
  function child(parentPath,query,embedded=true){
    const store=new Map([[api.runKey,JSON.stringify(r)]]);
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
    ['/preview/group-campaign-dev/index.html',q.replace('archer','mage'),true],
    ['/preview/group-campaign-dev/index.html',q,false],
    ['/preview/group-campaign-dev/index.html',q+'&lease='+lease,true],
  ])assert.equal(child(parentPath,params,embedded).context.requested(),false);
  assert.equal(child('/preview/index.html','?group-training&class=archer',false).context.requested(),true);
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
  c.events.get('message')({origin:'http://evil',source:c.parent,data:{type:'ashes-group-dev-start',visit:token,lease}});
  assert.equal(c.context.group_campaign_can_run(),false);
  c.events.get('message')({origin:'http://localhost',source:c.parent,data:{type:'ashes-group-dev-start',visit:token,lease}});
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
  console.log('PASS isolated DEV parent/child bridge, actual Rust win/loss/one-dead fixtures; checkpoint lease rotation, duplicate and stale rejection; no campaign integration');
 }finally{fs.rmSync(tmp,{recursive:true,force:true});}
})().catch(e=>{console.error(e);process.exitCode=1;});
