/* Real isolated practice input, no forged combat state/health/phase. Each skill
 * starts in a fresh arena to observe actual authored motion, release/contact
 * and visual presentation. Optional screencast snapshots are captured directly.
 * SKILL_URL=http://127.0.0.1:8000/preview/ node tests/skills-browser.cjs
 */
'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs');
const {chromium}=require('playwright');
const url=process.env.SKILL_URL||'http://127.0.0.1:8000/preview/';
const chosen=(process.env.SKILL_CLASSES||'samurai,barbarian,archer,mage').split(',');
const skills=(process.env.SKILL_KEYS||'Q,E,F').split(',');
const out=process.env.SKILL_SCREENSHOTS;
const expected={
 samurai:{Q:['Dash','CombatDash'],E:['Heavy','CombatSweep'],F:['Ultimate(Samurai)','UltimateMoon']},
 barbarian:{Q:['Dash','CombatDash'],E:['Heavy','AxeSlam'],F:['Ultimate(Barbarian)','UltimateQuake']},
 archer:{Q:['Shoot(Pierce)','BowPierce'],E:['Shoot(Volley)','BowVolley'],F:['Ultimate(Archer)','UltimateRain']},
 mage:{Q:['Shoot(Pierce)','MagePower'],E:['Heavy','MageArea'],F:['Ultimate(Mage)','UltimateStar']}
};
const samples=p=>p.evaluate(()=>window.skillSamples||[]);
const last=async p=>(await samples(p)).at(-1);
async function until(p,pred,max=120000){
 const end=Date.now()+max;while(Date.now()<end){let s=await last(p);if(s&&pred(s))return s;await p.waitForTimeout(80);}
 throw Error('timed out '+JSON.stringify(await last(p)));
}
const free=s=>['Idle','Walk','Run'].includes(s.playerPose);
const dist=s=>Math.hypot(s.ex-s.px,s.ez-s.pz);
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 const c=await browser.newContext({viewport:{width:720,height:540}});
 await c.addInitScript(()=>{window.__ashesTelemetry=true;window.skillSamples=[];window.addEventListener('ashes-combat-telemetry',e=>window.skillSamples.push({...e.detail,wall:(performance.timeOrigin+performance.now())/1000}));});
 const p=await c.newPage(),errors=[],logs=[];p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 p.on('console',m=>{if(m.text().includes('Playing authored clip'))logs.push(m.text());});
 let captures=[];let cdp;
 if(out){fs.mkdirSync(out,{recursive:true});cdp=await c.newCDPSession(p);cdp.on('Page.screencastFrame',e=>{captures.push({t:e.metadata.timestamp??Date.now()/1000,data:e.data});if(captures.length>250)captures.shift();void cdp.send('Page.screencastFrameAck',{sessionId:e.sessionId}).catch(()=>{});});await cdp.send('Page.startScreencast',{format:'jpeg',quality:90,maxWidth:720,maxHeight:540,everyNthFrame:1});}
 try {
  for(const name of chosen)for(const key of skills){
   const [pose,clip]=expected[name][key],melee=['samurai','barbarian'].includes(name);
   logs.length=0;captures=[];
   await p.goto(new URL('arena/index.html?quality=low&samurai&mini&class='+name,url).href,{waitUntil:'domcontentloaded',timeout:180000});
   await p.locator('canvas').focus({timeout:180000});
   await p.keyboard.down('KeyW');
   try{await until(p,s=>s.t>0&&(melee?dist(s)<(key==='Q'?2.9:1.75):dist(s)<5.5));}finally{await p.keyboard.up('KeyW');}
   const ready=await until(p,s=>free(s)&&s.playerHp>0);
   await p.keyboard.press('Key'+key);
   const started=await until(p,s=>s.t>=ready.t&&s.playerPose===pose);
   const first=await until(p,s=>s.t>started.t&&(s.enemyHp<started.enemyHp||s.released||s.ultimateBits||s.playerPose!==pose||!free(s)&&s.t>started.t+0.65));
   // Real pose selection plus release/contact should be visible in raw telemetry.
   const end=await until(p,s=>s.t>started.t+0.15&&s.playerPose!==pose);
   const rows=(await samples(p)).filter(s=>s.t>=started.t&&s.t<=end.t);
   assert(logs.some(m=>m.includes('Playing authored clip '+clip+' (player)')),'expected authored '+clip+' '+logs.join(';'));
   const released=rows.filter(s=>s.released).map(s=>s.released);
   const damaged=rows.some(s=>s.enemyHp<started.enemyHp);
   const impacts=rows.filter(s=>s.ultimateBits).length;
   if(out){
    const moment=rows.find(s=>s.ultimateBits||s.enemyHp<started.enemyHp)||rows.find(s=>s.released)||rows.find(s=>s.t>=started.t+.25)||first;
    for(const [suffix,offset] of [['',.20],['-contact',0],['-after',.45]]){
     const wanted=moment.wall+offset;
     const captured=captures.reduce((best,f)=>Math.abs(f.t-wanted)<Math.abs((best?.t??1e12)-wanted)?f:best,null);
     if(captured)fs.writeFileSync(out+'/'+name+'-'+key+suffix+'.jpg',Buffer.from(captured.data,'base64'));
    }
   }
   console.log(name,key,JSON.stringify({pose,clip,start:started.t,end:end.t,released,damaged,impacts,hp:end.playerHp,enemyHp:end.enemyHp}));
  }
  assert.deepEqual(errors,[]);
  console.log('PASS real practice clip selection and contact/release observation; misses/interruption are not hidden');
 }catch(e){if(out)await p.screenshot({path:out+'/failure.png'}).catch(()=>{});console.error(e.message,logs,errors);throw e;}finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
