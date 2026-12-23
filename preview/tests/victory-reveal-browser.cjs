/* Exact compiled arena, ordinary free Samurai practice. A minimal same-origin
 * observer parent records real result messages. No game state, HP, result,
 * checkpoint or save writes; all attack/approach input is actual keyboard. */
'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs'),{chromium}=require('playwright');
const root=process.env.FINISHER_URL||'http://127.0.0.1:8293/preview/',out=process.env.FINISHER_OUT||'/tmp/a71-finisher-browser',wall=Number(process.env.FINISHER_WALL||180000);
fs.mkdirSync(out,{recursive:true});
const free=s=>s&&['Idle','Walk','Run'].includes(s.playerPose), dist=s=>Math.hypot(s.ex-s.px,s.ez-s.pz);
(async()=>{
 const C=require('@sparticuz/chromium').default,b=await chromium.launch({executablePath:await C.executablePath(),args:C.args,headless:true});
 const c=await b.newContext({viewport:{width:480,height:360}});
 await c.addInitScript(()=>{window.__ashesTelemetry=true;window.samples=[];window.addEventListener('ashes-combat-telemetry',e=>samples.push({...e.detail,wall:performance.timeOrigin+performance.now()}));});
 const p=await c.newPage(),errors=[],logs=[],held=new Set();let frame;
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 p.on('console',m=>logs.push({text:m.text(),wall:Date.now()}));
 const rows=()=>frame.evaluate(()=>samples),last=async()=>(await rows()).at(-1);
 async function wait(fn,t=wall){const end=Date.now()+t;while(Date.now()<end){let v;try{v=await fn();}catch{}if(v)return v;await p.waitForTimeout(35);}throw Error('timeout '+JSON.stringify(await last())+' logs '+JSON.stringify(logs.slice(-8)));}
 async function key(k,down){if(held.has(k)===down)return;await p.keyboard[down?'down':'up'](k);if(down)held.add(k);else held.delete(k);}
 async function stop(){for(const k of [...held])await key(k,false)}
 async function approach(radius){const end=Date.now()+wall;try{while(Date.now()<end){const s=await last();if(s?.playerHp<=0)throw Error('defeat');if(s?.enemyHp===0)return s;if(s&&dist(s)<=radius&&free(s))return s;const wanted=[];if(s){const dx=s.ex-s.px,dz=s.ez-s.pz;if(Math.abs(dx)>.25&&dist(s)>radius)wanted.push(dx>0?'KeyD':'KeyA');if(Math.abs(dz)>.25&&dist(s)>radius)wanted.push(dz>0?'KeyS':'KeyW');}else wanted.push('KeyW');for(const k of ['KeyW','KeyA','KeyS','KeyD'])await key(k,wanted.includes(k));await p.waitForTimeout(35);}throw Error('approach timeout');}finally{await stop();}}
 try{
 const observer=new URL('finisher-observer-test.html',root).href,arena=new URL('arena/index.html?quality=low&samurai&class=samurai',root).href;
 // Only the test wrapper is fulfilled. Exact bundled JS/WASM/GLB requests
 // remain untouched. This parent never sends a message or changes storage.
 await p.route(observer,r=>r.fulfill({contentType:'text/html',body:`<!doctype html><meta charset="utf-8"><style>html,body,iframe{margin:0;width:100%;height:100%;border:0;display:block}</style><iframe src="${arena}"></iframe><script>window.results=[];addEventListener('message',e=>{if(e.origin===location.origin&&e.source===document.querySelector('iframe').contentWindow&&e.data?.type==='ashes-samurai-win'){results.push({data:e.data,wall:performance.timeOrigin+performance.now()})}})</script>`}));
 await p.goto(observer,{timeout:wall,waitUntil:'domcontentloaded'});
 frame=await wait(()=>p.frames().find(f=>f.url()===arena));
 await wait(()=>logs.some(x=>x.text.includes('Samurai rig ready: player'))&&logs.some(x=>x.text.includes('Samurai rig ready: target')));
 await frame.locator('canvas').focus();
 const initial=await approach(1.45);assert(initial.enemyHp>0&&initial.playerHp>0);
 const attempts=[];let ultTried=false;
 for(let n=0;n<28;n++){
  const ready=await approach(1.45);if(ready.enemyHp===0)break;
  // Spend F once, then vary Q/E/X; the actual simulation decides contact,
  // resource/cooldown and interruptions. No enemy-health fixture or injection.
  const k=!ultTried?'KeyF':['KeyQ','KeyE','KeyX','KeyX'][n%4];ultTried=true;
  await p.keyboard.press(k);attempts.push({k,t:ready.t,hp:ready.enemyHp});
  await wait(async()=>{const s=await last();return s&&(s.enemyHp===0||s.playerHp===0||s.t>ready.t+.55);});
  const now=await last();if(now?.enemyHp===0)break;if(now?.playerHp===0)throw Error('real practice defeated');
 }
 const lethal=await wait(async()=> (await rows()).find(s=>s.enemyHp===0&&s.cue==='Win'));
 assert(lethal.playerHp>0);await stop();
 await wait(()=>logs.some(x=>x.text.includes('Playing authored clip BladeVictory (player)'))&&logs.some(x=>x.text.includes('Playing authored clip BossCollapse (enemy)')));
 const results=()=>p.evaluate(()=>results);
 const first=await wait(async()=>(await results())[0]);
 assert.equal(first.data.fighter,'samurai');assert.equal(first.data.hp,lethal.playerHp);assert.equal(first.data.mini,false);assert.equal(first.data.boss,false);
 const delay=first.wall-lethal.wall;assert(delay>=750,'result sent before presentation: '+delay);
 // Actual attempted input after terminal cannot resume combat or produce a
 // second result. Practice parent observes rather than settling a campaign.
 await p.keyboard.press('KeyX');await p.keyboard.press('Space');await p.waitForTimeout(1600);
 assert.equal((await results()).length,1);const after=await last();
 assert.equal(after.t,lethal.t);assert.equal(after.playerHp,lethal.playerHp);assert.equal(after.enemyHp,0);assert.equal(after.stamina,lethal.stamina);
 assert.equal(await frame.evaluate(()=>Object.keys(localStorage).filter(k=>k.includes('run')||k.includes('combat-v1')).length),0);
 assert.deepEqual(errors,[]);
 let screenshot=null;try{screenshot=out+'/actual-practice-terminal-held.png';await p.screenshot({path:screenshot,timeout:30000});}catch(e){console.error('optional capture failed',e.message);screenshot=null;}
 const proof={initial,attempts,lethal,first,delay,after,posted:(await results()).length,clips:logs.filter(x=>x.text.includes('Playing authored clip')),errors,screenshot};
 fs.writeFileSync(out+'/proof.json',JSON.stringify(proof,null,2));fs.writeFileSync(out+'/telemetry.json',JSON.stringify(await rows(),null,2));console.log('PASS actual ordinary practice victory, authored settle/collapse, result exactly once, frozen subsequent input, no campaign save',JSON.stringify(proof));
 }catch(e){console.error('failure',e.message,errors);fs.writeFileSync(out+'/failure-logs.json',JSON.stringify(logs,null,2));if(frame)fs.writeFileSync(out+'/failure-telemetry.json',JSON.stringify(await rows().catch(()=>[]),null,2));throw e;}finally{await stop().catch(()=>{});await b.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
