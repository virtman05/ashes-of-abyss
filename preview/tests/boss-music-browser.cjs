/* Exact compiled artifact, direct ordinary practice. Observe actual WebAudio
 * native sources and gains without replacing audio or injecting combat state.
 * This is a graph/lifecycle check, not subjective sound or hardware proof. */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const url=process.env.MUSIC_URL||'http://127.0.0.1:8000/preview/arena/index.html?quality=low&samurai&elite&boss&class=archer&phase=2';
async function until(p,check,ms=240000){
 const end=Date.now()+ms;while(Date.now()<end){const v=await check();if(v)return v;await p.waitForTimeout(100);}
 throw Error('timed out waiting for actual boss music state');
}
(async()=>{
 const options={headless:true};
 if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 try{
 const context=await browser.newContext({viewport:{width:800,height:540}});
 await context.addInitScript(()=>{
  window.__ashesTelemetry=true;window.bossMusicProof={sources:[],sfx:0,frame:null};
  window.addEventListener('ashes-combat-telemetry',e=>bossMusicProof.frame=e.detail);
  const proof=window.bossMusicProof, ids=new WeakMap(), gainIds=new WeakMap();
  const start=AudioBufferSourceNode.prototype.start,stop=AudioScheduledSourceNode.prototype.stop,connect=AudioNode.prototype.connect,target=AudioParam.prototype.setTargetAtTime;
  AudioBufferSourceNode.prototype.start=function(...args){
   const result=start.apply(this,args);
   if(this.loop){
    const row={seconds:this.buffer.duration,rate:this.buffer.sampleRate,stopped:false,volume:[]};
    ids.set(this,row);if(this.__musicGain)gainIds.set(this.__musicGain,row);proof.sources.push(row);
   }else proof.sfx++;
   return result;
  };
  AudioNode.prototype.connect=function(destination,...args){
   const result=connect.apply(this,[destination,...args]);if(this instanceof AudioBufferSourceNode&&destination instanceof GainNode)this.__musicGain=destination.gain;return result;
  };
  AudioScheduledSourceNode.prototype.stop=function(...args){const result=stop.apply(this,args);if(ids.has(this))ids.get(this).stopped=true;return result;};
  AudioParam.prototype.setTargetAtTime=function(...args){const result=target.apply(this,args);if(gainIds.has(this))gainIds.get(this).volume.push(args[0]);return result;};
 });
 const p=await context.newPage(),errors=[];
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 await p.goto(url,{waitUntil:'domcontentloaded',timeout:180000});
 await p.locator('#ashes-duel-sound').waitFor({timeout:240000});
 const read=()=>p.evaluate(()=>window.bossMusicProof);
 assert.equal((await read()).sources.length,0,'no music without trusted fight input');
 await p.locator('canvas').focus({timeout:180000});await p.keyboard.down('KeyD');
 try{await until(p,async()=>{const r=await read();return r.frame?.phase===2&&r.sources.length===2&&r.sources.every(x=>x.volume.length)&&r;});}finally{await p.keyboard.up('KeyD');}
 let r=await read();assert.deepEqual(r.sources.map(s=>s.volume.at(-1)),[.20,.12]);assert(r.sources.every(s=>s.seconds===16&&s.rate===12000&&!s.stopped));
 const before=r.sfx;await p.keyboard.down('KeyX');
 try{await until(p,async()=> (await read()).sfx>before);}finally{await p.keyboard.up('KeyX');}
 await p.locator('#ashes-effects summary').click();const music=p.getByLabel('Музыка босса',{exact:true});assert.equal(await music.isChecked(),true);
 await music.uncheck();await until(p,async()=> (await read()).sources.every(x=>x.stopped));
 assert.equal(await p.evaluate(()=>localStorage.getItem('ashes-boss-music-v1')),'off');
 await music.check();await until(p,async()=> (await read()).sources.length===4);
 assert.equal(await p.evaluate(()=>localStorage.getItem('ashes-boss-music-v1')),'on');
 await p.locator('#ashes-effects summary').click();await p.locator('#ashes-duel-sound').click();
 await until(p,async()=> (await read()).sources.every(s=>s.stopped));
 assert.deepEqual(errors,[]);
 console.log('PASS actual phase-II boss music graph, loops:',JSON.stringify((await read()).sources),'SFX count '+(await read()).sfx,'music + master toggles persisted; no page/asset errors');
 await context.close();
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
