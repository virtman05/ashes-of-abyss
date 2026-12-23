/* Gated artifact only; no writes to simulation. Real inputs/telemetry.
   NODE_PATH=... CHROMIUM_SPARTICUZ=1 GROUP_URL=http://127.0.0.1:8260/preview/arena/index.html?group-training&class=mage node tests/group-mage-browser.cjs */
'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs');
const {chromium}=require('playwright');
const url=process.env.GROUP_URL||'http://127.0.0.1:8260/preview/arena/index.html?group-training&class=mage';
const shots=process.env.GROUP_SCREENSHOTS;
const wall=Number(process.env.GROUP_WALL_MS||180000);
async function until(page,check,ms=wall){const end=Date.now()+ms;while(Date.now()<end){let v=await check();if(v)return v;await page.waitForTimeout(70);}throw Error('timed out waiting for real Mage state');}
const last=p=>p.evaluate(()=>window.groupLast);
const samples=p=>p.evaluate(()=>window.groupSamples);
const store=p=>p.evaluate(()=>[localStorage.getItem('ashes-harness-run-v4'),localStorage.getItem('ashes-harness-combat-v1')]);
async function shot(p,name){if(shots){fs.mkdirSync(shots,{recursive:true});await p.screenshot({path:shots+'/'+name+'.png'});}}
async function reset(p){
 await p.keyboard.down('KeyR');
 try{await until(p,async()=>{const s=await last(p);return s?.clock===0&&s.hp===85&&s.hp0===96&&s.hp1===112&&s.q===0&&s.e===0&&s.defense===0&&s.flights===0&&s.mana===100;});}finally{await p.keyboard.up('KeyR');}
 // Reset may already have clock=0. Wait for actual rendered frames after R keyup
 // before a just_pressed attack, preventing R and X in the same Bevy update.
 const n=(await samples(p)).length;
 await until(p,async()=>(await samples(p)).length>=n+3,30000);
 return (await samples(p)).length;
}
async function pulse(p,key,sim=0.07){
 const before=(await last(p)).clock;
 await p.keyboard.down(key);
 try{await until(p,async()=>{const s=await last(p);return s?.clock>=before+sim;},20000);}finally{await p.keyboard.up(key);}
}
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 const c=await browser.newContext({viewport:{width:720,height:540}});
 const page=await c.newPage(),errors=[];
 page.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 page.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 try{
  await c.addInitScript(()=>{window.__ashesGroupTelemetry=true;window.groupSamples=[];window.addEventListener('ashes-group-telemetry',e=>{window.groupLast=e.detail;window.groupSamples.push(e.detail);});});
  await page.goto(url);assert(await page.evaluate(()=>self===top));const before=await store(page);
  await until(page,async()=>{const s=await last(page);return s?.modelReady&&s.hp===85&&s.hp0===96&&s.hp1===112&&s.mana===100;});
  await page.locator('canvas').focus();
  assert.equal(await page.locator('#ashes-duel-mana').evaluate(el=>el.value),100);
  await shot(page,'mage-three-rigs');
  for(const [key,kind,damage,cost] of [['KeyX','Normal',13,0],['KeyQ','Pierce',34,30]]){
   const start=await reset(page);
   await pulse(page,key);
   let trace=await until(page,async()=>{
    const a=(await samples(page)).slice(start);
    if(a.some(s=>s.missing))throw Error('actual staff socket missing');
    const released=a.find(s=>s.released.endsWith(':'+kind));
    if(released&&a.at(-1)?.clock>=released.clock+0.65)return a;
    return false;
   });
   const releases=trace.filter(v=>v.released.endsWith(':'+kind));
   assert.equal(releases.length,1);
   const r=releases[0];
   assert(Number.isFinite(r.releaseY)&&r.releaseY>0.15&&r.releaseY<3&&r.flights===1&&r.rendered===1);
   assert.equal(r.hit0+r.hit1,0,'no instant hit on release');
   assert(trace.some(v=>v.clock>r.clock&&v.impacts===1&&v.hit0+v.hit1===damage),'real flight did not contact either foe');
   if(cost){assert(trace.some(v=>v.mana>=100-cost&&v.mana<100-cost+3));assert(r.q>0);}
   else assert.equal(r.mana,100);
   console.log(kind,'release',r.released,r.clock,r.releaseX,r.releaseY,r.releaseZ,'impact',trace.filter(v=>v.impacts).map(v=>[v.clock,v.hit0,v.hit1]),'mana',r.mana);
   await shot(page,kind+'-after-real-flight');
  }
  let start=await reset(page);await pulse(page,'KeyE');
  const area=await until(page,async()=>{const a=(await samples(page)).slice(start);let v=a.find(v=>v.spellContact);return v?{cast:a.find(v=>v.spellActive),impact:v,trace:a}:false;});
  assert(area.cast);assert(area.cast.e>0&&area.cast.mana>=58&&area.cast.mana<61);
  assert.equal(area.impact.spellX,area.cast.spellX);assert.equal(area.impact.spellZ,area.cast.spellZ);
  assert(Math.abs(area.impact.spellRadius-3.2)<0.001);
  assert(area.impact.spellHit0===17&&area.impact.spellHit1===17);
  assert(area.impact.clock>area.cast.clock);
  console.log('locked E real center and contact',area.cast.spellX,area.cast.spellZ,area.impact.clock,area.impact.spellHit0,area.impact.spellHit1,area.impact.mana);
  await shot(page,'locked-E-actual-impact');
  // Walk toward enemies and time actual C ward against Guard windup.
  let blocked=null;
  for(let attempt=0;attempt<3&&!blocked;attempt++){
   start=await reset(page);await page.keyboard.down('KeyW');
   try{
    await until(page,async()=>{let s=await last(page);return s?.active===0&&s.target0==='Windup';},20000);
   }finally{await page.keyboard.up('KeyW');}
   const wind=(await samples(page)).slice(start).find(v=>v.active===0&&v.target0==='Windup');
   try{
    await until(page,async()=>{const s=await last(page);return s?.active===0&&s.target0==='Windup'&&s.clock-wind.clock>=0.39;},20000);
    await pulse(page,'KeyC');
    blocked=await until(page,async()=>{const a=(await samples(page)).slice(start);return a.find(v=>/^0:Block/.test(v.incoming));},15000);
   }catch{}
  }
  assert(blocked);assert.equal(blocked.hp,76);assert(blocked.mana<100&&blocked.defense>4.5);
  console.log('actual ward contact',blocked.incoming,blocked.hp,blocked.mana,blocked.defense);
  await shot(page,'ward-real-partial-hit');
  await reset(page);assert.deepEqual(await store(page),before);assert.deepEqual(errors,[]);
  console.log('PASS gated Mage actual input, projectile/area/ward, no campaign exposure/rewards');
 }catch(e){console.error('failure',e.message,JSON.stringify((await samples(page).catch(()=>[])).slice(-8)),errors);throw e;}finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
