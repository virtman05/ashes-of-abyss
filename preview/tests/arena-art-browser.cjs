/* Exact local browser artifact, real model loading and rendered frames.
 * No game state writes, simulated contact, or screenshot alteration. */
'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs');
const {chromium}=require('playwright');
const url=process.env.ART_URL||'http://127.0.0.1:8281/preview/';
const out=process.env.ART_SCREENSHOTS||'/tmp/arena-art';
const scenes=[
 ['bone','samurai&mini&class=mage','BoneExecutioner'],
 ['king','samurai&elite&boss&class=archer','RotKing'],
 ['queen','samurai&elite&boss&chapter2&queen&class=samurai','AshQueen'],
];
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);const c=await browser.newContext({viewport:{width:960,height:720}});
 const p=await c.newPage(),errors=[],logs=[];const cdp=await c.newCDPSession(p);
 p.on('console',m=>{logs.push(m.text());});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e))});
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url())});fs.mkdirSync(out,{recursive:true});
 try {
  for(const [name,query,form] of scenes.filter(([n])=>!process.env.ART_SCENES||process.env.ART_SCENES.split(",").includes(n))){
   logs.length=0;await p.goto(new URL('arena/index.html?quality=low&'+query,url).href,{waitUntil:'domcontentloaded',timeout:180000});
   const end=Date.now()+180000;
   while(!(logs.some(x=>x.includes('Samurai rig ready: player'))&&logs.some(x=>x.includes('Samurai rig ready: target'))&&logs.some(x=>x.includes('Distinct enemy sculpture: '+form)))){
    if(Date.now()>end)throw Error('rig not ready '+name+' '+logs.slice(-15).join('\n'));await p.waitForTimeout(100);
   }
   await p.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(r)))));
   const screenshot=await cdp.send('Page.captureScreenshot',{format:'png',captureBeyondViewport:false,fromSurface:true});
   fs.writeFileSync(out+'/'+name+'.png',Buffer.from(screenshot.data,'base64'));
   const info=await p.locator('canvas').evaluate(e=>({w:e.width,h:e.height}));assert.deepEqual(info,{w:960,h:720});
   console.log('actual rendered scene',name,form,info);
  }
  assert.deepEqual(errors,[]);console.log('PASS actual asset rigs and screenshots (art comparison not frame-rate benchmark)');
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
