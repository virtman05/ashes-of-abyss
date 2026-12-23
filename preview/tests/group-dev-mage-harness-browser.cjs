/* Gated artifact only; choose non-default Mage via real parent selector,
 * issue actual E, reload while its committed cast is pre-contact, verify
 * exact class-bound frozen checkpoint/lease, Continue, witness real E
 * contact once, deliberately abandon (0 DEV reward), reload unchanged.
 * No mutable game/storage hooks; telemetry listeners are read-only.
 */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const url=process.env.GROUP_DEV_URL||'http://127.0.0.1:8294/preview/group-campaign-dev/index.html';
const wall=Number(process.env.GROUP_WALL_MS||180000);
const runKey='ashes-group-campaign-dev-v1';
const until=async(p,f,ms=wall)=>{const end=Date.now()+ms;while(Date.now()<end){const v=await f();if(v)return v;await p.waitForTimeout(35);}throw Error('Mage DEV encounter timeout');};
const record=p=>p.evaluate(k=>JSON.parse(localStorage.getItem(k)||'null'),runKey);
const main=p=>p.evaluate(()=>[localStorage.getItem('ashes-harness-run-v4'),localStorage.getItem('ashes-harness-combat-v1')]);
const frame=p=>p.frames().find(f=>f.url().includes('group-campaign-dev='));
const last=p=>frame(p)?.evaluate(()=>window.lastGroup).catch(()=>null);
const cp=async(p,r)=>p.evaluate(({token,lease})=>JSON.parse(localStorage.getItem('ashes-group-campaign-dev-cp-v1:'+token+':'+lease)||'null'),r);
const fields=s=>[s.hp,s.hp0,s.hp1,s.clock,s.q,s.e,s.dodge,s.x,s.z,s.x0,s.z0,s.x1,s.z1,s.flights,s.active,s.pose,s.mana,s.spellX,s.spellZ,s.spellActive,s.spellContact];
const snapFields=core=>[core.player.player_hp,core.enemies[0].hp,core.enemies[1].hp,Math.fround(core.player.combat_time),Math.fround(core.player.mana),Math.fround(core.player.heavy_left),...core.cast_center.map(Math.fround)];
(async()=>{
 const options={headless:true};
 if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options),ctx=await browser.newContext({viewport:{width:720,height:620}});
 const p=await ctx.newPage(),errors=[];
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 try{
  await ctx.addInitScript(()=>{window.__ashesGroupTelemetry=true;window.samples=[];window.addEventListener('ashes-group-telemetry',e=>{window.lastGroup=e.detail;window.samples.push(e.detail);});});
  await p.goto(url,{waitUntil:'domcontentloaded',timeout:180000});
  const before=await main(p),selector=p.locator('#fighter');
  assert.equal(await selector.inputValue(),'archer','default unchanged');
  await selector.selectOption('mage',{timeout:120000});
  await p.locator('#new').click({timeout:180000});
  const start=await until(p,async()=>{const r=await record(p),s=await last(p);return r?.started&&r.fighter==='mage'&&s?.modelReady&&r;});
  assert.equal(await selector.inputValue(),'mage');assert.equal(await selector.isDisabled(),true);
  assert(new URL(frame(p).url()).searchParams.get('class')==='mage');
  const initial=JSON.parse((await cp(p,start)).state);
  assert.equal(initial.version,4);assert.equal(initial.player.class,'Mage');assert.equal(initial.player.start_hp,85);
  assert.equal(initial.player.weapon,'RuneStaff');assert.equal(initial.player.gear,'Standard');
  assert.deepEqual(initial.enemies.map(e=>e.hp),[96,112]);assert.equal(initial.player.player_hp,85);
  await frame(p).locator('canvas').focus({timeout:180000});
  await p.keyboard.down('KeyE');
  let cast;
  try{cast=await until(p,async()=>{const s=await last(p);return s?.pose==='Heavy'&&s.spellActive&&!s.spellContact&&s.e>0&&s.mana<100&&s;});}
  finally{await p.keyboard.up('KeyE');}
  assert.equal((await record(p)).reward,0);
  console.log('actual Mage E before reload',cast.clock,cast.mana,cast.e,cast.spellX,cast.spellZ);
  await p.reload({waitUntil:'domcontentloaded',timeout:180000});
  const restored=await until(p,async()=>{const s=await last(p),r=await record(p);return r?.lease!==start.lease&&r.started&&r.fighter==='mage'&&s?.modelReady&&!(await p.locator('#continue').isDisabled())&&{r,s};});
  const raw=await cp(p,restored.r),core=JSON.parse(raw.state);
  assert.equal(restored.r.token,start.token);assert.equal(raw.lease,restored.r.lease);
  assert.equal(await selector.inputValue(),'mage');assert.equal(await selector.isDisabled(),true);
  assert.equal(new URL(frame(p).url()).searchParams.get('class'),'mage');
  assert.equal(core.version,4);assert.equal(core.player.class,'Mage');assert.equal(core.player.start_hp,85);
  assert.equal(core.player.player.pose,'Heavy');assert.equal(core.player.player.contact_done,false);
  assert.deepEqual([restored.s.hp,restored.s.hp0,restored.s.hp1,restored.s.clock,restored.s.mana,restored.s.e,restored.s.spellX,restored.s.spellZ],snapFields(core));
  assert.equal(restored.s.spellActive,true);assert.equal(restored.s.spellContact,false);
  await p.waitForTimeout(1200);assert.deepEqual(fields(await last(p)),fields(restored.s));
  console.log('restored frozen Mage precontact',restored.s.clock,restored.s.mana,restored.s.e,restored.s.spellX,restored.s.spellZ,'lease rotated');
  await p.locator('#continue').click({timeout:120000});
  const impact=await until(p,async()=>frame(p)?.evaluate(()=>window.samples.find(s=>s.spellContact)));
  assert(impact.clock>restored.s.clock);assert.equal(impact.spellX,restored.s.spellX);assert.equal(impact.spellZ,restored.s.spellZ);
  assert(impact.spellHit0+impact.spellHit1>0,'resumed E must actually strike at least one target');
  assert.equal(restored.s.hp0-impact.hp0,impact.spellHit0);assert.equal(restored.s.hp1-impact.hp1,impact.spellHit1);
  assert.equal((await record(p)).reward,0);
  console.log('real resumed E impact',impact.clock,impact.spellHit0,impact.spellHit1,impact.hp0,impact.hp1);
  await p.locator('#abandon').click({timeout:120000});
  const ended=await until(p,async()=>{const r=await record(p);return r?.status==='abandoned'&&r;});
  assert.equal(ended.fighter,'mage');assert.equal(ended.reward,0);assert.equal(await cp(p,ended),null);
  await p.reload({waitUntil:'domcontentloaded',timeout:180000});
  await until(p,async()=> (await p.locator('#reward').textContent()).includes('0'));
  assert.deepEqual(await record(p),ended);assert.deepEqual(await main(p),before);assert.deepEqual(errors,[]);
  console.log('PASS actual non-default Mage selection, precontact E restore/Continue/impact, class locked, abandonment reward0; production campaign untouched');
 }catch(e){console.error('failure',e.message,JSON.stringify({record:await record(p).catch(()=>null),last:await last(p),errors}));throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
