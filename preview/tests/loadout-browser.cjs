/* Isolated UI fixture: seeds existing progress only after verifying fresh class/locked behavior. Does not prove a played victory. Run against an extracted candidate on local HTTP. */
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const {join}=require('node:path'),{tmpdir}=require('node:os');
const url=process.env.LOADOUT_URL||'http://127.0.0.1:8265/preview/',save='ashes-harness-run-v4';
(async()=>{
 const options={headless:true};
 if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 try {
 for(const [w,h,mobile] of [[1366,900,false],[360,800,true],[800,360,true]]){
  const c=await browser.newContext({viewport:{width:w,height:h},isMobile:mobile,hasTouch:mobile,deviceScaleFactor:1});
  const p=await c.newPage(),errors=[];p.on('pageerror',err=>errors.push(String(err)));
  await p.goto(url);await p.locator('#camp-equipment').click();await p.locator('#class-archer').click();
  assert.equal(await p.locator('#doll-weapon').textContent(),'Лук следопыта');
  assert.equal(await p.locator('[data-item="longbow"]').count(),0);
  await p.locator('#gear-filter').click();await p.locator('[data-item="longbow"]').click();
  assert(await p.locator('#compare-equip').isDisabled());assert.match(await p.locator('#gear-comparison').innerText(),/7 → 9/);
  assert.match(await p.locator('#gear-comparison').innerText(),/9 → 12/);assert.match(await p.locator('#gear-comparison').innerText(),/43 → 48/);
  // Isolated UI fixture: established existing campaign progress with real equipment unlocked
  // (not evidence of a played victory).
  await p.evaluate(k=>{const r=JSON.parse(localStorage.getItem(k));r.path=['north-gate','road-market','shield-watch'];r.gold=100;r.dust=12;r.inventory=['seal','fang','amber'];localStorage.setItem(k,JSON.stringify(r));},save);
  await p.reload();await p.locator('#camp-equipment').click();
  const prior=await p.evaluate(k=>localStorage.getItem(k),save);
  await p.locator('[data-item="longbow"]').click();
  assert.equal(await p.evaluate(k=>localStorage.getItem(k),save),prior);
  assert.equal(await p.locator('#doll-figure').getAttribute('data-preview'),'true');
  assert.match(await p.locator('#gear-comparison').innerText(),/7 → 9/);
  assert.match(await p.locator('#gear-comparison').innerText(),/9 → 12/);
  assert.match(await p.locator('#gear-comparison').innerText(),/43 → 48/);
  assert.match(await p.locator('#gear-comparison').innerText(),/Базовый урон E \(ведущий залп\)\s+14/);
  assert.match(await p.locator('#gear-comparison').innerText(),/Базовый урон E \(2-й и 3-й залпы\)\s+14/);
  assert(await p.locator('#compare-equip').isEnabled());
  await p.screenshot({path:join(process.env.LOADOUT_SCREENSHOTS||tmpdir(),'a64-loadout-'+w+'x'+h+'.png'),fullPage:true});
  await p.locator('#compare-back').click();assert.equal(await p.locator('#doll-figure').getAttribute('data-preview'),'false');assert.equal(await p.evaluate(k=>localStorage.getItem(k),save),prior);
  await p.locator('[data-item="longbow"]').focus();await p.keyboard.press('Enter');await p.locator('#compare-equip').click();
  assert.equal(await p.locator('#doll-weapon').textContent(),'Янтарный лук');
  assert.equal(await p.evaluate(k=>JSON.parse(localStorage.getItem(k)).weapon,save),'longbow');
  for(const kind of ['head','armor','hands','feet','talisman','weapon']){
   await p.locator('[data-slot="'+kind+'"]').click();assert.equal(await p.locator('[data-slot="'+kind+'"]').getAttribute('aria-pressed'),'true');
  }
  await p.locator('#camp-talents').click();assert(await p.locator('#talents-pane').isVisible());
  await p.locator('#camp-smith').click();assert(await p.locator('#view').isVisible());
  await p.locator('#camp-route').click();assert(await p.locator('[data-node]').first().isVisible());
  await p.reload();await p.locator('#camp-equipment').click();assert.equal(await p.locator('#doll-weapon').textContent(),'Янтарный лук');
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));assert.deepEqual(errors,[]);
  console.log('PASS isolated UI fixture',w,h,'all slots, exact ranged preview, cancel/save/reload, talents/smith/map, zero overflow');
  await c.close();
 }
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
