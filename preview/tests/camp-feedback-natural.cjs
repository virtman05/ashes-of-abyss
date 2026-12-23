/* Real-input equipment unlock; no HP injection, training jump, or synthetic
 * victory. Run against extracted candidate served on HTTP:
 * NODE_PATH=/path/to/node_modules CHROMIUM_SPARTICUZ=1 CHECKPOINT_URL=http://127.0.0.1:8248/preview/ node tests/camp-feedback-natural.cjs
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
  await page.locator('[data-node="forest-track"]').click();
  await until(page,async()=> (await state(page))?.visit?.started);
  await frame(page).locator('canvas').focus();
  await page.keyboard.down('KeyX');
  await page.keyboard.down('KeyD');
  try{
   const end=Date.now()+120000;
   const last={};
   while(Date.now()<end){
    const r=await state(page);if(r.path.includes('forest-track')||r.outcome)break;
    const controls=frame(page);
    for(const [key,bit] of [['KeyQ',64],['KeyE',512]]){
     const b=controls.locator('[data-action="'+bit+'"]');
     if(await b.getAttribute('data-ready').catch(()=>null)==='true'&&Date.now()-(last[key]||0)>1000){await page.keyboard.press(key);last[key]=Date.now();}
    }
    await page.waitForTimeout(180);
   }
  }finally{await page.keyboard.up('KeyX');await page.keyboard.up('KeyD');}
  const prelude=await state(page);assert(prelude.path.includes('forest-track')&&!prelude.outcome,'prelude must be won naturally');
  assert.equal(prelude.ultimateRest,false);
  assert.equal((await state(page)).inventory.includes('fang'),true);
  assert.match(await page.locator('.result-kicker').innerText(),/Победа/i);
  assert.equal(await page.locator('.result-hero').getAttribute('data-rarity'),'1');
  const screenshot=tag=>page.screenshot({path:require('node:path').join(process.env.CAMP_SCREENSHOTS||require('node:os').tmpdir(),'a64-camp-natural-'+tag+'.png'),fullPage:true});
  await screenshot('victory');
  const skip=page.getByRole('button',{name:'Пропустить карты',exact:true});if(await skip.count())await skip.click();
  await page.getByRole('button',{name:'Вернуться на карту',exact:true}).click();
  await page.locator('[data-node="scout-cache"]').click();
  await page.getByRole('button',{name:'Открыть сундук',exact:true}).click();
  const after=await state(page);
  assert(after.path.includes('scout-cache')&&after.inventory.includes('scout'));
  assert.equal(await page.locator('.result-hero').getAttribute('data-rarity'),'2');
  assert.match(await page.locator('.result-item').innerText(),/Редкий/i);
  assert.doesNotMatch(await page.locator('.result-hero').innerText(),/Дубликат/i);
  assert.equal(await page.locator('#app').getAttribute('data-camp-cue'),'rare');
  assert.match(await page.locator('#camp-feedback').innerText(),/Знак следопыта/);
  await screenshot('rare');
  await page.getByRole('button',{name:'Вернуться на карту',exact:true}).click();
  await page.reload();assert.deepEqual(await state(page),after);
  assert.equal(await page.locator('#app').getAttribute('data-camp-cue'),'');
  console.log('PASS natural forest-track victory + real scout-cache rare loot, receipt, actual persisted inventory and no replay. Combat HP',90-prelude.wounds);
 }catch(error){console.error('failure checkpoint',JSON.stringify({run:await state(page).catch(()=>null),checkpoint:await snap(page).catch(()=>null),errors}));throw error;}finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
