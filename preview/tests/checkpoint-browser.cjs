/* Real-input campaign reload test; no HP injection, training jump, or synthetic
 * victory. Run against extracted 0.63 candidate served on HTTP:
 * NODE_PATH=/path/to/node_modules CHROMIUM_SPARTICUZ=1 CHECKPOINT_URL=http://127.0.0.1:8248/preview/ node tests/checkpoint-browser.cjs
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
  if(!await page.locator('#loadout').evaluate(el=>el.open))await page.locator('#loadout > summary').click();
  await page.locator('#class-archer').click();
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
  await page.locator('[data-node="road-market"]').click();
  await page.getByRole('button',{name:'Дальше по выбранной тропе',exact:true}).click();
  const pre=await state(page);
  await page.locator('[data-node="shield-watch"]').click();
  await until(page,async()=> (await state(page))?.visit?.started);
  const entry=await state(page);assert.equal(entry.visit.id,'shield-watch');
  assert.equal(entry.visit.hp,90-pre.wounds);
  assert.match(await page.locator('iframe').getAttribute('src'),/&run&hp=/);
  await frame(page).locator('canvas').focus();
  // Take an actual contact (loss is a failure, never healed) and then trigger F
  // on the wounded living archer. The ordinary campaign continues afterwards.
  await page.keyboard.down('KeyX');
  try{
   const wounded=await until(page,async()=>{const d=(await snap(page))?.duel;return d&&!d.lost&&d.player_hp<entry.visit.hp&&d.player_hp>20&&d;},120000);
   console.log('actual damage',entry.visit.hp,'->',wounded.player_hp,'at',wounded.combat_time);
   const button=frame(page).locator('#ashes-ultimate');
   await button.click();
   const used=await until(page,async()=>{const d=(await snap(page))?.duel;return d?.ultimate_used&&!d.lost&&d;},120000);
   console.log('actual committed F',used.combat_time,'landed mask',used.ultimate_landed,'enemy HP',used.target_hp);
  }finally{await page.keyboard.up('KeyX');}
  const before=await snap(page);
  assert(before.duel.ultimate_used&&!before.duel.won&&!before.duel.lost);
  await page.reload();
  await frame(page).locator('#ashes-checkpoint-panel').getByRole('button',{name:'Продолжить бой'}).waitFor({timeout:180000});
  const resumed=await state(page),restored=await snap(page);
  assert.equal(resumed.visit.checkpointToken,entry.visit.checkpointToken);
  assert.notEqual(resumed.visit.lease,entry.visit.lease);
  assert.equal(resumed.visit.ultimateUsed,true);assert.equal(resumed.ultimateRest,true);
  assert.equal(restored.duel.ultimate_used,true);
  assert.equal(restored.duel.ultimate_available,false);
  assert(restored.duel.player_hp<=before.duel.player_hp,'no healing in same phase');
  assert(restored.duel.target_hp<=before.duel.target_hp,'no reset enemy health');
  assert(restored.duel.combat_time>=before.duel.combat_time,'no combat clock reset');
  assert.deepEqual(restored.duel.boss_phase,before.duel.boss_phase);
  assert.equal(resumed.gold,pre.gold);assert.deepEqual(resumed.path,pre.path);
  await page.waitForTimeout(1500);
  assert.deepEqual(await snap(page),restored,'resumed arena freezes until deliberate continuation');
  if(process.env.CHECKPOINT_SCREENSHOT)await page.screenshot({path:process.env.CHECKPOINT_SCREENSHOT});
  await frame(page).locator('#ashes-checkpoint-panel').getByRole('button',{name:'Продолжить бой'}).click();
  await until(page,async()=>{const s=await snap(page);return s&&s.duel.combat_time>restored.duel.combat_time;},120000);
  const progressed=await snap(page);assert(progressed.duel.ultimate_used&&!progressed.duel.ultimate_available);
  console.log('resumed exact snapshot',JSON.stringify({hp:restored.duel.player_hp,enemyHp:restored.duel.target_hp,t:restored.duel.combat_time,phase:restored.duel.boss_phase,player:restored.player,target:restored.target,ultLanded:restored.duel.ultimate_landed,flights:restored.flights.length}));
  await page.locator('#combat-exit').click();
  await page.getByRole('button',{name:'Завершить забег без награды'}).click();
  const end=await state(page);assert.equal(end.outcome,'abandoned');assert.equal(end.visit,null);
  assert.equal(end.gold,pre.gold);assert.equal(await snap(page),null);
  await page.reload();assert.equal((await state(page)).outcome,'abandoned');
  assert.deepEqual(errors,[]);
  console.log('PASS actual campaign reload: wounded state, spent F, clock, frozen pause, explicit abandon and no rewards');
 }catch(error){console.error('failure checkpoint',JSON.stringify({run:await state(page).catch(()=>null),checkpoint:await snap(page).catch(()=>null),errors}));throw error;}finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
