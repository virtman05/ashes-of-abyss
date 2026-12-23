/* Explicit isolated UI-only test save (path/owned item fixture, no synthetic
 * achievement claimed). All compare, Back, Equip, rarity and salvage actions
 * are real browser inputs on the exact packaged inventory HTML. */
'use strict';const assert=require('node:assert/strict'),fs=require('node:fs'),{chromium}=require('playwright');
const url=process.env.VISUAL_URL||'http://127.0.0.1:8293/preview/',out=process.env.VISUAL_OUT||'/tmp/a78-visual-evidence',save='ashes-harness-run-v4';fs.mkdirSync(out,{recursive:true});
(async()=>{const C=require('@sparticuz/chromium').default,b=await chromium.launch({executablePath:await C.executablePath(),args:C.args,headless:true});try{
 for(const [w,h,fighter,base,alt] of [[1366,900,'barbarian','axe','maul'],[360,800,'mage','staff','orb'],[800,360,'archer','recurve','longbow']]){
  const mobile=w<1000,c=await b.newContext({viewport:{width:w,height:h},isMobile:mobile,hasTouch:mobile,deviceScaleFactor:1}),p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(String(e)));
  await p.goto(url);await p.locator('#camp-equipment').click();await p.locator('#class-'+fighter).click();await p.evaluate(k=>{const r=JSON.parse(localStorage.getItem(k));r.path=['north-gate'];r.inventory=['seal','mirror'];r.equipped='seal';r.dust=0;localStorage.setItem(k,JSON.stringify(r));},save);await p.reload();await p.locator('#camp-equipment').click();
  const saved=()=>p.evaluate(k=>localStorage.getItem(k),save),original=await saved(),figure=p.locator('#doll-figure'),svg=figure.locator('svg');
  await svg.scrollIntoViewIfNeeded();const readPoint=()=>svg.evaluate(e=>{const p=new DOMPoint(9,170).matrixTransform(e.getScreenCTM());return {x:p.x,y:p.y,hit:document.elementFromPoint(p.x,p.y)?.closest('[data-doll-slot]')?.dataset.dollSlot}});let point=await readPoint();
  // In landscape the fixed confirmation bar may cover the lower part of
  // the SVG. Scroll the actual point into the visible region before tapping.
  if(point.hit!=='weapon'){await p.evaluate(y=>window.scrollBy(0,y-innerHeight*.42),point.y);point=await readPoint();}
  assert.equal(point.hit,'weapon');if(mobile)await p.touchscreen.tap(point.x,point.y);else await p.mouse.click(point.x,point.y);
  assert.equal(await p.locator('#equipment-choice-title').textContent(),'Оружие · выбор');
  const visible=selector=>figure.locator(selector).evaluate(el=>getComputedStyle(el).display!=='none');
  if(fighter==='mage')assert(await visible('.mage-hood'));if(fighter!=='archer'){assert(await visible('.'+base));assert(!(await visible('.'+alt)));}
  const icons=await p.locator('#equipment .gear-card-button').evaluateAll(es=>Object.fromEntries(es.map(e=>[e.dataset.item,e.querySelector('.gear-icon path').getAttribute('d')])));assert(icons[base]&&icons[alt]&&icons[base]!==icons[alt]);
  await figure.scrollIntoViewIfNeeded();await p.screenshot({path:out+'/'+fighter+'-'+base+'.png'});
  await p.locator('#equipment [data-item="'+alt+'"]').click();assert.equal(await saved(),original);assert.equal(await figure.getAttribute('data-preview'),'true');assert.equal(await figure.getAttribute('data-weapon'),alt);
  if(fighter!=='archer'){assert(!(await visible('.'+base)));assert(await visible('.'+alt));}else{assert(await visible('.bow'));const shape=await figure.locator('.bow').evaluate(e=>({pathCount:e.querySelectorAll('path').length,transform:getComputedStyle(e).transform}));assert.equal(shape.pathCount,2);assert.match(shape.transform,/1\.13/);}
  await figure.scrollIntoViewIfNeeded();await p.screenshot({path:out+'/'+fighter+'-'+alt+'-preview.png'});await p.locator('#compare-back').click();assert.equal(await saved(),original);assert.equal(await figure.getAttribute('data-weapon'),base);assert.equal(await p.evaluate(()=>document.activeElement?.dataset.item),alt);
  await p.locator('#equipment [data-item="'+alt+'"]').click();await p.locator('#compare-equip').click();assert.equal(JSON.parse(await saved()).weapon,alt);await p.reload();await p.locator('#camp-equipment').click();assert.equal(await figure.getAttribute('data-weapon'),alt);
  await p.locator('[data-slot="talisman"]').click();await p.locator('#rarity-filter').selectOption('3');await p.locator('#loadout-items [data-item="mirror"]').click();const prior=await saved();assert.equal(await figure.getAttribute('data-charm'),'mirror');assert.equal(JSON.parse(prior).equipped,'seal');
  const summary=p.locator('#inventory-salvage summary');await summary.click();const salvage=p.getByRole('button',{name:/Разобрать Осколок зеркала/});assert.equal(await p.locator('#salvage-choices button').count(),1);await salvage.scrollIntoViewIfNeeded();
  p.once('dialog',d=>d.dismiss());await salvage.click();assert.equal(await saved(),prior);assert.equal(await figure.getAttribute('data-charm'),'mirror');
  p.once('dialog',d=>d.accept());await salvage.click();const state=JSON.parse(await saved());assert.deepEqual(state.inventory,['seal']);assert.equal(state.equipped,'seal');assert.equal(state.dust,5);assert.equal(await figure.getAttribute('data-charm'),'seal');assert.equal(await figure.getAttribute('data-preview'),'false');assert(!(await p.locator('#doll-tryon').isVisible()));assert(await p.locator('#compare-equip').isDisabled());assert.equal(await p.locator('#rarity-filter').inputValue(),'3');assert.equal(await p.locator('#loadout-items').innerText(),'Нет артефактов этого уровня.');assert.equal(await p.locator('#salvage-choices').innerText(),'Нет лишних вещей для разбора.');assert.equal(await p.evaluate(()=>document.activeElement===document.querySelector('#inventory-salvage summary')),true);
  await summary.scrollIntoViewIfNeeded();await p.screenshot({path:out+'/'+fighter+'-salvaged.png'});assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth),w);await p.reload();assert.equal(JSON.parse(await saved()).dust,5);assert.deepEqual(JSON.parse(await saved()).inventory,['seal']);assert.deepEqual(errors,[]);
  console.log('PASS isolated UI fixture',fighter,w,h,'distinct glyph/shape, actual body tap, nonmutating preview/Back, one Equip, cancelled/confirmed dismantle, empty filter and focus, reload, no errors',JSON.stringify({icons,point}));await c.close();
 }
}finally{await b.close()}})().catch(e=>{console.error(e);process.exitCode=1});
