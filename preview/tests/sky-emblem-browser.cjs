/* True-input actual Archer F presentation, no state freeze/injection or HP
 * mutation. Snapshots bracket real telemetry; screenshots are actual
 * CDP page surfaces, never cached screencast frames. */
'use strict';
const fs=require('node:fs'),assert=require('node:assert/strict');
const {chromium}=require('playwright');
const root=process.env.SKY_URL||'http://127.0.0.1:8297/preview/';
const out=process.env.SKY_OUT||'/tmp/a64-sky-emblem-real';
const wall=Number(process.env.SKY_WALL_MS||180000);
fs.mkdirSync(out,{recursive:true});
(async()=>{
 const options={headless:true};
 if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 const c=await browser.newContext({viewport:{width:960,height:720}});
 await c.addInitScript(()=>{window.__ashesTelemetry=true;window.skySamples=[];window.addEventListener('ashes-combat-telemetry',e=>skySamples.push(e.detail));});
 const p=await c.newPage(),errors=[],logs=[],captures=[],inputs=[],held=new Set();
 const cdp=await c.newCDPSession(p);
 const rows=()=>p.evaluate(()=>window.skySamples),last=()=>p.evaluate(()=>window.skySamples.at(-1));
 const free=s=>s&&['Idle','Walk','Run'].includes(s.playerPose);
 p.on('console',m=>{const t=m.text();logs.push(t);if(/Samurai rig ready|Distinct enemy sculpture|Playing authored clip UltimateRain|Eirin released/.test(t))console.log('engine',t);});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 async function key(k,down){
  if(held.has(k)===down)return;
  const s=await last();await p.keyboard[down?'down':'up'](k);
  if(down)held.add(k);else held.delete(k);inputs.push({t:s?.t,key:k,down});
 }
 async function wait(fn,ms=wall){
  const end=Date.now()+ms;while(Date.now()<end){const s=await last();if(s&&fn(s))return s;await p.waitForTimeout(70);}
  throw Error('timed out '+JSON.stringify(await last()));
 }
 async function waitRigs(){
  const end=Date.now()+wall;
  while(!(logs.some(x=>x.includes('Samurai rig ready: player'))&&logs.some(x=>x.includes('Samurai rig ready: target'))&&logs.some(x=>x.includes('Distinct enemy sculpture: BoneExecutioner')))){
   if(Date.now()>end)throw Error('rig not ready '+logs.slice(-15).join('\n'));await p.waitForTimeout(100);
  }
  await p.locator('canvas').focus({timeout:wall});
 }
 async function begin(){
  logs.length=0;
  await p.goto(new URL('arena/index.html?quality=low&samurai&mini&class=archer',root).href,{waitUntil:'domcontentloaded',timeout:wall});
  await waitRigs();
  // Movement begins real time; no telemetry before actual input.
  await key('KeyD',true);
  try{await wait(s=>s.t>0);}finally{await key('KeyD',false);}
  return await wait(s=>free(s)&&s.playerHp>0);
 }
 async function capture(name){
  const before=await last(),shot=await cdp.send('Page.captureScreenshot',{format:'png',captureBeyondViewport:false,fromSurface:true}),after=await last();
  fs.writeFileSync(out+'/'+name+'.png',Buffer.from(shot.data,'base64'));
  captures.push({name,before,after});console.log('actual surface',name,JSON.stringify({before,after}));
  return {before,after};
 }
 try{
  const initial=await begin();
  await key('KeyF',true);
  let start;try{start=await wait(s=>s.playerPose==='Ultimate(Archer)'||s.playerHp<=0);}finally{await key('KeyF',false);}
  assert(start.playerHp>0&&start.playerPose==='Ultimate(Archer)','legitimate F activation');
  // Capture as soon as the observed authored charge begins, while it runs.
  const charging=await capture('sky-F-charge');
  if(charging.after?.playerPose==='Ultimate(Archer)'&&!charging.after.ultimateBits){
   await wait(s=>s.ultimateBits>0||s.playerPose!=='Ultimate(Archer)');
  }
  const now=await last();
  if(now?.playerPose==='Ultimate(Archer)'&&now.playerHp>0)await capture('sky-F-pulse');
  const end=await wait(s=>s.playerPose!=='Ultimate(Archer)'||s.playerHp<=0);
  const fRows=await rows();
  fs.writeFileSync(out+'/sky-F-telemetry.json',JSON.stringify(fRows,null,2));
  fs.writeFileSync(out+'/sky-F-console.log',logs.join('\n'));
  const pulseRows=fRows.filter((s,i)=>s.ultimateBits!==fRows[i-1]?.ultimateBits);
  console.log('actual F outcome',JSON.stringify({initial,start,end,pulseRows,authoredClip:logs.some(x=>x.includes('Playing authored clip UltimateRain (player)'))}));
  assert(logs.some(x=>x.includes('Playing authored clip UltimateRain (player)')),'actual authored F clip');
  assert.deepEqual(errors,[]);
  if(process.env.SKY_Q==='1'){
   // Separate real practice reload (not mutating HP); prior F results retained.
   const qInitial=await begin();
   await key('KeyQ',true);
   let qStart;try{qStart=await wait(s=>s.playerPose==='Shoot(Pierce)'||s.playerHp<=0);}finally{await key('KeyQ',false);}
   assert(qStart.playerPose==='Shoot(Pierce)'&&qStart.playerHp>0);
   await capture('sky-Q-charge');
   const qEnd=await wait(s=>s.playerPose!=='Shoot(Pierce)'||s.playerHp<=0);
   const qRows=await rows();fs.writeFileSync(out+'/sky-Q-telemetry.json',JSON.stringify(qRows,null,2));fs.writeFileSync(out+'/sky-Q-console.log',logs.join('\n'));
   console.log('actual Q outcome',JSON.stringify({qInitial,qStart,qEnd,releases:qRows.filter(s=>s.released==='Pierce')}));
  }
  fs.writeFileSync(out+'/sky-captures.json',JSON.stringify(captures,null,2));
  fs.writeFileSync(out+'/sky-inputs.json',JSON.stringify(inputs,null,2));
  assert.deepEqual(errors,[]);
  console.log('PASS actual authored input/visual surfaces; inspect emblem/arrow geometry and timestamps separately');
 }catch(e){console.error('failure',e.message,JSON.stringify(await last().catch(()=>null)),errors);await capture('sky-failure').catch(()=>{});throw e;}
 finally{for(const k of [...held])await key(k,false).catch(()=>{});await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
