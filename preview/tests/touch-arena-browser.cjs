/* Actual direct normal duel: browser-emulated touch geometry and backing
 * resolution, not physical hardware FPS. No campaign save or forged outcomes. */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const {join}=require('node:path'),{tmpdir}=require('node:os');
const url=process.env.TOUCH_ARENA_URL||'http://127.0.0.1:8282/preview/';
const wait=async(p,pred,timeout=90000)=>{const end=Date.now()+timeout;while(Date.now()<end){let v;try{v=await pred();}catch{}if(v)return v;await p.waitForTimeout(100);}throw Error('timed out waiting for real arena');};
const elements=['#ashes-duel-joystick','#ashes-duel-actions button','#ashes-duel-sound','#ashes-effects summary','.duel-training-restart','.duel-vigor','#ashes-duel-technique'];
(async()=>{
 const options={headless:true};
 if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 try{
 for(const [w,h,dpr,fighter] of [[360,800,3,'mage'],[800,360,3,'archer'],[800,360,1,'archer']]){
  const c=await browser.newContext({viewport:{width:w,height:h},isMobile:true,hasTouch:true,deviceScaleFactor:dpr});
  await c.addInitScript(()=>{window.__ashesTelemetry=true;window.touchSamples=[];window.addEventListener('ashes-combat-telemetry',e=>{window.touchSamples.push(e.detail);if(window.touchSamples.length>4000)window.touchSamples.shift();});});
  const p=await c.newPage(),errors=[];p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
  p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
  await p.goto(new URL('arena/index.html?quality=low&samurai&class='+fighter,url).href);
  await p.locator('#ashes-duel-actions #ashes-ultimate').waitFor({timeout:180000});
  await p.locator('canvas').waitFor({timeout:180000});
  const geometry=await p.evaluate(sels=>{
   const boxes=[...new Set(sels.flatMap(s=>Array.from(document.querySelectorAll(s))))].map(e=>{const b=e.getBoundingClientRect();return {id:e.id||e.dataset.action||e.tagName,x:b.x,y:b.y,w:b.width,h:b.height,hit:e.contains(document.elementFromPoint(b.x+b.width/2,b.y+b.height/2)),interactive:e.matches('button,summary')};}).filter(x=>x.w>0&&x.h>0);
   const overlaps=[];for(let i=0;i<boxes.length;i++)for(let j=i+1;j<boxes.length;j++){const a=boxes[i],b=boxes[j];const x=Math.min(a.x+a.w,b.x+b.w)-Math.max(a.x,b.x),y=Math.min(a.y+a.h,b.y+b.h)-Math.max(a.y,b.y);if(x>1&&y>1)overlaps.push([a.id,b.id,Math.round(x*y)]);}
   const c=document.querySelector('canvas'),canvas=c.getBoundingClientRect();
   return {dpr:devicePixelRatio,view:[innerWidth,innerHeight],canvasCss:[canvas.width,canvas.height],canvasBuffer:[c.width,c.height],boxes,overlaps};
  },elements);
  console.log('actual canvas measurement',fighter,JSON.stringify({dpr:geometry.dpr,view:geometry.view,canvasCss:geometry.canvasCss,canvasBuffer:geometry.canvasBuffer}));
  assert.deepEqual(geometry.overlaps,[],JSON.stringify(geometry));
  assert(Math.abs(geometry.canvasCss[0]-geometry.view[0])<2&&Math.abs(geometry.canvasCss[1]-geometry.view[1])<2);
  assert(geometry.canvasBuffer[0]>0&&geometry.canvasBuffer[1]>0);
  for(const b of geometry.boxes.filter(b=>b.interactive)){assert(b.w>=43.9&&b.h>=43.9&&b.hit,JSON.stringify(b));}
  // DPR3 geometry is measured before attempting heavy rendering input.
  if(dpr===1){
   const sample=()=>p.evaluate(()=>window.touchSamples||[]);
   const cdp=await c.newCDPSession(p);
   const point=async(sel,id,dx=0)=>{const b=await p.locator(sel).boundingBox();return {x:b.x+b.width/2+dx,y:b.y+b.height/2,id};};
   const stick=await point('#ashes-duel-joystick',1,30),attack=await point('[data-action="16"]',2),dodge=await point('[data-action="256"]',3);
   await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[stick,attack]});
   await wait(p,async()=>{const s=await sample();return s.find(x=>x.released==='Normal'&&s[0]&&Math.hypot(x.px-s[0].px,x.pz-s[0].pz)>.15);},90000);
   const mark=(await sample()).at(-1).t;
   await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[stick,attack,dodge]});
   await wait(p,async()=>(await sample()).find(x=>x.t>mark&&x.playerPose==='Dodge'),90000);
   await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
   await wait(p,async()=>['Idle','Walk','Run'].includes((await sample()).at(-1).playerPose),90000);
   const ult=await point('#ashes-ultimate',4),castAt=(await sample()).at(-1).t;
   await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[ult]});
   await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
   await wait(p,async()=>(await sample()).find(x=>x.t>castAt&&(x.ultimateBits!==0||String(x.playerPose).includes('Ultimate'))),90000);
   await p.screenshot({path:join(process.env.TOUCH_SCREENSHOTS||tmpdir(),'a64-touch-actual-archer-800x360.png')});
   console.log('actual archer touch: movement + held normal released, dodge while held, F activated');
  }
  assert.deepEqual(errors,[]);
  console.log('PASS actual direct arena',fighter,w,h,'DPR',dpr,'full viewport, disjoint accessible controls');
  await c.close();
 }
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
