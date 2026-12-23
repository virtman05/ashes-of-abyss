/* Natural route through the actual browser client. No synthetic wins, gear or HP.
 * Optional RECORD_DIR captures raw CDP screencast frames and actual WebAudio
 * output; audio is observed by connecting a MediaStreamDestination in parallel
 * with the game's own destination, never replacing the audible game output.
 */
'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const {chromium}=require('playwright');
const url=process.env.SLICE_URL||'http://127.0.0.1:8253/preview/';
const save='ashes-harness-run-v4';
const out=process.env.RECORD_DIR;
const wait=async(p,pred,ms=180000)=>{const end=Date.now()+ms;while(Date.now()<end){let v;try{v=await pred();}catch{}if(v)return v;await p.waitForTimeout(100);}throw Error('timed out waiting for actual game state');};
const state=p=>p.evaluate(k=>JSON.parse(localStorage.getItem(k)),save);
const samples=p=>p.frameLocator('iframe').locator('canvas').evaluate(()=>window.sliceSamples||[]);
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 const c=await browser.newContext({viewport:{width:720,height:540}});
 const p=await c.newPage(),errors=[],frames=[],audios={},allTelemetry=[];let screencast;
 await p.exposeFunction('sliceTelemetry',row=>allTelemetry.push(row));
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 if(out){
  fs.mkdirSync(out,{recursive:true});
  await p.exposeFunction('sliceAudioChunk',(id,t,data)=>{
   if(!audios[id])audios[id]={t,file:path.join(out,'audio-'+Object.keys(audios).length+'.webm')};
   fs.appendFileSync(audios[id].file,Buffer.from(data,'base64'));
  });
  screencast=await c.newCDPSession(p);
  screencast.on('Page.screencastFrame',e=>{const file=path.join(out,'frame-'+String(frames.length).padStart(6,'0')+'.jpg');fs.writeFileSync(file,Buffer.from(e.data,'base64'));frames.push({file,t:e.metadata.timestamp??Date.now()/1000});void screencast.send('Page.screencastFrameAck',{sessionId:e.sessionId}).catch(()=>{});});
  await screencast.send('Page.startScreencast',{format:'jpeg',quality:75,maxWidth:720,maxHeight:540,everyNthFrame:1});
 }
 await c.addInitScript(record=>{
   if(self!==top){window.__ashesTelemetry=true;window.sliceSamples=[];window.addEventListener('ashes-combat-telemetry',e=>{window.sliceSamples.push(e.detail);void top.sliceTelemetry({arena:location.search,...e.detail});});}
   if(!record||!window.AudioNode||!window.MediaRecorder)return;
   const orig=AudioNode.prototype.connect,seen=new WeakMap(),recordings=[];
   AudioNode.prototype.connect=function(destination,...args){
    const value=orig.call(this,destination,...args);
    try{
     if(destination===this.context.destination && !seen.has(this.context) && typeof this.context.createMediaStreamDestination==='function'){
      const d=this.context.createMediaStreamDestination();orig.call(this,d);
      const rec=new MediaRecorder(d.stream),id=Date.now()+'-'+Math.random(),t=Date.now()/1000;
      seen.set(this.context,rec);recordings.push(rec);
      rec.addEventListener('dataavailable',async e=>{if(!e.data.size)return;const data=new Uint8Array(await e.data.arrayBuffer());let binary='';for(let i=0;i<data.length;i+=4096)binary+=String.fromCharCode(...data.slice(i,i+4096));await top.sliceAudioChunk(id,t,btoa(binary));});
      rec.start(500);
     }
    }catch{}
    return value;
   };
   window.sliceStopAudio=()=>{for(const r of recordings)if(r.state!=='inactive')r.stop();};
 },Boolean(out));
 function log(...a){console.log(...a);}
 try{
  await p.goto(url);
  await p.locator('#camp-equipment').click();await p.locator('#class-archer').click();
  await p.locator('#camp-route').click();await p.locator('[data-node="north-gate"]').click();
  await wait(p,async()=>(await state(p))?.visit?.started);
  await p.frameLocator('iframe').locator('canvas').focus();
  await p.keyboard.down('KeyX');await p.keyboard.down('KeyD');
  try{
   const end=Date.now()+180000,last={};
   while(Date.now()<end){
    const r=await state(p);if(r.path.includes('north-gate')||r.outcome)break;
    for(const [key,bit] of [['KeyQ',64],['KeyE',512]]){
     const control=p.frameLocator('iframe').locator('[data-action="'+bit+'"]');
     if(await control.getAttribute('data-ready').catch(()=>null)==='true'&&Date.now()-(last[key]||0)>1000){await p.keyboard.press(key);last[key]=Date.now();}
    }
    await p.waitForTimeout(180);
   }
  }finally{await p.keyboard.up('KeyX');await p.keyboard.up('KeyD');}
  const won=await state(p);assert(won.path.includes('north-gate')&&!won.outcome);
  const skip=p.getByRole('button',{name:'Пропустить карты',exact:true});if(await skip.count())await skip.click();
  await p.getByRole('button',{name:'Вернуться на карту',exact:true}).click();
  await p.locator('#camp-equipment').click();
  const pre=await state(p);await p.locator('[data-item="longbow"]').click();
  assert.deepEqual(await state(p),pre,'preview must not save');
  assert.match(await p.locator('#gear-comparison').innerText(),/7 → 9/);
  assert.match(await p.locator('#gear-comparison').innerText(),/9 → 12/);
  assert.match(await p.locator('#gear-comparison').innerText(),/43 → 48/);
  if(out)await p.screenshot({path:path.join(out,'comparison.png')});
  await p.locator('#compare-equip').click();
  assert.equal((await state(p)).weapon,'longbow');
  log('Natural gear acquired',90-pre.wounds,'HP');
  await p.locator('#camp-route').click();await p.locator('[data-node="road-market"]').click();
  await p.getByRole('button',{name:'Дальше по выбранной тропе',exact:true}).click();
  await p.locator('[data-node="shield-watch"]').click();
  await wait(p,async()=>(await state(p))?.visit?.started);
  assert.match(await p.locator('iframe').getAttribute('src'),/weapon=longbow/);
  await p.frameLocator('iframe').locator('canvas').focus();
  // First show ordinary fire and the response to a real reflected arrow.
  await p.keyboard.down('KeyX');
  try{
   await wait(p,async()=>(await samples(p)).find(x=>x.reflected),120000);
   await p.keyboard.press('Space');
   const dodge=await wait(p,async()=>(await samples(p)).find(x=>x.playerPose==='Dodge'));
   assert(dodge.stamina<=74.1);
   // After demonstrating held-fire roll, release X so deliberate skill
   // inputs are not starved by auto-fire/cancel loops on a slow renderer.
   await p.keyboard.up('KeyX');
   const directions=['KeyD','KeyW','KeyA','KeyS'];let activeDir=null;
   try{
    const last={};let end=Date.now()+240000,extended=false;
    while(Date.now()<end){
     const run=await state(p);if(run.outcome||!run.visit)break;
     const s=await samples(p),lastSample=s.at(-1),q=s.some(x=>x.released==='Pierce'),e=s.some(x=>x.released==='Volley'),f=s.some(x=>x.ultimateBits!==0);
     if(lastSample?.playerHp===0)break;
     if(q&&e&&f)break;
     if(!lastSample){await p.waitForTimeout(100);continue;}
     if(!extended&&lastSample.playerPose==="Ultimate(Archer)"){end=Math.max(end,Date.now()+60000);extended=true;}
     const t=lastSample.t, distance=Math.hypot(lastSample.ex-lastSample.px,lastSample.ez-lastSample.pz);
     const desired=directions[Math.floor(Math.max(0,t-dodge.t)/1.5)%4];
     const free=['Idle','Walk','Run'].includes(lastSample.playerPose);
     const danger=['Lunge','AreaWindup','Cleave','Windup'].includes(lastSample.enemyPose)&&distance<3.0;
     const safe=!danger||lastSample.enemyPose==='Open';
     if(desired!==activeDir){if(activeDir)await p.keyboard.up(activeDir);await p.keyboard.down(desired);activeDir=desired;}
     if(danger&&free&&t-(last.dodge??-10)>1.9&&await p.frameLocator('iframe').locator('[data-action="256"]').getAttribute('data-ready').catch(()=>null)==='true'){
      await p.keyboard.press('Space');last.dodge=t;
     }else if(free&&safe&&distance<7.8){
      if(!q&&t-(last.Q??-10)>.75&&await p.frameLocator('iframe').locator('[data-action="64"]').getAttribute('data-ready').catch(()=>null)==='true'){
       await p.keyboard.press('KeyQ');last.Q=t;
      }else if(q&&!e&&t-(last.E??-10)>.8&&await p.frameLocator('iframe').locator('[data-action="512"]').getAttribute('data-ready').catch(()=>null)==='true'){
       await p.keyboard.press('KeyE');last.E=t;
      }else if(q&&e&&!f&&t-(last.F??-10)>.8){
       await p.keyboard.press('KeyF');last.F=t;
      }
     }
     await p.waitForTimeout(120);
    }
   }finally{if(activeDir)await p.keyboard.up(activeDir);}
  }finally{await p.keyboard.up('KeyX');}
  let evidence=allTelemetry.filter(x=>x.arena.includes('shield')&&x.arena.includes('mini'));
  assert(evidence.some(x=>x.reflected),'actual reflection');
  assert(evidence.some(x=>x.playerPose==='Dodge'),'actual dodge');
  assert(evidence.some(x=>x.released==='Pierce'),'actual Q');
  assert(evidence.some(x=>x.released==='Volley'),'actual E');
  assert(evidence.some(x=>x.ultimateBits!==0),'actual F');
  // Wait for four scheduled impacts or an actual interruption, not synthetic damage.
  await p.waitForTimeout(1000);
  evidence=allTelemetry.filter(x=>x.arena.includes('shield')&&x.arena.includes('mini'));
  const result={last:evidence.at(-1),reflections:evidence.filter(x=>x.reflected).length,impacts:evidence.filter(x=>x.ultimateBits).map(x=>[x.t,x.ultimateBits,x.enemyHp]),released:evidence.filter(x=>x.released).map(x=>[x.t,x.released]),phaseReached:Math.max(...evidence.map(x=>x.phase))};
  log('PASS actual campaign inventory and abilities',JSON.stringify(result));
  if(out){fs.writeFileSync(path.join(out,'telemetry.json'),JSON.stringify(evidence));fs.writeFileSync(path.join(out,'result.json'),JSON.stringify(result));}
  assert.deepEqual(errors,[]);
 }finally{
  if(out){
   for(const f of p.frames())try{await f.evaluate(()=>window.sliceStopAudio?.());}catch{}
   await p.waitForTimeout(600).catch(()=>{});
   await screencast?.send('Page.stopScreencast').catch(()=>{});
   fs.writeFileSync(path.join(out,'manifest.json'),JSON.stringify({frames,audios,errors}));fs.writeFileSync(path.join(out,'all-telemetry.json'),JSON.stringify(allTelemetry));
  }
  await browser.close();
 }
})().catch(err=>{console.error(err);process.exitCode=1;});
