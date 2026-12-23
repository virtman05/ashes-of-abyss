/* Explicit UI-only fixture, no synthetic victory claim. */
const assert=require('node:assert/strict');const {chromium}=require('playwright');const C=require('@sparticuz/chromium').default;const url=process.env.COMPACT_URL||'http://127.0.0.1:8299/preview/',out=process.env.COMPACT_OUT||'/tmp/a67-compact-evidence';
(async()=>{const b=await chromium.launch({executablePath:await C.executablePath(),args:C.args,headless:true});try{
for(const [w,h] of [[1366,900],[360,800],[800,360]]){
 const c=await b.newContext({viewport:{width:w,height:h},isMobile:w<1000,hasTouch:w<1000,deviceScaleFactor:1});
 const p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(String(e)));
 await p.goto(url);await p.locator('#camp-equipment').click();await p.locator('#class-archer').click();
 await p.evaluate(()=>{let k='ashes-harness-run-v4',r=JSON.parse(localStorage.getItem(k));r.path=['north-gate'];r.inventory=['seal','fang','amber','scout','ash','execution','mirror','bastion','oath'];r.equipped='fang';localStorage.setItem(k,JSON.stringify(r));});
 await p.reload();await p.locator('#camp-equipment').click();await p.locator('[data-slot="talisman"]').click();
 const saved=await p.evaluate(()=>localStorage.getItem('ashes-harness-run-v4'));
 const list=p.locator('#loadout-items .artifact-list-card');assert.equal(await list.count(),9);
 const rects=await list.evaluateAll(es=>es.map(e=>({h:e.getBoundingClientRect().height,brief:e.querySelector('.artifact-brief').textContent,full:e.textContent})));
 assert(rects.every(r=>r.h<=102 && r.brief.length<=70));assert(!rects.some(r=>r.full.includes('Заряд расходуется при попадании ведущей волны')));
 await list.first().scrollIntoViewIfNeeded();await p.screenshot({path:out+'/inventory-'+w+'x'+h+'.png'});
 const picked=p.locator('[data-item="mirror"]');await picked.click();assert.match(await p.locator('#gear-comparison').innerText(),/Заряд расходуется при попадании ведущей волны/);
 assert.equal(await p.evaluate(()=>localStorage.getItem('ashes-harness-run-v4')),saved);assert(await p.locator('#compare-equip').isEnabled());assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth),w);
 assert.deepEqual(errors,[]);console.log('PASS compact actual fixture',w,h,JSON.stringify(rects.map(r=>({h:r.h,brief:r.brief}))));await c.close();
}
}finally{await b.close()}})().catch(e=>{console.error(e);process.exitCode=1})
