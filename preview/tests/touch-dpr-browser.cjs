/* Actual direct normal duel after movement input, DPR3 backing resolution
 * measurements. Browser emulation only, not hardware performance. */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const url=process.env.TOUCH_ARENA_URL||'http://127.0.0.1:8285/preview/';
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 try{
 for(const [w,h] of [[360,800],[800,360]]){
  const c=await browser.newContext({viewport:{width:w,height:h},isMobile:true,hasTouch:true,deviceScaleFactor:3});
  await c.addInitScript(()=>{window.__ashesTelemetry=true;window.touchSamples=[];window.addEventListener('ashes-combat-telemetry',e=>window.touchSamples.push(e.detail));});
  const p=await c.newPage();await p.goto(new URL('arena/index.html?quality=low&samurai&class=archer',url).href);
  await p.locator('#ashes-duel-joystick').waitFor({timeout:180000});
  const measure=()=>p.evaluate(()=>{const canvas=document.querySelector('canvas'),r=canvas.getBoundingClientRect();return {dpr:devicePixelRatio,css:[r.width,r.height],buffer:[canvas.width,canvas.height],frames:window.touchSamples.length};});
  const before=await measure();
  const cdp=await c.newCDPSession(p),r=await p.locator('#ashes-duel-joystick').boundingBox();
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:r.x+r.width/2+30,y:r.y+r.height/2,id:1}]});
  await p.waitForFunction(()=>window.touchSamples.length>=10,{timeout:180000});
  await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
  const after=await measure();
  assert.equal(after.dpr,3);assert(after.frames>=10);
  assert.deepEqual(before.css,[w,h]);assert.deepEqual(after.css,[w,h]);
  console.log('actual rendered DPR3 measurement',w,h,JSON.stringify({before,after}));
  await c.close();
 }
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
