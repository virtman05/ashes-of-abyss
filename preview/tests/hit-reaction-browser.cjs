/* Real isolated practice, actual HP changes and authored hit/recovery logs.
 * HIT_URL=http://127.0.0.1:8000/preview/ node tests/hit-reaction-browser.cjs */
'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs');
const {chromium}=require('playwright');
const url=process.env.HIT_URL||'http://127.0.0.1:8000/preview/';
const chosen=(process.env.HIT_CLASSES||'samurai,barbarian,archer,mage').split(',');
const out=process.env.HIT_SCREENSHOTS;
const last=p=>p.evaluate(()=>window.hitSamples.at(-1));
async function wait(p,fn,ms=120000){const end=Date.now()+ms;while(Date.now()<end){const s=await last(p);if(s&&fn(s))return s;await p.waitForTimeout(70);}throw Error('timed out '+JSON.stringify(await last(p)));}
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 const c=await browser.newContext({viewport:{width:720,height:540}});
 await c.addInitScript(()=>{window.__ashesTelemetry=true;window.hitSamples=[];window.addEventListener('ashes-combat-telemetry',e=>window.hitSamples.push(e.detail));});
 const p=await c.newPage(),errors=[],logs=[];
 p.on('console',m=>{if(m.text().includes('Playing authored clip'))logs.push(m.text());});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 if(out)fs.mkdirSync(out,{recursive:true});
 try {
  for(const name of chosen){
   logs.length=0;await p.goto(new URL('arena/index.html?quality=low&samurai&class='+name,url).href);
   await p.locator('canvas').focus();
   await p.keyboard.down('KeyW');
   let approach;
   try{approach=await wait(p,s=>s.t>0&&Math.hypot(s.ex-s.px,s.ez-s.pz)<1.50);}finally{await p.keyboard.up('KeyW');}
   const first=await wait(p,s=>s.playerHp<approach.playerHp&&s.playerPose==='Hit');
   const expected=logs.find(m=>/Playing authored clip (HitReaction|Hit|HeavyRecoil) \(player\)/.test(m));
   await wait(p,s=>s.t>first.t+.05&&logs.some(m=>/Playing authored clip (HitReaction|Hit|HeavyRecoil) \(player\)/.test(m)));
   if(out)await p.screenshot({path:out+'/'+name+'-hit.png'});
   const recovered=await wait(p,s=>s.t>first.t&&['Idle','Walk','Run'].includes(s.playerPose));
   assert(recovered.playerHp>0,'should recover from real hit');
   console.log(name,JSON.stringify({damage:approach.playerHp-first.playerHp,t:first.t,pose:first.playerPose,recovery:recovered.t,clip:expected||logs.find(m=>/Playing authored clip (HitReaction|Hit|HeavyRecoil) \(player\)/.test(m))}));
  }
  assert.deepEqual(errors,[]);
  console.log('PASS actual received damage, hit animation and recovery for '+chosen.join(','));
 }catch(e){if(out)await p.screenshot({path:out+'/failure.png'}).catch(()=>{});console.error(e.message,logs,errors);throw e;}finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
