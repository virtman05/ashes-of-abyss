/* Deterministic isolated graph fixture. It runs the exact inline WebAudio
 * segment from web.rs, not a copied implementation. No browser playback,
 * speakers, audio recording or perception claims.
 */
'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const vm=require('node:vm');
const source=fs.readFileSync(path.join(__dirname,'../src/samurai/web.rs'),'utf8');
const start=source.indexOf('const AUDIO_PREF'),end=source.indexOf('export function duel_status',start);
assert(start>=0&&end>start);
const program=source.slice(start,end).replace(/^export /gm,'')+[
'globalThis.api={duel_sound,installAudio,applySoundPreference,openAudio,',
'state:()=>({musicPhase,musicOn,musicMixPhase,musicNodes,musicBuffers,soundOn,fx,voiceCount:activeVoices.size,cap:MAX_VOICES,context:audio,',
'cueCount:soundPriorities.size,lastCount:lastSound.size,pending,',
'cues:[...soundPriorities.keys()],priorities:[...activeVoices].map(v=>v.priority)}),',
'duel_music_state,pauseMusic:()=>{checkpointPaused=true;syncMusic()},continueMusic:()=>{checkpointPaused=false;syncMusic()},failMusic:()=>{checkpointFailed=true;syncMusic()},toggle:()=>soundToggle,reduced:()=>{fx={shake:false,flashes:false}}};'].join('\n');
const awaitResume=async()=>{for(let i=0;i<8;i++)await Promise.resolve();};

function fixture({mobile=false,denied=false,initialOff=false,musicOff=false}={}){
 const contexts=[],store=new Map(initialOff?[['ashes-duel-audio','off']]:[]);let wall=0;if(musicOff)store.set('ashes-boss-music-v1','off');
 class Events{
  constructor(){this.listeners=new Map();}
  addEventListener(type,fn){if(!this.listeners.has(type))this.listeners.set(type,new Set());this.listeners.get(type).add(fn);}
  removeEventListener(type,fn){this.listeners.get(type)?.delete(fn);}
  dispatch(type,opts={}){for(const fn of [...this.listeners.get(type)||[]])fn({type,isTrusted:true,target:null,repeat:false,stopPropagation(){},...opts});}
 }
 class Element extends Events{
  constructor(){super();this.attrs={};this.children=[];}
  setAttribute(k,v){this.attrs[k]=v;}
  append(...v){this.children.push(...v);}
 }
 class Param{
  constructor(){this.value=0;this.events=[];}
  setValueAtTime(v,t){assert(Number.isFinite(v)&&Number.isFinite(t));this.value=v;this.events.push(['set',v,t]);}
  exponentialRampToValueAtTime(v,t){assert(v>0&&Number.isFinite(t));this.value=v;this.events.push(['exp',v,t]);}
  cancelScheduledValues(t){this.events.push(['cancel',t]);}
  setTargetAtTime(v,t,c){assert(v>=0&&c>0);this.value=v;this.events.push(['target',v,t,c]);}
 }
 class Node{
  constructor(ctx,kind){this.ctx=ctx;this.kind=kind;this.connected=[];this.disconnected=false;ctx.nodes.push(this);}
  connect(n){this.connected.push(n);return n;}
  disconnect(){this.connected=[];this.disconnected=true;}
 }
 class Source extends Node{
  constructor(ctx,kind){super(ctx,kind);this.frequency=new Param();this.ended=false;ctx.sources.push(this);}
  start(t,offset,duration){assert(t>=this.ctx.currentTime);this.startAt=t;this.offset=offset;this.duration=duration;
   if(this.kind==='noise'&&!this.loop){assert(offset>=0&&duration>0&&offset+duration<=1.00001);this.stopAt=t+duration;}}
  stop(t=this.ctx.currentTime){assert(Number.isFinite(t));this.stopAt=t;if(t<=this.ctx.currentTime)this.finish();}
  finish(){if(this.ended)return;this.ended=true;this.onended?.();}
 }
 class Context{
  constructor(){this.currentTime=0;this.sampleRate=48000;this.state='suspended';this.nodes=[];this.sources=[];this.destination=new Node(this,'destination');contexts.push(this);}
  createGain(){const n=new Node(this,'gain');n.gain=new Param();return n;}
  createDynamicsCompressor(){const n=new Node(this,'limiter');for(const k of ['threshold','knee','ratio','attack','release'])n[k]=new Param();return n;}
  createBuffer(ch,length,rate){assert(ch===1&&(length===rate||length===rate*16));const f=new Float32Array(length);return{getChannelData(){return f;}};}
  createBufferSource(){return new Source(this,'noise');}
  createOscillator(){return new Source(this,'tone');}
  createBiquadFilter(){const n=new Node(this,'filter');n.frequency=new Param();n.Q=new Param();return n;}
  async resume(){await Promise.resolve();if(denied)throw Error('autoplay blocked');this.state='running';}
  async close(){this.state='closed';}
  advance(dt){this.currentTime+=dt;for(const s of this.sources)if(s.stopAt<=this.currentTime)s.finish();}
 }
 const win=new Events(),doc=new Events(),parent=win;doc.hidden=false;doc.createElement=()=>new Element();
 win.AudioContext=Context;win.matchMedia=q=>({matches:mobile&&q.includes('pointer')});
 win.location={origin:'http://test.invalid',search:''};
 const localStorage={getItem:k=>store.get(k)??null,setItem:(k,v)=>store.set(k,String(v))};
 const sandbox={checkpointPaused:false,checkpointFailed:false,window:win,self:win,top:win,parent,URLSearchParams,document:doc,location:win.location,navigator:{userActivation:{isActive:false}},performance:{now:()=>wall},localStorage,console};
 vm.createContext(sandbox);vm.runInContext(program,sandbox);
 const api=sandbox.api,panel=new Element();api.installAudio(panel);
 const current=()=>contexts.at(-1),advance=(s)=>{wall+=s*1000;current()?.advance(s);};
 return {api,win,doc,store,contexts,current,advance};
}

