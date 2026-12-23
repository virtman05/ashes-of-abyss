'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const fs=require('node:fs');const dpr=Number(process.env.DPR||'3'),out=process.env.DPR_OUT||'/tmp/ashes-dpr-hud';fs.mkdirSync(out,{recursive:true});
const url=process.env.DPR_URL||'http://127.0.0.1:8297/preview/arena/index.html?quality=low&samurai&class=archer';
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 try{
 const c=await browser.newContext({viewport:{width:360,height:800},isMobile:true,hasTouch:true,deviceScaleFactor:dpr});
 await c.addInitScript(()=>{
  window.__ashesTelemetry=true;window.samples=[];
  window.addEventListener('ashes-combat-telemetry',e=>samples.push(e.detail));
  const original=HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext=function(...args){
   const ctx=original.apply(this,args);if(ctx&&args[0]==='webgl2')window.__actualGL=ctx;return ctx;
  };
 });
 const p=await c.newPage(),errors=[],scales=[];p.on('console',m=>{const match=m.text().match(/Mobile HUD CSS scale ([\d.]+), buffer (\d+)x(\d+), backend ([\d.]+)/);if(match)scales.push({scale:Number(match[1]),buffer:[Number(match[2]),Number(match[3])],backend:Number(match[4])});});p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 await p.goto(url);
 await p.locator('#ashes-duel-joystick').waitFor({timeout:240000});
 const measure=()=>p.evaluate(()=>{
  const canvas=document.querySelector('canvas'),r=canvas.getBoundingClientRect(),gl=window.__actualGL;
  const boxes=[...document.querySelectorAll('#ashes-duel-status,#ashes-effects summary,#ashes-duel-joystick,#ashes-duel-actions button,#ashes-duel-sound,#ashes-ultimate')].map(e=>{const r=e.getBoundingClientRect();return [e.id||e.dataset.action||e.tagName,r.x,r.y,r.width,r.height];});
  return {dpr:devicePixelRatio,css:[r.width,r.height],buffer:[canvas.width,canvas.height],gl:gl?[gl.drawingBufferWidth,gl.drawingBufferHeight]:null,frames:samples.length,viewport:[innerWidth,innerHeight],boxes,latest:samples.at(-1)?.t};
 });
 const cdp=await c.newCDPSession(p),r=await p.locator('#ashes-duel-joystick').boundingBox();
 const before=await measure();await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:r.x+r.width/2+30,y:r.y+r.height/2,id:1}]});
 await p.waitForFunction(()=>samples.length>=10,{timeout:240000});await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
 const portrait=await measure();console.log('PORTRAIT',JSON.stringify({before,portrait}));
 assert.equal(portrait.dpr,dpr);assert.deepEqual(portrait.css,[360,800]);
 try{await p.screenshot({path:out+'/portrait-dpr'+dpr+'.png',timeout:45000,scale:'css'});}catch(e){console.log('optional portrait screenshot',e.message);}
 const frameBefore=(await measure()).frames;
 await p.setViewportSize({width:800,height:360});
 await p.waitForFunction(n=>{const c=document.querySelector('canvas'),r=c.getBoundingClientRect();return r.width===800&&r.height===360&&samples.length>=n+10&&c.width>c.height;},frameBefore,{timeout:240000});
 const landscape=await measure();console.log('LANDSCAPE',JSON.stringify(landscape));assert.equal(landscape.dpr,dpr);assert.deepEqual(landscape.css,[800,360]);
 const r2=await p.locator('#ashes-duel-joystick').boundingBox();await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:r2.x+r2.width/2-30,y:r2.y+r2.height/2,id:2}]});
 await p.waitForFunction(n=>samples.length>=n+5,landscape.frames,{timeout:240000});await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
 console.log('ROTATED MOVEMENT',JSON.stringify(await measure()));
 try{await p.screenshot({path:out+'/landscape-dpr'+dpr+'.png',timeout:45000,scale:'css'});}catch(e){console.log('optional landscape screenshot',e.message);}
 for(const m of [portrait,landscape]){
  const log=scales.findLast(l=>JSON.stringify(l.buffer)===JSON.stringify(m.buffer));assert(log,'actual resize scale log for '+m.buffer);
  const expected=(m.buffer[0]/m.css[0]+m.buffer[1]/m.css[1])/2/log.backend;
  assert(Math.abs(log.scale-expected)<.002,'UI scale follows real buffer/CSS/backend ratio');
 }
 assert.deepEqual(errors,[]);await c.close();console.log('PASS actual DPR'+dpr+' normal low-quality same-arena rotation, input, native context and logged Bevy UiScale',JSON.stringify(scales),'; screenshot needs visual inspection; not phone benchmark');
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
