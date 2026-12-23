/* Gated artifact only; real embedded child, actual keyboard and parent UI.
 * NODE_PATH=... CHROMIUM_SPARTICUZ=1 GROUP_DEV_URL=http://127.0.0.1:8284/preview/group-campaign-dev/index.html node tests/group-dev-harness-browser.cjs
 * No mutation of game state, storage or terminal messages. Browser is optional
 * evidence; pure transaction tests don't substitute for this played fight.
 */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const url=process.env.GROUP_DEV_URL||'http://127.0.0.1:8284/preview/group-campaign-dev/index.html';
const wall=Number(process.env.GROUP_WALL_MS||240000);
const runKey='ashes-group-campaign-dev-v1';
const until=async(p,f,ms=wall)=>{const end=Date.now()+ms;while(Date.now()<end){const v=await f();if(v)return v;await p.waitForTimeout(70);}throw Error('DEV real encounter timeout');};
const record=p=>p.evaluate(k=>JSON.parse(localStorage.getItem(k)||'null'),runKey);
const main=p=>p.evaluate(()=>[localStorage.getItem('ashes-harness-run-v4'),localStorage.getItem('ashes-harness-combat-v1')]);
const frame=p=>p.frames().find(f=>f.url().includes('group-campaign-dev='));
const last=p=>frame(p)?.evaluate(()=>window.lastGroup).catch(()=>null);
const cp=async(p,r)=>p.evaluate(({token,lease})=>JSON.parse(localStorage.getItem('ashes-group-campaign-dev-cp-v1:'+token+':'+lease)||'null'),r);
const alive=s=>[{i:0,hp:s.hp0,x:s.x0,z:s.z0},{i:1,hp:s.hp1,x:s.x1,z:s.z1}].filter(e=>e.hp>0).map(e=>({...e,d:Math.hypot(e.x-s.x,e.z-s.z)})).sort((a,b)=>a.d-b.d);
async function hold(p,key,condition){await p.keyboard.down(key);try{return await until(p,condition);}finally{await p.keyboard.up(key);}}
const actualFrameFields=s=>[s.hp,s.hp0,s.hp1,s.clock,s.q,s.e,s.dodge,s.x,s.z,s.x0,s.z0,s.x1,s.z1,s.flights,s.active,s.pose];
async function fight(p) {
 const held=new Set();let sawOne=false,lastWarning=-1,warnStart=0,keyReady=0;
 try{
  await p.keyboard.down('KeyX');held.add('KeyX');
  return await until(p,async()=>{
   const r=await record(p),s=await last(p);if(!s)return false;
   if(r.status==='win'){
     assert.equal(r.reward,1);assert.equal(s.hp0,0);assert.equal(s.hp1,0);assert(s.hp>0);
     return {s,sawOne};
   }
   if(r.status!=='active'||s.hp===0)throw Error('actual fight lost or abandoned');
   if((s.hp0===0)!==(s.hp1===0)){sawOne=true;assert.equal(r.reward,0);}
   assert.equal(r.reward,0);
   const target=alive(s)[0];if(!target)return false;
   const ax=(target.x-s.x)/target.d,az=(target.z-s.z)/target.d;
   let dx=0,dz=0;
   if(target.d<4.2){dx=-ax;dz=-az;if(Math.abs(s.x+dx*.5)>6.95||s.z+dz*.5>6.85||s.z+dz*.5< -7.75){dx=az;dz=-ax;}}
   else if(target.d>5){dx=ax;dz=az;}
   const next=new Set(['KeyX']);
   if(Math.abs(dx)>.32)next.add(dx>0?'KeyD':'KeyA');
   if(Math.abs(dz)>.32)next.add(dz>0?'KeyS':'KeyW');
   for(const k of held)if(!next.has(k)){await p.keyboard.up(k);held.delete(k);}
   for(const k of next)if(!held.has(k)){await p.keyboard.down(k);held.add(k);}
   if(s.active!==lastWarning){lastWarning=s.active;warnStart=s.clock;}
   const pose=s.active===0?s.target0:s.target1;
   let skill=null;
   if(s.active>=0&&pose==='Windup'&&s.clock-warnStart>=(s.active===0?.40:.70)&&target.d<2.8&&s.dodge<=0)skill='Space';
   else if(s.clock>=keyReady&&target.d<6){
     if(s.q<=0)skill='KeyQ';else if(s.e<=0)skill='KeyE';
   }
   if(skill){
     const t=s.clock;
     await p.keyboard.down(skill);
     try{await until(p,async()=>{const v=await last(p);return v?.clock>=t+.06||(await record(p)).status!=='active';},10000);}finally{await p.keyboard.up(skill);}
     keyReady=t+.25;
   }
   return false;
  },Number(process.env.GROUP_DEV_FIGHT_MS||600000));
 }finally{for(const k of held)await p.keyboard.up(k).catch(()=>{});}
}
(async()=>{
 const options={headless:true};
 if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options),ctx=await browser.newContext({viewport:{width:820,height:720}});
 const p=await ctx.newPage(),errors=[];
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 try{
  await ctx.addInitScript(()=>{window.__ashesGroupTelemetry=true;window.samples=[];window.addEventListener('ashes-group-telemetry',e=>{window.lastGroup=e.detail;window.samples.push(e.detail);});});
  await p.goto(url,{waitUntil:'domcontentloaded',timeout:180000});
  const before=await main(p);
  await p.locator('#new').click({timeout:180000});
  const start=await until(p,async()=>{const r=await record(p),s=await last(p);return r?.started&&s?.modelReady&&r;});
  await frame(p).locator('canvas').focus({timeout:180000});
  const flight=await hold(p,'KeyQ',async()=>{const s=await last(p);return s?.flights>0&&s.q>0&&s;});
  console.log('actual Q flight before reload',flight.clock,flight.flights,flight.q);
  assert.equal((await record(p)).reward,0);
  // Real reload rotates lease and freezes the exact saved snapshot.
  await p.reload({waitUntil:'domcontentloaded',timeout:180000});
  const restored=await until(p,async()=>{const s=await last(p),r=await record(p);return r?.lease!==start.lease&&r.started&&s?.modelReady&&!(await p.locator('#continue').isDisabled())&&{r,s};});
  const raw=await cp(p,restored.r),core=JSON.parse(raw.state);
  assert.equal(restored.r.token,start.token);assert.equal(raw.lease,restored.r.lease);
  assert.equal(restored.s.clock,Math.fround(core.player.combat_time));assert.equal(restored.s.hp,core.player.player_hp);
  assert.equal(restored.s.hp0,core.enemies[0].hp);assert.equal(restored.s.hp1,core.enemies[1].hp);
  assert(restored.s.clock>0);
  const savedFlights=core.flights.reduce((n,w)=>n+w.arrows.length,0);assert.equal(restored.s.flights,savedFlights);
  console.log("restored actual core",restored.s.clock,restored.s.hp,restored.s.hp0,restored.s.hp1,"flight",savedFlights,"lease rotated",restored.r.lease!==start.lease);
  await p.waitForTimeout(1200);assert.deepEqual(actualFrameFields(await last(p)),actualFrameFields(restored.s));
  await p.locator('#continue').click({timeout:120000});
  await frame(p).locator('canvas').focus({timeout:120000});
  const done=await fight(p);console.log('actual both-dead DEV reward',done.s.hp,done.s.clock,'one-dead observed',done.sawOne);
  const win=await record(p);assert.equal(win.status,'win');assert.equal(win.reward,1);
  assert.equal(await cp(p,win),null);
  await p.reload({waitUntil:'domcontentloaded',timeout:180000});
  await until(p,async()=> (await p.locator('#reward').textContent()).includes('1'));
  assert.deepEqual(await record(p),win,'reload cannot duplicate fixture reward');
  assert.deepEqual(await main(p),before);assert.deepEqual(errors,[]);
  console.log('PASS actual child fight, lease reload/freeze, one-shot DEV reward; production campaign untouched');
 }catch(e){console.error('failure',e.message,JSON.stringify({record:await record(p).catch(()=>null),last:await last(p),errors}));throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
