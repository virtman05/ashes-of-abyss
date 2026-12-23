/* Exact gated build only. Manual DEV checkpoint, never campaign. This test
 * observes telemetry/localStorage and issues real keyboard/buttons; never
 * writes HP, positions, snapshot JSON or contact flags.
 * GROUP_CP_PROFILE=armored|archer|mage, GROUP_URL=...&checkpoint
 */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const profile=process.env.GROUP_CP_PROFILE||'armored',armored=profile==='armored';
const cls=armored?'samurai':profile;
const url=process.env.GROUP_URL||'http://127.0.0.1:8284/preview/arena/index.html?group-training&class='+cls+(armored?'&armored':'')+'&checkpoint';
const key='ashes-group-training-dev-v1:'+(armored?'armored-samurai':cls);
const wall=Number(process.env.GROUP_WALL_MS||180000);
const until=async(p,f,ms=wall)=>{const end=Date.now()+ms;while(Date.now()<end){const v=await f();if(v)return v;await p.waitForTimeout(35);}throw Error('dev checkpoint timeout');};
const last=p=>p.evaluate(()=>window.lastGroup);
const save=p=>p.evaluate(()=>[localStorage.getItem('ashes-harness-run-v4'),localStorage.getItem('ashes-harness-combat-v1')]);
const slot=p=>p.evaluate(k=>localStorage.getItem(k),key);
const state=p=>p.locator('#group-dev-checkpoint').getAttribute('data-state');
const fields=s=>[s.hp,s.hp0,s.hp1,s.stamina,s.q,s.e,s.dodge,s.clock,s.pose,s.x,s.z,s.x0,s.z0,s.x1,s.z1,s.active,s.target0,s.target1,s.flights,s.mana,s.spellX,s.spellZ,s.spellActive,s.shieldPose,s.shieldLeft];
async function walkShield(p) {
 const held=new Set();try{
  await until(p,async()=>{const s=await last(p),dx=s.x0-s.x,dz=s.z0-s.z;
   assert.equal(s.shieldPose,'Guard');
   if(Math.hypot(dx,dz)<=2.30)return true;
   const keys=new Set();if(Math.abs(dx)>0.26)keys.add(dx>0?'KeyD':'KeyA');if(Math.abs(dz)>0.26)keys.add(dz>0?'KeyS':'KeyW');
   for(const k of held)if(!keys.has(k)){await p.keyboard.up(k);held.delete(k);}
   for(const k of keys)if(!held.has(k)){await p.keyboard.down(k);held.add(k);}
   return false;
  });
 }finally{for(const k of held)await p.keyboard.up(k);}
}
async function press(p,key,condition){await p.keyboard.down(key);try{return await until(p,condition);}finally{await p.keyboard.up(key);}}
(async()=>{
 const opts={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;opts.executablePath=await C.executablePath();opts.args=C.args;}else if(process.env.CHROMIUM_PATH)opts.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(opts),context=await browser.newContext({viewport:{width:720,height:540}});
 const p=await context.newPage(),errors=[];
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 try {
  await context.addInitScript(()=>{window.__ashesGroupTelemetry=true;window.samples=[];window.addEventListener('ashes-group-telemetry',e=>{window.lastGroup=e.detail;window.samples.push(e.detail);});});
  await p.goto(url,{waitUntil:'domcontentloaded',timeout:180000});
  await until(p,async()=>{const s=await last(p);return s?.modelReady&&s.clock===0&&(await state(p))==='1';});
  await p.locator('canvas').focus({timeout:180000});
  const campaign=await save(p);assert.equal(await slot(p),null);
  if(armored) {
   await walkShield(p);
   await press(p,'KeyE',async()=>{const s=await last(p);return s?.shieldPose==='Open'&&s.shieldBreaks>0;});
  }else if(cls==='archer'){
   // Initial separation gives an actual flight, not an instant spawned hit.
   await press(p,'KeyQ',async()=>{const s=await last(p);return s?.flights>0;});
  }else{
   await press(p,'KeyE',async()=>{const s=await last(p);return s?.spellActive&&!s.spellContact;});
  }
  await press(p,'KeyK',async()=> (await state(p))==='2');
  const frozen=await last(p),raw=await slot(p);
  assert(raw,'manual save wrote DEV slot');
  assert.equal(JSON.parse(raw).version,armored?5:4);
  if(armored){assert.equal(frozen.shieldPose,'Open');assert(frozen.shieldLeft>0);assert(frozen.hp0<124);}
  else if(cls==='archer')assert(frozen.flights>0,'must save a real live arrow');
  else assert(frozen.spellActive,'must save locked Mage E');
  await p.waitForTimeout(1200);assert.deepEqual(fields(await last(p)),fields(frozen));
  await p.reload({waitUntil:'domcontentloaded',timeout:180000});
  const restored=await until(p,async()=>{const s=await last(p);return s?.modelReady&&(await state(p))==='2'&&s;});
  assert.deepEqual(fields(restored),fields(frozen));assert.equal(await slot(p),raw);
  if(cls==='archer')await until(p,async()=>{const s=await last(p);return s?.rendered===s?.flights;});
  await p.waitForTimeout(1200);assert.deepEqual(fields(await last(p)),fields(frozen));
  await p.locator('#group-dev-checkpoint-action').click({timeout:120000});
  const progressed=await until(p,async()=>{const s=await last(p);return s?.clock>frozen.clock&&s;});
  if(armored)assert(progressed.shieldLeft<=frozen.shieldLeft);
  if(cls==='archer'){
    const done=await until(p,async()=>{const s=await last(p);return s?.flights===0&&s;});
    const events=await p.evaluate(()=>window.samples.filter(s=>s.impacts>0));
    assert(events.length<=1,'one saved wave cannot contact repeatedly');
    assert(done.hp0<=restored.hp0&&done.hp1<=restored.hp1);
  }
  assert.deepEqual(await save(p),campaign);assert.deepEqual(errors,[]);
  console.log('PASS frozen checkpoint reload and explicit continue',profile,fields(frozen),fields(progressed));
 }catch(e){console.error(e.message,JSON.stringify((await p.evaluate(()=>window.samples||[]).catch(()=>[])).slice(-10)),errors);throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
