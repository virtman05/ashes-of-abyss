/* Future exact compiled candidate test. Real input and read-only telemetry/logs;
 * no injected animation poses, game state, or save progress. */
'use strict';
const assert=require('node:assert/strict');const {chromium}=require('playwright');
const url=process.env.GAIT_URL||'http://127.0.0.1:8297/preview/arena/index.html?quality=low&samurai&class=archer';
const until=async(p,pred,ms=240000)=>{const end=Date.now()+ms;while(Date.now()<end){let v;try{v=await pred();}catch{}if(v)return v;await p.waitForTimeout(100);}throw Error('timed out waiting for actual game/skin diagnostics');};
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);const c=await browser.newContext({viewport:{width:720,height:540}});const p=await c.newPage(),logs=[],errors=[];
 p.on('console',m=>logs.push(m.text()));p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 const samples=()=>p.evaluate(()=>window.gaitSamples||[]);
 try{
  await c.addInitScript(()=>{window.__ashesTelemetry=true;window.gaitSamples=[];window.addEventListener('ashes-combat-telemetry',e=>window.gaitSamples.push(e.detail));});
  await p.goto(url,{waitUntil:'domcontentloaded',timeout:180000});await p.locator('#ashes-ultimate').waitFor({timeout:180000});await p.locator('canvas').focus({timeout:180000});
  await p.keyboard.down('KeyD');
  try{
   const first=await until(p,async()=>logs.find(s=>s.includes('Player Run distance clock: actual step')));
   const m=first.match(/actual step ([\d.]+) m, clip seek ([\d.]+) s, play speed ([\d.]+)/);assert(m,first);const step=Number(m[1]),seek=Number(m[2]),speed=Number(m[3]);assert(step>0&&step<=.266);assert(Math.abs(seek-step/5.9)<.00025);assert.equal(speed,0);
   const blocked=await until(p,async()=>logs.find(s=>s.includes('Player Run: zero root travel, blending visually to Idle')));
   const trace=await samples();assert(trace.length>3);const run=trace.filter(x=>x.playerPose==='Run');assert(run.length>2);
   assert(Math.max(...run.map(x=>x.px))-Math.min(...run.map(x=>x.px))>2,'actual root moved');
   assert(trace.some((v,i)=>i>0&&v.playerPose==='Run'&&Math.abs(v.px-trace[i-1].px)<1e-5),'real Run state at clamped wall');
   console.log('actual Run clock',first,'actual zero-travel blend',blocked);
   if(process.env.GAIT_SCREENSHOT)await p.screenshot({path:process.env.GAIT_SCREENSHOT,timeout:120000}).catch(e=>console.log('optional screenshot failed:',e.message));
  }finally{await p.keyboard.up('KeyD');}
  // Re-enter actual attack/dodge using the ordinary same controls; this is a
  // regression check only, not a proof of every authored bone contact frame.
  const mark=(await samples()).at(-1).t;await p.keyboard.down('KeyX');
  try{
   await until(p,async()=>(await samples()).find(v=>v.t>mark&&v.released==='Normal'));
   const castAt=(await samples()).at(-1).t;await p.keyboard.down('Space');
   try{await until(p,async()=>(await samples()).find(v=>v.t>castAt&&v.playerPose==='Dodge'));}finally{await p.keyboard.up('Space');}
  }finally{await p.keyboard.up('KeyX');}
  assert.deepEqual(errors,[]);console.log('PASS actual compiled player Run displacement clock, blocked visual Idle, normal release and dodge cancel');
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
