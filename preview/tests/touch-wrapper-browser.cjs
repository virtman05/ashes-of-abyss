/* Parent wrapper + exact inline HUD fixture, no WASM. Verifies fullscreen API
 * handling and parent/iframe controls, not gameplay or phone FPS. */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const url=process.env.TOUCH_WRAPPER_URL||'http://127.0.0.1:8283/preview/',save='ashes-harness-run-v4';
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 try{
 for(const [w,h] of [[360,800],[800,360]]){
  const c=await browser.newContext({viewport:{width:w,height:h},isMobile:true,hasTouch:true,deviceScaleFactor:1});
  const p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(String(e)));
  await p.goto(url);await p.locator('#camp-equipment').click();await p.locator('#class-archer').click();await p.locator('#camp-route').click();
  const prior=await p.evaluate(k=>localStorage.getItem(k),save);
  await p.getByRole('button',{name:'Испытание: Король гнили',exact:true}).click();
  await p.frameLocator('iframe').locator('#ashes-duel-actions #ashes-ultimate').waitFor();
  const geometry=()=>p.evaluate(()=>{
   const iframe=document.querySelector('iframe'),r=iframe.getBoundingClientRect(),doc=iframe.contentDocument;
   const selectors=['#ashes-duel-joystick','#ashes-duel-actions button','#ashes-duel-sound','#ashes-effects summary','.duel-training-restart','.duel-vigor','#ashes-duel-technique'];
   const boxes=[...new Set(selectors.flatMap(s=>Array.from(doc.querySelectorAll(s))))].map(e=>{const b=e.getBoundingClientRect();return {id:e.id||e.dataset.action||e.tagName,x:r.x+b.x,y:r.y+b.y,w:b.width,h:b.height};}).filter(x=>x.w>0&&x.h>0);
   for(const e of document.querySelectorAll('#training-exit,#arena-fullscreen:not([hidden])')){const b=e.getBoundingClientRect();boxes.push({id:e.id,x:b.x,y:b.y,w:b.width,h:b.height});}
   const overlaps=[];for(let i=0;i<boxes.length;i++)for(let j=i+1;j<boxes.length;j++){const a=boxes[i],b=boxes[j];const x=Math.min(a.x+a.w,b.x+b.w)-Math.max(a.x,b.x),y=Math.min(a.y+a.h,b.y+b.h)-Math.max(a.y,b.y);if(x>1&&y>1)overlaps.push([a.id,b.id,Math.round(x*y)]);}
   return {view:[innerWidth,innerHeight],frame:[r.x,r.y,r.width,r.height],boxes,overlaps,fullscreen:!!document.fullscreenElement};
  });
  const a=await geometry();
  assert.deepEqual(a.overlaps,[],JSON.stringify(a));assert.deepEqual(a.frame,[0,0,...a.view]);
  const fullscreen=p.locator('#arena-fullscreen');let toggled=false;
  if(await fullscreen.isVisible()){
   const old=await fullscreen.getAttribute('aria-pressed'),src=await p.locator('iframe').getAttribute('src');
   await fullscreen.click();await p.waitForTimeout(300);
   toggled=(await fullscreen.getAttribute('aria-pressed'))!==old;
   assert.equal(await p.locator('iframe').getAttribute('src'),src);
   const b=await geometry();assert.deepEqual(b.overlaps,[],JSON.stringify(b));assert.deepEqual(b.frame,[0,0,...b.view]);
  }
  assert.equal(await p.evaluate(k=>localStorage.getItem(k),save),prior);
  await p.locator('#training-exit').click();assert.equal(await p.locator('iframe').count(),0);
  assert.equal(await p.evaluate(k=>localStorage.getItem(k),save),prior);
  assert.deepEqual(errors,[]);
  console.log('PASS isolated parent wrapper',w,h,'viewport',a.view,'auto fullscreen',a.fullscreen,'manual toggle changed',toggled,'controls disjoint/save untouched');
  await c.close();
 }
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
