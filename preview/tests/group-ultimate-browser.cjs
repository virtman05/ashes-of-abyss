/* Explicit gated DEV group ultimate acceptance. Never use public arena.
 * GROUP_CLASS=samurai|barbarian|archer|mage NODE_PATH=... CHROMIUM_SPARTICUZ=1
 * GROUP_URL=http://127.0.0.1:8260/preview/arena/index.html?group-training&class=samurai&ultimate
 * node tests/group-ultimate-browser.cjs
 * No state injection; all combat/movement is real input and observations.
 */
'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs');
const {chromium}=require('playwright');
const cls=process.env.GROUP_CLASS||'samurai';
const spec={samurai:{hp:100,pulses:[.42,.73,1.04],base:[42,52,75],approach:3.1},barbarian:{hp:120,pulses:[.86],base:[172],approach:3.7},archer:{hp:90,pulses:[.79,1.12,1.45,1.78],base:[40,40,40,65]},mage:{hp:85,pulses:[.78,1.34],base:[35,140]}}[cls];
assert(spec,'known class');
const url=process.env.GROUP_URL||'http://127.0.0.1:8260/preview/arena/index.html?group-training&class='+cls+'&ultimate';
const shots=process.env.GROUP_SCREENSHOTS;
const wall=Number(process.env.GROUP_WALL_MS||180000);
async function until(page,check,ms=wall){const end=Date.now()+ms;while(Date.now()<end){let v=await check();if(v)return v;await page.waitForTimeout(70);}throw Error('timed out waiting for real group F state');}
const last=p=>p.evaluate(()=>window.groupLast);
const samples=p=>p.evaluate(()=>window.groupSamples);
const store=p=>p.evaluate(()=>[localStorage.getItem('ashes-harness-run-v4'),localStorage.getItem('ashes-harness-combat-v1')]);
async function shot(p,name){if(shots){fs.mkdirSync(shots,{recursive:true});await p.screenshot({path:shots+'/'+cls+'-'+name+'.png'});}}
async function reset(p){
 await p.keyboard.down('KeyR');
 try{await until(p,async()=>{const s=await last(p);return s?.clock===0&&s.hp===spec.hp&&s.hp0===96&&s.hp1===112&&s.ultimateReady&&!s.ultimateUsed;});}finally{await p.keyboard.up('KeyR');}
 const n=(await samples(p)).length;await until(p,async()=>(await samples(p)).length>=n+3,30000);
 return (await samples(p)).length;
}
async function pulse(p,key,sim=0.07){
 const before=(await last(p)).clock;
 await p.keyboard.down(key);
 try{await until(p,async()=>{const s=await last(p);return s?.clock>=before+sim||s?.hp0===0&&s?.hp1===0||s?.hp===0;},30000);}finally{await p.keyboard.up(key);}
}
const distance=s=>[Math.hypot(s.x-s.x0,s.z-s.z0),Math.hypot(s.x-s.x1,s.z-s.z1)];
async function approach(p,reach,both=true){
 await p.keyboard.down('KeyW');
 try{return await until(p,async()=>{const s=await last(p);return s?.hp===0?false:s&&(both?Math.max(...distance(s)):Math.min(...distance(s)))<=reach?s:false;});}
 finally{await p.keyboard.up('KeyW');}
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
  await page.goto(url,{waitUntil:'domcontentloaded',timeout:180000});assert(await page.evaluate(()=>self===top));const before=await store(page);
  await until(page,async()=>{const s=await last(page);return s?.modelReady&&s.hp===spec.hp&&s.hp0===96&&s.hp1===112&&s.ultimateDev&&s.ultimateReady;});
  await page.locator('canvas').focus({timeout:180000});
  assert(await page.locator('#ashes-ultimate').isVisible());
  assert.equal(await page.locator('#ashes-ultimate .ultimate-state').textContent(),'Готова');
  await shot(page,'F-ready');
  // Exercise an ordinary X first, then genuine training restart.
  let start=await reset(page);
  if(spec.approach)await approach(page,1.58,false);
  await pulse(page,'KeyX');
  const normal=await until(page,async()=>{let a=(await samples(page)).slice(start);return a.find(v=>v.hit0+v.hit1>0);});
  assert.equal(normal.pulseBits,0);assert(normal.ultimateReady&&!normal.ultimateUsed);
  console.log(cls,'ordinary X real contact',normal.hit0,normal.hit1);
  // F test starts at full independently restored target HP, no state writes.
  start=await reset(page);
  if(spec.approach)await approach(page,spec.approach);
  const initial=await last(page);assert(initial.ultimateReady);
  await pulse(page,'KeyF');
  let committed=await until(page,async()=>{const a=(await samples(page)).slice(start);return a.find(v=>v.ultimateUsed&&v.pose.startsWith('Ultimate'));});
  assert(!committed.ultimateReady&&committed.pulseBits===0&&committed.hp0===96&&committed.hp1===112);
  // Snapshot accepted at actual start; no damage before due pulse, stable ranged center.
  const final=await until(page,async()=>{const s=await last(page);if(!s)return false;return (s.hp===0||s.hp0===0&&s.hp1===0||s.ultimateUsed&&!s.pose.startsWith('Ultimate'))?s:false;});
  const trace=(await samples(page)).slice(start),frames=trace.filter(v=>v.pulseBits);
  assert(frames.length>0,'F never produced real pulse');
  let seen=0,total0=0,total1=0;
  for(const frame of frames){
   assert.equal(seen&frame.pulseBits,0,'pulse cannot replay');seen|=frame.pulseBits;
   for(let i=0;i<spec.pulses.length;i++)if(frame.pulseBits&(1<<i))assert(frame.ultimateElapsed>=spec.pulses[i]-.002||frame.hp0===0&&frame.hp1===0);
   assert.equal(frame.hit0,frame.pulseHit0);assert.equal(frame.hit1,frame.pulseHit1);
   total0+=frame.pulseHit0;total1+=frame.pulseHit1;
  }
  assert(total0>0&&total1>0,'actual F must contact both living enemies in this route');
  assert.equal(96-final.hp0,total0);assert.equal(112-final.hp1,total1);
  assert(trace.every(v=>v.pulseBits!==0||v.pulseHit0===0&&v.pulseHit1===0));
  if(!spec.approach)assert(trace.filter(v=>v.ultimateUsed).every(v=>v.ultimateX===committed.ultimateX&&v.ultimateZ===committed.ultimateZ),'locked ground center must never follow foes');
  console.log(cls,'actual F pulses',frames.map(v=>[v.clock,v.pulseBits,v.pulseHit0,v.pulseHit1]),'remaining',final.hp0,final.hp1,'charge',final.ultimateReady,final.ultimateUsed);
  await shot(page,'F-actual-result');
  // Spent charge cannot activate again, even if training won.
  const beforeRetry=(await samples(page)).length;await page.keyboard.press('KeyF');await until(page,async()=>(await samples(page)).length>=beforeRetry+3,30000);
  assert((await last(page)).ultimateUsed&&!(await last(page)).ultimateReady);
  await reset(page);assert((await last(page)).ultimateReady);assert.equal(await page.locator('#ashes-ultimate .ultimate-state').textContent(),'Готова');
  // Optional actual interruption, strongly timed Guard hit during slow Barb F.
  if(cls==='barbarian'&&process.env.GROUP_INTERRUPT==='1'){
   start=await reset(page);
   await page.keyboard.down('KeyW');
   let warning;
   try{warning=await until(page,async()=>{const v=await last(page);return v?.active===0&&v.target0==='Windup'?v:false;});}finally{await page.keyboard.up('KeyW');}
   await until(page,async()=>{const v=await last(page);return v?.active===0&&v.target0==='Windup'&&v.clock-warning.clock>=.15;});
   await pulse(page,'KeyF',.05);
   const harmed=await until(page,async()=>{const a=(await samples(page)).slice(start);return a.find(v=>v.ultimateUsed&&/^0:Hurt/.test(v.incoming));});
   assert(harmed.hp<spec.hp&&harmed.pulseBits===0&&harmed.ultimateUsed&&!harmed.ultimateReady);
   assert(harmed.pose==='Hit'||harmed.pose==='Down');
   console.log(cls,'real F interrupted by Guard, charge remains spent',harmed.hp,harmed.incoming);
   await shot(page,'F-interrupted');
  }
  await reset(page);assert.deepEqual(await store(page),before);assert.deepEqual(errors,[]);
  console.log('PASS explicit DEV '+cls+' ultimate real geometry and charge; no campaign mutation');
 }catch(e){console.error('failure',e.message,JSON.stringify((await samples(page).catch(()=>[])).slice(-8)),errors);throw e;}finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
