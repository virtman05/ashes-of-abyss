/* Run against served complete artifact after rebuilding; ordinary practice UI.
 * NODE_PATH=... CHROMIUM_SPARTICUZ=1 POSE_URL=http://127.0.0.1:8000/preview/ POSE_SCREENSHOTS=/tmp/poses node tests/boss-pose-browser.cjs
 * This verifies selection of the actual authored animation and captures the
 * visible rendering mid-action. It is not campaign or physical-device proof.
 */
'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs');
const {chromium}=require('playwright');
const url=process.env.POSE_URL||'http://127.0.0.1:8000/preview/';
const shots=process.env.POSE_SCREENSHOTS||'/tmp/ashes-boss-poses';
const cases=[
 ['bastion-guard',2,'Железный бастион · дозор','Guard','BastionBrace',.4],
 ['bastion-charge',3,'Железный бастион · дозор','Lunge','BastionCharge',.25],
 ['queen-seal',1,'Испытание: Королева пепла','Cast','QueenSeal',.35],
 ['queen-meteor',2,'Испытание: Королева пепла','MeteorRain','QueenMeteor',.85],
];
const selected=process.env.POSE_CASES?.split(',')||cases.map(c=>c[0]);
const frame=p=>p.frameLocator('iframe');
async function telemetry(p){return frame(p).locator('canvas').evaluate(()=>window.poseSamples||[]);}
async function until(page,check,ms=180000){
 const end=Date.now()+ms;while(Date.now()<end){let v;try{v=await check();}catch{}if(v)return v;await page.waitForTimeout(70);}
 throw Error('timed out waiting for actual arena state');
}
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);const context=await browser.newContext({viewport:{width:720,height:540}});
 const page=await context.newPage(),errors=[],logs=[];
 page.on('console',m=>{if(m.text().includes('Playing authored clip'))logs.push(m.text());});
 page.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 page.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 await context.addInitScript(()=>{if(self!==top){window.__ashesTelemetry=true;window.poseSamples=[];window.addEventListener('ashes-combat-telemetry',e=>window.poseSamples.push(e.detail));}});
 fs.mkdirSync(shots,{recursive:true});
 try {
  for(const [id,phase,name,pose,clip,offset] of cases){
   if(!selected.includes(id))continue;
   logs.length=0;await page.goto(url);
   await page.locator('#camp-equipment').click();
   await page.locator('#class-archer').click();
   await page.locator('#camp-route').click();
   await page.locator('[data-practice-phase="'+phase+'"]').click();
   if(id.startsWith('bastion'))await page.getByText('Испытания мини-боссов (без наград)',{exact:true}).click();
   await page.getByRole('button',{name,exact:false}).last().click();
   await frame(page).locator('canvas').focus();
   await page.keyboard.down('KeyD');
   try{await until(page,async()=> (await telemetry(page)).find(s=>s.phase===phase&&s.t>0));} finally {await page.keyboard.up('KeyD');}
   const first=await until(page,async()=> (await telemetry(page)).find(s=>s.enemyPose===pose));
   // Wait while the intended pose is currently visible, rather than taking
   // a screenshot after an old state found in the historical record.
   const seen=await until(page,async()=>{
    const s=(await telemetry(page)).at(-1);
    return s?.enemyPose===pose&&s.t>=first.t+offset&&logs.some(m=>m.includes('Playing authored clip '+clip+' (enemy)'))&&s;
   });
   await page.screenshot({path:shots+'/'+id+'.png'});
   const last=(await telemetry(page)).at(-1);
   console.log(id,clip,'observed',seen.t,'phase',seen.phase,'HP',seen.playerHp,'at screenshot',last?.enemyPose,last?.t);
   assert(logs.some(m=>m.includes('Playing authored clip '+clip+' (enemy)')));
   await page.locator('#training-exit').click();
  }
  assert.deepEqual(errors,[]);
  console.log('PASS selected practice animation logs; screenshot files are actual browser captures');
 }catch(e){console.error(e.message,logs,errors);throw e;}finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
