/* Synthetic Bevy frame intervals passed into real UI code. No renderer or hardware FPS claim. */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const {join}=require('node:path'),{tmpdir}=require('node:os');
const fs=require('node:fs'),http=require('node:http');
let url=process.env.TOUCH_LAYOUT_URL;
let server=null;
async function fixture(){
 if(url)return;
 const web=fs.readFileSync(join(__dirname,'../src/samurai/web.rs'),'utf8');
 const inline=web.slice(web.indexOf('r#"')+3,web.indexOf('"#)]'));
 const arena=fs.readFileSync(join(__dirname,'../web-run/arena.html'),'utf8');
 const css=arena.match(/<style>[\s\S]*?<\/style>/)[0];
 const html='<!doctype html><meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover, user-scalable=no">'+css+
 '<canvas></canvas><script type=module>import * as controls from "./controls.js";window.controls=controls;controls.duel_controls("mirror","Осколок зеркала");controls.duel_hud(.75,1,1,1,30,1,50);controls.duel_status("","Зеркало заряжено · E +12 · Контрудар · Точные окна");window.__ready=true;</script>';
 server=http.createServer((req,res)=>{if(req.url.startsWith('/controls.js')){res.setHeader('content-type','text/javascript');res.end(inline);}else{res.setHeader('content-type','text/html; charset=utf-8');res.end(html);}});
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 url='http://127.0.0.1:'+server.address().port+'/';
}
const rects=async p=>p.evaluate(()=>{
 const sels=['#ashes-ultimate','#ashes-duel-joystick','#ashes-duel-actions button','#ashes-duel-sound','#ashes-effects summary','.duel-training-restart','.duel-vigor','#ashes-duel-technique'];
 const elements=[...new Set(sels.flatMap(s=>Array.from(document.querySelectorAll(s))))];
 const boxes=elements.map(e=>{const r=e.getBoundingClientRect();return {id:e.id||e.dataset.action||e.tagName,x:r.x,y:r.y,w:r.width,h:r.height,button:e.matches('button,summary'),visible:r.width>0&&r.height>0,hit:e.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2))};}).filter(x=>x.visible);
 const overlaps=[];for(let i=0;i<boxes.length;i++)for(let j=i+1;j<boxes.length;j++){const a=boxes[i],b=boxes[j];const x=Math.min(a.x+a.w,b.x+b.w)-Math.max(a.x,b.x),y=Math.min(a.y+a.h,b.y+b.h)-Math.max(a.y,b.y);if(x>1&&y>1)overlaps.push([a.id,b.id,Math.round(x*y)]);}
 return {boxes,overlaps};
});
(async()=>{
 await fixture();
 const options={headless:true};
 if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 try{
 for(const [w,h] of [[320,780],[360,800],[800,360]]){
  const c=await browser.newContext({viewport:{width:w,height:h},isMobile:true,hasTouch:true,deviceScaleFactor:1});
  const p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(String(e)));
  await p.goto(url+'?samurai&class=archer');await p.waitForFunction(()=>window.__ready);
  const summary=p.locator('#ashes-effects summary'),readout=summary.locator('span'),toggle=p.getByLabel('FPS / время кадра');
  const samples=async(n,delta)=>p.evaluate(([n,delta])=>{for(let i=0;i<n;i++)controls.duel_frame_timing(delta)},[n,delta]);
  assert.equal(await readout.isVisible(),false);await samples(100,0.02);assert.equal(await readout.isVisible(),false);
  await summary.click();assert.equal(await toggle.isChecked(),false);await toggle.check();
  assert.equal(await p.evaluate(()=>localStorage.getItem('ashes-duel-frame-readout-v1')),'on');assert.equal(await readout.textContent(),'Измерение…');
  await samples(10,0.02);assert.equal(await readout.textContent(),'Измерение…');
  await samples(40,0.02);assert.equal(await readout.textContent(),'50 FPS · 20мс');
  await summary.click();assert.equal(await readout.isVisible(),true);assert.deepEqual((await rects(p)).overlaps,[]);
  assert(await readout.evaluate(e=>e.scrollWidth<=e.clientWidth+1),'readout text fits its summary');
  await samples(12,0.1);assert.equal(await readout.textContent(),'10 FPS · 100мс');
  await p.evaluate(()=>document.dispatchEvent(new Event('visibilitychange')));await samples(2,0.794);assert.equal(await readout.textContent(),'1.3 FPS · 794мс');assert(await readout.evaluate(e=>e.scrollWidth<=e.clientWidth+1),'slow renderer timing still fits');
  await p.evaluate(()=>{controls.duel_ultimate_hud(0);window.__ultimateMutations=0;new MutationObserver(records=>window.__ultimateMutations+=records.length).observe(document.querySelector('#ashes-ultimate'),{attributes:true,childList:true,subtree:true});});
  await p.evaluate(()=>{for(let i=0;i<60;i++)controls.duel_ultimate_hud(0);});assert.equal(await p.evaluate(()=>window.__ultimateMutations),0,'60 unchanged ultimate updates should not dirty DOM');
  await p.evaluate(()=>controls.duel_ultimate_hud(2));assert(await p.evaluate(()=>window.__ultimateMutations)>0);assert.equal(await p.locator('#ashes-ultimate').getAttribute('data-ready'),'false');assert.match(await p.locator('#ashes-ultimate').innerText(),/Откат: 1 бой/);
  // All six actual UI states are passed synthetically to this fixture; this
  // tests legibility and control geometry only, not combat activation.
  const ultimate=p.locator('#ashes-ultimate'),stateText=ultimate.locator('.ultimate-state');
  const full=['Готова','Потрачена','Откат: 1 бой','Выполняется','Можно подготовить','В очереди'];
  const short=['Готова','Нет заряда','Откат: 1 бой','Идёт','Можно нажать','В очереди'];
  for(let i=0;i<6;i++){
    await p.evaluate(i=>controls.duel_ultimate_hud(i),i);
    assert.equal(await stateText.textContent(),short[i]);assert.equal(await ultimate.getAttribute('aria-description'),full[i]);assert.equal(await ultimate.getAttribute('data-ready'),String(i===0||i===4));
    const fit=await ultimate.evaluate(e=>{const b=e.getBoundingClientRect(),s=e.querySelector('.ultimate-state'),r=s.getBoundingClientRect();return b.width>=44&&b.height>=44&&r.left>=b.left&&r.right<=b.right+.5&&r.top>=b.top&&r.bottom<=b.bottom+.5&&s.scrollWidth<=s.clientWidth+1&&e.contains(document.elementFromPoint(b.x+b.width/2,b.y+b.height/2));});
    assert(fit,'ultimate visible state fits own hit target: '+short[i]+' '+w+'x'+h);
    assert.deepEqual((await rects(p)).overlaps,[]);
  }
  await p.evaluate(()=>controls.duel_ultimate_hud(3));
  await p.screenshot({path:join(tmpdir(),'a64-frame-fixture-'+w+'x'+h+'.png')});
  await p.reload();await p.waitForFunction(()=>window.__ready);assert.equal(await readout.isVisible(),true);assert.equal(await readout.textContent(),'Измерение…');
  await summary.click();assert.equal(await toggle.isChecked(),true);await toggle.uncheck();await summary.click();
  await samples(10,0.3);assert.equal(await readout.isVisible(),false);
  await p.reload();await p.waitForFunction(()=>window.__ready);assert.equal(await readout.isVisible(),false);
  await p.evaluate(()=>localStorage.setItem('ashes-duel-frame-readout-v1','on'));
  await p.goto(url+'?group-training&samurai');await p.waitForFunction(()=>window.__ready);await summary.click();
  const unavailable=p.getByLabel('FPS недоступен в групповой тренировке');assert.equal(await unavailable.isDisabled(),true);assert.equal(await readout.isVisible(),false);
  assert.equal(await p.evaluate(()=>localStorage.getItem('ashes-duel-frame-readout-v1')),'on','group training never changes saved preference');
  await p.goto(url+'?samurai&class=mage');await p.waitForFunction(()=>window.__ready);
  await p.evaluate(()=>{window.__manaMutations=0;new MutationObserver(records=>window.__manaMutations+=records.length).observe(document.querySelector('#ashes-duel-mana'),{attributes:true});for(let i=0;i<60;i++)controls.duel_hud(.75,1,1,1,30,1,50);});assert.equal(await p.evaluate(()=>window.__manaMutations),0,'60 unchanged mana meter updates should not dirty DOM');
  await p.evaluate(()=>controls.duel_hud(.75,1,1,1,30,1,49));assert(await p.evaluate(()=>window.__manaMutations)>0);assert.equal(await p.locator('#ashes-duel-mana').evaluate(e=>e.value),49);
  assert.deepEqual(errors,[]);await c.close();
  console.log('PASS synthetic frame timing UI',w,h,'off by default, sample averaging, retained preference, no collision, gated group disabled');
 }
 }finally{await browser.close();if(server)await new Promise(resolve=>server.close(resolve));}
})().catch(err=>{console.error(err);process.exitCode=1;});
