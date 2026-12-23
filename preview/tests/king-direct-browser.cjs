/* Direct supported phase-III practice, real inputs and read-only event observations.
 * No runs, checkpoints, rewards or game state injection. */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const url=process.env.KING_URL||'http://127.0.0.1:8273/preview/';
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);const c=await browser.newContext({viewport:{width:480,height:360}});
 await c.addInitScript(()=>{window.__ashesTelemetry=true;window.samples=[];window.addEventListener('ashes-combat-telemetry',e=>window.samples.push(e.detail));});
 const p=await c.newPage(),errors=[];p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e))});
 const rows=()=>p.evaluate(()=>window.samples);
 const wait=async(fn,ms=200000)=>{const end=Date.now()+ms;while(Date.now()<end){const v=fn(await rows());if(v)return v;await p.waitForTimeout(100)}throw Error('timed out '+JSON.stringify((await rows()).slice(-3)));};
 try{
  await p.goto(new URL('arena/index.html?quality=low&samurai&elite&boss&phase=3&class=archer',url).href,{waitUntil:'domcontentloaded',timeout:180000});
  await p.locator('canvas').focus({timeout:180000});await p.keyboard.down('KeyD');
  try{await wait(a=>a.find(v=>v.phase===3&&v.t>0));}finally{await p.keyboard.up('KeyD');}
  const warning=await wait(a=>a.find(v=>v.phase===3&&v.enemyPose==='MeteorRain'));
  const opened=await wait(a=>a.find(v=>v.t>warning.t&&v.enemyPose==='Open'));
  const hint=await p.locator('#ashes-duel-status').textContent({timeout:180000});
  const end=await wait(a=>a.find(v=>v.t>opened.t&&v.enemyPose!=='Open'));
  assert(end.t-opened.t>=2.40,'actual core exposed at least the advertised window');
  assert(opened.playerHp>0);assert.deepEqual(errors,[]);
  console.log('actual phase III warning, open, duration',warning.t,opened.t,end.t-opened.t,'HP',opened.playerHp,'HUD',hint);
  console.log('PASS direct phase III real practice without campaign effects');
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
