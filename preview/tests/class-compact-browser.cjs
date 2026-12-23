/* UI-only isolated test save, not a played victory. No campaign outcome forged. */
'use strict';
const assert=require('node:assert/strict');const {chromium}=require('playwright');const {join}=require('node:path');
const url=process.env.LOADOUT_URL||'http://127.0.0.1:8289/preview/',save='ashes-harness-run-v4';
const out=process.env.LOADOUT_SCREENSHOTS||'/tmp/a64-inventory-inspector/screens';
(async()=>{
 const opt={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;opt.executablePath=await C.executablePath();opt.args=C.args;}else if(process.env.CHROMIUM_PATH)opt.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(opt);
 try{
 for(const [w,h,mobile] of [[1366,900,false],[360,800,true],[800,360,true],[800,360,false]]){
  const c=await browser.newContext({viewport:{width:w,height:h},isMobile:mobile,hasTouch:mobile,deviceScaleFactor:1});const p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(String(e)));
  await p.goto(url);await p.locator('#camp-equipment').click();await p.locator('#class-archer').click();
  assert(await p.locator('#class-controls').isVisible(),'unlocked class selection always visible');assert.equal(await p.locator('#locked-class-summary').isVisible(),false);assert(await p.locator('#class-archer').isEnabled());
  await p.locator('[data-slot="talisman"]').click();
  const empty=await p.evaluate(k=>localStorage.getItem(k),save);
  assert.equal(await p.locator('#compare-equip').textContent(),'Пусто');assert(await p.locator('#compare-equip').isDisabled());assert.match(await p.locator('#gear-comparison').innerText(),/Пустая ячейка/);assert.equal(await p.locator('.compare-columns > div').count(),1);
  assert.equal(await p.evaluate(k=>localStorage.getItem(k),save),empty);
  await p.locator('[data-slot="weapon"]').click();await p.locator('#gear-filter').click();await p.locator('[data-item="longbow"]').click();assert.equal(await p.locator('#compare-equip').textContent(),'Закрыто');assert(await p.locator('#compare-equip').isDisabled());
  await p.evaluate(k=>{const r=JSON.parse(localStorage.getItem(k));r.path=['north-gate'];r.inventory=['seal','fang','amber','scout','ash','execution','mirror','bastion','oath'];r.gold=100;r.dust=20;localStorage.setItem(k,JSON.stringify(r));},save);
  await p.reload();await p.locator('#camp-equipment').click();
  const desktop=w===1366,locked=p.locator('#locked-class-summary'),classControl=p.locator('#class-controls'),classTitle=p.locator('#locked-class-title');
  const currentSave=await p.evaluate(k=>localStorage.getItem(k),save);
  assert(await p.locator('#class-archer').isDisabled());
  if(desktop){assert(await classControl.isVisible());assert.equal(await locked.isVisible(),false);}
  else{
   assert.equal(await classControl.isVisible(),false);assert(await locked.isVisible());assert.equal(await locked.evaluate(e=>e.open),false);assert.match(await classTitle.innerText(),/Эйрин · класс закреплён/);
   assert((await classTitle.boundingBox()).height>=44);
   const top=()=>p.locator('.paper-doll').evaluate(e=>e.getBoundingClientRect().top+scrollY);
   const collapsed=await top(),marker=()=>classTitle.evaluate(e=>getComputedStyle(e,'::after').content);
   assert.match(await marker(),/＋/);
   await classTitle.click();assert(await locked.evaluate(e=>e.open));assert.match(await marker(),/−/);
   assert.match(await p.locator('#locked-class-note').innerText(),/Слабость.*Ульта F/s);
   assert((await top())>collapsed+60,'expanded class explanation has a genuine layout cost on compact screen');
   assert.equal(await p.evaluate(k=>localStorage.getItem(k),save),currentSave);
   await classTitle.focus();await p.keyboard.press('Enter');assert.equal(await locked.evaluate(e=>e.open),false);
   assert(Math.abs((await top())-collapsed)<2,'collapse restores compact silhouette position');
   await p.screenshot({path:join(out,`class-compact-${w}x${h}-${mobile?'touch':'fine'}.png`)});
  }
  assert.match(await p.locator('#build-guide-summary').evaluate(e=>getComputedStyle(e,'::after').content),/＋/,'closed nested details have plus, not minus');
  assert.equal(await p.evaluate(k=>localStorage.getItem(k),save),currentSave);
  await p.locator('[data-slot="talisman"]').click();
  const prior=await p.evaluate(k=>localStorage.getItem(k),save);
  const info=()=>p.evaluate(()=>{const r=id=>{const b=document.querySelector(id).getBoundingClientRect();return {x:b.x,y:b.y,w:b.width,h:b.height,bottom:b.bottom,right:b.right}};return {inspector:r('#gear-inspector'),compare:r('#gear-comparison'),actions:r('#gear-actions'),doll:r('.equipment-figure'),list:r('.equipment-choices'),back:r('#compare-back'),equip:r('#compare-equip'),viewport:[innerWidth,innerHeight],scroll:scrollY,overflow:document.documentElement.scrollWidth,position:getComputedStyle(document.querySelector('#gear-inspector')).position,actionsPos:getComputedStyle(document.querySelector('#gear-actions')).position,listOverflow:getComputedStyle(document.querySelector('.equipment-choices')).overflowY,inspectorOverflow:getComputedStyle(document.querySelector('#gear-inspector')).overflowY}});
  const g=await info();assert(g.overflow<=w+1,JSON.stringify(g));assert.equal(g.listOverflow,'visible');assert.equal(g.inspectorOverflow,'visible');
  if(desktop){assert.equal(g.position,'sticky');assert.equal(g.actionsPos,'static');assert(g.doll.right<=g.list.x&&g.list.right<=g.inspector.x);assert(Math.abs(g.inspector.y-g.list.y)<1);assert(g.compare.y-g.actions.bottom<12&&g.compare.y>=g.actions.bottom);assert(g.actions.bottom<=h);}
  else{assert.equal(g.actionsPos,'fixed');assert(g.actions.bottom<=h+1&&g.actions.bottom>=h-1&&g.back.h>=44&&g.equip.h>=44);}
  await p.screenshot({path:join(out,`inspector-start-${w}x${h}-${mobile?'touch':'fine'}.png`)});
  const card=p.locator('[data-item="seal"]');await card.focus();const beforeSelection=await info();await p.keyboard.press('Enter');
  assert.equal(await p.evaluate(k=>localStorage.getItem(k),save),prior);assert.equal(await card.getAttribute('aria-pressed'),'true');assert.equal(await p.locator('#doll-figure').getAttribute('data-preview'),'true');assert.equal(await p.locator('#compare-equip').textContent(),'Надеть');assert(await p.locator('#compare-equip').isEnabled());assert.match(await p.locator('#gear-comparison').innerText(),/Сравнение перед заменой/);
  const selected=await info();if(desktop){assert(selected.inspector.y>=-1&&selected.actions.y>=-1&&selected.actions.bottom<=h);assert(Math.abs(selected.scroll-beforeSelection.scroll)<2,'keyboard preview should not jump desktop list');assert(selected.doll.y>=-1&&selected.doll.y<h);}
  else{assert(selected.compare.y>=-1&&selected.compare.y<=h-44,JSON.stringify(selected));assert(selected.actions.bottom>=h-1&&selected.actions.bottom<=h+1);}
  await p.screenshot({path:join(out,`inspector-selected-${w}x${h}-${mobile?'touch':'fine'}.png`)});
  await p.locator('#compare-back').click();assert.equal(await p.evaluate(k=>localStorage.getItem(k),save),prior);assert.equal(await p.locator('#doll-figure').getAttribute('data-preview'),'false');assert.equal(await p.evaluate(()=>document.activeElement?.dataset.item),'seal');assert.equal(await p.locator('#compare-equip').textContent(),'Выбрать предмет');
  await p.keyboard.press('Enter');await p.locator('#compare-equip').click();assert.equal(await p.evaluate(k=>JSON.parse(localStorage.getItem(k)).equipped,save),'seal');
  const equipped=await p.evaluate(k=>localStorage.getItem(k),save);assert.notEqual(equipped,prior);await p.reload();await p.locator('#camp-equipment').click();assert.equal(await p.locator('#doll-talisman').textContent(),'Печать дуэлянта');assert.deepEqual(errors,[]);
  console.log('PASS isolated inventory inspector',w,h,mobile?'touch':'fine',JSON.stringify({before:g,selected}));await c.close();
 }
 }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1;});
