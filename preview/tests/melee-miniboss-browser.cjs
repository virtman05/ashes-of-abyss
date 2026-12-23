/* Exact candidate practice acceptance. Read-only actual telemetry and natural
 * keyboard; phases selected by public practice URLs, no state writes, no
 * clock changes, no campaign achievement. One browser, sequential scenes. */
'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs'),{chromium}=require('playwright');
const root=process.env.MELEE_URL||'http://127.0.0.1:8298/preview/',out=process.env.MELEE_OUT||'/tmp/a68-melee-miniboss-browser',wall=Number(process.env.MELEE_WALL||150000);
const range=s=>Math.hypot(s.ex-s.px,s.ez-s.pz),free=s=>s&&['Idle','Walk','Run'].includes(s.playerPose);
(async()=>{
 const C=require('@sparticuz/chromium').default;
 const b=await chromium.launch({executablePath:await C.executablePath(),args:C.args,headless:true});
 const c=await b.newContext({viewport:{width:720,height:540}});
 await c.addInitScript(()=>{window.__ashesTelemetry=true;window.samples=[];window.addEventListener('ashes-combat-telemetry',e=>samples.push({...e.detail,status:document.querySelector('#ashes-duel-status')?.textContent||''}));});
 const p=await c.newPage(),errors=[],logs=[],held=new Set(),proof={root,scenarios:[]},inputs=[];
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});p.on('console',m=>logs.push(m.text()));
 const last=()=>p.evaluate(()=>samples.at(-1)),rows=()=>p.evaluate(()=>samples);
 async function wait(fn,t=wall){const end=Date.now()+t;while(Date.now()<end){let v;try{v=await fn();}catch{}if(v)return v;await p.waitForTimeout(35);}throw Error('timeout '+JSON.stringify(await last().catch(()=>null)));}
 async function key(k,down,s,reason){if(held.has(k)===down)return;await p.keyboard[down?'down':'up'](k);if(down)held.add(k);else held.delete(k);inputs.push({t:s?.t,key:k,down,reason,wall:Date.now()});}
 async function stop(){for(const k of [...held])await key(k,false,null,'release all actual controls')}
 async function movement(s,dx,dz,reason){const wanted=[];if(Math.abs(dx)>.28)wanted.push(dx>0?'KeyD':'KeyA');if(Math.abs(dz)>.28)wanted.push(dz>0?'KeyS':'KeyW');for(const k of ['KeyW','KeyA','KeyS','KeyD'])await key(k,wanted.includes(k),s,reason);}
 async function moveToward(s){await movement(s,s.ex-s.px,s.ez-s.pz,'approach natural range')}
 async function moveAway(s){await movement(s,s.px-s.ex,s.pz-s.ez,'leave visible contact zone')}
 async function band(lo,hi,untilPose=null){const end=Date.now()+wall;try{
  while(Date.now()<end){
   const s=await last();if(s&&s.playerHp<=0)throw Error('defeated during approach');
   if(s&&untilPose&&s.enemyPose===untilPose)return s;
   if(s&&!untilPose&&range(s)>=lo&&range(s)<=hi)return s;
   if(s){if(range(s)>hi)await moveToward(s);else if(range(s)<lo)await moveAway(s);else await stop();}
   else await key('KeyW',true,null,'start natural practice');
   await p.waitForTimeout(30);
  }throw Error('range band timeout '+JSON.stringify(await last()));
 }finally{await stop();}}
 async function reachWithin(lo,hi,pose,tStart){const end=Date.now()+wall;try{
  while(Date.now()<end){const s=await last();if(s?.playerHp<=0)throw Error('defeat');if(!s||s.t<tStart){await p.waitForTimeout(30);continue;}
   if(s.enemyPose!==pose)return {ended:s};
   if(range(s)>=lo&&range(s)<=hi)return s;
   if(range(s)>hi)await moveToward(s);else await moveAway(s);await p.waitForTimeout(30);
  }throw Error('band during tell timeout');
 }finally{await stop();}}
 async function capture(name){const before=await last().catch(()=>null);try{await p.screenshot({path:out+'/'+name+'.png',timeout:45000});const after=await last().catch(()=>null);console.log('actual screenshot',name,JSON.stringify({before,after}));return {name,before,after};}catch(e){console.error('optional capture failure',e.message);return null;}}
 async function begin(kind,phase){await stop();logs.length=0;
  const elite=kind==='bone'?'':kind==='coffin'?'&elite':'&elite&chapter2';
  await p.goto(new URL('arena/index.html?quality=low&samurai&mini&class=samurai'+elite+'&phase='+phase,root).href,{timeout:wall,waitUntil:'domcontentloaded'});
  await wait(()=>logs.some(x=>x.includes('Samurai rig ready: player'))&&logs.some(x=>x.includes('Samurai rig ready: target')));
  await p.locator('canvas').focus();
 }
 async function tellInBand(kind,phase,lo,hi,pose){
  // Practice reset/navigation may be retried only for initial positioning, not
  // mutated state. Each attempt is recorded. Do not retry a completed loss.
  for(let n=1;n<=2;n++){
   await begin(kind,phase);await band(lo,hi);
   let first=await wait(async()=>{const a=await rows();return a.find(s=>!['Idle','Walk','Run'].includes(s.enemyPose));});
   if(first.enemyPose===pose){assert.equal(first.phase,phase);return {first,n};}
   console.log('actual initial positioning missed intended tell',kind,phase,n,JSON.stringify(first));proof.scenarios.push({kind,phase,attempt:n,first,positioningOnly:true});
   await capture(kind+'-p'+phase+'-positioning-'+n);
  }
  throw Error('could not naturally induce '+kind+' '+pose);
 }
 async function bone(){
  const {first,n}=await tellInBand('bone',2,1.05,1.45,'Windup');assert(range(first)<=1.73);console.log('Bone actual first tell',JSON.stringify(first));
  // Deliberately allow first physical hit, never force enemy health/pose.
  const hit=await wait(async()=>{const a=await rows();return a.find(s=>s.t>first.t&&s.playerHp<first.playerHp&&s.enemyPose==='Windup');});
  const second=await wait(async()=>{const a=await rows();return a.find(s=>s.t>hit.t&&s.enemyPose==='Cleave');});assert(second.playerHp===hit.playerHp);
  console.log('Bone actual distinct second tell',JSON.stringify(second));
  const shot=await capture('bone-phase2-cleave-tell');
  // New warning is long enough to respond; genuine sideways roll plus radial
  // movement if still in range. No need to risk another stationary contact.
  let s=await last();if(s.enemyPose==='Cleave'&&free(s)){
   await key('KeyD',true,s,'sideways escape from delayed heavy lane');
   await p.keyboard.press('Space');inputs.push({t:s.t,key:'Space',down:true,reason:'actual roll after second tell'});
   await wait(async()=>{const r=await last();return r?.playerPose==='Dodge'||r?.enemyPose!=='Cleave'?r:null;},20000).catch(()=>null);await stop();
  }
  // If still in pose, move radially away until outside 3.2m.
  s=await last();if(s.enemyPose==='Cleave'&&range(s)<3.35)await reachWithin(3.35,4.0,'Cleave',second.t);
  const a=await wait(async()=>{const q=await rows();return q.find(s=>s.t>second.t&&s.enemyPose==='Open');});assert.equal(a.playerHp,hit.playerHp,'second delayed hit escaped');assert(a.t-second.t>=1.15,'delayed second attack did not instantly terminate');
  const contact= (await rows()).find(s=>s.t>second.t&&s.t<=a.t&&['AreaBlast','DodgeAvoided'].includes(s.cue));
  assert(contact,'actual second contact/avoid cue');console.log('Bone actual second contact/escape/open',JSON.stringify({hit,second,contact,open:a,delay:contact.t-second.t}));
  const openShot=await capture('bone-phase2-open');
  const result={kind:'bone',phase:2,attempt:n,first,hit,second,contact,open:a,delay:contact.t-second.t,tellScreenshot:shot,openScreenshot:openShot};
  fs.writeFileSync(out+'/bone-p2-telemetry.json',JSON.stringify(await rows(),null,2));fs.writeFileSync(out+'/bone-p2-logs.txt',logs.join('\n'));return result;
 }
 async function coffin(phase){
  // Phase I naturally commits circle at <=2.25m; phase II also at 2.8m.
  // For a controlled geometry comparison, begin both at <=2.15m then walk
  // outward into the same actual 2.75–2.85m band before impact, no roll.
  const {first,n}=await tellInBand('coffin',phase,1.75,2.1,'AreaWindup');assert(range(first)<=2.30);console.log('Coffin actual area tell phase',phase,JSON.stringify(first));
  const positioned=await reachWithin(2.75,2.87,'AreaWindup',first.t);assert(!positioned.ended,'missed timing to compare radius');
  const shot=await capture('coffin-phase'+phase+'-area');
  // Stand in the measured band. Check contact event, not only end HP.
  const hit=await wait(async()=>{const a=await rows();return a.find(s=>s.t>first.t&&s.enemyPose==='AreaWindup'&&(s.playerHp<first.playerHp||s.cue==='AreaBlast'));});
  const d=range(hit);assert(d>2.65&&d<2.95,'same measured band between old and new circle radii, actual d='+d);
  if(phase===1){assert.equal(hit.playerHp,first.playerHp);assert.equal(hit.cue,'AreaBlast');}
  else {assert(hit.playerHp<first.playerHp,'phase II larger circle hits at same actual distance');}
  console.log('Coffin actual area contact',JSON.stringify({phase,d,hit,shot}));
  const result={kind:'coffin',phase,attempt:n,first,positioned,hit,d,shot};
  fs.writeFileSync(out+'/coffin-p'+phase+'-telemetry.json',JSON.stringify(await rows(),null,2));fs.writeFileSync(out+'/coffin-p'+phase+'-logs.txt',logs.join('\n'));return result;
 }
 try{
  for(const name of (process.env.MELEE_CASES||'bone,coffin').split(',')){
   if(name==='bone'){proof.scenarios.push(await bone());console.log('PASS actual Bone delayed second tell and geometric escape');}
   if(name==='coffin'){proof.scenarios.push(await coffin(1));proof.scenarios.push(await coffin(2));console.log('PASS actual Coffin area growth measured in two practice phases');}
  }
  assert.equal(await p.evaluate(()=>Object.keys(localStorage).filter(k=>k.includes('run')).length),0);assert.deepEqual(errors,[]);
  console.log('PASS exact gated-free real normal practice scenarios, no campaign writes');
 }catch(e){proof.failure=String(e);proof.last=await last().catch(()=>null);proof.lastRows=await rows().catch(()=>[]);await capture('failure');console.error('failure',e.message,JSON.stringify(proof.last),errors);throw e;}
 finally{await stop().catch(()=>{});proof.inputs=inputs;proof.errors=errors;proof.logs=logs;fs.writeFileSync(out+'/proof.json',JSON.stringify(proof,null,2));await b.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
