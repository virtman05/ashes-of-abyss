const assert=require('node:assert/strict'), vm=require('node:vm'), fs=require('node:fs');
const src=fs.readFileSync(require('node:path').join(__dirname, '../web-run/index.html'),'utf8').match(/<script>([\s\S]*)<\/script>/)[1];
const origin='https://test.invalid';
function setup(initial) {
 const timers=new Map(), listeners={}, storage=new Map(initial), mounted={}, loot={};
 let next=0;
 function el(){return { children:[], events:{}, classList:{add(){},toggle(){}}, append(...args){this.children.push(...args)}, replaceChildren(){this.children=[]}, focus(){}, remove(){this.removed=true}, contentWindow:{}, addEventListener(k,f){this.events[k]=f}, querySelector(){return loot}, set innerHTML(v){this.html=v;this.children=[]} }} 
 const ctx=vm.createContext({document:{querySelector(k){return mounted[k]??=el()},createElement:el},window:{addEventListener(k,f){listeners[k]=f}},location:{origin,protocol:'https:'},localStorage:{getItem:k=>storage.get(k)??null,setItem:(k,v)=>storage.set(k,v),removeItem:k=>storage.delete(k)},setTimeout:f=>{timers.set(++next,f);return next},clearTimeout:k=>timers.delete(k)});
 vm.runInContext(src,ctx);
 const value=x=>vm.runInContext(x,ctx);
 return {value,store:storage,el:mounted,loot,publish:e=>listeners.message(e),complete(){const [id,f]=timers.entries().next().value;timers.delete(id);f()},count:()=>timers.size};
}
const K='ashes-harness-run-v1';
const a=setup();
assert.equal(a.el['#view'].children[0].children.length,3);
a.value('samurai()');let frame=a.value('frame');
assert.equal(frame.src,'arena/index.html?quality=low&samurai');
a.publish({origin:'https://other.invalid',source:frame.contentWindow,data:{type:'ashes-samurai-win'}});
a.publish({origin,source:{},data:{type:'ashes-samurai-win'}});
a.publish({origin,source:frame.contentWindow,data:{type:'ashes-harness-hit',points:100}});
assert.equal(a.count(),0);
a.publish({origin,source:frame.contentWindow,data:{type:'ashes-samurai-win'}});
a.publish({origin,source:frame.contentWindow,data:{type:'ashes-samurai-win'}});
assert.equal(a.count(),1);
a.complete();assert.equal(a.value('screen'),'reward');assert.equal(a.store.get(K),'samurai');assert.equal(a.loot.textContent,'Печать дуэлянта');
const b=setup(a.store);assert.equal(b.value('path'),'samurai');b.value('reset(); fight()');
frame=b.value('frame');assert.equal(frame.src,'arena/index.html?quality=low');
b.publish({origin,source:frame.contentWindow,data:{type:'ashes-samurai-win'}});
assert.equal(b.count(),0);
b.publish({origin,source:frame.contentWindow,data:{type:'ashes-harness-hit',points:50}});
b.complete();assert.equal(b.store.get(K),'fight');
b.value('reset(); chest(); award("chest")');assert.equal(b.store.get(K),'chest');
const c=setup();c.value('samurai()');frame=c.value('frame');c.publish({origin,source:frame.contentWindow,data:{type:'ashes-samurai-win'}});c.value('map()');assert.equal(c.count(),0);assert.equal(c.store.size,0);
console.log('PASS: 3 routes, correct iframe URLs, filtered events, duel win and one reward, persistence/reset, Eirin + chest regression, return without reward');
