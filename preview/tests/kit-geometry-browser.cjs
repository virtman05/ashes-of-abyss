/* Exact compiled practice, no campaign achievement/loot or save mutation.
 * Supported gear query selects explicit isolated loadout fixture only.
 * One sequential browser context, actual animated sockets logged by scene,
 * actual shot and roll input after static screenshot. */
'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs');
const {chromium}=require('playwright');
const root=process.env.KIT_URL||'http://127.0.0.1:8000/preview/arena/index.html?quality=low&samurai&class=archer';
const out=process.env.KIT_OUT||'/tmp/ashes-kit-geometry';
const setCases=(process.env.KIT_CASES||'plain,guard,wind').split(',');
async function until(p,check,ms=240000){
 const end=Date.now()+ms;while(Date.now()<end){const r=await check();if(r)return r;await p.waitForTimeout(100);}
 throw Error('timed out waiting for actual rig/action');
}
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
 for(const set of setCases){
  assert(['plain','guard','wind'].includes(set));logs.length=0;
  const url=new URL(root);url.searchParams.set('hands',set);url.searchParams.set('feet',set);
  await p.goto(url.href);await p.locator('#ashes-duel-sound').waitFor({timeout:240000});
  await until(p,async()=>logs.some(x=>x.includes('Samurai rig ready: player'))&&logs.some(x=>x.includes('Samurai rig ready: target')));
  const mounts=logs.filter(x=>x.includes('Equipped geometry:'));
  if(set==='plain')assert.equal(mounts.length,0);
  else{
   assert.equal(mounts.length,4,'actual paired forearm/shin accessory mounts only');
   const kind=set[0].toUpperCase()+set.slice(1);
   for(const [slot,joint] of [['Hands','lowerarm_l'],['Hands','lowerarm_r'],['Feet','calf_l'],['Feet','calf_r']])
    assert(mounts.some(x=>x.includes('Equipped geometry: '+kind+' '+slot+' on animated '+joint)),joint);
  }
  console.log('ACTUAL KIT FIXTURE',set,JSON.stringify(mounts));
  try{await p.screenshot({path:out+'/'+set+'-idle.png',timeout:90000});}catch(e){console.log('optional screenshot timeout',e.message);}
  await p.locator('canvas').focus();await p.keyboard.down('KeyX');
  try{await until(p,async()=> (await read()).find(x=>x.released==='Normal'&&x.playerHp>0));}finally{await p.keyboard.up('KeyX');}
  const shot=(await read()).find(x=>x.released==='Normal');assert(shot);
  // Real free/cancellable pose, not a direct state injection.
  await until(p,async()=>{const s=(await read()).at(-1);return s?.playerHp>0&&['Idle','Run','Walk'].includes(s.playerPose)&&s;});
  await p.keyboard.press('Space');const roll=await until(p,async()=> (await read()).find(x=>x.playerPose==='Dodge'));
  console.log('ACTUAL SHOT AND DODGE',set,JSON.stringify({shot:{t:shot.t,pose:shot.playerPose},roll:{t:roll.t,stamina:roll.stamina,pose:roll.playerPose}}));
  assert(roll.stamina<100);
  assert.equal(await p.evaluate(()=>localStorage.getItem('ashes-harness-run-v4')),null,'direct fixture cannot create a campaign save');
 }
 assert.deepEqual(errors,[]);await c.close();console.log('PASS plain/Guard/Wind real practice fixture mounts + real shot/roll; screenshots require visual inspection; no campaign grants');
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
