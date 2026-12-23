/* Gated real-input browser acceptance. Requires a separate artifact compiled
 * with --features group-core. Direct top-level training only, no campaign/map.
 * NODE_PATH=... CHROMIUM_SPARTICUZ=1 GROUP_URL=http://127.0.0.1:8260/preview/arena/index.html?group-training&class=barbarian node tests/group-scene-browser.cjs
 * GROUP_WIN=1 additionally tries a complete ordinary real-input victory.
 * No game state is written or injected: telemetry listeners are read-only.
 */
'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs');
const { chromium }=require('playwright');
const url=process.env.GROUP_URL||'http://127.0.0.1:8260/preview/arena/index.html?group-training&class=barbarian';
const shots=process.env.GROUP_SCREENSHOTS;
const wall=Number(process.env.GROUP_WALL_MS||180000);
const until=async(page,check,ms=wall)=>{const end=Date.now()+ms;while(Date.now()<end){const v=await check();if(v)return v;await page.waitForTimeout(80);}throw Error('timed out waiting for real group training state');};
const last=page=>page.evaluate(()=>window.groupLast);
const samples=page=>page.evaluate(()=>window.groupSamples||[]);
const free=s=>['Idle','Walk','Run'].includes(s?.pose);
const living=s=>[{i:0,hp:s.hp0,x:s.x0,z:s.z0},{i:1,hp:s.hp1,x:s.x1,z:s.z1}].filter(e=>e.hp>0).map(e=>({...e,d:Math.hypot(e.x-s.x,e.z-s.z)})).sort((a,b)=>a.d-b.d);
const direction=(s,e)=>Math.abs(e.x-s.x)>Math.abs(e.z-s.z)?(e.x>s.x?'KeyD':'KeyA'):(e.z>s.z?'KeyS':'KeyW');
const storage=p=>p.evaluate(()=>[localStorage.getItem('ashes-harness-run-v4'),localStorage.getItem('ashes-harness-combat-v1')]);
async function pulse(page,key){
 const before=(await last(page))?.clock;
 await page.keyboard.down(key);
 try{await until(page,async()=>{const s=await last(page);return s&&s.clock>=before+0.07;},10000);}catch{}
 finally{await page.keyboard.up(key);}
}
async function approach(page,ready,farthest=false){
 let held=null;
 try{
  return await until(page,async()=>{
   const s=await last(page);if(!s||!s.modelReady)return false;
   if(s.hp===0)throw Error('defeat before approach');
   const enemies=living(s);if(!enemies.length)return false;
   if(ready(s,enemies)){if(held){await page.keyboard.up(held);held=null;}return s;}
   const target=farthest?enemies.at(-1):enemies[0];
   const next=direction(s,target);
   if(next!==held){if(held)await page.keyboard.up(held);await page.keyboard.down(next);held=next;}
   return false;
  });
 }finally{if(held)await page.keyboard.up(held).catch(()=>{});}
}
async function reset(page){
 await page.keyboard.down('KeyR');
 try{await until(page,async()=>{const s=await last(page);return s?.clock===0&&s.hp===120&&s.hp0===96&&s.hp1===112&&s.q===0&&s.e===0&&s.rage===0;});}finally{await page.keyboard.up('KeyR');}
}
async function waitReady(page){
 await until(page,async()=>{const s=await last(page);return s?.modelReady&&s.hp===120&&s.hp0===96&&s.hp1===112;});
 await page.locator('canvas').focus();
}
async function scenario(page,key,ready,multi=false){
 for(let attempt=0;attempt<3;attempt++){
  await reset(page);
  await approach(page,(s,enemies)=>free(s)&&ready(enemies),multi);
  const start=(await last(page)).clock;
  const first=(await samples(page)).length;
  await pulse(page,key);
  const outcome=await until(page,async()=>{
   const a=await samples(page);
   const hit=a.slice(first).find(s=>s.clock>=start&&(s.hit0>0||s.hit1>0));
   if(hit)return hit;
   const now=a.at(-1);
   if(now?.clock>=start+1.5||now?.hp===0)return {failed:true,now};
   return false;
  });
  if(!outcome.failed&&(!multi||outcome.hit0>0&&outcome.hit1>0))return outcome;
 }
 throw Error('real input '+key+' never produced expected contact');
}
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 const c=await browser.newContext({viewport:{width:720,height:540}});
 const page=await c.newPage(),errors=[];
 page.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 page.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 try{
  await c.addInitScript(()=>{window.__ashesGroupTelemetry=true;window.groupSamples=[];window.addEventListener('ashes-group-telemetry',e=>{window.groupLast=e.detail;window.groupSamples.push(e.detail);});});
  await page.goto(url);
  assert(await page.evaluate(()=>self===top),'not an embedded campaign');
  const before=await storage(page);
  await waitReady(page);
  if(shots){fs.mkdirSync(shots,{recursive:true});await page.screenshot({path:shots+'/all-three-rigs.png'});}
  console.log('actual three rigs ready',await last(page));
  const x=await scenario(page,'KeyX',a=>a[0].d<=1.57);
  assert((x.hit0>0)!==(x.hit1>0),'X must hit exactly one real enemy');
  assert.equal(96-x.hp0,x.hit0);assert.equal(112-x.hp1,x.hit1);
  assert.equal(x.hit0+x.hit1,22);assert.equal(x.rage,15);
  console.log('X actual independent contact',x.hit0,x.hit1,x.hp0,x.hp1);
  const q=await scenario(page,'KeyQ',a=>a[0].d<=2.70);
  assert((q.hit0>0)!==(q.hit1>0),'Q must hit exactly one real enemy');
  assert(q.q>0,'one shared Q cooldown started');
  assert.equal(96-q.hp0,q.hit0);assert.equal(112-q.hp1,q.hit1);
  assert.equal(q.hit0+q.hit1,27);
  console.log('Q actual independent contact',q.hit0,q.hit1,q.hp0,q.hp1,q.q);
  const e=await scenario(page,'KeyE',a=>a.length===2&&a.every(v=>v.d<=2.95),true);
  assert(e.hit0>0&&e.hit1>0,'one radial E cast must geometrically contact both');
  assert(e.e>0,'one shared E cooldown started');
  assert.equal(96-e.hp0,e.hit0);assert.equal(112-e.hp1,e.hit1);
  assert.equal(e.hit0,18);assert.equal(e.hit1,18);
  if(shots)await page.screenshot({path:shots+'/E-both-hit.png'});
  console.log('E actual both contacts',e.hit0,e.hit1,e.hp0,e.hp1,e.e);
  await reset(page);
  await approach(page,(s,a)=>a.length===2&&a.every(v=>v.d<2.1),true);
  const damaged=await until(page,async()=>{
   const all=await samples(page);
   // Last run begins at most recent clock == 0.
   const start=all.findLastIndex(s=>s.clock===0);
   const a=all.slice(start);
   const guard=a.find(s=>/^0:Hurt/.test(s.incoming));
   const sweeper=a.find(s=>/^1:Hurt/.test(s.incoming));
   return guard&&sweeper&&{guard,sweeper};
  });
  assert(damaged.guard.hp<120&&damaged.sweeper.hp<120);
  console.log('both independently damage same player',damaged.guard.incoming,damaged.sweeper.incoming);
  if(shots)await page.screenshot({path:shots+'/two-enemies-one-player.png'});
  // Ordinary keyboard approach, then time C to the actual locked Guard tell.
  let blocked=null;
  for(let attempt=0;attempt<3&&!blocked;attempt++){
   await reset(page);
   await approach(page,(s,a)=>a[0].d<=1.60);
   try {
    let windAt=null;
    await until(page,async()=>{
     const now=await last(page);
     const guard=(now.active===0&&now.target0==='Windup');
     if(!guard){windAt=null;return false;}
     if(windAt===null){
       const event=(await samples(page)).filter(v=>v.active===0&&v.target0==='Windup'&&v.clock<=now.clock).at(-1);
       // First consecutive Windup sample from current warning only.
       const all=(await samples(page)).filter(v=>v.clock<=now.clock);
       let i=all.length-1;while(i>0&&all[i-1].active===0&&all[i-1].target0==='Windup'&&all[i-1].clock<=all[i].clock)i--;
       windAt=all[i]?.clock??event?.clock??now.clock;
     }
     if(now.clock-windAt>=0.42){await pulse(page,'KeyC');return true;}
     return false;
    },30000);
    blocked=await until(page,async()=>{
     const all=await samples(page);return all.slice(all.findLastIndex(v=>v.clock===0)).find(v=>/^0:Block/.test(v.incoming));
    },15000);
   }catch{}
  }
  assert(blocked,'real timed C block must occur');
  const trace=await samples(page), i=trace.findIndex(v=>v.clock===blocked.clock&&v.incoming===blocked.incoming&&v.hp===blocked.hp&&v.rage===blocked.rage);
  assert(i>0);assert.equal(trace[i-1].hp-blocked.hp,6);assert.equal(blocked.rage,Math.min(100,trace[i-1].rage+25));
  console.log('actual partial block',blocked.incoming,blocked.hp,blocked.rage);
  assert.deepEqual(await storage(page),before,'training must not modify campaign save/checkpoint');
  assert.deepEqual(errors,[]);
  console.log('PASS actual group training contacts; no campaign exposure/rewards');
 }catch(e){console.error('failure',e.message,JSON.stringify((await samples(page).catch(()=>[])).slice(-8)),errors);throw e;}finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
