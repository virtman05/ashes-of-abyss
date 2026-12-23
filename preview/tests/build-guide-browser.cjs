/* Build guide only: real browser interactions plus a clearly isolated
 * progressed fixture for readiness. No forged battle results. */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const {join}=require('node:path'),{tmpdir}=require('node:os');
const url=process.env.BUILD_GUIDE_URL||'http://127.0.0.1:8276/preview/',save='ashes-harness-run-v4';
(async()=>{
 const options={headless:true};
 if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 try{
 for(const [w,h,mobile] of [[1366,900,false],[360,800,true],[800,360,true]]){
  const c=await browser.newContext({viewport:{width:w,height:h},isMobile:mobile,hasTouch:mobile,deviceScaleFactor:1});
  const p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(String(e)));
  const state=()=>p.evaluate(k=>JSON.parse(localStorage.getItem(k)),save);
  const saved=()=>p.evaluate(k=>localStorage.getItem(k),save);
  const screenshot=tag=>p.screenshot({path:join(process.env.BUILD_GUIDE_SCREENSHOTS||tmpdir(),'a64-build-'+tag+'-'+w+'x'+h+'.png'),fullPage:true});
  await p.goto(url);await p.locator('#camp-equipment').click();
  assert.equal(await p.locator('#build-guide').evaluate(e=>e.open),false);
  assert(await p.locator('.paper-doll').isVisible());
  for(const [fighter,names] of Object.entries({samurai:['Ответ стража','Шквал стали'],barbarian:['Каменный бастион','Громовой раскол'],archer:['Снайпер дозора','Танец стрел'],mage:['Барьер резонанса','Пепельная буря']})){
   await p.locator('#class-'+fighter).click();
   assert.equal((await state()).fighter,fighter);
   if(!await p.locator('#build-guide').evaluate(e=>e.open))await p.locator('#build-guide-summary').click();
   assert.equal(await p.locator('[data-build]').count(),2);assert(await p.locator('#equipment-pane').isHidden());
   const before=await saved();
   for(const [index,name] of names.entries()){
    await p.locator('[data-build="'+index+'"]').click();
    assert.equal(await p.locator('[data-build="'+index+'"]').getAttribute('aria-pressed'),'true');
    assert.match(await p.locator('.build-summary h3').innerText(),new RegExp(name));
    assert.match(await p.locator('.build-summary').innerText(),/Сильная сторона:/);
    assert.match(await p.locator('.build-summary').innerText(),/Цена билда:/);
    assert.equal(await p.locator('.build-rotation li').count(),3);
    assert(await p.locator('.build-row[data-state="locked"]').count()>0);
    assert.match(await p.locator('#build-guide-content').innerText(),/Нужно ещё/);
    assert.equal(await saved(),before);
    assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
    if(fighter==='archer'&&index===0)await screenshot('eirin-sniper');
    if(fighter==='mage'&&index===1)await screenshot('mage-storm');
   }
   await p.getByRole('button',{name:'К древу талантов',exact:true}).click();
   assert(await p.locator('#talents-pane').isVisible());assert.equal(await saved(),before);
   assert.equal(await p.locator('#build-guide').evaluate(e=>e.open),false);
   await p.locator('#build-guide-summary').click();
   assert.equal(await p.locator('[data-build="1"]').getAttribute('aria-pressed'),'true');
   await p.getByRole('button',{name:'К слотам снаряжения',exact:true}).click();
   assert(await p.locator('#equipment-pane').isVisible());assert.equal(await saved(),before);
  }
  // Existing progressed fixture: preview status must reflect real stored items
  // and learned prerequisites rather than automatically applying a target kit.
  const current=await state();
  await p.evaluate(({key,r})=>localStorage.setItem(key,JSON.stringify({...r,fighter:'archer',weapon:'longbow',armor:'wind',head:'wind',hands:'guard',feet:'wind',inventory:['execution','fang'],equipped:'execution',rune:'blood',technique:'eagle-eye',talents:3,path:['north-gate','risk-ash-duelist','marsh-ambush','risk-iron-guardian','ruin-elite']})),{key:save,r:current});
  await p.reload();await p.locator('#camp-equipment').click();await p.locator('#build-guide-summary').click();await p.locator('[data-build="0"]').click();
  assert.match(await p.locator('.build-ready').innerText(),/Готово 10\/10/);
  const before=await saved();await p.locator('[data-build="1"]').click();
  assert.doesNotMatch(await p.locator('.build-ready').innerText(),/Готово 12\/12/);
  assert.match(await p.locator('#build-guide-content').innerText(),/Ещё не получен/);
  assert.equal(await saved(),before);
  assert.deepEqual(errors,[]);
  console.log('PASS isolated build planning UI',w,h,'all eight guides, navigation, exact readiness, no mutation/overflow');
  await c.close();
 }
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
