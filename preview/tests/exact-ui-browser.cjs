/* Exact downloaded normal CI candidate, local HTTP. UI specimen fixture is explicitly synthetic;
 * arena/frame timing is the untouched compiled WASM, never simulated. */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const {join}=require('node:path');
const url=process.env.EXACT_CANDIDATE_URL||'http://127.0.0.1:8288/preview/';
const out=process.env.EXACT_CANDIDATE_SCREENSHOTS||'/tmp/a64-newest-verify';
const save='ashes-harness-run-v4',pref='ashes-duel-frame-readout-v1';
const ids=['seal','fang','amber','scout','ash','execution','mirror','bastion','oath','crown','eclipse'];
const tiers=[1,1,2,2,2,3,3,3,3,4,4];
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const wait=async(pred,timeout=120000)=>{const end=Date.now()+timeout;while(Date.now()<end){let v;try{v=await pred();}catch{}if(v)return v;await sleep(250)}throw Error('timed out waiting for actual arena');};
async function overlayGeometry(p){return p.evaluate(()=>{
 const iframe=document.querySelector('iframe'),r=iframe.getBoundingClientRect(),doc=iframe.contentDocument;
 const selectors=['#ashes-duel-joystick','#ashes-duel-actions button','#ashes-duel-sound','#ashes-effects summary','.duel-training-restart','.duel-vigor','#ashes-duel-technique'];
 const boxes=[...new Set(selectors.flatMap(s=>Array.from(doc.querySelectorAll(s))))].map(e=>{const b=e.getBoundingClientRect();return {id:e.id||e.dataset.action||e.tagName,x:r.x+b.x,y:r.y+b.y,w:b.width,h:b.height};}).filter(x=>x.w>0&&x.h>0);
 for(const e of document.querySelectorAll('#training-exit,#arena-fullscreen:not([hidden])')){const b=e.getBoundingClientRect();boxes.push({id:e.id,x:b.x,y:b.y,w:b.width,h:b.height});}
 const overlaps=[];for(let i=0;i<boxes.length;i++)for(let j=i+1;j<boxes.length;j++){const a=boxes[i],b=boxes[j];const x=Math.min(a.x+a.w,b.x+b.w)-Math.max(a.x,b.x),y=Math.min(a.y+a.h,b.y+b.h)-Math.max(a.y,b.y);if(x>1&&y>1)overlaps.push([a.id,b.id,Math.round(x*y)]);}
 return {view:[innerWidth,innerHeight],frame:[r.x,r.y,r.width,r.height],boxes,overlaps,fullscreen:!!document.fullscreenElement};
});}
const checkGeometry=g=>{assert.deepEqual(g.overlaps,[],JSON.stringify(g));assert.deepEqual(g.frame,[0,0,...g.view]);};
(async()=>{
 const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 try{
 // UI specimens: do not claim a played or earned victory. All test saves are isolated.
 for(const [w,h,mobile] of (process.env.EXACT_ARENA_ONLY==='1'?[]:[[1366,900,false],[360,800,true],[800,360,true]])){
  const c=await browser.newContext({viewport:{width:w,height:h},isMobile:mobile,hasTouch:mobile,deviceScaleFactor:1});
  const p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(String(e)));
  await p.goto(url);await p.locator('#camp-equipment').click();await p.locator('[data-slot="talisman"]').click();
  assert.match(await p.locator('#loadout-items').innerText(),/Пока пусто/);
  const fresh=await p.evaluate(k=>localStorage.getItem(k),save);
  assert(await p.locator('#boss-relics').isVisible());await p.locator('#boss-relics summary').click();
  assert.equal(await p.locator('#boss-relics li .gear-icon path').count(),2);
  assert.match(await p.locator('#boss-relics').innerText(),/Получается за победу/);
  assert.equal(await p.evaluate(k=>localStorage.getItem(k),save),fresh);
  await p.evaluate(({k,ids})=>{const r=JSON.parse(localStorage.getItem(k));r.path=['north-gate'];r.inventory=ids;r.gold=100;r.dust=20;localStorage.setItem(k,JSON.stringify(r));},{k:save,ids:ids.slice(0,9)});
  await p.reload();await p.locator('#camp-equipment').click();await p.locator('[data-slot="talisman"]').click();
  const prior=await p.evaluate(k=>localStorage.getItem(k),save);
  const data=await p.evaluate(({ids,tiers})=>ids.map((id,i)=>{
   const e=i<9?document.querySelector('[data-item="'+id+'"]')?.closest('li'):document.querySelectorAll('#boss-relics li')[i-9];
   const path=e.querySelector('.gear-icon path');return {id,tier:e.dataset.rarity,label:e.querySelector('.loot-tier').textContent,d:path.getAttribute('d'),length:path.getTotalLength(),expected:artifactGlyphs[id],grade:artifactMeta[id].rarity};
  }),{ids,tiers});
  assert.equal(new Set(data.map(x=>x.d)).size,11);for(let i=0;i<data.length;i++){const x=data[i];assert.equal(x.tier,String(tiers[i]));assert.equal(x.label,`Ур. ${tiers[i]} · ${x.grade}`);assert.equal(x.d,x.expected);assert(x.length>10);}
  for(const tier of [3,2,1]){await p.locator('#rarity-filter').selectOption(String(tier));assert.equal(await p.locator('#loadout-items li[data-rarity]').count(),tiers.slice(0,9).filter(x=>x===tier).length);}
  await p.locator('#rarity-filter').selectOption('all');await p.screenshot({path:join(out,`fixture-icons-inventory-${w}x${h}.png`),fullPage:true});
  await p.locator('#camp-smith').click();const forged=await p.locator('#view .gear-icon path').evaluateAll(nodes=>nodes.map(e=>e.getAttribute('d')));
  for(const x of data.slice(0,9))assert(forged.includes(x.d));assert.equal(await p.evaluate(k=>localStorage.getItem(k),save),prior);
  await p.screenshot({path:join(out,`fixture-icons-smith-${w}x${h}.png`),fullPage:true});
  // Dedicated read-only reward UI specimen, not earned loot: render actual card function only.
  const rewards=await p.evaluate(ids=>{page('reward','UI specimen – not earned',resultMarkup('item','reward'));ids.forEach((id,i)=>resultItem(id,i>0));return [...view.querySelectorAll('.result-loot-card')].map(e=>({label:e.querySelector('.loot-tier').textContent,d:e.querySelector('.gear-icon path').getAttribute('d'),tier:e.dataset.rarity}));},ids);
  assert.equal(rewards.length,11);for(let i=0;i<11;i++){assert.equal(rewards[i].d,data[i].d);assert.equal(rewards[i].tier,data[i].tier);assert.equal(rewards[i].label,data[i].label);}
  assert.equal(await p.evaluate(k=>localStorage.getItem(k),save),prior);assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
  assert.deepEqual(errors,[]);await p.screenshot({path:join(out,`fixture-icons-reward-${w}x${h}.png`),fullPage:true});await c.close();
  console.log('PASS isolated exact candidate UI artifact specimens',w,h,'11 unique paths+tiers; filter, forge, reward consistency; read-only after fixture; no overflow');
 }
 // Genuine training in the exact compiled arena, no injected samples or achievements.
 const c=await browser.newContext({viewport:{width:360,height:800},isMobile:true,hasTouch:true,deviceScaleFactor:1});
 const p=await c.newPage(),errors=[];p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 await p.goto(url);await p.locator('#camp-equipment').click();await p.locator('#class-archer').click();await p.locator('#camp-route').click();
 const prior=await p.evaluate(k=>localStorage.getItem(k),save),srcBefore=await p.locator('iframe').count();assert.equal(srcBefore,0);
 await p.getByText('Испытания мини-боссов (без наград)',{exact:true}).click();await p.getByRole('button',{name:'Костяной палач · старый мост',exact:true}).click();
 const f=p.frameLocator('iframe'),summary=f.locator('#ashes-effects summary'),readout=summary.locator('span'),toggle=f.getByLabel('FPS / время кадра');
 await f.locator('#ashes-ultimate').waitFor({timeout:180000});await f.locator('canvas').waitFor({timeout:180000});
 const initial=await overlayGeometry(p);checkGeometry(initial);assert.equal(await p.locator('#training-exit').textContent(),'На карту');assert.equal(await p.locator('#training-exit').getAttribute('aria-label'),'Вернуться на карту');
 assert.equal(await readout.isVisible(),false);await summary.click();await toggle.check();await summary.click();
 const sample=await wait(async()=>{const t=await readout.textContent();return /^\d+(?:\.\d+)? FPS · \d+(?:\.\d+)?(?:мс|с)$/.test(t)&&t;});
 checkGeometry(await overlayGeometry(p));assert.equal(await p.evaluate(k=>localStorage.getItem(k),pref),'on');
 await p.screenshot({path:join(out,'actual-fps-training-portrait.png')});
 const fullscreen=p.locator('#arena-fullscreen'),src=await p.locator('iframe').getAttribute('src');let toggled=false;
 if(await fullscreen.isVisible()){const old=await fullscreen.getAttribute('aria-pressed');await fullscreen.click();await wait(async()=>(await fullscreen.getAttribute('aria-pressed'))!==old,10000);toggled=true;}
 assert.equal(await p.locator('iframe').getAttribute('src'),src);checkGeometry(await overlayGeometry(p));
 await readout.evaluate(e=>{window.__orientationFrames=0;new MutationObserver(()=>window.__orientationFrames++).observe(e,{childList:true,characterData:true,subtree:true});});
 await p.setViewportSize({width:800,height:360});await wait(async()=>{const g=await overlayGeometry(p);return g.view[0]===800&&g.view[1]===360&&g.frame[2]===800&&g.frame[3]===360&&g},30000);
 await wait(async()=>f.locator('canvas').evaluate(e=>e.width===800&&e.height===360&&window.__orientationFrames>=2),120000);
 const rotated=await overlayGeometry(p);checkGeometry(rotated);assert.equal(await p.locator('#training-exit').getAttribute('aria-label'),'Вернуться на карту');
 const landscapeSample=await wait(async()=>{const t=await readout.textContent();return /^\d+(?:\.\d+)? FPS · \d+(?:\.\d+)?(?:мс|с)$/.test(t)&&t;});
 await p.screenshot({path:join(out,'actual-fps-training-landscape.png')});
 await summary.click();await toggle.uncheck();await summary.click();assert.equal(await readout.isVisible(),false);assert.equal(await p.evaluate(k=>localStorage.getItem(k),pref),'off');
 await p.locator('#training-exit').click();assert.equal(await p.locator('iframe').count(),0);assert.equal(await p.evaluate(k=>localStorage.getItem(k),save),prior);assert.deepEqual(errors,[]);
 console.log('PASS ACTUAL exact compiled training',JSON.stringify({initial,rotated,sample,landscapeSample,fullscreenToggle:toggled,saveUnchanged:true}));await c.close();
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
