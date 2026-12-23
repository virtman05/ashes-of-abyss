/* Gated real-input browser acceptance; requires a group-core-only artifact.
 * GROUP_URL=http://127.0.0.1:8260/preview/arena/index.html?group-training&class=samurai&armored
 * No mutable game hooks: telemetry only, genuine keyboard, no injected game state.
 */
'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs');
const {chromium}=require('playwright');
const url=process.env.GROUP_URL||'http://127.0.0.1:8260/preview/arena/index.html?group-training&class=samurai&armored';
const wall=Number(process.env.GROUP_WALL_MS||180000);
const until=async(p,f,ms=wall)=>{const end=Date.now()+ms;while(Date.now()<end){const v=await f();if(v)return v;await p.waitForTimeout(35);}throw Error('armored real-input timeout');};
const last=p=>p.evaluate(()=>window.lastGroup);
const save=p=>p.evaluate(()=>[localStorage.getItem('ashes-harness-run-v4'),localStorage.getItem('ashes-harness-combat-v1')]);
async function initial(p) {
  return until(p,async()=>{const s=await last(p);return s?.modelReady&&s.shieldSocketReady&&s.armoredDev&&s.hp0===124&&s.hp1===112&&s.clock===0&&s.shieldPose==='Guard'&&s;});
}
async function approach(p,range) {
  const held=new Set();
  try{
    return await until(p,async()=>{
      const s=await last(p),dx=s.x0-s.x,dz=s.z0-s.z;
      assert.equal(s.shieldPose,'Guard','approach must reach shield before real guard expiry');
      if(Math.hypot(dx,dz)<=range)return s;
      const keys=new Set();
      if(Math.abs(dx)>0.26)keys.add(dx>0?'KeyD':'KeyA');
      if(Math.abs(dz)>0.26)keys.add(dz>0?'KeyS':'KeyW');
      for(const k of held)if(!keys.has(k)){await p.keyboard.up(k);held.delete(k);}
      for(const k of keys)if(!held.has(k)){await p.keyboard.down(k);held.add(k);}
      return false;
    });
  }finally{for(const k of held)await p.keyboard.up(k);}
}
async function attempt(p,key,event,range) {
  await p.keyboard.down('KeyR');try{await initial(p);}finally{await p.keyboard.up('KeyR');}
  const from=await p.evaluate(()=>window.groups.length);
  await approach(p,range);
  const before=(await last(p)).clock;
  await p.keyboard.down(key);
  try { await until(p,async()=> (await last(p)).clock>=before+0.07,10000); } finally { await p.keyboard.up(key); }
  return until(p,async()=>p.evaluate(({from,event})=>window.groups.slice(from).find(s=>s[event]>0),{from,event}),30000);
}
(async()=>{
  const opts={headless:true};
  if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;opts.executablePath=await C.executablePath();opts.args=C.args;}else if(process.env.CHROMIUM_PATH)opts.executablePath=process.env.CHROMIUM_PATH;
  const browser=await chromium.launch(opts);
  const c=await browser.newContext({viewport:{width:720,height:540}});
  const p=await c.newPage(),errors=[];
  p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
  p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
  try {
    await c.addInitScript(()=>{window.__ashesGroupTelemetry=true;window.groups=[];window.addEventListener('ashes-group-telemetry',e=>{window.lastGroup=e.detail;window.groups.push(e.detail);});});
    await p.goto(url,{waitUntil:'domcontentloaded',timeout:180000});const before=await save(p);const start=await initial(p);
    assert.equal(start.ultimateDev,false);assert.equal(start.ultimateReady,false);
    await p.locator('canvas').focus({timeout:180000});
    const shots=process.env.GROUP_SCREENSHOTS;
    if(shots){fs.mkdirSync(shots,{recursive:true});await p.screenshot({path:shots+'/armored-guard-rig.png',timeout:120000});}
    const x=await attempt(p,'KeyX','shieldBlocks',1.40);
    assert.equal(x.shieldPose,'Guard');assert.equal(x.hit0,0);assert.equal(x.hp0,124);
    assert.equal(x.shieldBreaks,0);
    console.log('actual X blocked',x.clock,x.hp0,x.hit0,x.shieldLeft);
    const e=await attempt(p,'KeyE','shieldBreaks',2.30);
    assert.equal(e.shieldPose,'Open');assert(e.hit0>0);
    assert.equal(124-e.hp0,e.hit0);assert(e.e>0);
    assert.equal(112-e.hp1,e.hit1);
    console.log('actual E guard break',e.clock,e.hit0,e.hit1,e.e,e.shieldLeft);
    if(shots)await p.screenshot({path:shots+'/armored-guard-broken.png',timeout:120000});
    await p.keyboard.press('KeyR');await initial(p);
    assert.deepEqual(await save(p),before);assert.deepEqual(errors,[]);
    console.log('PASS real shield contact and reset, no campaign saves');
  }catch(e){console.error('failure',e.message,JSON.stringify((await p.evaluate(()=>window.groups||[]).catch(()=>[])).slice(-8)),errors);throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
