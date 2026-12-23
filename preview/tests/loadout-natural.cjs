/* Real-input equipment unlock; no HP injection, training jump, or synthetic
 * victory. Run against extracted candidate served on HTTP:
 * NODE_PATH=/path/to/node_modules CHROMIUM_SPARTICUZ=1 CHECKPOINT_URL=http://127.0.0.1:8248/preview/ node tests/loadout-natural.cjs
 */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const url=process.env.CHECKPOINT_URL||'http://127.0.0.1:8248/preview/';
const save='ashes-harness-run-v4',checkpoint='ashes-harness-combat-v1';
const until=async(p,pred,ms=180000)=>{const end=Date.now()+ms;while(Date.now()<end){let v;try{v=await pred();}catch{}if(v)return v;await p.waitForTimeout(100);}throw Error('timed out waiting for real combat state');};
const state=p=>p.evaluate(k=>JSON.parse(localStorage.getItem(k)),save);
const snap=p=>p.evaluate(k=>{const c=JSON.parse(localStorage.getItem(k)||'null');return c&&JSON.parse(c.state);},checkpoint);
const frame=p=>p.frameLocator('iframe');
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 const c=await browser.newContext({viewport:{width:720,height:540}});
 const page=await c.newPage(),errors=[];
 page.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 page.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 try{
  await c.addInitScript(()=>{if(self!==top){window.__ashesTelemetry=true;window.samples=[];window.addEventListener('ashes-combat-telemetry',e=>window.samples.push(e.detail));}});
  await page.goto(url);
  await page.locator('#camp-equipment').click();
  await page.locator('#class-archer').click();
  await page.locator('#camp-route').click();
  await page.locator('[data-node="north-gate"]').click();
  await until(page,async()=> (await state(page))?.visit?.started);
  await frame(page).locator('canvas').focus();
  await page.keyboard.down('KeyX');
  await page.keyboard.down('KeyD');
  try{
   const end=Date.now()+120000;
   const last={};
   while(Date.now()<end){
    const r=await state(page);if(r.path.includes('north-gate')||r.outcome)break;
    const controls=frame(page);
    for(const [key,bit] of [['KeyQ',64],['KeyE',512]]){
     const b=controls.locator('[data-action="'+bit+'"]');
     if(await b.getAttribute('data-ready').catch(()=>null)==='true'&&Date.now()-(last[key]||0)>1000){await page.keyboard.press(key);last[key]=Date.now();}
    }
    await page.waitForTimeout(180);
   }
  }finally{await page.keyboard.up('KeyX');await page.keyboard.up('KeyD');}
  const prelude=await state(page);assert(prelude.path.includes('north-gate')&&!prelude.outcome,'prelude must be won naturally');
  assert.equal(prelude.ultimateRest,false);
  const skip=page.getByRole('button',{name:'Пропустить карты',exact:true});if(await skip.count())await skip.click();
  await page.getByRole('button',{name:'Вернуться на карту',exact:true}).click();
  await page.locator('#camp-equipment').click();
  const prior=await state(page);
  await page.locator('[data-item="longbow"]').click();
  assert.deepEqual(await state(page),prior);
  assert.match(await page.locator('#gear-comparison').innerText(),/7 → 9/);
  assert.match(await page.locator('#gear-comparison').innerText(),/9 → 12/);
  await page.locator('#compare-equip').click();
  assert.equal((await state(page)).weapon,'longbow');
  await page.locator('#camp-route').click();
  await page.reload();await page.locator('#camp-equipment').click();
  assert.equal(await page.locator('#doll-weapon').textContent(),'Янтарный лук');
  await page.screenshot({path:require('node:path').join(process.env.LOADOUT_SCREENSHOTS||require('node:os').tmpdir(),'a64-loadout-real-win.png'),fullPage:true});
  console.log('PASS natural north-gate victory, unlocked/equipped longbow and restored gear. Actual prelude HP',90-prior.wounds);
 }catch(error){console.error('failure checkpoint',JSON.stringify({run:await state(page).catch(()=>null),checkpoint:await snap(page).catch(()=>null),errors}));throw error;}finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
