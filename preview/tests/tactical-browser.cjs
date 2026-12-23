/* Exact normal CI artifact tactical practice smoke. No campaign, synthetic HP,
 * hidden phase jump, injected state, or patched game code. Read-only telemetry
 * and ordinary keyboard input. 
 * NODE_PATH=... CHROMIUM_SPARTICUZ=1 TACTICAL_URL=http://127.0.0.1:8262/preview/ node tactical-browser.cjs
 */
'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs');
const {chromium}=require('playwright');
const url=process.env.TACTICAL_URL||'http://127.0.0.1:8262/preview/';
const chosen=(process.env.TACTICAL_CASES||'bow,barbarian').split(',');
const out=process.env.TACTICAL_SCREENSHOTS;
const wall=Number(process.env.TACTICAL_WALL_MS||180000);
const samples=p=>p.evaluate(()=>window.tacticalSamples||[]);
const last=async p=>(await samples(p)).at(-1);
const status=p=>p.locator('#ashes-duel-technique').textContent();
const dist=s=>Math.hypot(s.ex-s.px,s.ez-s.pz);
const free=s=>['Idle','Walk','Run'].includes(s?.playerPose);
async function until(p,check,ms=wall){
 const end=Date.now()+ms;while(Date.now()<end){const v=await check();if(v)return v;await p.waitForTimeout(70);}
 throw Error('timed out '+JSON.stringify(await last(p)));
}
async function approach(p,range){
 await p.locator('canvas').focus();
 await p.keyboard.down('KeyW');
 try{return await until(p,async()=>{const s=await last(p);return s&&s.t>0&&dist(s)<=range&&s.playerHp>0&&s;});}
 finally{await p.keyboard.up('KeyW');}
}
async function begin(p,query){
 await p.goto(new URL('arena/index.html?quality=low&samurai&'+query,url).href);
 assert(await p.evaluate(()=>self===top),'direct standalone practice expected');
 await p.locator('canvas').focus();
}
function shotRow(rows,start){
 const first=rows.findIndex((s,i)=>i>start&&s.playerPose==='Shoot(Normal)'&&rows[i-1].playerPose!=='Shoot(Normal)');
 if(first<0)return null;
 const released=rows.findIndex((s,i)=>i>=first&&s.released==='Normal');
 if(released<0)return null;
 return {first:rows[first],previous:rows[first-1],release:rows[released],draw:rows[released].t-rows[first-1].t,firstIndex:first,releaseIndex:released};
}
async function testBow(p,logs,weapon){
 logs.length=0;
 await begin(p,'class=archer&weapon='+weapon);
 await p.keyboard.down('KeyD');
 try{await until(p,async()=>{const s=await last(p);return s&&s.t>0&&s;});}finally{await p.keyboard.up('KeyD');}
 await until(p,async()=>{const s=await last(p);return free(s)&&s;});
 if(out)await p.screenshot({path:out+'/'+weapon+'-ready.png'});
 const marker=(await samples(p)).length-1;
 await p.keyboard.down('KeyX');
 let shot;
 try{shot=await until(p,async()=>shotRow(await samples(p),marker));}
 finally{await p.keyboard.up('KeyX');}
 const expected=weapon==='longbow'?.34:.24;
 assert(shot.draw>=expected-0.002&&shot.draw<=expected+0.052,
   'normal draw release outside one real 50ms frame: '+JSON.stringify(shot));
 assert(shot.release.enemyHp===shot.previous.enemyHp,'release is separate from later projectile hit');
 const hit=await until(p,async()=>{
  const rows=await samples(p);
  return rows.find((s,i)=>i>shot.releaseIndex&&s.incoming==='Normal'&&s.enemyHp<shot.previous.enemyHp);
 });
 const damage=shot.previous.enemyHp-hit.enemyHp;
 assert.equal(damage,weapon==='longbow'?12:9,'actual ordinary projectile damages target');
 assert(logs.some(m=>/Playing authored clip Bow(?:Focus|Strafe) \(player\)/.test(m)),'missing actual bow clip log');
 const geometry=logs.some(m=>m.includes('Equipped longbow geometry: extended limbs at original grip'));
 assert.equal(geometry,weapon==='longbow','only the Longbow loadout should extend actual bow geometry');
 if(out)await p.screenshot({path:out+'/'+weapon+'-after-hit.png'});
 const result={weapon,startedAt:shot.previous.t,firstShoot:shot.first.t,release:shot.release.t,draw:shot.draw,hit:hit.t,damage,geometry,logs:logs.filter(m=>/longbow geometry|Eirin released|BowFocus|BowStrafe/.test(m))};
 console.log('actual bow',JSON.stringify(result));return result;
}
async function testCounter(p,logs){
 logs.length=0;
 // Iron Bastion phase I naturally raises guard then uses a direct Windup.
 // A timed Barbarian C should block a real incoming strike, not grant a buff
 // merely on keypress; the next landed Q must consume the four-second buff.
 await begin(p,'class=barbarian&mini&shield');
 const ready=await approach(p,1.52);
 assert(ready.playerHp>0);
 assert(!(await status(p)).includes('Ответный раскол'),'counter not present before real defense');
 let windup=await until(p,async()=>{
  const rows=await samples(p),s=rows.at(-1);if(!s||s.enemyPose!=='Windup'||!free(s))return false;
  let i=rows.length-1;while(i>0&&rows[i-1].enemyPose==='Windup')i--;
  if(s.t-rows[i].t>0.34)return false;
  return rows[i];
 });
 await until(p,async()=>{const s=await last(p);return s&&s.enemyPose==='Windup'&&s.t>=windup.t+.16&&s;});
 await p.keyboard.down('KeyC');
 let guard;
 try{guard=await until(p,async()=> (await samples(p)).find(s=>s.playerPose==='Parry'&&s.t>=windup.t));}
 finally{await p.keyboard.up('KeyC');}
 const block=await until(p,async()=>{
  const rows=await samples(p);
  return rows.find(s=>s.t>=guard.t&&/^Block\(/.test(s.cue));
 });
 assert(block.playerHp<guard.playerHp&&block.playerHp>0,'must be actual reduced incoming damage');
 assert.equal(block.enemyHp,guard.enemyHp,'block is defense, not enemy damage');
 const visible=await until(p,async()=>{const t=await status(p);return /Ответный раскол.*4 с/.test(t)&&t;});
 if(out)await p.screenshot({path:out+'/barbarian-counter-earned.png'});
 const freeAt=await until(p,async()=>{const s=await last(p);return s&&s.t>=block.t&&free(s)&&s;});
 assert(freeAt.t-block.t<1.6,'counter still available after actual defense recovery');
 const before=freeAt.enemyHp;
 await p.keyboard.down('KeyQ');
 let dash;
 try{dash=await until(p,async()=> (await samples(p)).find(s=>s.t>=freeAt.t&&s.playerPose==='Dash'));}
 finally{await p.keyboard.up('KeyQ');}
 const hit=await until(p,async()=>{
  const rows=await samples(p);return rows.find(s=>s.t>=dash.t&&s.enemyHp<before&&/^Dash\(/.test(s.cue));
 });
 const damage=before-hit.enemyHp;
 assert(damage>=52,'base 27 + genuine counter 25 with armor penetration or open bonus: '+damage);
 assert(hit.t-block.t<4.0,'hit must precede natural expiration of counter');
 const consumed=await until(p,async()=>{const s=await status(p);return !s.includes('Ответный раскол')&&s;});
 assert(!(consumed||'').includes('Ответный раскол'));
 if(out)await p.screenshot({path:out+'/barbarian-counter-spent.png'});
 console.log('actual barbarian defense and counter',JSON.stringify({windup:windup.t,guard:guard.t,block:block.t,blockCue:block.cue,playerHp:guard.playerHp+'→'+block.playerHp,visible,dash:dash.t,hit:hit.t,damage,consumed,logs:logs.filter(m=>/Playing authored clip.*\(player\)/.test(m))}));
}
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 const c=await browser.newContext({viewport:{width:720,height:540}});
 await c.addInitScript(()=>{window.__ashesTelemetry=true;window.tacticalSamples=[];window.addEventListener('ashes-combat-telemetry',e=>window.tacticalSamples.push(e.detail));});
 const p=await c.newPage(),errors=[],logs=[];
 p.on('console',m=>{const t=m.text();if(/Equipped longbow geometry|Eirin released|Playing authored clip/.test(t))logs.push(t);});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 if(out)fs.mkdirSync(out,{recursive:true});
 try{
  if(chosen.includes('bow')){
   const recurve=await testBow(p,logs,'recurve');
   const longbow=await testBow(p,logs,'longbow');
   assert(longbow.draw-recurve.draw>=.05&&longbow.draw-recurve.draw<=.15,'actual Longbow draw difference');
   console.log('PASS real recurve and longbow draw, actual geometry and ordinary projectile damage',longbow.draw-recurve.draw);
  }
  if(chosen.includes('barbarian')){
   await testCounter(p,logs);
   console.log('PASS actual timed Barbarian block, visible four-second counter, landed Q and consumption');
  }
  assert.deepEqual(errors,[]);
  console.log('PASS exact normal tactical practice smoke (no campaign reward claims)');
 }catch(e){if(out)await p.screenshot({path:out+'/failure.png'}).catch(()=>{});console.error('failure',e.message,JSON.stringify((await samples(p).catch(()=>[])).slice(-10)),logs,errors);throw e;}finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
