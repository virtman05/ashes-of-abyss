/* Same exact normal practice. Real backward key input turns avatar toward
 * camera; no debug camera/animation/state injection. Fixture only. */
'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs');
const {chromium}=require('playwright');
const root=process.env.KIT_URL||'http://127.0.0.1:8293/preview/arena/index.html?quality=low&samurai&class=archer';
const out=process.env.KIT_OUT||'/tmp/a64-kit-exact-evidence/turn';
const fighter=new URL(root).searchParams.get('class')||'samurai',cases=(process.env.KIT_CASES||'plain,guard,wind').split(',');
async function until(p,check,ms=240000){const end=Date.now()+ms;while(Date.now()<end){const r=await check();if(r)return r;await p.waitForTimeout(100);}throw Error('timed out waiting for actual turn');}
(async()=>{
 fs.mkdirSync(out,{recursive:true});
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 try{
 const c=await browser.newContext({viewport:{width:720,height:640}});
 await c.addInitScript(()=>{window.__ashesTelemetry=true;window.samples=[];window.addEventListener('ashes-combat-telemetry',e=>samples.push(e.detail));});
 const p=await c.newPage(),errors=[],logs=[];
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 p.on('console',m=>{if(/Equipped geometry|Samurai rig ready/.test(m.text()))logs.push(m.text());});
 const read=()=>p.evaluate(()=>window.samples);
 for(const set of cases){
  logs.length=0;const url=new URL(root);url.searchParams.set('head',set);url.searchParams.set('hands','plain');url.searchParams.set('feet','plain');
  await p.goto(url.href);await p.locator('#ashes-duel-sound').waitFor({timeout:240000});
  await until(p,async()=>logs.some(x=>x.includes('Samurai rig ready: player'))&&logs.some(x=>x.includes('Samurai rig ready: target')));
  const mounts=logs.filter(x=>x.includes('Equipped geometry:'));assert.equal(mounts.length,set==='plain'?0:1);if(set!=='plain')assert(mounts[0].includes('Equipped geometry: '+set[0].toUpperCase()+set.slice(1)+' Head on animated Head'));
  await p.locator('canvas').focus();await p.keyboard.down('KeyS');
  let turn;
  try{turn=await until(p,async()=> (await read()).find(x=>x.playerPose==='Run'&&x.pz>=4.25&&x.playerHp>0));}finally{await p.keyboard.up('KeyS');}
  const idle=await until(p,async()=>{const s=(await read()).at(-1);return s&&s.playerPose==='Idle'&&s.playerHp>0&&s;});
  console.log('ACTUAL TURN',fighter,set,JSON.stringify({turn:{t:turn.t,px:turn.px,pz:turn.pz,pose:turn.playerPose},idle:{t:idle.t,px:idle.px,pz:idle.pz,pose:idle.playerPose,hp:idle.playerHp},mounts:logs.filter(x=>x.includes('Equipped geometry:'))}));
  try{await p.screenshot({path:out+'/'+fighter+'-'+set+'-turned.png',timeout:90000});}catch(e){console.log('screenshot timeout',e.message);}
  console.log('AT SCREENSHOT',JSON.stringify((await read()).at(-1)));
  assert.equal(await p.evaluate(()=>localStorage.getItem('ashes-harness-run-v4')),null);
 }
 assert.deepEqual(errors,[]);await c.close();console.log('PASS actual head-only facing turn fixtures; screenshots need visual inspection, not all-frame clipping proof');
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
