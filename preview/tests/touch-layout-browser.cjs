/* Isolated exact inline-control DOM fixture, no WASM or rendered combat. */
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
 for(const [w,h] of [[360,800],[800,360]]){
  const c=await browser.newContext({viewport:{width:w,height:h},isMobile:true,hasTouch:true,deviceScaleFactor:1});
  for(const fighter of ['archer','mage','barbarian','samurai']){
   for(const campaign of [true,false]){
    const p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(String(e)));
    await p.goto(url+'?samurai&class='+fighter+(campaign?'&run':''));
    await p.waitForFunction(()=>window.__ready);
    const report=await rects(p);assert.deepEqual(report.overlaps,[],JSON.stringify({w,h,fighter,campaign,report}));
    assert(report.boxes.every(b=>b.x>=0&&b.y>=0&&b.x+b.w<=w+1&&b.y+b.h<=h+1));
    for(const b of report.boxes.filter(b=>b.button)){assert(b.w>=43.9&&b.h>=43.9,JSON.stringify(b));assert(b.hit,JSON.stringify(b));}
    assert.equal(await p.locator('#ashes-duel-actions #ashes-ultimate').count(),1);
    assert.equal(await p.locator('.duel-training-restart').count(),campaign?0:1);
    await p.locator('#ashes-effects summary').click();assert.equal(await p.locator('#ashes-effects').evaluate(e=>e.open),true);
    const menu=await p.evaluate(()=>{
     const content=document.querySelector('#ashes-effects > div').getBoundingClientRect(),labels=[...document.querySelectorAll('#ashes-effects label')].map(e=>e.getBoundingClientRect().height);
     const controls=['#ashes-duel-joystick','#ashes-duel-actions button','.duel-training-restart'].flatMap(s=>Array.from(document.querySelectorAll(s))).map(e=>e.getBoundingClientRect());
     return {labels,overlap:controls.some(r=>Math.min(content.right,r.right)-Math.max(content.left,r.left)>1&&Math.min(content.bottom,r.bottom)-Math.max(content.top,r.top)>1)};
    });
    assert(menu.labels.every(h=>h>=44));assert.equal(menu.overlap,false,JSON.stringify({w,h,fighter,campaign,menu}));
    await p.locator('#ashes-effects input').first().focus();await p.keyboard.press('KeyF');assert.equal(await p.evaluate(()=>controls.duel_read_controls())&1024,0,'F does not cast while effects menu is focused');
    const beforeFx=await p.locator('#ashes-effects input').first().isChecked();await p.locator('#ashes-effects label').first().click();assert.equal(await p.evaluate(()=>JSON.parse(localStorage.getItem('ashes-duel-fx-v1')).shake),!beforeFx);
    await p.locator('#ashes-effects summary').click();
    if(fighter==='archer'&&campaign){
     const cdp=await c.newCDPSession(p);
     const point=async(sel,id,dx=0)=>{const b=await p.locator(sel).boundingBox();return {x:b.x+b.width/2+dx,y:b.y+b.height/2,id};};
     const stick=await point('#ashes-duel-joystick',1,30),attack=await point('[data-action="16"]',2),dodge=await point('[data-action="256"]',3),ult=await point('#ashes-ultimate',4);
     await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[stick,attack]});
     const held=await p.evaluate(()=>({bits:controls.duel_read_controls(),x:controls.duel_move_x()}));assert(held.bits&16);assert(held.x>.8);
     await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[stick,attack,dodge,ult]});
     const combined=await p.evaluate(()=>({bits:controls.duel_read_controls(),x:controls.duel_move_x()}));
     assert(combined.bits&16);assert(combined.bits&256);assert(combined.bits&1024);assert(combined.x>.8);
     await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
     const released=await p.evaluate(()=>({bits:controls.duel_read_controls(),x:controls.duel_move_x()}));assert.equal(released.bits,0);assert.equal(released.x,0);
     await p.screenshot({path:join(tmpdir(),'a64-touch-dom-'+w+'x'+h+'.png')});
    }
    assert.deepEqual(errors,[]);
    await p.close();
   }
  }
  console.log('PASS patched control DOM fixture',w,h,'all four classes campaign/training, disjoint hit regions, 44px targets, FX menu and native simultaneous stick/X/dodge/F');
  await c.close();
 }
 }finally{await browser.close();if(server)await new Promise(resolve=>server.close(resolve));}
})().catch(err=>{console.error(err);process.exitCode=1;});
