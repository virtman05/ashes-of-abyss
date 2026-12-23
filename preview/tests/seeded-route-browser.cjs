/* Isolated map UI fixture: seeds existing progress/terminal state to exercise
 * noncombat supply collection, merchant purchase, reload and NG+ transition.
 * Does not simulate or claim any played combat victory. */
'use strict';
const assert=require('node:assert/strict');
const {chromium}=require('playwright');
const {join}=require('node:path'),{tmpdir}=require('node:os');
const url=process.env.ROUTE_URL||'http://127.0.0.1:8274/preview/',save='ashes-harness-run-v4';
(async()=>{
 const options={headless:true};
 if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
 const browser=await chromium.launch(options);
 try{
 for(const [w,h,mobile] of [[1366,900,false],[360,800,true],[800,360,true]]){
  const c=await browser.newContext({viewport:{width:w,height:h},isMobile:mobile,hasTouch:mobile,deviceScaleFactor:1});
  const p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(String(e)));
  const state=()=>p.evaluate(k=>JSON.parse(localStorage.getItem(k)),save);
  const fixture=r=>p.evaluate(({key,r})=>localStorage.setItem(key,JSON.stringify(r)),{key:save,r});
  const noOverflow=()=>p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1);
  const screenshot=tag=>p.screenshot({path:join(process.env.ROUTE_SCREENSHOTS||tmpdir(),'a65-route-'+tag+'-'+w+'x'+h+'.png'),fullPage:true});
  await p.goto(url);
  const first=await state();
  assert.match(first.routeSeed,/^[a-f0-9]{8}$/);
  assert.match(await p.locator('.route-seed').innerText(),new RegExp(first.routeSeed,'i'));
  assert.equal(await p.locator('[data-node]').count(),3);
  assert.equal(await p.locator('[data-node][data-risk="medium"]').count(),3);
  assert.match(await p.locator('[data-node="north-gate"]').innerText(),/96 HP/);
  assert(await p.locator('[data-node="north-gate"]').evaluate(el=>{
   const style=getComputedStyle(el,"::before"),card=el.getBoundingClientRect(),title=el.querySelector("strong").getBoundingClientRect();
   const iconEdge=parseFloat(style.left)+parseFloat(style.width)*1.21;return title.left-card.left>=iconEdge;
  }),"title clears icon");
  assert(await noOverflow());await screenshot('start');
  await p.reload();assert.equal((await state()).routeSeed,first.routeSeed);
  const seeded={...first,routeSeed:'01020304',path:['forest-track'],wounds:20,gold:100,dust:10,inventory:['fang']};
  await fixture(seeded);await p.reload();
  const chest=p.locator('[data-node="scout-cache"]'),shop=p.locator('[data-node="road-market"]');
  assert.equal(await chest.getAttribute('data-risk'),'low');
  assert.match(await chest.innerText(),/запас:/i);assert.match(await shop.innerText(),/талисманы по 25:/i);
  const bonus=(await chest.innerText()).match(/запас: (\+5 монет|\+2 осколка|перевязка до 12 HP)/i)?.[1];
  assert(bonus);assert(await noOverflow());await screenshot('variant');
  const preview=await shop.innerText();assert.doesNotMatch(preview,/Клык следопыта/);
  await chest.click();assert.match(await p.locator('#view').innerText(),new RegExp(bonus.replace(/[+]/g,'\\+'),'i'));
  await p.reload();assert.match(await p.locator('#view').innerText(),new RegExp(bonus.replace(/[+]/g,'\\+'),'i'));
  await p.getByRole('button',{name:'Открыть сундук',exact:true}).click();
  const loot=await state();
  assert.equal(loot.gold,110+(bonus.startsWith('+5')?5:0));
  assert.equal(loot.dust,10+(bonus.startsWith('+2')?2:0));
  assert.equal(loot.wounds,20-(bonus.startsWith('перевязка')?12:0));
  assert.deepEqual(loot.inventory,['fang','scout']);
  assert.doesNotMatch(await p.locator('.result-hero').innerText(),/Дубликат/i);await screenshot('receipt');
  await p.getByRole('button',{name:'Вернуться на карту',exact:true}).click();await p.reload();assert.deepEqual(await state(),loot);
  await fixture(seeded);await p.reload();await shop.click();
  const card=p.locator('.merchant-stock [data-offer]:not([data-offer="forge-materials"])');assert.equal(await card.count(),3);assert.equal(await p.locator('[data-offer="fang"]').count(),0);
  const offered=await card.evaluateAll(es=>es.map(e=>({id:e.dataset.offer,name:e.querySelector('strong').textContent})));assert(offered.every(o=>preview.includes(o.name)));
  await p.reload();assert.deepEqual(await card.evaluateAll(es=>es.map(e=>e.dataset.offer)),offered.map(o=>o.id));
  const chosen=offered[0].id,offer=p.locator('[data-offer="'+chosen+'"]');await offer.getByRole('button',{name:'Купить за 25',exact:true}).click();
  const bought=await state();assert.equal(bought.gold,75);assert.equal(bought.visit.bought,true);assert(bought.inventory.includes(chosen));assert.equal(await offer.count(),0);
  await p.reload();assert.equal(await offer.count(),0);assert.deepEqual(await card.evaluateAll(es=>es.map(e=>e.dataset.offer)),offered.slice(1).map(o=>o.id));assert(await card.evaluateAll(es=>es.every(e=>e.querySelector('button').disabled)));assert.deepEqual(await state(),bought);await screenshot('merchant-missing');
  assert(await noOverflow());
  // Terminal path fixture verifies the NG+ transition UI and new seed.
  const path=['north-gate','risk-ash-duelist','marsh-ambush','risk-iron-guardian','ruin-elite','rot-king','glass-archive','citadel-risk-gate','citadel-risk-duel','citadel-risk-hunt','ashen-queen'];
  await fixture({...seeded,path,outcome:'won',gold:150,dust:14,inventory:['fang','scout'],equipped:'fang',cards:['edge'],bossLoot:['crown','eclipse'],talents:1});
  await p.reload();assert.match(await p.locator('.ng-preview').innerText(),/Что переносится/i);
  assert.match(await p.locator('.ng-preview').innerText(),/Что сбрасывается/i);assert.match(await p.locator('.ng-preview').innerText(),/Эхо игроков пока не подключены/i);
  assert(await noOverflow());await screenshot('ng');
  await p.getByRole('button',{name:'Начать NG+1',exact:true}).click();
  const ng=await state();assert.equal(ng.cycle,1);assert.notEqual(ng.routeSeed,seeded.routeSeed);assert.equal(ng.gold,0);assert.equal(ng.wounds,0);assert.deepEqual(ng.cards,[]);assert.deepEqual(ng.inventory,['fang','scout']);assert.equal(ng.dust,14);
  assert(await noOverflow());assert.deepEqual(errors,[]);
  console.log('PASS isolated seeded route fixture',w,h,'stable fresh seed, actual chest supply and rotating shop, NG+ carry/reset, zero overflow');
  await c.close();
 }
 }finally{await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1;});
