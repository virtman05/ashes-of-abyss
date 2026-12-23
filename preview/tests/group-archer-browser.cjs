/* Gated artifact only. Real keyboard input and read-only event observations.
   NODE_PATH=... CHROMIUM_SPARTICUZ=1 GROUP_URL=http://127.0.0.1:8260/preview/arena/index.html?group-training&class=archer node tests/group-archer-browser.cjs */
'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs');
const {chromium}=require('playwright');
const url=process.env.GROUP_URL||'http://127.0.0.1:8260/preview/arena/index.html?group-training&class=archer';
const shots=process.env.GROUP_SCREENSHOTS;
const wall=Number(process.env.GROUP_WALL_MS||180000);
async function until(page,check,ms=wall){const end=Date.now()+ms;while(Date.now()<end){let v=await check();if(v)return v;await page.waitForTimeout(70);}throw Error('timed out waiting for real group training state');}
const last=p=>p.evaluate(()=>window.groupLast);
const samples=p=>p.evaluate(()=>window.groupSamples);
const store=p=>p.evaluate(()=>[localStorage.getItem('ashes-harness-run-v4'),localStorage.getItem('ashes-harness-combat-v1')]);
async function shot(p,name){if(shots){fs.mkdirSync(shots,{recursive:true});await p.screenshot({path:shots+'/'+name+'.png'});}}
async function reset(p){
 await p.keyboard.down('KeyR');
 try{await until(p,async()=>{const s=await last(p);return s?.clock===0&&s.hp===90&&s.hp0===96&&s.hp1===112&&s.q===0&&s.e===0&&s.defense===0&&s.flights===0;});}
 finally{await p.keyboard.up('KeyR');}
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
  await page.goto(url);
  assert(await page.evaluate(()=>self===top));const before=await store(page);
  await until(page,async()=>{const s=await last(page);return s?.modelReady&&s.hp===90&&s.hp0===96&&s.hp1===112;});
  await page.locator('canvas').focus();
  await shot(page,'eirin-three-rigs');
  for(const [key,kind,damage] of [['KeyX','Normal',9],['KeyQ','Pierce',43],['KeyE','Volley',14]]){
   const start=await reset(page);
   await pulse(page,key);
   const count=kind==='Volley'?3:1;
   let trace=await until(page,async()=>{
    const a=(await samples(page)).slice(start);
    if(a.some(s=>s.missing))throw Error('actual nock missing');
    const released=a.filter(s=>s.released.endsWith(':'+kind));
    if(released.length>=count && a.at(-1)?.clock>=released.at(-1).clock+0.38)return a;
    return false;
   });
   const releases=trace.filter(v=>v.released.endsWith(':'+kind));
   // Held X queues the next real shot during the initial animation; this is intentional.
   if(kind==='Normal')assert(releases.length>=1&&releases.length<=2);else assert.equal(releases.length,count);
   assert.equal(new Set(releases.map(v=>v.released)).size,releases.length);
   assert(releases.every(v=>Number.isFinite(v.releaseY)&&v.releaseY>0.4&&v.releaseY<2.1&&v.flights>0&&v.rendered===v.flights));
   assert.equal(releases[0].hit0+releases[0].hit1,0,'no instant damage on release');
   assert(trace.some(v=>v.clock>releases[0].clock&&v.impacts>0),'real flight did not contact either foe');
   for(const v of trace.filter(v=>v.impacts>0))assert(v.hit0+v.hit1<=damage*v.impacts,'one damage budget per wave');
   if(kind==='Volley')assert(trace.filter(v=>v.impacts>0).reduce((n,v)=>n+v.impacts,0)<=3);
   if(kind!=='Normal')assert(releases.every(v=>(kind==='Pierce'?v.q:v.e)>0));
   await shot(page,kind+'-after-real-flight');
   console.log(kind,'releases',releases.map(v=>[v.released,v.clock,v.releaseX,v.releaseY,v.releaseZ,v.flights]),'actual impacts',trace.filter(v=>v.impacts).map(v=>[v.clock,v.hit0,v.hit1]),'misses',trace.filter(v=>v.misses).length);
  }
  let start=await reset(page);
  const old=await last(page);await pulse(page,'KeyC',0.10);
  const back=await until(page,async()=>{let s=await last(page);return s?.clock>=0.33?s:false;});
  const distance=Math.hypot(back.x-old.x,back.z-old.z);
  assert(distance>1.8&&distance<=2.11);assert(back.defense>3.4);
  console.log('actual C displacement',distance,back.defense);
  start=await reset(page);
  await page.keyboard.down('KeyX');
  try{
   await until(page,async()=>{let s=await last(page);return s?.pose.startsWith('Shoot')&&s.clock>=0.05;});
   await page.keyboard.down('KeyA');await page.keyboard.down('Space');
   try{
    await until(page,async()=>{let s=await last(page);return s?.pose==='Dodge'&&s.dodge>0;});
    const rolled=await last(page);assert(rolled.stamina<100);
    await shot(page,'held-X-real-roll');console.log('held X permits dodge',rolled.pose,rolled.dodge,rolled.stamina);
   }finally{await page.keyboard.up('Space');await page.keyboard.up('KeyA');}
  }finally{await page.keyboard.up('KeyX');}
  await reset(page);assert.deepEqual(await store(page),before);
  assert.deepEqual(errors,[]);
  console.log('PASS gated Eirin actual input/flight, no campaign exposure/rewards');
 }catch(e){console.error('failure',e.message,JSON.stringify((await samples(page).catch(()=>[])).slice(-8)),errors);throw e;}finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
