/* Actual Chromium input and authored clip smoke; no campaign save writes.
 * DEFENSE_URL=http://127.0.0.1:8000/preview/ node tests/defense-browser.cjs */
'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs');
const {chromium}=require('playwright');
const url=process.env.DEFENSE_URL||'http://127.0.0.1:8000/preview/';
const chosen=(process.env.DEFENSE_CLASSES||'samurai,barbarian,archer,mage').split(',');
const out=process.env.DEFENSE_SCREENSHOTS;
const clips={samurai:['BladeRoll','BladeGuard'],barbarian:['AxeRoll','AxeGuard'],archer:['CombatRoll','CombatBackstep'],mage:['MageRoll','MageWard']};
const last=p=>p.evaluate(()=>window.defenseSamples.at(-1));
async function wait(p,fn,ms=120000){
 const end=Date.now()+ms;while(Date.now()<end){const a=await last(p);if(a&&fn(a))return a;await p.waitForTimeout(30);}
 throw Error('timed out '+JSON.stringify(await last(p)));
}
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 const c=await browser.newContext({viewport:{width:720,height:540}});
 await c.addInitScript(()=>{window.__ashesTelemetry=true;window.defenseSamples=[];window.addEventListener('ashes-combat-telemetry',e=>window.defenseSamples.push(e.detail));});
 const p=await c.newPage(),errors=[],logs=[];
 p.on('console',m=>{if(m.text().includes('Playing authored clip'))logs.push(m.text());});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 if(out)fs.mkdirSync(out,{recursive:true});
 try {
  for(const name of chosen){
   logs.length=0;
   await p.goto(new URL('arena/index.html?quality=low&samurai&class='+name,url).href);
   await p.locator('canvas').focus();
   await p.keyboard.down('KeyD');
   try { await wait(p,s=>s.t>0); } finally { await p.keyboard.up('KeyD'); }
   if(name==='archer')await p.keyboard.down('KeyX');else await p.keyboard.press('KeyX');
   const attack=await wait(p,s=>/^(Light|Shoot)\(/.test(s.playerPose));
   await p.keyboard.down('KeyD');
   await p.keyboard.down('Space');
   const roll=await wait(p,s=>s.playerPose==='Dodge'&&s.t>=attack.t);
   await p.keyboard.up('Space');await p.keyboard.up('KeyD');
   assert(roll.t-attack.t<0.24,'held attack must cancel promptly to roll');
   assert(attack.stamina-roll.stamina>=18,'must spend real stamina');
   if(out)await p.screenshot({path:out+'/'+name+'-roll.png'});
   if(name!=='archer'){await wait(p,s=>s.t>roll.t&&/^(Idle|Run|Walk)$/.test(s.playerPose));await p.keyboard.press('KeyX');}
   const after=await wait(p,s=>s.t>roll.t&&/^(Light|Shoot)\(/.test(s.playerPose));
   assert(after.t-roll.t<1.6,'attack returns after dodge');
   assert(Math.hypot(after.px-roll.px,after.pz-roll.pz)>1.9,'real displacement');
   await p.keyboard.down('KeyC');
   const defense=await wait(p,s=>s.t>=after.t&&(name==='archer'?s.playerPose==='Backstep':s.playerPose==='Parry'));
   await p.keyboard.up('KeyC');if(name==='archer')await p.keyboard.up('KeyX');
   assert(defense.t-after.t<0.24,'held attack must cancel promptly to C');
   if(name==='samurai'||name==='barbarian')assert(after.stamina-defense.stamina>=10,'C must spend stamina when canceling');
   if(out)await p.screenshot({path:out+'/'+name+'-defense.png'});
   assert(logs.some(m=>m.includes('Playing authored clip '+clips[name][0]+' (player)')),'expected authored roll: '+logs.join(';'));
   assert(logs.some(m=>m.includes('Playing authored clip '+clips[name][1]+' (player)')),'expected authored defense: '+logs.join(';'));
   console.log(name,name==='archer'?'actual held X → roll → resumed X → C':'actual attack → roll → next attack → C',JSON.stringify({attack:attack.t,roll:roll.t,after:after.t,defense:defense.t,stamina:roll.stamina,playerHp:defense.playerHp,logs:logs.filter(x=>x.includes('(player)'))}));
  }
  assert.deepEqual(errors,[]);
  console.log('PASS real browser attack cancel, resource spend and movement for '+chosen.join(','));
 }catch(e){if(out)await p.screenshot({path:out+'/failure.png'}).catch(()=>{});console.error('failure',e.message,logs,errors);throw e;}finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
