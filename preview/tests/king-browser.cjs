/* Real Chromium practice phase checks. No campaign rewards, injected HP,
 * simulated contact, or artificial phase transition. Serve a full artifact.
 * NODE_PATH=... CHROMIUM_SPARTICUZ=1 KING_URL=http://127.0.0.1:8249/preview/ node tests/king-browser.cjs
 */
'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs');
const {chromium}=require('playwright');
const url=process.env.KING_URL||'http://127.0.0.1:8249/preview/';
const screenshot=process.env.KING_SCREENSHOTS;
const selectedPhases=(process.env.KING_PHASES||'1,2,3').split(',').map(Number);
assert(selectedPhases.length&&selectedPhases.every(n=>[1,2,3].includes(n)));
const frame=p=>p.frameLocator('iframe');
const telemetry=async p=>frame(p).locator('canvas').evaluate(()=>window.kingSamples||[]);
async function until(page, check, ms=180000){
 const end=Date.now()+ms;while(Date.now()<end){let v;try{v=await check();}catch{}if(v)return v;await page.waitForTimeout(100);}
 throw Error('timed out waiting for real practice state');
}
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 const c=await browser.newContext({viewport:{width:720,height:540}});
 const page=await c.newPage(),errors=[];
 page.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 page.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 try{
  await c.addInitScript(()=>{if(self!==top){window.__ashesTelemetry=true;window.kingSamples=[];window.addEventListener('ashes-combat-telemetry',e=>window.kingSamples.push(e.detail));}});
  for(const phase of selectedPhases){
   await page.goto(url);
   await page.locator('#camp-equipment').click();
   await page.locator('#class-archer').click();
   await page.locator('#camp-route').click();
   await page.locator('[data-practice-phase="'+phase+'"]').click();
   await page.getByRole('button',{name:'Испытание: Король гнили',exact:false}).click();
   await frame(page).locator('canvas').focus();
   await page.keyboard.down('KeyD');
   try{await until(page,async()=> (await telemetry(page)).find(s=>s.phase===phase&&s.t>0));} finally { await page.keyboard.up('KeyD'); }
   const pose=phase===1?'AreaWindup':'MeteorRain';
   const first=await until(page,async()=> (await telemetry(page)).find(s=>s.enemyPose===pose));
   if(screenshot){fs.mkdirSync(screenshot,{recursive:true});await until(page,async()=> (await telemetry(page)).find(s=>s.enemyPose===pose&&s.t>=first.t+(phase===1?0.48:0.62)));await page.screenshot({path:screenshot+'/phase'+phase+'-warning.png'});}
   if(phase===1){
    const hit=await until(page,async()=> (await telemetry(page)).find(s=>s.t>first.t&&s.playerHp<90));
    const rows=(await telemetry(page)).filter(s=>s.t>=first.t&&s.t<=hit.t&&s.enemyPose===pose);
    assert(rows.length>1);assert(hit.t-first.t>=0.84,'root full tell remains visible');assert(rows.every(s=>Math.hypot(s.ex-first.ex,s.ez-first.ez)<0.02),'rooted boss does not track position');
    console.log('phase I actual rooted hit',first.t,hit.t,hit.playerHp);
   }else if(phase===2){
    const pool=await until(page,async()=> (await telemetry(page)).find(s=>s.playerHp<90));
    if(screenshot)await page.screenshot({path:screenshot+'/phase2-active.png'});
    const persistent=await until(page,async()=>{const a=await telemetry(page);return a.find((s,i)=>s.enemyPose!=='MeteorRain'&&s.t>pool.t&&i>0&&s.playerHp<a[i-1].playerHp);});
    assert.notEqual(persistent.playerPose,'Hit','persistent pool must not stun movement');
    if(screenshot)await page.screenshot({path:screenshot+'/phase2-persist.png'});
    await page.keyboard.down('KeyD');
    try{await until(page,async()=> (await telemetry(page)).find(s=>s.t>persistent.t&&Math.abs(s.px-persistent.px)>2.0));} finally { await page.keyboard.up('KeyD'); }
    const now=(await telemetry(page)).at(-1);assert(now.playerHp>0);
    console.log('phase II actual pool damage',pool.t,pool.playerHp,'persistent after cast',persistent.t,persistent.playerHp,'walked out',now.px,now.playerHp);
   }else{
    const open=await until(page,async()=> (await telemetry(page)).find(s=>s.t>first.t&&s.enemyPose==='Open'));
    if(screenshot)await page.screenshot({path:screenshot+'/phase3-core.png'});
    const hint=await frame(page).locator('#ashes-duel-status').textContent();
    assert.match(hint,/Сердце открыто/);
    const end=await until(page,async()=> (await telemetry(page)).find(s=>s.t>open.t&&s.enemyPose!=='Open'));
    assert(end.t-open.t>=2.40,'actual core exposed for announced window');
    console.log('phase III actual rifts and core',first.t,open.t,end.t,open.playerHp,hint);
   }
   await page.locator('#training-exit').click();
  }
  assert.deepEqual(errors,[]);
  console.log('PASS actual training phases '+selectedPhases.join(',')+'; no campaign rewards/long-fight claim');
 }catch(e){console.error('failure',e.message,JSON.stringify((await telemetry(page).catch(()=>[])).slice(-10)),errors);throw e;}finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
