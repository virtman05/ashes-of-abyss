/* Exact real normal or gated Mage practice. Observe actual one hood mount and
 * actual visual screenshot; no injected HP, player state or camera. */
'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs');
const {chromium}=require('playwright');
const url=process.env.MAGE_URL||'http://127.0.0.1:8000/preview/arena/index.html?quality=low&samurai&class=mage';
const output=process.env.MAGE_OUT||'/tmp/ashes-mage-hood';
const group=new URL(url).searchParams.has('group-training'),head=group?'plain':new URL(url).searchParams.get('head')||'plain';
async function until(p,check,ms=240000){const end=Date.now()+ms;while(Date.now()<end){const v=await check();if(v)return v;await p.waitForTimeout(100);}throw Error('timed out waiting for actual Mage rig');}
(async()=>{
 fs.mkdirSync(output,{recursive:true});
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 try{
 const c=await browser.newContext({viewport:{width:720,height:640}});
 await c.addInitScript(()=>{window.__ashesTelemetry=true;window.samples=[];window.addEventListener('ashes-combat-telemetry',e=>samples.push(e.detail));});
 const p=await c.newPage(),errors=[],logs=[];
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 p.on('console',m=>{if(/Mage open hood mounted|Equipped geometry|rig .*ready|Samurai rig ready/.test(m.text()))logs.push(m.text());});
 await p.goto(url);await p.locator('#ashes-duel-sound').waitFor({timeout:240000});
 await until(p,async()=>group?[0,1,2].every(id=>logs.some(x=>x.includes('Group rig '+id+' ready'))):['player','target'].every(id=>logs.some(x=>x.includes('Samurai rig ready: '+id))));
 const hood=logs.filter(x=>x.includes('Mage open hood mounted')),headMounts=logs.filter(x=>x.includes('Equipped geometry:')&&x.includes(' Head on animated Head'));
 if(head==='plain'){assert.equal(hood.length,1);assert(hood[0].includes('animated Head ('+(group?'group':'normal')+')'));assert.equal(headMounts.length,0);}
 else{assert.equal(hood.length,0,'equipped headwear must replace plain mage hood');assert.equal(headMounts.length,1);assert(headMounts[0].includes(head[0].toUpperCase()+head.slice(1)+' Head on animated Head'));}
 await p.screenshot({path:output+'/mage-'+(group?'group':'normal')+'-'+head+'-idle.png',timeout:90000});
 if(!group&&head==='plain'){
  await p.locator('canvas').focus();await p.keyboard.down('KeyD');
  try{await until(p,async()=>p.evaluate(()=>samples.length>=5));}finally{await p.keyboard.up('KeyD');}
  await p.keyboard.press('KeyF');await until(p,async()=>p.evaluate(()=>samples.some(s=>s.playerPose==='Ultimate(Mage)')));
  try{await p.screenshot({path:output+'/mage-normal-F.png',timeout:90000});}catch(e){console.log('optional F screenshot timeout',e.message);}
 }
 assert.deepEqual(errors,[]);assert.equal(await p.evaluate(()=>localStorage.getItem('ashes-harness-run-v4')),null);
 console.log('PASS actual Mage head fixture',head,JSON.stringify({hood,headMounts}),'no campaign save; idle screenshot requires visual floor inspection');
 await c.close();
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
