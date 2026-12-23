/* Real-input browser comparison. Run against an extracted Pages artifact served by HTTP:
 *   python -m http.server 8220 --bind 127.0.0.1 --directory /path/to/artifact
 *   NODE_PATH=/path/to/node_modules BENCH_URL=http://127.0.0.1:8220/preview/ node tests/bastion-browser.cjs
 * Install playwright (and its Chromium) in the runner, or use CHROMIUM_SPARTICUZ=1 with
 * @sparticuz/chromium. BENCH_SECONDS (default 60) is GAME seconds, not wall time;
 * BENCH_TIMEOUT_MS caps each attempt's wall time (software-rendered Chrome is slow).
 * Optional BENCH_OUTPUT writes complete observations JSON; BENCH_SCREENSHOTS is a directory.
 * BENCH_VIDEO_DIR records actual browser gameplay if Playwright's FFmpeg is installed.
 * BENCH_PROGRESS=1 prints the current visible combat status every 10 wall seconds.
 * BENCH_ULT_PHASE=3 reserves the ultimate until phase III; BENCH_ULT_PHASE=0 disables it.
 * Nothing writes live saves or game state. Each compared attempt starts from a copy of
 * the same naturally earned, pre-battle browser checkpoint (never a mid-fight restore).
 */
'use strict';
const assert = require('node:assert/strict');
const fs = require('node:fs');
const { chromium } = require('playwright');
const url = process.env.BENCH_URL || 'http://127.0.0.1:8220/preview/';
const duration = Number(process.env.BENCH_SECONDS || 60);
const timeout = Number(process.env.BENCH_TIMEOUT_MS || 900000);
const ultPhase = Number(process.env.BENCH_ULT_PHASE || 1);
assert.ok(Number.isFinite(duration)&&duration>0&&Number.isFinite(timeout)&&timeout>0&&[0,1,2,3].includes(ultPhase),'invalid benchmark settings');
const viewport = { width: 720, height: 540 };
const saveKey = 'ashes-harness-run-v4';
const enemy = 'Железный бастион';
const state = page => page.evaluate(key => JSON.parse(localStorage.getItem(key)), saveKey);
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
const statusPattern = /^(.+?) · Эйрин (\d+) · (.+?) (\d+)(?: · (III|II|I) · (\d+):(\d+))?$/;
function parseStatus(text) {
  const match = text.match(statusPattern);
  return match && { cue: match[1], hp: +match[2], enemy: match[3], enemyHp: +match[4],
    phase: { I: 1, II: 2, III: 3 }[match[5]] || 1,
    t: match[6] === undefined ? null : +match[6] * 60 + +match[7] };
}
async function context(browser, storageState) {
  return browser.newContext({ viewport, ...(storageState ? { storageState } : {}),
    ...(process.env.BENCH_VIDEO_DIR?{recordVideo:{dir:process.env.BENCH_VIDEO_DIR,size:viewport}}:{}) });
}
function watch(page) {
  const out = { logs: [], errors: [], observations: [], bridge: [], telemetry: [] };
  page.on('console', m => {
    const message = m.text();
    if (/Eirin released|Bastion reflected|Ultimate Archer|Arena edge reached|Roll distance|Bastion telemetry|COMBAT_TELEMETRY/.test(message))
      out.logs.push({ at: Date.now(), message });
  });
  page.on('response', r => { if (r.status() >= 400) out.errors.push(`${r.status()} ${r.url()}`); });
  page.on('pageerror', e => { if (!e.message.startsWith('Using exceptions for control flow')) out.errors.push(String(e)); });
  // Read only: subscribe to genuine messages from the campaign iframe. No postMessage sends.
  return { out, setup: async () => {
    await page.exposeFunction('benchObservation', o => out.observations.push(o));
    await page.exposeFunction('benchBridgeEvent', o => out.bridge.push(o));
    await page.exposeFunction('benchTelemetry', o => out.telemetry.push(o));
    await page.addInitScript(() => {
      if (self !== top) {
        window.__ashesTelemetry = true;
        window.__benchLastTelemetry = null;
        addEventListener('ashes-combat-telemetry', e => { window.__benchLastTelemetry = e.detail; void top.benchTelemetry({ at:Date.now(), ...e.detail }); });
        return;
      }
      addEventListener('message', e => {
        if (e.origin === location.origin && document.querySelector('iframe')?.contentWindow === e.source && /^ashes-samurai-/.test(e.data?.type))
          void window.benchBridgeEvent({ at: Date.now(), ...e.data });
      });
    });
  } };
}
async function getArena(page, out, node, expected) {
  const f = page.frameLocator('iframe');
  await page.locator(`[data-node="${node}"]`).click();
  await f.locator('#ashes-duel-status').filter({ hasText: expected }).waitFor({ state: 'attached', timeout: 180000 });
  await page.waitForFunction(key => JSON.parse(localStorage.getItem(key))?.visit?.started, saveKey, { timeout: 180000 });
  const frame = await (await page.locator('iframe').elementHandle()).contentFrame();
  assert.match(frame.url(), /[?&]run(?:&|$)/, 'ordinary campaign mode is required');
  assert.ok(!frame.url().includes('phase='), 'no training phase jump');
  // MutationObserver captures real HUD value transitions, including rapidly changing HP.
  await frame.evaluate(() => {
    let last = '';
    function sample() {
      const st = document.querySelector('#ashes-duel-status');
      const hint = document.querySelector('#ashes-duel-technique');
      const stamina = document.querySelector('#ashes-duel-stamina');
      const buttons = [32,64,256,512].map(n => { const b = document.querySelector(`[data-action="${n}"]`); return [n,b?.dataset.ready,b?.dataset.cooldown]; });
      const ultimate = document.querySelector('#ashes-ultimate');
      const o = {status:st.textContent, hint:hint.textContent,stamina:stamina?.value,buttons, ultimate:ultimate?.textContent};
      const key = JSON.stringify(o);
      if (last !== key) { last = key; void top.benchObservation({ at:Date.now(), ...o }); }
    }
    new MutationObserver(sample).observe(document.querySelector('#ashes-duel-overlay'), { subtree:true, attributes:true, childList:true, characterData:true });
    sample();
  });
  await frame.evaluate(() => window.focus());
  return frame;
}
async function selectArcher(page) {
  await page.goto(url);
  if (!await page.locator('#loadout').evaluate(el => el.open)) await page.locator('#loadout > summary').click();
  await page.locator('#class-archer').click();
  assert.equal((await state(page)).fighter, 'archer');
}
async function controls(frame) {
  return frame.evaluate(() => ({
    status:document.querySelector('#ashes-duel-status')?.textContent || '',
    hint:document.querySelector('#ashes-duel-technique')?.textContent || '',
    ready: Object.fromEntries([32,64,256,512].map(n=>[n,document.querySelector(`[data-action="${n}"]`)?.dataset.ready==='true'])),
    cooldown: Object.fromEntries([32,64,256,512].map(n=>[n,document.querySelector(`[data-action="${n}"]`)?.dataset.cooldown || ''])),
    ultimate: document.querySelector('#ashes-ultimate')?.dataset.ready === 'true',
    telemetry: window.__benchLastTelemetry
  }));
}
// Holds/releases are dispatched by Playwright keyboard to the focused game canvas, not game internals.
async function drive(page, frame, out, {mode, maxSeconds, wallLimit, prelude=false}) {
  const held = new Set();
  const pressedAt=new Map(),retryAfter=new Map();
  async function key(name, want) {
    if (want && !held.has(name)) { await page.keyboard.down(name); held.add(name); }
    else if (!want && held.has(name)) { await page.keyboard.up(name); held.delete(name); }
  }
  const start = Date.now();
  let last = null, reason = 'wall-limit', final = null, t0 = null, fIssued = false, nextLog=0;
  const actions=[];
  try {
    await key('KeyX', true);
    while (Date.now() - start < wallLimit) {
      let c;
      try { c=await controls(frame); } catch (e) {
        if (out.bridge.some(o=>/ashes-samurai-(win|loss)$/.test(o.type))) { reason='finished'; break; }
        throw e;
      }
      const status = parseStatus(c.status);
      if (status) { last=status; t0 ??= status.t; }
      const simT=c.telemetry?.t ?? last?.t;
      if(process.env.BENCH_PROGRESS&&Date.now()-start>=nextLog){console.log('PROGRESS',mode,prelude?'prelude':'bastion',Math.round((Date.now()-start)/1000),c.status,c.hint);nextLog+=10000;}
      if (out.bridge.some(o=>/ashes-samurai-(win|loss)$/.test(o.type))) { reason='finished'; break; }
      if (last?.hp === 0 || last?.enemyHp === 0) { reason='terminal-hp'; break; }
      if (!prelude && last && simT >= maxSeconds) { reason='game-time-limit'; break; }
      // Same movement input schedule for comparisons (skill animations change actual speed).
      // Use the visible in-game clock, not a difference in SwiftShader wall-clock performance.
      const elapsed = prelude ? (Date.now()-start)/1000 : (simT || 0);
      const pulseClock=c.telemetry?.t??(Date.now()-start)/1000;
      const pulseLength=c.telemetry?0.18:1.0;
      async function pulse(k,want){
        if(held.has(k)&&(!want||pulseClock-pressedAt.get(k)>=pulseLength)){await key(k,false);retryAfter.set(k,pulseClock+(c.telemetry?0.10:0.35));return;}
        if(want&&!held.has(k)&&pulseClock>=(retryAfter.get(k)||0)){pressedAt.set(k,pulseClock);actions.push({t:last?.t,key:k,hint:c.hint,status:c.status});await key(k,true);}
      }
      const moving = mode !== 'stationary';
      const direction = ['KeyD','KeyS','KeyA','KeyW'][Math.floor(elapsed/2)%4];
      for (const k of ['KeyW','KeyA','KeyS','KeyD']) await key(k, moving && k===direction);
      const smart = mode === 'smart';
      const open = /ОКНО УЯЗВИМОСТИ|Страж открыт/.test(c.hint+' '+c.status);
      const guard = /Щит поднят|Стойка босса|Отражённая стрела/.test(c.hint+' '+c.status);
      // Q pierces guard; E exploits exposed/marked targets; F only once on an opening.
      // Keys are edge-triggered in Bevy: hold long enough for a rendered tick, release
      // on activation or after a short pulse, retry only when current UI still permits it.
      for (const [k,want] of [
        ['KeyQ',smart && (c.ready[64]||held.has('KeyQ')&&!c.cooldown[64]) && (prelude||guard||open||elapsed>=2)],
        ['KeyE',smart && (c.ready[512]||held.has('KeyE')&&!c.cooldown[512]) && (prelude||open||/метка|Метка|Контратака/.test(c.hint)) && !held.has('KeyQ')],
        ['KeyF',smart && !prelude && !fIssued && ultPhase>0 && ((c.ultimate&&open&&last?.phase>=ultPhase)||held.has('KeyF'))],
      ]) {
        if (k==='KeyF' && (out.bridge.some(o=>o.type==='ashes-samurai-ultimate')||!c.ultimate&&held.has(k))) { fIssued=true; await key(k,false);continue; }
        await pulse(k,want);
      }
      // Optional shared evasive routine: both moving tests attempt dodge on a telegraph.
      // It is intentionally the same in both variants; no invulnerability or reset injected.
      const evade = !prelude&&moving&&/Тяжёлый замах|Зона удара|готовит выпад|Ближняя связка/.test(last?.cue||'');
      await pulse('Space', Boolean(evade && (c.ready[256] || held.has('Space')&&!c.cooldown[256])));
      await delay(80);
    }
  } finally {
    for (const k of [...held]) await key(k,false).catch(()=>{});
    const end=out.bridge.findLast(o=>/ashes-samurai-(win|loss)$/.test(o.type));
    final={reason,wallSeconds:(Date.now()-start)/1000,last, result:end?.type || null, actions, startT:t0, tLimit:prelude?null:maxSeconds};
  }
  return final;
}
function summarize(out, run) {
  const frames=out.telemetry.filter(f=>Number.isFinite(f.t));
  let cutoffAt=Infinity;
  if(run.reason==='game-time-limit'){
    const i=frames.findIndex(f=>f.t>=run.tLimit);
    if(i>=0){cutoffAt=frames[i].at;frames.splice(i+1);}
    else{const o=out.observations.find(i=>parseStatus(i.status)?.t>=run.tLimit);if(o)cutoffAt=o.at;}
  }
  const logs=out.logs.filter(l=>l.at<=cutoffAt);
  const events=[];
  for (const item of out.observations.filter(o=>o.at<=cutoffAt)) {
    const s=parseStatus(item.status); if (!s || s.t===null) continue;
    const prev=events.at(-1);
    if (!prev || prev.status!==item.status) events.push({...s,status:item.status,stamina:item.stamina,hint:item.hint});
  }
  const damageByCue={X:0,Q:0,E:0,F:0,other:0},hitByCue={X:0,Q:0,E:0,F:0,other:0};
  let enemyDamage=0,playerDamage=0,heal=0,visibleMisses=0,visibleAvoids=0;
  const phaseTimes={};
  for (let i=0;i<events.length;i++) {
    const e=events[i],prev=events[i-1]; phaseTimes[e.phase] ??=e.t;
    if (!prev) continue;
    const diff=prev.enemyHp-e.enemyHp;
    if (diff>0) {
      enemyDamage+=diff;
      const k=/^Пробивная стрела · -/.test(e.cue)?'Q':/^Веер стрел · -/.test(e.cue)?'E':/^Стрела · -/.test(e.cue)?'X':/^Небесный ливень · [−-]/.test(e.cue)?'F':'other';
      damageByCue[k]+=diff;hitByCue[k]++;
    } else if (diff<0) heal-=diff;
    playerDamage+=Math.max(0,prev.hp-e.hp);
    if (e.cue!==prev.cue) {
      if (/^(Мимо|Небесный ливень · мимо)$/.test(e.cue)) visibleMisses++;
      if (/^Уворот!/.test(e.cue)) visibleAvoids++;
    }
  }
  const exact=frames.length?{first:frames[0],last:frames.at(-1),damage:0,incomingDamage:0,healed:0,misses:0,reflected:0,returnedHits:0,ultimateImpacts:0,distanceM:0,phaseStartedAt:{},contactDamageBySource:{},contactCountsBySource:{},evadeCueTransitions:0,openExposureSeconds:0,damageWhileOpen:0,damageWhileGuarding:0,phaseDamage:{}}:null;
  if(exact)for(let i=0;i<frames.length;i++){
    const f=frames[i],prev=frames[i-1];exact.phaseStartedAt[f.phase]??=f.t;
    exact.misses+=Number(Boolean(f.miss));exact.reflected+=Number(Boolean(f.reflected));exact.returnedHits+=Number(Boolean(f.returnedHit));
    exact.ultimateImpacts+=(Number(f.ultimateBits)||0).toString(2).replaceAll('0','').length;
    if(!prev)continue;
    const d=prev.enemyHp-f.enemyHp;
    exact.damage+=Math.max(0,d);exact.healed+=Math.max(0,-d);exact.incomingDamage+=Math.max(0,prev.playerHp-f.playerHp);
    exact.distanceM+=Math.hypot(f.px-prev.px,f.pz-prev.pz);
    const open=['Open','Countered'].includes(prev.enemyPose);
    if(open){exact.openExposureSeconds+=Math.max(0,f.t-prev.t);exact.damageWhileOpen+=Math.max(0,d);}
    if(prev.enemyPose==='Guard')exact.damageWhileGuarding+=Math.max(0,d);
    exact.phaseDamage[prev.phase]=(exact.phaseDamage[prev.phase]||0)+Math.max(0,d);
    if(d>0){const sources=[f.ultimateBits?'ultimate':null,f.periodic?'periodic':null,f.incoming||null].filter(Boolean);const source=sources.length>1?'coincident:'+sources.join('+'):sources[0]||String(f.cue||'unknown');exact.contactDamageBySource[source]=(exact.contactDamageBySource[source]||0)+d;exact.contactCountsBySource[source]=(exact.contactCountsBySource[source]||0)+1;}
    if(f.cue==='DodgeAvoided')exact.evadeCueTransitions++;
    if(f.playerPose==='Dodge'&&prev.playerPose!=='Dodge'){exact.dodgeActivations=(exact.dodgeActivations||0)+1;exact.dodgeStaminaSpent=(exact.dodgeStaminaSpent||0)+Math.max(0,prev.stamina-f.stamina);}
    if(f.playerPose==='Backstep'&&prev.playerPose!=='Backstep')exact.backstepActivations=(exact.backstepActivations||0)+1;
  }
  if(exact){
    const intervals=frames.slice(1).map((f,i)=>f.at-frames[i].at).filter(n=>n>0).sort((a,b)=>a-b);
    exact.meanObservedFps=frames.length*1000/Math.max(1,frames.at(-1).at-frames[0].at);
    exact.p95FrameIntervalMs=intervals[Math.floor(intervals.length*.95)]??null;
    exact.minimumStamina=frames.reduce((n,f)=>Math.min(n,f.stamina),Infinity);
  }
  const releases={Normal:0,Pierce:0,Volley:0};
  for (const l of logs) { const m=l.message.match(/Eirin released (Normal|Pierce|Volley)/); if(m)releases[m[1]]++; }
  const first=events[0],last=events.at(-1)||run.last;
  const terminal=out.bridge.findLast(o=>/ashes-samurai-(win|loss)$/.test(o.type));
  const finalHp=run.reason==='game-time-limit'&&exact?exact.last.playerHp:terminal?.type==='ashes-samurai-loss'?0:terminal?.hp??last?.hp;
  return { ...run, first, last, finalHp, phaseTimes, enemyDamage, playerDamage, phaseHeal:heal,
    damageByCue, hitByCue, visibleMisses, visibleAvoids,
    releases, reflections:logs.filter(l=>l.message.includes('Bastion reflected an arrow')).length,
    ultimateImpactLogs:logs.filter(l=>l.message.includes('Ultimate Archer impact bits')).map(l=>l.message),
    edges:logs.filter(l=>l.message.includes('Arena edge reached')).map(l=>l.message),
    telemetrySamples:frames.length, exact,
    caveat:'HUD-derived counts are lower bounds; cues may overwrite each other, other damage is unassigned. Release/reflection counts use actual engine logs.' };
}
async function prelude(browser) {
  const c=await context(browser),page=await c.newPage(),w=watch(page);await w.setup();
  try {
    await selectArcher(page);
    const frame=await getArena(page,w.out,'north-gate',/Страж \d+/);
    const run=await drive(page,frame,w.out,{mode:'smart',prelude:true,wallLimit:timeout});
    await page.waitForFunction(key=>{const r=JSON.parse(localStorage.getItem(key));return r?.path?.includes('north-gate')||r?.outcome;},saveKey,{timeout:30000});
    const s=await state(page);assert.ok(s.path.includes('north-gate')&&!s.outcome,`Prelude failed: ${JSON.stringify({run,s})}`);
    assert.equal(s.ultimateRest,false,'keep F for actual Bastion');
    const skip=page.getByRole('button',{name:'Пропустить карты',exact:true});if(await skip.count())await skip.click();
    await page.getByRole('button',{name:'Вернуться на карту',exact:true}).click();
    await page.locator('[data-node="road-market"]').click();
    // Deliberate no-heal baseline. This is the same normal run; preserve naturally earned HP.
    await page.getByRole('button',{name:'Дальше по выбранной тропе',exact:true}).click();
    const checkpoint=await state(page);assert.deepEqual(checkpoint.path,['north-gate','road-market']);assert.ok(!checkpoint.visit&&!checkpoint.outcome);
    assert.equal(checkpoint.ultimateRest,false);assert.equal(checkpoint.fighter,'archer');
    console.log('PRELUDE WON',JSON.stringify({checkpoint,run,bridge:w.out.bridge,errors:w.out.errors}));
    assert.deepEqual(w.out.errors,[]);
    return {storage:await c.storageState(),checkpoint,preludeReport:{run,bridge:w.out.bridge,observations:w.out.observations,logs:w.out.logs}};
  } finally {await c.close();}
}
(async()=>{
  const opts={headless:true};
  if(process.env.CHROMIUM_SPARTICUZ==='1') {
    const Chromium=require('@sparticuz/chromium').default; opts.executablePath=await Chromium.executablePath();opts.args=Chromium.args;
  } else if(process.env.CHROMIUM_PATH)opts.executablePath=process.env.CHROMIUM_PATH;
  const browser=await chromium.launch(opts);
  const report={url,viewport,duration,browserVersion:browser.version(),attempts:{}};
  const saveReport=()=>{if(process.env.BENCH_OUTPUT)fs.writeFileSync(process.env.BENCH_OUTPUT,JSON.stringify(report,null,2));};
  try {
    const checkpoint=await prelude(browser);report.checkpoint=checkpoint.checkpoint;report.prelude=checkpoint.preludeReport;saveReport();
    for (const mode of (process.env.BENCH_MODES||'stationary,moving,smart').split(',')) {
      assert.ok(['stationary','moving','smart'].includes(mode));
      const c=await context(browser,checkpoint.storage),page=await c.newPage(),w=watch(page);await w.setup();
      try {
        await page.goto(url);assert.deepEqual(await state(page),checkpoint.checkpoint,'same naturally earned pre-battle checkpoint');
        if(process.env.BENCH_PROGRESS)console.log('ENTER BASTION',mode);
        const frame=await getArena(page,w.out,'shield-watch',/Железный бастион \d+/);
        if(process.env.BENCH_PROGRESS)console.log('ARENA READY',mode,frame.url());
        const data=await drive(page,frame,w.out,{mode,maxSeconds:duration,wallLimit:timeout});
        if(process.env.BENCH_SCREENSHOTS)await page.screenshot({path:`${process.env.BENCH_SCREENSHOTS}/bastion-${mode}.png`,timeout:60000});
        const summary=summarize(w.out,data);assert.ok(summary.first && summary.last,'visible combat observations required');
        assert.ok(summary.releases.Normal>0||summary.releases.Pierce>0,'engine must release actual arrows');
        assert.equal(summary.first.phase,1,'ordinary first phase, not training skip');
        assert.equal(summary.first.hp,90-checkpoint.checkpoint.wounds,'same starting HP');
        if(w.out.telemetry.length)assert.ok(summary.exact.last.t>=summary.exact.first.t&&summary.exact.first.phase===1);
        report.attempts[mode]={summary,...w.out,after:await state(page)};
        console.log('ATTEMPT',mode,JSON.stringify(summary));saveReport();
        assert.deepEqual(w.out.errors,[]);
      } finally {await c.close();}
    }
    if (report.attempts.moving&&report.attempts.smart) {
      const a=report.attempts.moving.summary,b=report.attempts.smart.summary;
      const elapsed=x=>x.exact?x.exact.last.t-x.exact.first.t:x.last.t-x.first.t;
      const same=Math.abs(elapsed(a)-elapsed(b))<0.15;
      const damage=x=>x.exact?.damage??x.enemyDamage;
      report.comparison={sameInterval:same, movingGameSeconds:elapsed(a),smartGameSeconds:elapsed(b),movingDamage:damage(a),smartDamage:damage(b),movingHp:a.finalHp,smartHp:b.finalHp, movingOpenExposure:a.exact?.openExposureSeconds??null,smartOpenExposure:b.exact?.openExposureSeconds??null,movingOpenDamage:a.exact?.damageWhileOpen??null,smartOpenDamage:b.exact?.damageWhileOpen??null,
        improvementPercent:same&&damage(a)>0?100*(damage(b)/damage(a)-1):null};
      console.log('COMPARISON',JSON.stringify(report.comparison));
    }
  } finally {
    saveReport();
    await browser.close();
  }
})().catch(err=>{console.error(err);process.exitCode=1;});
