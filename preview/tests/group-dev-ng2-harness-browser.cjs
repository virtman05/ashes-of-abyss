/* Gated artifact only; real NG+2 full-health preset, actual keyboard and parent UI.
 * NODE_PATH=... CHROMIUM_SPARTICUZ=1 GROUP_DEV_URL=http://127.0.0.1:8284/preview/group-campaign-dev/index.html node tests/ng2-harness-browser.cjs
 * No mutation of game state, storage or terminal messages. Browser is optional
 * evidence; pure transaction tests don't substitute for this played fight.
 */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const url=process.env.GROUP_DEV_URL||'http://127.0.0.1:8284/preview/group-campaign-dev/index.html';
const wall=Number(process.env.GROUP_WALL_MS||240000);
const runKey='ashes-group-campaign-dev-v1';
const until=async(p,f,ms=wall)=>{const end=Date.now()+ms;while(Date.now()<end){const v=await f();if(v)return v;await p.waitForTimeout(70);}throw Error('DEV real encounter timeout');};
const record=p=>p.evaluate(k=>JSON.parse(localStorage.getItem(k)||'null'),runKey);
const main=p=>p.evaluate(()=>[localStorage.getItem('ashes-harness-run-v4'),localStorage.getItem('ashes-harness-combat-v1')]);
const frame=p=>p.frames().find(f=>f.url().includes('group-campaign-dev='));
const last=p=>frame(p)?.evaluate(()=>window.lastGroup).catch(()=>null);
const cp=async(p,r)=>p.evaluate(({token,lease})=>JSON.parse(localStorage.getItem('ashes-group-campaign-dev-cp-v1:'+token+':'+lease)||'null'),r);
async function hold(p,key,condition){await p.keyboard.down(key);try{return await until(p,condition);}finally{await p.keyboard.up(key);}}
const actualFrameFields=s=>[s.hp,s.hp0,s.hp1,s.maxHp0,s.maxHp1,s.clock,s.q,s.e,s.dodge,s.x,s.z,s.x0,s.z0,s.x1,s.z1,s.flights,s.active,s.pose];
(async()=>{
 const options={headless:true};
 if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options),ctx=await browser.newContext({viewport:{width:820,height:720}});
 const p=await ctx.newPage(),errors=[];
 p.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url());});
 p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow'))errors.push(String(e));});
 try{
  await ctx.addInitScript(()=>{window.__ashesGroupTelemetry=true;window.samples=[];window.addEventListener('ashes-group-telemetry',e=>{window.lastGroup=e.detail;window.samples.push(e.detail);});});
  await p.goto(url,{waitUntil:'domcontentloaded',timeout:180000});
  const before=await main(p),selector=p.locator('#fighter'),profile=p.locator('#entry-profile'),entryHp=p.locator('#entry-hp');
  assert.equal(await selector.inputValue(),'archer');assert.equal(await profile.inputValue(),'full');
  await p.waitForFunction(()=>document.querySelector('#entry-hp').textContent.includes('90 HP'));
  assert.equal(await record(p),null,'fresh default does not fabricate a record');
  await profile.selectOption('ng2',{timeout:120000});
  assert((await entryHp.textContent()).includes('90 HP'));
  assert((await entryHp.textContent()).includes('120 / 136 HP'));
  await p.locator('#new').click({timeout:180000});
  const start=await until(p,async()=>{const r=await record(p),s=await last(p);return r?.started&&r.fighter==='archer'&&r.entryProfile==='ng2'&&s?.modelReady&&r;});
  assert.equal(await selector.isDisabled(),true);assert.equal(await profile.isDisabled(),true);
  assert.equal(await profile.inputValue(),'ng2');assert.equal(await selector.inputValue(),'archer');
  const query=new URL(frame(p).url()).searchParams;assert.equal(query.get('entry'),'ng2');assert.equal(query.get('class'),'archer');assert.equal(query.has('hp'),false);assert.equal(query.has('cycle'),false);
  const initialRaw=await cp(p,start),initial=JSON.parse(initialRaw.state);
  assert.equal(initialRaw.entryProfile,'ng2');assert.equal(initial.version,6);assert.equal(initial.player.class,'Archer');assert.equal(initial.player.start_hp,90);assert.equal(initial.player.player_hp,90);
  assert.equal(initial.cycle,2);assert.equal(initial.player.cycle,0);assert.equal(initial.player.target_hp,96);assert.equal(initial.player.gear,'Standard');assert.deepEqual(initial.enemies.map(e=>e.hp),[120,136]);
  const fresh=await last(p);assert.deepEqual([fresh.hp,fresh.hp0,fresh.hp1,fresh.maxHp0,fresh.maxHp1],[90,120,136,120,136]);
  const overlay=frame(p).locator('#ashes-duel-overlay');
  assert.equal(await overlay.getAttribute('data-max-hp-guard'),'120');assert.equal(await overlay.getAttribute('data-max-hp-sweeper'),'136');
  console.log('actual fixed NG+2 full entry',initial.player.start_hp,initial.player.player_hp,initial.enemies.map(e=>e.hp),'profile locked');
  await frame(p).locator('canvas').focus({timeout:180000});
  // One short ordinary move starts the fight; then let the real enemy land a hit.
  const begun=await hold(p,'KeyW',async()=>{const s=await last(p);return s?.clock>.06&&s;});
  const wounded=await until(p,async()=>frame(p)?.evaluate(()=>window.samples.find(s=>/^[01]:Hurt\(\d+\)$/.test(s.incoming)&&s.hp<90&&s.hp>0)));
  const hit=/^([01]):Hurt\((\d+)\)$/.exec(wounded.incoming);assert(hit);
  const damage=Number(hit[2]),base=hit[1]==='0'?18:14;assert.equal(damage,base+4);assert.equal(wounded.hp,90-damage);
  assert(wounded.clock>=begun.clock);assert.equal(wounded.hp0,120);assert.equal(wounded.hp1,136);assert.equal((await record(p)).reward,0);
  console.log('actual scaled incoming after NG+2 entry',wounded.clock,wounded.hp,wounded.incoming,'base',base,'bonus',damage-base);
  await p.reload({waitUntil:'domcontentloaded',timeout:180000});
  const restored=await until(p,async()=>{const s=await last(p),r=await record(p);return r?.lease!==start.lease&&r.started&&r.fighter==='archer'&&r.entryProfile==='ng2'&&s?.modelReady&&!(await p.locator('#continue').isDisabled())&&{r,s};});
  const raw=await cp(p,restored.r),core=JSON.parse(raw.state);
  assert.equal(restored.r.token,start.token);assert.equal(raw.lease,restored.r.lease);assert.equal(raw.entryProfile,'ng2');
  assert.equal(await selector.isDisabled(),true);assert.equal(await profile.isDisabled(),true);assert.equal(await profile.inputValue(),'ng2');assert.equal(await selector.inputValue(),'archer');assert((await entryHp.textContent()).includes('90 HP'));assert((await entryHp.textContent()).includes('120 / 136 HP'));
  assert.equal(new URL(frame(p).url()).searchParams.get('entry'),'ng2');
  assert.equal(core.version,6);assert.equal(core.player.class,'Archer');assert.equal(core.player.start_hp,90);assert.equal(core.cycle,2);assert.equal(core.player.cycle,0);assert.equal(core.player.target_hp,96);assert.deepEqual([restored.s.maxHp0,restored.s.maxHp1],[120,136]);assert(core.player.player_hp<=wounded.hp&&core.player.player_hp>0);
  assert.equal(restored.s.clock,Math.fround(core.player.combat_time));assert.equal(restored.s.hp,core.player.player_hp);
  assert.deepEqual([restored.s.hp0,restored.s.hp1],core.enemies.map(e=>e.hp));assert.deepEqual(core.enemies.map(e=>e.hp),[120,136]);
  await p.waitForTimeout(1200);assert.deepEqual(actualFrameFields(await last(p)),actualFrameFields(restored.s));
  console.log('actual NG+2 frozen restored',restored.s.clock,restored.s.hp,restored.s.hp0,restored.s.hp1,'lease rotated');
  await p.locator('#continue').click({timeout:120000});
  await frame(p).locator('canvas').focus({timeout:120000});
  let impact;
  await p.keyboard.down('KeyX');
  try{impact=await until(p,async()=>{const s=await last(p);return s?.clock>restored.s.clock&&(s.hp0<restored.s.hp0||s.hp1<restored.s.hp1)&&s;});}finally{await p.keyboard.up('KeyX');}
  assert.equal((await record(p)).reward,0);
  console.log('real resumed Archer contact',impact.clock,impact.hp,impact.hp0,impact.hp1);
  await p.locator('#abandon').click({timeout:120000});
  const ended=await until(p,async()=>{const r=await record(p);return r?.status==='abandoned'&&r;});
  assert.equal(ended.fighter,'archer');assert.equal(ended.entryProfile,'ng2');assert.equal(ended.reward,0);assert.equal(await cp(p,ended),null);
  await p.reload({waitUntil:'domcontentloaded',timeout:180000});
  await until(p,async()=> (await p.locator('#reward').textContent()).includes('0'));
  assert.deepEqual(await record(p),ended);assert.deepEqual(await main(p),before);assert.deepEqual(errors,[]);
  console.log('PASS actual fixed NG+2 full entry (DEV only, not campaign NG+ completion), real incoming, class/profile locked exact reload and frozen Continue, actual resumed contact, abandonment reward0; production campaign untouched');
 }catch(e){console.error('failure',e.message,JSON.stringify({record:await record(p).catch(()=>null),last:await last(p),errors}));throw e;}finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
