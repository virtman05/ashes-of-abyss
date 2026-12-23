/* Isolated UI fixture: seeds existing campaign resources and a terminal loss,
 * never submits a fabricated combat result. Native WebAudio graph operations
 * are instrumented; this verifies scheduling/muting, not speaker acoustics. */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const {join}=require('node:path'),{tmpdir}=require('node:os');
const url=process.env.CAMP_URL||'http://127.0.0.1:8270/preview/';
const save='ashes-harness-run-v4',pref='ashes-duel-audio';
(async()=>{
 const options={headless:true};
 if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 try{
 for(const [w,h,mobile] of [[1366,900,false],[360,800,true],[800,360,true]]){
  const c=await browser.newContext({viewport:{width:w,height:h},isMobile:mobile,hasTouch:mobile,deviceScaleFactor:1});
  await c.addInitScript(()=>{
   if(self!==top)return;
   window.__campAudio={contexts:0,notes:[]};
   const Native=window.AudioContext||window.webkitAudioContext;
   if(!Native)return;
   window.AudioContext=class extends Native{
    constructor(...args){super(...args);window.__campAudio.contexts++;}
    createOscillator(){const oscillator=super.createOscillator(),start=oscillator.start.bind(oscillator);
     oscillator.start=(...args)=>{window.__campAudio.notes.push({type:oscillator.type,at:args[0]});return start(...args);};return oscillator;}
   }
  });
  const p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(String(e)));
  const state=()=>p.evaluate(k=>JSON.parse(localStorage.getItem(k)),save);
  const notes=()=>p.evaluate(()=>window.__campAudio.notes.length);
  const cue=()=>p.locator('#app').getAttribute('data-camp-cue');
  const screenshot=tag=>p.screenshot({path:join(process.env.CAMP_SCREENSHOTS||tmpdir(),'a64-camp-'+tag+'-'+w+'x'+h+'.png'),fullPage:true});
  await p.goto(url);
  assert.equal(await p.evaluate(()=>window.__campAudio.contexts),0,'no AudioContext on page load');
  assert.equal(await notes(),0);
  await p.locator('#camp-equipment').click();
  await p.waitForFunction(()=>window.__campAudio.notes.length>=1);
  assert.equal(await cue(),'select');
  await p.locator('#class-archer').click();
  await p.evaluate(k=>{const r=JSON.parse(localStorage.getItem(k));r.path=['north-gate','road-market','shield-watch'];r.gold=150;r.dust=20;r.inventory=['seal','fang','amber'];r.equipped='seal';localStorage.setItem(k,JSON.stringify(r));},save);
  await p.reload();assert.equal(await p.evaluate(()=>window.__campAudio.contexts),0);
  await p.locator('#camp-equipment').click();await p.waitForFunction(()=>window.__campAudio.notes.length>=1);
  await p.locator('[data-item="longbow"]').click();
  const prior=await state();
  const beforeEquip=await notes();await p.locator('#compare-equip').click();
  assert.equal((await state()).weapon,'longbow');assert.equal(await cue(),'equip');assert.equal(await notes(),beforeEquip+2);
  assert.match(await p.locator('#camp-feedback').innerText(),/Янтарный лук/);
  const beforeForge=await notes();await p.locator('#camp-smith').click();
  await p.getByRole('button',{name:'Усилить до +1 · 3 оскол. / 20 монет',exact:true}).first().click();
  assert.equal((await state()).gold,prior.gold-20);assert.equal((await state()).dust,prior.dust-3);assert.equal((await state()).forge.weapon.longbow,1);assert.equal(await cue(),'forge');assert.equal(await notes(),beforeForge+3);
  assert.match(await p.locator('#view').innerText(),/Бонус X\/Q\/E: \+2 → \+4/);
  await screenshot('forge');
  await p.getByRole('button',{name:'Выковать · 6 оскол. / 30 монет',exact:true}).first().click();
  assert.equal(await cue(),'forge');assert.equal((await state()).gold,prior.gold-50);
  p.once('dialog',d=>d.accept());
  const beforeBreak=await notes();await p.getByRole('button',{name:'Разобрать · +2 оскол.',exact:true}).click();
  assert.equal((await state()).inventory.includes('fang'),false);assert.equal(await cue(),'dismantle');assert.equal(await notes(),beforeBreak+2);
  await p.locator('#camp-route').click();await p.locator('#camp-sound').click();
  assert.equal(await p.evaluate(k=>localStorage.getItem(k),pref),'off');
  const muted=await notes();await p.locator('#camp-equipment').click();await p.locator('[data-item="recurve"]').click();await p.locator('#compare-equip').click();
  assert.equal(await notes(),muted,'muted operations schedule zero oscillators');
  assert.equal((await state()).weapon,'recurve');
  await p.reload();assert.equal(await p.locator('#camp-sound').getAttribute('aria-pressed'),'false');assert.equal(await p.evaluate(()=>window.__campAudio.contexts),0);
  // A separate isolated terminal fixture verifies quick restart presentation.
  await p.evaluate(k=>{const r=JSON.parse(localStorage.getItem(k));r.outcome='lost';localStorage.setItem(k,JSON.stringify(r));},save);
  await p.reload();assert.equal(await p.locator('#view').getAttribute('data-result-screen'),'finish');
  assert.equal(await p.locator('#app').getAttribute('data-camp-cue'),'','no playback on terminal reload');
  assert.match(await p.locator('.result-kicker').innerText(),/Поражение/i);
  assert(await p.locator('.result-item').isHidden(),'defeat presents no loot');
  await screenshot('defeat');
  await p.getByRole('button',{name:'Новый забег',exact:true}).click();
  assert.equal((await state()).outcome,null);assert.equal((await state()).path.length,0);
  assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
  assert.deepEqual(errors,[]);
  console.log('PASS isolated camp fixture',w,h,'native audio schedule, equip/forge/dismantle, persistent mute, quick reset, zero overflow');
  await c.close();
 }
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