(async()=>{
 const f=fixture();
 assert.equal(f.contexts.length,0,'no AudioContext without activation');
 f.win.dispatch('pointerdown',{isTrusted:false});await awaitResume();
 assert.equal(f.contexts.length,0,'synthetic event must not unlock');
 f.win.dispatch('pointerdown');
 f.api.duel_sound('warning');assert.equal(f.current().state,'suspended');assert.equal(f.api.state().pending.event,'warning');await awaitResume();
 assert.equal(f.current().state,'running');
 assert(f.current().sources.length>0,'fresh pending mechanical warning played after resume');
 f.advance(2);assert.equal(f.api.state().voiceCount,0);
 const signatures=new Map();
 for(const event of f.api.state().cues){
  const c=f.current(),before=c.sources.length;
  f.api.duel_sound(event);const s=c.sources.slice(before);
  assert(s.length>=1&&s.length<=8,event+' bounded layers');
  assert(s.every(v=>Number.isFinite(v.stopAt)&&v.stopAt-v.startAt<=.8&&v.stopAt>=v.startAt),event+' finite source');
  // Compare graph features/timings, not subjective audio.
  signatures.set(event,JSON.stringify(s.map(v=>[v.kind,v.type??null,+(v.stopAt-v.startAt).toFixed(3),v.frequency.events.map(e=>e[1])])));
  f.api.duel_sound(event);assert.equal(c.sources.length,before+s.length,event+' duplicate within cooldown');
  f.advance(2);assert.equal(f.api.state().voiceCount,0,event+' ended');
  assert(s.every(v=>v.disconnected),event+' disconnected source');
  assert(c.nodes.filter(n=>!n.disconnected).length===3,event+' only persistent bus/limiter/destination survive');
 }
 for(const [a,b] of [['hit-target','hit-flesh'],['parry','block'],['slash','axe-slash'],['arrow','arrow-pierce'],['arrow-volley','magic-lance'],['dodge','backstep'],['king-root','king-rifts'],['king-feint','warning'],['king-feint','king-cleave'],['queen-nova','queen-echo'],['boss-phase','lunge-warning']])
  assert.notEqual(signatures.get(a),signatures.get(b),a+' versus '+b);
 const c=f.current();
 const feintStart=c.sources.length;f.api.duel_sound('king-feint');
 const feint=c.sources.slice(feintStart);
 assert.equal(feint.filter(v=>v.kind==='tone').length,2,'distinct two-tick first tell');
 assert(Math.max(...feint.map(v=>v.stopAt))-Math.min(...feint.map(v=>v.startAt))<.24,'feint remains short');
 f.advance(.4);
 const cleaveStart=c.sources.length;f.api.duel_sound('king-cleave');
 assert(c.sources.length>cleaveStart,'follow-up not suppressed by feint cooldown');
 f.advance(2);
 const before=c.sources.length;f.api.duel_sound('unknown-event');
 assert.equal(c.sources.length,before);assert(f.api.state().lastCount<=f.api.state().cueCount);
 for(const event of f.api.state().cues)f.api.duel_sound(event);
 assert(f.api.state().voiceCount<=24,'desktop active voice cap');
 assert(c.nodes.filter(n=>!n.disconnected).length<=24*4+3,'desktop node cap');
 f.advance(2);assert.equal(f.api.state().voiceCount,0);
 f.api.duel_sound('queen-nova');
 f.api.toggle().dispatch('click',{isTrusted:false});assert.equal(f.api.state().soundOn,true);
 f.api.toggle().dispatch('click');
 assert.equal(f.store.get('ashes-duel-audio'),'off');
 assert.equal(f.api.state().voiceCount,0,'muting clears tails');
 const muted=c.sources.length;f.api.duel_sound('parry');f.api.duel_sound('king-feint');f.api.duel_sound('king-cleave');assert.equal(c.sources.length,muted);
 f.store.set('ashes-duel-audio','on');f.win.dispatch('storage',{key:'ashes-duel-audio'});assert.equal(f.api.state().soundOn,true);
 f.api.reduced();f.advance(.3);f.api.duel_sound('bastion-guard');assert(c.sources.length>muted,'visual reduction does not mute mechanics');
 f.doc.hidden=true;f.doc.dispatch('visibilitychange');assert.equal(f.api.state().voiceCount,0);
 const hidden=c.sources.length;f.api.duel_sound('warning');assert.equal(c.sources.length,hidden);
 f.doc.hidden=false;f.win.dispatch('pagehide',{persisted:false});await awaitResume();assert.equal(c.state,'closed');
 const m=fixture({mobile:true});m.win.dispatch('pointerdown');await awaitResume();
 assert.equal(m.api.state().cap,16);
 for(const event of m.api.state().cues)m.api.duel_sound(event);
 assert(m.api.state().voiceCount<=16);assert(m.current().nodes.filter(n=>!n.disconnected).length<=16*4+3);
 assert(m.api.state().priorities.some(p=>p===3),'critical cues admitted under saturation');
 m.advance(2);assert.equal(m.api.state().voiceCount,0);
 const denied=fixture({denied:true});denied.win.dispatch('pointerdown');denied.api.duel_sound('warning');await awaitResume();
 assert.equal(denied.current().state,'suspended');assert.equal(denied.current().sources.length,0);assert.equal(denied.api.state().pending,undefined);
 const off=fixture({initialOff:true});off.win.dispatch('pointerdown');await awaitResume();assert.equal(off.contexts.length,0);
 // Deterministic noise cursor across fresh contexts.
 const a=fixture(),b=fixture();for(const x of [a,b]){x.win.dispatch('pointerdown');await awaitResume();x.api.duel_sound('arrow-pierce');}
 assert.deepEqual(a.current().sources.map(s=>s.offset),b.current().sources.map(s=>s.offset));
 const music=fixture();music.api.duel_music_state(1);
 assert.equal(music.contexts.length,0,'boss entrance cannot autoplay');
 music.win.dispatch('pointerdown');await awaitResume();
 let ms=music.api.state(),ctx=music.current();
 assert.equal(ms.musicNodes.length,2,'two independent music layers only');
 assert.equal(ms.musicMixPhase,1);assert.equal(ms.musicBuffers.length,2);
 assert.equal(ms.voiceCount,0,'background not in SFX voice pool');
 const layers=ms.musicNodes,pcm=ms.musicBuffers.map(x=>x.getChannelData(0));
 assert(pcm.every(x=>x.length===192000&&x.every(Number.isFinite)));
 const peak=pcm.map(a=>a.reduce((m,v)=>Math.max(m,Math.abs(v)),0));
 const rms=pcm.map(a=>Math.sqrt(a.reduce((sum,v)=>sum+v*v,0)/a.length));
 assert(peak.every(x=>x<.8&&x>.1));assert(rms[0]>.08&&rms[1]>.04);
 assert(pcm.every(a=>Math.abs((a[0]-a[a.length-1])-(a[1]-a[0]))<.002),'loop seam slope continuous');
 assert.equal(layers[1].gain.gain.value,0,'phase I no percussion');
 for(let i=0;i<1000;i++)music.api.duel_music_state(1);
 assert.equal(ctx.sources.length,2,'same phase no nodes per frame');
 music.api.duel_music_state(2);assert.equal(ctx.sources.length,2);assert.equal(layers[1].gain.gain.value,.12);
 music.api.duel_music_state(3);assert.equal(ctx.sources.length,2);assert.equal(layers[1].gain.gain.value,.19);
 for(const cue of music.api.state().cues)music.api.duel_sound(cue);
 assert.equal(music.api.state().musicNodes,layers);assert(music.api.state().voiceCount<=24);
 music.advance(2);assert.equal(music.api.state().voiceCount,0);assert.equal(ctx.nodes.filter(n=>!n.disconnected).length,7);
 music.api.pauseMusic();assert.equal(music.api.state().musicNodes,undefined);assert(layers.every(v=>v.source.disconnected&&v.gain.disconnected));
 music.api.continueMusic();assert.equal(music.api.state().musicMixPhase,3);
 const second=music.api.state().musicNodes;
 music.doc.hidden=true;music.doc.dispatch('visibilitychange');assert.equal(music.api.state().musicNodes,undefined);
 music.doc.hidden=false;music.doc.dispatch('visibilitychange');assert.equal(music.api.state().musicMixPhase,3);assert(second.every(v=>v.source.disconnected));
 music.store.set('ashes-boss-music-v1','off');music.win.dispatch('storage',{key:'ashes-boss-music-v1'});assert.equal(music.api.state().musicNodes,undefined);
 music.api.duel_sound('warning');assert(music.api.state().voiceCount>0,'music off keeps SFX');
 music.store.set('ashes-boss-music-v1','on');music.win.dispatch('storage',{key:'ashes-boss-music-v1'});assert.equal(music.api.state().musicMixPhase,3);
 music.api.toggle().dispatch('click');assert.equal(music.api.state().musicNodes,undefined);assert.equal(music.api.state().voiceCount,0);
 music.api.toggle().dispatch('click');assert.equal(music.api.state().musicMixPhase,3);
 music.api.duel_music_state(0);assert.equal(music.api.state().musicNodes,undefined,'terminal/reset music off');
 music.api.duel_music_state(2);music.api.failMusic();assert.equal(music.api.state().musicNodes,undefined,'invalid checkpoint silence');
 music.win.dispatch('pagehide',{persisted:false});await awaitResume();assert.equal(ctx.state,'closed');assert.equal(music.api.state().musicBuffers.length,0);
 const silentBoss=fixture({musicOff:true});silentBoss.api.duel_music_state(3);silentBoss.win.dispatch('pointerdown');await awaitResume();assert.equal(silentBoss.current().sources.length,0);
 const deniedBoss=fixture({denied:true});deniedBoss.api.duel_music_state(2);deniedBoss.win.dispatch('pointerdown');await awaitResume();assert.equal(deniedBoss.current().sources.length,0);
 console.log('PASS boss PCM loops, peaks '+peak.map(x=>x.toFixed(3))+', RMS '+rms.map(x=>x.toFixed(3))+', phase gain, 1000 no-op frames, independent SFX cap, checkpoint/visibility/toggles/off/denied/cleanup');
 console.log('PASS '+signatures.size+' exact cue graphs; deterministic offsets, duplicate throttles, bounded 24/16 voices, ended cleanup, priority admission, gesture/pref/hidden/denied lifecycle. Graph test only, not audible review.');
})().catch(e=>{console.error(e);process.exitCode=1;});
