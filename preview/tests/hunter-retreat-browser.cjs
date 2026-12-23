/* Genuine direct ordinary Hunter phase practice. No write to simulation, no
 * artificial HP/time/pose changes, no campaign achievement. Inputs are real
 * keyboard events; read-only telemetry proves committed cues and contacts. */
'use strict';const assert=require('node:assert/strict'),fs=require('node:fs'),{chromium}=require('playwright');
const root=process.env.HUNTER_URL||'http://127.0.0.1:8293/preview/',out=process.env.HUNTER_OUT||'/tmp/a67-hunter-real',wall=Number(process.env.HUNTER_WALL||180000);fs.mkdirSync(out,{recursive:true});
const dist=s=>Math.hypot(s.ex-s.px,s.ez-s.pz),enemyDelta=(a,b)=>Math.hypot(a.ex-b.ex,a.ez-b.ez),free=s=>s&&['Idle','Walk','Run'].includes(s.playerPose);
(async()=>{const C=require('@sparticuz/chromium').default,b=await chromium.launch({executablePath:await C.executablePath(),args:C.args,headless:true});const c=await b.newContext({viewport:{width:720,height:540}});await c.addInitScript(()=>{window.__ashesTelemetry=true;window.samples=[];window.addEventListener('ashes-combat-telemetry',e=>samples.push(e.detail));});const p=await c.newPage(),errors=[],logs=[],held=new Set();p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url())});p.on('console',m=>logs.push(m.text()));const last=()=>p.evaluate(()=>samples.at(-1)),rows=()=>p.evaluate(()=>samples);
 async function wait(fn,t=wall){const end=Date.now()+t;while(Date.now()<end){let v;try{v=await fn();}catch{}if(v)return v;await p.waitForTimeout(35);}throw Error('timeout '+JSON.stringify(await last())+' logs '+logs.slice(-8).join('\n'));}
 async function key(k,down){if(held.has(k)===down)return;await p.keyboard[down?'down':'up'](k);if(down)held.add(k);else held.delete(k);}
 async function stop(){for(const k of [...held])await key(k,false)}
 async function moveToward(s){const dx=s.ex-s.px,dz=s.ez-s.pz;const wanted=[];if(Math.abs(dx)>.35)wanted.push(dx>0?'KeyD':'KeyA');if(Math.abs(dz)>.35)wanted.push(dz>0?'KeyS':'KeyW');for(const k of ['KeyW','KeyA','KeyS','KeyD'])await key(k,wanted.includes(k));}
 async function approach(radius,allowed=null){const end=Date.now()+wall;try{while(Date.now()<end){const s=await last();if(s&&s.playerHp<=0)throw Error('defeated during approach');if(s&&(!allowed||allowed(s))&&dist(s)<=radius)return s;if(s&&allowed&&!allowed(s))throw Error('opening ended before approach '+JSON.stringify(s));if(s)await moveToward(s);else await key('KeyW',true);await p.waitForTimeout(35);}throw Error('approach timeout');}finally{await stop();}}
 async function capture(name){const before=await last();try{await p.screenshot({path:out+'/'+name+'.png',timeout:45000});const after=await last();console.log('actual screenshot',name,JSON.stringify({before,after}));return {name,before,after};}catch(e){console.error('optional capture failed',e.message);return null;}}
 async function begin(phase){await stop();logs.length=0;await p.goto(new URL('arena/index.html?quality=low&samurai&mini&stalker&class=samurai&phase='+phase,root).href,{timeout:wall,waitUntil:'domcontentloaded'});await wait(()=>logs.some(x=>x.includes('Samurai rig ready: player'))&&logs.some(x=>x.includes('Samurai rig ready: target'))&&logs.some(x=>x.includes('Distinct enemy sculpture')&&/Hunter/i.test(x)));await p.locator('canvas').focus();}
 async function catchRetreat(phase,opened){
  // Stay within contact range during the complete real punish window. Do not
  // attack before the retreat is observed. A lateral movement sample must occur.
  if(dist(opened)>1.65)await approach(1.65,s=>s.enemyPose==='Open');
  const retreat=await wait(async()=>{const s=await last();return s?.enemyPose==='Retreat'&&s.t>opened.t?s:null;});
  assert(retreat.playerHp>0);const moved=await wait(async()=>{const s=await last();return s?.enemyPose==='Retreat'&&enemyDelta(s,retreat)>.08?s:null;});
  // Facing was established by genuine approach. Pursuit is an actual Q press,
  // not directly forcing target state. Verify next contact against saved HP.
  const facing=await last();await p.keyboard.press('KeyQ');
  const q=await wait(async()=>{const a=await rows();return a.find(s=>s.t>moved.t&&s.playerPose==='Dash'&&s.enemyPose==='Retreat');});
  const caught=await wait(async()=>{const a=await rows();return a.find((s,i)=>s.t>=q.t&&s.enemyPose==='Open'&&s.cue==='StalkerOpen'&&s.enemyHp<retreat.enemyHp&&a[i-1]?.enemyPose==='Retreat');});
  assert(caught.playerHp===retreat.playerHp,'Q catch not a free evade or damage mutation');assert(caught.t-moved.t<.65,'catch happens in actual retreat window');
  const result={phase,opened,retreat,moved,facing,q,caught,openDuration:retreat.t-opened.t,enemyMovement:enemyDelta(moved,retreat),damage:retreat.enemyHp-caught.enemyHp};console.log('actual pursuit catches retreat',JSON.stringify(result));return result;
 }
 try{
 for(const phase of [2,3]){
  await begin(phase);const reach=await approach(phase===2?1.38:2.9);const expected=phase===2?'CloseSlash(1)':'Lunge';
  const tell=await wait(async()=>{const a=await rows();return a.find(s=>s.phase===phase&&s.enemyPose===expected);});console.log('actual committed tell',phase,expected,'distance',dist(tell),JSON.stringify(tell));assert(phase===2?dist(tell)<=1.80:dist(tell)>1.65&&dist(tell)<=3.40);
  let defended;
  if(phase===2){
   // Close strike at .31/1.3 sec: the visible tell now allows precise parry.
   await p.keyboard.press('KeyC');defended=await wait(async()=>{const a=await rows();return a.find(s=>s.t>=tell.t&&s.cue==='Parry'&&s.enemyPose==='Countered');});
  }else{
   // Lunge locks facing at .40/1.4s, contacts at .68/1.4s. Real sideways
   // roll input after the visible tell; verify dodge/miss separately from HP.
   await wait(async()=>{const s=await last();return s?.enemyPose==='Lunge'&&s.t>=tell.t+.17?s:null;});
   await key('KeyD',true);try{await p.keyboard.press('Space');await wait(async()=>{const s=await last();return s?.playerPose==='Dodge'?s:null;});}finally{await key('KeyD',false)}
   defended=await wait(async()=>{const a=await rows();return a.find(s=>s.t>tell.t&&(s.cue==='DodgeAvoided'||s.cue==='LungeMiss')&&s.playerHp===tell.playerHp);});
  }
  assert.equal(defended.playerHp,tell.playerHp);console.log('actual defense',phase,JSON.stringify(defended));
  const opened=await wait(async()=>{const a=await rows();return a.find(s=>s.t>=defended.t&&s.enemyPose==='Open'&&s.playerHp===tell.playerHp);});
  // Dodge may still be moving when recovery begins; wait for actual controllable state.
  await wait(async()=>{const s=await last();return free(s)&&s.enemyPose==='Open'?s:null;});
  const result=await catchRetreat(phase,opened);const shot=await capture('hunter-phase'+phase+'-caught');
  assert.equal(await p.evaluate(()=>Object.keys(localStorage).filter(k=>k.includes('run')).length),0);assert.deepEqual(errors,[]);
  fs.writeFileSync(out+'/phase'+phase+'-telemetry.json',JSON.stringify(await rows(),null,2));fs.writeFileSync(out+'/phase'+phase+'-logs.txt',logs.join('\n'));fs.writeFileSync(out+'/phase'+phase+'-proof.json',JSON.stringify({reach,tell,defended,opened,result,shot,errors},null,2));
  console.log('PASS actual phase '+phase+' adaptive tell, defense, retreat movement and confirmed Q catch');
 }
 }catch(e){console.error('failure',e.message,JSON.stringify(await last().catch(()=>null)),errors);fs.writeFileSync(out+'/failure-telemetry.json',JSON.stringify(await rows().catch(()=>[]),null,2));fs.writeFileSync(out+'/failure-logs.txt',logs.join('\n'));throw e;}finally{await stop().catch(()=>{});await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
