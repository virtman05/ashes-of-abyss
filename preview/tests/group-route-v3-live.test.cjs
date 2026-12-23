/* Explicit transport stub only. Executes actual generated canonical map and
 * live adapter in VM; this does NOT prove Rust renderer/browser acceptance. */
'use strict';
const assert=require('node:assert/strict'),vm=require('node:vm'),fs=require('node:fs'),path=require('node:path');
const pageSource=fs.readFileSync(path.join(__dirname,'../web-run/group-route-v3-dev.live.generated.html'),'utf8');
// Canonical arena iframe is absolute full viewport. These generated-only
// controls must stack above it; a VM click alone cannot prove hit testing.
assert.match(pageSource,/main\.arena iframe\{position:absolute;inset:0;width:100%;height:100%/);
assert.match(pageSource,/main\.arena #group-v3-overlay\{position:absolute;z-index:8/);
assert.match(pageSource,/main\.arena #group-v3-abandon\{position:absolute;z-index:5[^}]*min-height:44px/);
assert.match(pageSource,/main\.arena #group-v3-continue\{[^}]*min-height:44px/);
assert.match(pageSource,/#group-v3-overlay\[hidden\][^}]*display:none!important/);
assert.doesNotMatch(fs.readFileSync(path.join(__dirname,'../web-run/index.html'),'utf8'),/id="group-v3-parent-controls"/);
const src=pageSource.match(/<script type="module">([\s\S]*)<\/script>/)[1].replace(/^\s*import [^\n]+\n/gm,'');
const origin='https://test.invalid';let seq=0;const json=x=>JSON.parse(JSON.stringify(x));
function setup(api,storage,lockAvailable=true){
 const mounted={},selectors={},listeners={},posts=[];let failWrite=false;
 function el(){return {style:{},dataset:{},children:[],events:{},attributes:{},classList:{add(){},toggle(){}},append(...args){this.children.push(...args);},replaceChildren(){this.children=[];},focus(){},setAttribute(k,v){this.attributes[k]=v;},remove(){this.removed=true;},contentWindow:{focus(){},postMessage(d,o){posts.push({d,o});}},addEventListener(k,f){this.events[k]=f;},querySelector(k){return selectors[k]??=el();},set innerHTML(v){this.html=v;this.children=[];}};}
 const find=(x,id)=>x.id===id?x:x.children.map(c=>find(c,id)).find(Boolean);
 const ctx=vm.createContext({...api,URLSearchParams,matchMedia:()=>({matches:true,addEventListener(){}}),navigator:{locks:{request:(key,opts,fn)=>{assert.equal(key,api.devRunKey+'-lock');assert.equal(opts.ifAvailable,true);return fn(lockAvailable?{}:null);}}},
  document:{querySelector(k){if(k==='#abort-panel')return null;const p=k.startsWith('#')?Object.values(mounted).map(x=>find(x,k.slice(1))).find(Boolean):null;return p??(mounted[k]??=el());},createElement:el},window:{addEventListener(k,f){(listeners[k]??=[]).push(f);}},
  location:{origin,protocol:'https:',reload(){}},crypto:{getRandomValues:b=>{b.fill(0);new DataView(b.buffer).setUint32(12,++seq);return b;}},localStorage:{getItem:k=>storage.get(k)??null,setItem:(k,v)=>{if(failWrite&&k===api.devRunKey)throw Error('quota');storage.set(k,v);},removeItem:k=>storage.delete(k)}});
 vm.runInContext(src,ctx);const value=x=>vm.runInContext(x,ctx);return {value,storage,mounted,posts,fail:v=>{failWrite=v;},emit:(k,e)=>{for(const f of listeners[k]||[])f(e);}};
}
(async()=>{
const api={...await import('../web-run/group-route-v3.mjs'),...await import('../web-run/group-v3-parent-state.mjs')};const key=api.devRunKey,main='ashes-harness-run-v4',mainRaw='production untouched',storage=new Map([[main,mainRaw]]);
// Fake transport codec only for exact adapter event/transaction sequencing.
const codec={validate:(raw,visit,lease)=>{const x=JSON.parse(raw);if(x.visit!==visit||x.lease!==lease)throw Error('wrong id');return JSON.stringify({kind:x.kind,version:x.version,visit,lease,entry:x.entry,playerHp:x.state.player.player_hp,ultimateUsed:x.state.player.ultimate_used,enemies:x.state.enemies});},rebind:(raw,visit,old,next)=>{codec.validate(raw,visit,old);const x=JSON.parse(raw);x.lease=next;const encoded=JSON.stringify(x);return JSON.stringify({raw:encoded,summary:JSON.parse(codec.validate(encoded,visit,next))});}};
const current=()=>JSON.parse(storage.get(key)),packet=(r,hp=r.visit.hp,enemyHp=[96,112],used=false,time=0)=>JSON.stringify({kind:'ordinary-group',version:7,visit:r.visit.checkpointToken,lease:r.visit.lease,entry:r.visit.groupEntry,state:{player:{player_hp:hp,ultimate_used:used,combat_time:time},enemies:enemyHp.map((hp,i)=>({id:i,kind:i?'Sweeper':'Guard',hp,pose:hp?'Approach':'Down'})),flights:[]}});
const frame=a=>a.value('frame'),emit=(a,type,over={})=>{const r=current();a.emit('message',{origin,source:frame(a)?.contentWindow,data:{type,visit:r.visit.checkpointToken,lease:r.visit.lease,...over}});};
function put(raw){const r=current();storage.set(api.devCheckpointKey(r.visit.checkpointToken,r.visit.lease),raw);}
function ready(a){frame(a).contentWindow.__ashesV7Codec=codec;emit(a,'ashes-group-v7-ready');emit(a,'ashes-group-v7-codec-ready');}
const a=setup(api,storage);assert.equal(a.value('devLocked'),true);assert.equal(current().routeVersion,3);assert.equal(storage.get(main),mainRaw);a.value('chooseClass("archer")');a.value('enter("north-gate")');let r=current();assert(r.visit.groupEntry);assert.equal(r.visit.started,false);assert(frame(a).src.includes('group-route-v3-dev'));assert.equal(a.value('v3Accepted'),false);
const other=setup(api,storage,false);assert.equal(other.value('devReadOnly'),true);assert.equal(frame(other),null);assert.equal(current().visit.checkpointToken,r.visit.checkpointToken);
put(packet(r));ready(a);assert.equal(current().visit.started,true);assert.equal(a.value('v3Ready'),true);assert.equal(a.value('document.querySelector("#group-v3-overlay").hidden'),false);assert.equal(a.value('document.querySelector("#group-v3-continue").disabled'),false);assert.match(a.value('document.querySelector("#group-v3-message").textContent'),/Продолжить/);assert.equal(a.value('v3Accepted'),false);assert.equal(a.posts.length,0);a.value('document.querySelector("#group-v3-continue").events.click()');assert.equal(a.value('v3Accepted'),true);assert.equal(a.value('document.querySelector("#group-v3-overlay").hidden'),true);assert.equal(a.value('document.querySelector("#group-v3-continue").hidden'),true);assert.equal(a.posts.at(-1).d.type,'ashes-group-v7-start');
r=current();put(packet(r,81,[56,112],true,.8));emit(a,'ashes-group-v7-f');assert.equal(current().visit.ultimateUsed,true);assert.equal(current().ultimateRest,true);
const oldLease=current().visit.lease,token=current().visit.checkpointToken,oldRaw=storage.get(api.devCheckpointKey(token,oldLease));a.emit('pagehide',{});await Promise.resolve();
const b=setup(api,storage);assert.equal(b.value('v3Mode'),'rotation');assert.equal(current().visit.lease,oldLease);const pending=current().groupPendingLease;assert(pending&&pending!==oldLease);assert.equal(storage.get(api.devCheckpointKey(token,oldLease)),oldRaw);const oldFrame=frame(b);
ready(b);assert.equal(current().visit.lease,pending);assert.equal(current().groupPendingLease,null);assert.equal(storage.has(api.devCheckpointKey(token,oldLease)),false);assert.notEqual(frame(b),oldFrame);assert.equal(b.value('v3Mode'),'resume');assert.equal(current().visit.ultimateUsed,true);assert.equal(b.value('v3Accepted'),false);
ready(b);assert.equal(b.value('v3Ready'),true);assert.equal(b.posts.length,0);b.value('document.querySelector("#group-v3-continue").events.click()');assert.equal(b.posts.at(-1).d.lease,pending);assert.equal(b.value('v3Accepted'),true);
put(packet(current(),71,[0,1],true,2));emit(b,'ashes-group-v7-terminal');assert.equal(current().gold,0);assert(current().visit);
put(packet(current(),71,[0,0],true,3));b.emit('message',{origin,source:oldFrame.contentWindow,data:{type:'ashes-group-v7-terminal',visit:token,lease:oldLease}});assert.equal(current().gold,0);
b.fail(true);emit(b,'ashes-group-v7-terminal');assert.equal(current().gold,0);assert(current().visit);assert(storage.has(api.devCheckpointKey(token,pending)));assert.equal(b.value('document.querySelector("#group-v3-overlay").hidden'),false);assert.match(b.value('document.querySelector("#group-v3-message").textContent'),/не сохранена/);b.fail(false);emit(b,'ashes-group-v7-terminal');const won=current();assert.equal(won.gold,30);assert.deepEqual(won.path,['north-gate']);assert.deepEqual(won.inventory,['seal']);assert.equal(won.wounds,19);assert.equal(won.ultimateRest,true);assert.equal(won.visit,null);assert.equal(storage.has(api.devCheckpointKey(token,pending)),false);assert.equal(b.value('screen'),'reward');assert.equal(storage.get(main),mainRaw);
b.emit('pagehide',{});await Promise.resolve();const c=setup(api,storage);assert.deepEqual(current(),won);assert.equal(frame(c),null);assert.equal(c.value('available("north-gate")'),false);assert.equal(storage.get(main),mainRaw);
console.log('PASS generated canonical LIVE V3 parent: actual module/transport stub, lock owner, frozen ready, F durable, exact rotation, one-down/stale/failed-save rejection, canonical once reward/reload. NOT Rust/browser acceptance.');
})().catch(err=>{console.error(err);process.exitCode=1;});
