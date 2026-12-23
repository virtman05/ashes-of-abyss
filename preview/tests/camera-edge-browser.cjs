/* True-input camera framing at the distant arena edge. No state/camera injection.
 * A screenshot is observational, not a pixel-based or human quality proof.
 */
'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs');
const {chromium}=require('playwright');
const root=process.env.CAMERA_URL||'http://127.0.0.1:8285/preview/';
const out=process.env.CAMERA_OUT||'/tmp/ashes-camera-edge';
fs.mkdirSync(out,{recursive:true});
(async()=>{
 const options={headless:true};
 if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 const c=await browser.newContext({viewport:{width:720,height:540}});
 await c.addInitScript(()=>{window.__ashesTelemetry=true;window.cameraSamples=[];window.addEventListener('ashes-combat-telemetry',e=>cameraSamples.push(e.detail));});
 const p=await c.newPage(),errors=[],inputs=[];
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 const cdp=await c.newCDPSession(p);
 const rows=()=>p.evaluate(()=>window.cameraSamples),last=async()=>(await rows()).at(-1);
 const until=async(fn,ms=240000)=>{const end=Date.now()+ms;while(Date.now()<end){const s=await last();if(s&&fn(s))return s;await p.waitForTimeout(70);}throw Error('timed out '+JSON.stringify(await last()));};
 async function hold(keys,condition){for(const key of keys){await p.keyboard.down(key);inputs.push({t:(await last())?.t,key,down:true});}
  try{return await until(condition);}finally{for(const key of keys){await p.keyboard.up(key);inputs.push({t:(await last())?.t,key,down:false});}}
 }
 try{
  await p.goto(new URL('arena/index.html?quality=low&samurai&mage&mini&phase=2&class=archer',root).href,{waitUntil:'domcontentloaded',timeout:180000});
  await p.locator('canvas').focus({timeout:180000});
  const side=await hold(['KeyD'],s=>s.t>0&&(s.px>=4.8||s.playerHp===0));
  assert(side.playerHp>0,'alive after side move');
  // Approach the distant wall using real world-facing W. Never teleport.
  const edge=await hold(['KeyW'],s=>s.pz<=-6.7||s.playerHp===0);
  assert(edge.playerHp>0,'alive at edge');
  assert(edge.pz<side.pz-4,'world-facing W still moves toward negative Z');
  const targetInFront=await until(s=>s.playerHp===0||s.ez-s.pz>2.65);
  assert(targetInFront.playerHp>0,'alive with enemy between hero and camera');
  const before=await last();
  const shot=await cdp.send('Page.captureScreenshot',{format:'png',captureBeyondViewport:false,fromSurface:true});
  fs.writeFileSync(out+'/foreground-edge.png',Buffer.from(shot.data,'base64'));
  const after=await last();console.log('real foreground capture before/after',JSON.stringify({before,after}));
  fs.writeFileSync(out+'/telemetry.json',JSON.stringify(await rows()));fs.writeFileSync(out+'/input.json',JSON.stringify(inputs));
  assert.deepEqual(errors,[]);
  console.log('PASS real distant-edge screenshot and fixed world-facing input; inspect captured figure visibility');
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
