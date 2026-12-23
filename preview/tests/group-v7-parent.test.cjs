/* Execute the actual standalone V7 parent module in a disposable VM.
 * The codec is a transport stub, not a Rust validation claim. The actual
 * fixed V7 Rust codec and real F pulses have independent native tests.
 */
'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),path=require('node:path');
const source=fs.readFileSync(process.env.V7_PARENT_HTML||path.join(__dirname,'../web-run/group-configured-dev.html'),'utf8').split('<script type="module">')[1].split('</script>')[0];
const key='ashes-group-configured-dev-v7',cp=(v,l)=>'ashes-group-configured-dev-cp-v7:'+v+':'+l;
const TOKEN='11'.repeat(16),OLD='22'.repeat(16),NEW='33'.repeat(16);
const entry={kind:'ordinary-group',profile:'wounded-mage-f',fighter:'mage',entryHp:66,maxHp:85,cycle:0,ultimateAvailable:true,loadout:'standard-mage'};
const oldRecord={version:7,status:'active',token:TOKEN,lease:OLD,entry,started:true,ultimateUsed:true,reward:0,pendingLease:null};
// Opaque physical stand-in: the stub can deliberately mutate it to exercise
// actual parent acceptance. No fake gameplay or real snapshot claim.
const state={player:{combat_time:.31},flights:[],fixture:true};
const raw=l=>JSON.stringify({kind:'ordinary-group',version:7,visit:TOKEN,lease:l,state});
const sum=l=>({kind:'ordinary-group',version:7,visit:TOKEN,lease:l,playerHp:57,ultimateUsed:true,enemies:[{id:0,kind:'Guard',hp:61,pose:'Stagger'},{id:1,kind:'Sweeper',hp:112,pose:'Approach'}]});
function scenario(kind='good'){
 const store=new Map([[key,JSON.stringify(oldRecord)],[cp(TOKEN,OLD),raw(OLD)]]),writes=[],locks=[],events=new Map(),posts=[];
 const elements=Object.fromEntries(['arena','status','f','new','continue','abandon'].map(id=>[id,{textContent:'',disabled:false,hidden:false,src:'',focus(){}}]));
 const codec={
  validate(packet,v,l){if(packet!==raw(l)||v!==TOKEN||![OLD,NEW].includes(l))return '';return JSON.stringify(sum(l));},
  rebind(packet,v,l,n){
   assert.equal(packet,raw(OLD));assert.equal(v,TOKEN);assert.equal(l,OLD);assert.equal(n,NEW);
   // Exact pending old authority is still present when actual parent invokes
   // Rust rebind. A race changes record or raw *during* the call.
   const basis=JSON.parse(store.get(key));assert.equal(basis.lease,OLD);assert.equal(basis.pendingLease,NEW);
   assert.equal(store.has(cp(TOKEN,NEW)),false);
   if(kind==='basis-race')store.set(key,JSON.stringify({...basis,ultimateUsed:false}));
   if(kind==='raw-race')store.set(cp(TOKEN,OLD),raw(OLD)+' ');
   if(kind==='bad-summary')return JSON.stringify({raw:raw(NEW),summary:{...sum(NEW),playerHp:66}});
   if(kind==='bad-decoder')return '';
   return JSON.stringify({raw:raw(NEW),summary:sum(NEW)});
  }
 };
 const child={__ashesV7Codec:codec,postMessage:(d,o)=>posts.push({d,o})};
 elements.arena.contentWindow=child;
 const context=vm.createContext({
  console,URLSearchParams,Uint8Array,JSON,Object,Array,Number,Error,
  crypto:{getRandomValues:a=>{a.fill(0x33);return a;}},
  localStorage:{getItem:k=>store.get(k)??null,setItem:(k,v)=>{writes.push(k);store.set(k,v);},removeItem:k=>store.delete(k)},
  document:{getElementById:id=>elements[id]},
  navigator:{locks:{request:(name,fn)=>{locks.push(name);return Promise.resolve(fn());}}},
  location:{origin:'http://localhost'},
  window:{addEventListener:(type,fn)=>events.set(type,fn)}
 });
 vm.runInContext(source,context,{filename:'group-configured-dev.html:parent'});
 const record=()=>JSON.parse(store.get(key));
 const message=(type,l=OLD)=>events.get('message')({origin:'http://localhost',source:child,data:{type,visit:TOKEN,lease:l}});
 assert.equal(record().lease,OLD);assert.equal(record().pendingLease,NEW);
 assert.equal(elements.continue.disabled,true);assert.equal(store.has(cp(TOKEN,NEW)),false);
 assert.match(elements.arena.src,/lease=22/);
 return {record,message,store,writes,locks,elements,posts,child};
}
{
 const s=scenario();s.message('ashes-group-v7-ready');
 assert.equal(s.record().lease,NEW);assert.equal(s.record().pendingLease,null);
 assert.equal(s.record().reward,0);assert.equal(s.record().ultimateUsed,true);
 assert.equal(s.store.get(cp(TOKEN,NEW)),raw(NEW));assert.equal(s.store.has(cp(TOKEN,OLD)),false);
 assert(s.writes.indexOf(cp(TOKEN,NEW))>=0);assert.equal(s.writes[s.writes.indexOf(cp(TOKEN,NEW))+1],key,'persist new packet before activating new lease');
 assert.match(s.elements.arena.src,/lease=33/);
 assert.equal(s.elements.continue.disabled,true,'new renderer not ready yet');
 s.message('ashes-group-v7-ready',OLD);assert.equal(s.elements.continue.disabled,true,'stale ready rejected');
 s.message('ashes-group-v7-ready',NEW);assert.equal(s.elements.continue.disabled,false);
 assert.equal(s.posts.length,0,'restored scene frozen until explicit Continue');
 s.elements.continue.onclick();assert.equal(s.posts.length,1);assert.equal(s.posts[0].d.lease,NEW);assert.equal(s.posts[0].d.type,'ashes-group-v7-start');
 assert(s.locks.every(x=>x===key+'-lock'));
}
for(const kind of ['basis-race','raw-race','bad-summary','bad-decoder']){
 const s=scenario(kind);s.message('ashes-group-v7-ready');
 assert.equal(s.record().lease,OLD,kind);
 assert.equal(s.store.has(cp(TOKEN,NEW)),false,kind);
 assert.equal(s.store.has(cp(TOKEN,OLD)),true,kind);
 assert.equal(s.posts.length,0,kind);
 assert.equal(s.elements.continue.disabled,true,kind);
 assert.match(s.elements.status.textContent,/V7 остановлен/,kind);
}
console.log('PASS actual V7 inline parent ready/rotation, prior authority, persisted packet-before-lease, frozen Continue, stale Ready, changed basis/raw and bad summary/rebind rejection (codec transport stub; no browser or gameplay)');
