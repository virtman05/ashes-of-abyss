#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(inline_js = r#"
let down = 0, presses = 0, ui, stickX = 0, stickY = 0;
const ACTIONS = [
    ['Удар','Удар',16,'ЛКМ / X'],
    ['Парир.','Парировать',32,'ПКМ / C'],
    ['Кувырок','Уворот',256,'Пробел'],
    ['Рывок','Рывок с ударом',64,'Q'],
    ['Взмах','Круговой взмах',512,'E'],
    ['Заново','Начать заново',128,'R'],
];
// The reserved V3 query cannot fall through to ordinary samurai/&run even
// if extra parameters are supplied. Only typed Rust admission enables it.
const routeV3Query=new URLSearchParams(location.search).has('route-v3-duel');
let routeV3Entry=null,routeV3FHint=false;
export function is_samurai() { return routeV3Query?routeV3Entry!==null:new URLSearchParams(location.search).has('samurai'); }
export function duel_class() { if(routeV3Entry)return routeV3Entry.loadout.fighter;const c=new URLSearchParams(location.search).get("class");return ["barbarian","archer","mage"].includes(c)?c:"samurai"; }
export function duel_piece(slot) {
    if(routeV3Entry){const l=routeV3Entry.loadout,v=({head:l.kit.head,hands:l.kit.hands,feet:l.kit.feet,cards:l.cards.join(','),bossrelic:l.bossRelic,rune:l.rune,talents:l.talents,forgeWeapon:l.forgeWeapon,forgeArmor:l.forgeArmor})[slot];return v==null?'':String(v);}
    return new URLSearchParams(location.search).get(slot) || "";
}
export function duel_cards() { if(routeV3Entry)return routeV3Entry.loadout.cards.join(',');return new URLSearchParams(location.search).get("cards") || ""; }
export function duel_weapon() { if(routeV3Entry)return routeV3Entry.loadout.weapon||'';return new URLSearchParams(location.search).get("weapon") || ""; }
export function duel_armor() { if(routeV3Entry)return routeV3Entry.loadout.armor||'';return new URLSearchParams(location.search).get("armor") || ""; }
export function duel_technique() { if(routeV3Entry)return routeV3Entry.loadout.technique||'';return new URLSearchParams(location.search).get("technique") || ""; }
export function duel_gear() { if(routeV3Entry)return routeV3Entry.loadout.gear||'';return new URLSearchParams(location.search).get("gear") || ""; }
export function is_stalker() { if(routeV3Entry)return false;return is_samurai() && new URLSearchParams(location.search).has('stalker'); }
export function is_elite() { if(routeV3Entry)return false;return is_samurai() && !is_stalker() && new URLSearchParams(location.search).has('elite'); }
export function is_boss() { if(routeV3Entry)return false;return is_elite() && new URLSearchParams(location.search).has("boss"); }
export function is_shield() { if(routeV3Entry)return routeV3Entry.node==='shield-watch';return is_samurai() && !is_stalker() && !is_elite() && new URLSearchParams(location.search).has('shield'); }
export function is_mage() { if(routeV3Entry)return false;return is_samurai() && !is_stalker() && !is_elite() && !is_shield() && new URLSearchParams(location.search).has('mage'); }
export function is_chapter2(){if(routeV3Entry)return false;return is_samurai() && new URLSearchParams(location.search).has("chapter2");}
export function is_mini(){if(routeV3Entry)return routeV3Entry.node==='shield-watch';return is_samurai() && !is_boss() && new URLSearchParams(location.search).has("mini");}
export function is_queen(){if(routeV3Entry)return false;return is_boss() && is_chapter2() && new URLSearchParams(location.search).has("queen");}
export function is_campaign() { if(routeV3Entry)return true;return is_samurai() && new URLSearchParams(location.search).has('run'); }
export function duel_ng() {
    if(routeV3Entry)return routeV3Entry.cycle;
    const raw = new URLSearchParams(location.search).get('ng') || '';
    return /^[0-4]$/.test(raw) ? Number(raw) : 0;
}
export function duel_hp() { if(routeV3Entry)return String(routeV3Entry.entryHp);return new URLSearchParams(location.search).get('hp') || ''; }
// A single live visit owns a versioned checkpoint. The parent stores a fresh
// lease on each iframe load; an older tab must not overwrite progress or rewards.
const checkpointKey='ashes-harness-combat-v1', runKey='ashes-harness-run-v4';
const visitParams=new URLSearchParams(location.search);
const visitToken=visitParams.get('visit')||'', visitLease=visitParams.get('lease')||'';
const identity=()=>({visit:visitToken,lease:visitLease});
const context=()=>({stalker:is_stalker(),elite:is_elite(),boss:is_boss(),shield:is_shield(),mage:is_mage(),chapter2:is_chapter2(),queen:is_queen(),mini:is_mini(),fighter:duel_class(),ng:duel_ng(),...identity()});
const hasParent=()=>parent!==window && location.origin!=='null';
const validToken=s=>/^[a-f0-9]{32}$/.test(s);
// Strict V3 ordinary-duel validator gate. Actual renderer is enabled only
// after the Rust frozen descriptor parser admits the exact expected Duel.
export function route_v3_duel_descriptor_read(visit,lease,newLease){
    try{
        const q=visitParams;
        if(self===top||parent!==top||parent.location.origin!==location.origin||
           !/\/group-route-v3-dev\/(?:index\.html)?$/.test(parent.location.pathname)||
           q.get('route-v3-duel')!==''||q.get('visit')!==visit||q.get('lease')!==lease||
           !validToken(visit)||!validToken(lease)||
           [...q.keys()].some(k=>!['route-v3-duel','visit','lease'].includes(k))||
           ['route-v3-duel','visit','lease'].some(k=>q.getAll(k).length!==1))return '';
        // Never read the normal global run/checkpoint keys in this gate.
        const r=JSON.parse(localStorage.getItem('ashes-group-route-dev-v3')||'null'),v=r?.visit,d=v?.duelEntry,l=d?.loadout;
        const pending=r?.duelPendingLease??null;
        const path=JSON.stringify(r?.path);
        const admitted=v?.id==='shield-watch'&&path==='["north-gate","road-market"]'||
            v?.id==='supply-watch'&&path==='["north-gate","road-market","shield-watch","wood-market"]';
        if(r?.routeVersion!==3||r.outcome!==null||!admitted||r.groupPendingLease!=null||
           v.checkpointToken!==visit||v.lease!==lease||Object.hasOwn(v,'groupEntry')||
           typeof v.started!=='boolean'||typeof v.ultimateBlocked!=='boolean'||typeof v.ultimateUsed!=='boolean'||
           v.ultimateUsed&&(!v.started||v.ultimateBlocked)||r.ultimateRest!==(v.ultimateBlocked||v.ultimateUsed)||
           d?.descriptorVersion!==1||d.kind!=='duel-v1'||d.routeVersion!==3||d.node!==v.id||d.visitToken!==visit||
           JSON.stringify(d.path)!==JSON.stringify(r.path)||d.routeSeed!==r.routeSeed||d.campaign!==r.campaign||d.cycle!==r.cycle||
           d.entryHp!==v.hp||d.ultimateAvailable!==!v.ultimateBlocked||!l||l.fighter!==r.fighter||l.gear!==r.equipped||l.bossRelic!==r.bossRelic||l.rune!==r.rune||l.technique!==r.technique||
           l.weapon!==r.weapon||l.armor!==r.armor||l.kit?.head!==r.head||l.kit?.hands!==r.hands||l.kit?.feet!==r.feet||l.talents!==r.talents||JSON.stringify(l.cards)!==JSON.stringify(r.cards)||
           l.forgeWeapon!==(r.forge?.weapon?.[r.weapon]||0)||l.forgeArmor!==(r.forge?.armor?.[r.armor]||0)||
           pending!==null&&(!v.started||!validToken(pending)||pending===lease)||
           newLease!==''&&(!v.started||!validToken(newLease)||newLease===lease||pending!==newLease))return '';
        return JSON.stringify({entry:d,ultimateUsed:v.ultimateUsed,started:v.started,pendingLease:pending});
    }catch{return '';}
}
export function route_v3_duel_requested(){return routeV3Query;}
export function route_v3_duel_bootstrap(){return routeV3Query?route_v3_duel_descriptor_read(visitToken,visitLease,''):'';}
export function route_v3_duel_frozen(){return routeV3Entry?JSON.stringify(routeV3Entry):'';}
function routeV3Same(a,b){return a===b||!!a&&!!b&&typeof a==='object'&&typeof b==='object'&&Array.isArray(a)===Array.isArray(b)&&Object.keys(a).length===Object.keys(b).length&&Object.keys(a).every(k=>Object.hasOwn(b,k)&&routeV3Same(a[k],b[k]));}
function routeV3Current(){if(!routeV3Entry)return null;try{const r=JSON.parse(route_v3_duel_descriptor_read(visitToken,visitLease,''));return routeV3Same(r.entry,routeV3Entry)?r:null;}catch{return null;}}
const routeV3Key='ashes-group-route-dev-v3';
const routeV3CPKey=()=>routeV3Key+':duel-cp:'+visitToken+':'+visitLease;
const routeV3Post=type=>parent.postMessage({type,visit:visitToken,lease:visitLease},location.origin);
export function route_v3_duel_enable(raw){
    if(!routeV3Query||!raw||raw!==route_v3_duel_bootstrap())return false;
    try{routeV3Entry=JSON.parse(raw).entry;checkpointPaused=true;installCheckpointListeners();return true;}catch{return false;}
}
export function route_v3_duel_reject(){
    try{if(routeV3Query&&self!==top&&parent===top&&parent.location.origin===location.origin&&/\/group-route-v3-dev\/(?:index\.html)?$/.test(parent.location.pathname)&&validToken(visitToken)&&validToken(visitLease))routeV3Post('ashes-v3-duel-invalid');}catch{}
}
export function duel_checkpoint_active(){return is_campaign()&&hasParent();}
export function duel_checkpoint_resume(){return routeV3Entry?routeV3Current()?.started===true:visitParams.get('resume')==='1';}
let latestCheckpoint='', checkpointPaused=false, checkpointFailed=false, lastCheckpointWrite=-1;
function currentVisit(){
    if(routeV3Query)return routeV3Current();
    try{
        const v=JSON.parse(localStorage.getItem(runKey)||'null')?.visit;
        return validToken(visitToken)&&validToken(visitLease)&&v?.checkpointToken===visitToken&&v?.lease===visitLease?v:null;
    }catch{return null;}
}
export function duel_checkpoint_ultimate_spent(){return currentVisit()?.ultimateUsed===true;}
function showCheckpoint(text,button,onclick){
    let panel=document.getElementById('ashes-checkpoint-panel');
    if(!panel){panel=document.createElement('section');panel.id='ashes-checkpoint-panel';panel.setAttribute('role','dialog');panel.setAttribute('aria-label','Сохранение боя');
        panel.style.cssText='position:fixed;z-index:100;left:50%;top:50%;transform:translate(-50%,-50%);width:min(90%,420px);box-sizing:border-box;padding:20px;text-align:center;background:#171e22f5;color:#f4dfac;border:2px solid #c9a564;border-radius:12px;font:600 16px system-ui;box-shadow:0 10px 40px #000b';
        document.body.append(panel);
    }
    const p=document.createElement('p');p.textContent=text;
    const b=document.createElement('button');b.type='button';b.textContent=button;b.style.cssText='padding:12px;color:#1b201c;background:#e4bd7e;border:0;border-radius:6px;cursor:pointer;font:inherit';b.onclick=onclick;
    panel.replaceChildren(p,b);
}
function failCheckpoint(){
    if(checkpointFailed)return false;
    checkpointFailed=true; syncMusic();
    if(routeV3Entry)routeV3Post('ashes-v3-duel-invalid');
    showCheckpoint('Сохранение боя недоступно или этот забег открыт в другой вкладке. Бой остановлен. Перезагрузи страницу, чтобы восстановить последнюю сохранённую позицию.','Перезагрузить',()=>{try{parent.location.reload()}catch{location.reload()}});
    return false;
}
function flushCheckpoint(){
    if(!duel_checkpoint_active()||!latestCheckpoint||checkpointFailed)return !checkpointFailed;
    try{
        if(routeV3Entry){
            const r=routeV3Current();if(!r)return failCheckpoint();if(r.pendingLease!==null)return false;
            const packet=JSON.stringify({kind:'duel-v1-dev',version:1,visit:visitToken,lease:visitLease,entry:routeV3Entry,state:latestCheckpoint});
            if(packet.length>65536)return failCheckpoint();localStorage.setItem(routeV3CPKey(),packet);
            if(routeV3FHint){if(JSON.parse(latestCheckpoint).duel.ultimate_used!==true)return failCheckpoint();routeV3FHint=false;routeV3Post('ashes-v3-duel-f');}
        }else{
            if(!currentVisit())return failCheckpoint();localStorage.setItem(checkpointKey,JSON.stringify({token:visitToken,state:latestCheckpoint}));
        }
        lastCheckpointWrite=performance.now();return true;
    }catch{return failCheckpoint();}
}
export function duel_checkpoint_read(){
    try{
        if(routeV3Entry){
            const r=routeV3Current();if(!r?.started)return '';
            const raw=localStorage.getItem(routeV3CPKey())||'';if(!raw||raw.length>65536)return '';
            const p=JSON.parse(raw);return p?.kind==='duel-v1-dev'&&p.version===1&&p.visit===visitToken&&p.lease===visitLease&&routeV3Same(p.entry,routeV3Entry)&&typeof p.state==='string'&&p.state.length<=32768?p.state:'';
        }
        if(!currentVisit())return '';
        const value=localStorage.getItem(checkpointKey)||'';
        if(value.length>40000)return '';
        const c=JSON.parse(value);
        return c?.token===visitToken&&typeof c.state==='string'?c.state:'';
    }catch{return '';}
}
export function duel_checkpoint_write(state,force){
    if(!duel_checkpoint_active())return true;
    if(checkpointFailed)return false;
    if(!validToken(visitToken)||!validToken(visitLease)||state.length>32768)return failCheckpoint();
    if(routeV3Entry){const r=routeV3Current();if(!r)return failCheckpoint();if(r.pendingLease!==null)return true;}
    latestCheckpoint=state;
    return force||performance.now()-lastCheckpointWrite>=250?flushCheckpoint():true;
}
export function duel_checkpoint_invalid(){
    checkpointFailed=true; syncMusic();
    if(routeV3Entry)routeV3Post('ashes-v3-duel-invalid');else if(hasParent())parent.postMessage({type:'ashes-samurai-checkpoint-invalid',...context()},location.origin);
    showCheckpoint('Сохранение несовместимо или повреждено. Старый бой нельзя возобновить с полным здоровьем.','Перезагрузить',()=>{try{parent.location.reload()}catch{location.reload()}});
}
export function duel_checkpoint_pause(){
    checkpointPaused=true; syncMusic();
    if(routeV3Entry)return; // only the parent explicit Continue starts V3
    showCheckpoint('Бой восстановлен без лечения. Время остановлено: оцени позицию врага и опасные зоны.','Продолжить бой',()=>{
        checkpointPaused=false;syncMusic();down=presses=0;stickX=stickY=0;
        document.getElementById('ashes-checkpoint-panel')?.remove();
        document.querySelector('canvas')?.focus();
    });
}
export function duel_checkpoint_can_run(){return !checkpointPaused&&!checkpointFailed&&!document.hidden&&(!routeV3Entry||routeV3Current()?.pendingLease===null);}
let checkpointListeners=false;
function installCheckpointListeners(){
    if(checkpointListeners||!duel_checkpoint_active())return;checkpointListeners=true;
    window.addEventListener('pagehide',flushCheckpoint);
    window.addEventListener('beforeunload',flushCheckpoint);
    document.addEventListener('visibilitychange',()=>{if(document.hidden)flushCheckpoint();});
    window.addEventListener('storage',e=>{
        if(e.key===(routeV3Entry?routeV3Key:runKey)&&!currentVisit()&&!checkpointFailed&&latestCheckpoint)failCheckpoint();
    });
}
installCheckpointListeners();
let entryOffered=false,entryAccepted=false;
export function duel_entry_ready() {
    if (!is_campaign() || !hasParent()) return true;
    if (!entryOffered && ui && document.querySelector('canvas')) {
        entryOffered=true;
        window.addEventListener('message', event => {
            if (event.origin===location.origin && event.source===parent && event.data?.visit===visitToken && event.data?.lease===visitLease){
                if(routeV3Entry){const r=routeV3Current();if(event.data.type==='ashes-v3-duel-start'&&r?.started&&r.pendingLease===null){entryAccepted=true;checkpointPaused=false;down=presses=0;stickX=stickY=0;syncMusic();document.querySelector('canvas')?.focus();}}
                else if(event.data?.type==='ashes-samurai-start'&&currentVisit())entryAccepted=true;
            }
        });
        // Wait for the loaded actors and browser render, not just iframe load or WASM import.
        requestAnimationFrame(()=>requestAnimationFrame(()=>{
            if(!checkpointFailed){if(routeV3Entry){if(routeV3Current())routeV3Post('ashes-v3-duel-ready');}else parent.postMessage({type:'ashes-samurai-ready',...context()},location.origin);}
        }));
    }
    return entryAccepted;
}
export function duel_ultimate_available() { if(routeV3Entry)return routeV3Entry.ultimateAvailable;return !is_campaign() || visitParams.get('ult') !== '0'; }
export function duel_ultimate_used() {
    if (!is_campaign() || !hasParent()) return;
    if(routeV3Entry){routeV3FHint=true;return;}parent.postMessage({type:'ashes-samurai-ultimate',...context()},location.origin);
}
export function duel_result(won, hp, ultimateUsed) {
    if (!hasParent() || (!won && !is_campaign())) return;
    if(routeV3Entry){
        // Force actual terminal packet durable before notifying parent. The
        // end-of-frame Rust checkpoint already wrote this state.
        try{const d=JSON.parse(latestCheckpoint).duel;if(d.won!==won||d.player_hp!==hp||d.ultimate_used!==ultimateUsed||!flushCheckpoint())return;routeV3Post('ashes-v3-duel-terminal');}catch{failCheckpoint();}return;
    }
    const result=won?{type:'ashes-samurai-win',...context(),hp,ultimateUsed}:{type:'ashes-samurai-loss',...context()};
    parent.postMessage(result,location.origin);
}

const AUDIO_PREF = 'ashes-duel-audio';
const MUSIC_PREF = 'ashes-boss-music-v1';
const AudioType = window.AudioContext || window.webkitAudioContext;
const MASTER_VOLUME = 0.44, MAX_VOICES = window.matchMedia?.('(pointer: coarse)').matches ? 16 : 24;
let soundOn = true, audio, bus, noise, soundToggle, resume, pending;
let musicOn=true,musicPhase=0,musicInput,musicBuffers=[],musicNodes,musicMixPhase=0;
try{musicOn=localStorage.getItem(MUSIC_PREF)!=='off'}catch{}
// Original 16-second D minor bed: bowed low strings, sparse minor-second
// phrases and a restrained heartbeat. Two mono PCM loops are generated once
// per context at 12 kHz (1.54 MB). No timers, RAF, or per-frame node allocation.
const MUSIC_RATE=12000,MUSIC_SECONDS=16;
function createMusicBuffers(){
    const n=MUSIC_RATE*MUSIC_SECONDS,w=2*Math.PI;
    const base=audio.createBuffer(1,n,MUSIC_RATE),pulse=audio.createBuffer(1,n,MUSIC_RATE);
    const a=base.getChannelData(0),b=pulse.getChannelData(0);
    // Whole cycles across the loop, avoiding a discontinuity at its boundary.
    const d=Math.round(73.416*MUSIC_SECONDS)/MUSIC_SECONDS, fifth=Math.round(110*MUSIC_SECONDS)/MUSIC_SECONDS;
    const phrases=[[.8,146.83],[2.5,155.56],[4.4,130.81],[6.5,110],[9,146.83],[11,174.61],[13.2,155.56],[14.5,110]];
    let cursor=0;
    for(let i=0;i<n;i++){
        const t=i/MUSIC_RATE;
        if(cursor+1<phrases.length&&t>=phrases[cursor+1][0])cursor++;
        const phrase=phrases[cursor],u=t-phrase[0];
        const bow=.76+.24*Math.cos(w*t/4);
        let melody=0;
        if(u>=0&&u<1.38){
            const env=Math.sin(Math.PI*u/1.38)**2, f=phrase[1];
            melody=.11*env*(Math.sin(w*f*u)+.25*Math.sin(w*2*f*u+.46*Math.sin(w*5*u)));
        }
        a[i]=.21*bow*Math.sin(w*d*t)+.07*Math.sin(w*2*d*t)+.085*Math.cos(w*fifth*t)*(.7+.3*Math.cos(w*t/8))+melody;
        // Final phases introduce percussion, not an increase in SFX volume.
        const beat=t%1,tail=t%.5;
        let hit=0;
        if(beat<.31)hit=.22*Math.exp(-beat*13)*Math.min(1,beat/.009)*Math.sin(w*(44*beat+2.6*(1-Math.exp(-beat*12))));
        if(tail>.19&&tail<.48){const x=tail-.19;hit+=.055*Math.exp(-x*16)*Math.min(1,x/.016)*Math.sin(w*(82*x+1.1*(1-Math.exp(-x*10))));}
        b[i]=hit+.075*Math.sin(w*(2*d)*t)*(.5-.5*Math.cos(w*t/2));
    }
    return [base,pulse];
}
function stopMusic(){
    if(!musicNodes)return;
    for(const {source,gain} of musicNodes){try{source.stop()}catch{}try{source.disconnect();gain.disconnect()}catch{}}
    musicNodes=undefined;musicMixPhase=0;
}
function syncMusic(){
    const ready=soundOn&&musicOn&&musicPhase>0&&audio?.state==='running'&&!document.hidden&&!checkpointPaused&&!checkpointFailed;
    if(!ready){stopMusic();return;}
    if(musicNodes&&musicMixPhase===musicPhase)return;
    try{
        const now=audio.currentTime;
        if(!musicNodes){
            if(!musicBuffers.length)musicBuffers=createMusicBuffers();
            musicNodes=[];
            for(const buffer of musicBuffers){
                const source=audio.createBufferSource(),gain=audio.createGain();
                source.buffer=buffer;source.loop=true;gain.gain.value=0;
                musicNodes.push({source,gain});source.connect(gain);gain.connect(bus);
                source.start(now+.025);
            }
        }
        // Leave mechanical warnings dominant. Phase II adds the heartbeat;
        // phase III raises its depth, with slow, click-free intensity changes.
        const volumes=musicPhase===1?[.185,0]:musicPhase===2?[.20,.12]:[.215,.19];
        for(let i=0;i<musicNodes.length;i++){
            const gain=musicNodes[i].gain.gain;
            gain.cancelScheduledValues(now);gain.setTargetAtTime(volumes[i],now,.26);
        }
        musicMixPhase=musicPhase;
    }catch{stopMusic();}
}
export function duel_music_state(phase){
    if(musicPhase===phase)return;
    musicPhase=phase;syncMusic();
}
// A bounded best-effort pool: low-priority footwork cannot crowd out threats.
// Each layer owns its nodes until ended; no permanent oscillators or loops.
const activeVoices = new Set();
let layerPriority = 1, noiseCursor = 0x6a09e667;
function disposeVoice(voice, stop=false) {
    if (!activeVoices.delete(voice)) return;
    if (stop) try { voice.source.stop(); } catch {}
    for (const node of voice.nodes) try { node.disconnect(); } catch {}
}
function stopVoices() {
    for (const voice of [...activeVoices]) disposeVoice(voice,true);
}
function reserveVoice() {
    for (const voice of [...activeVoices])
        if (voice.until <= audio.currentTime) disposeVoice(voice);
    if (activeVoices.size < MAX_VOICES) return true;
    const victim = [...activeVoices].reduce((a,b) =>
        a.priority < b.priority || a.priority === b.priority && a.until <= b.until ? a : b);
    if (victim.priority > layerPriority) return false;
    disposeVoice(victim,true);
    return true;
}
function sampleOffset(length) {
    noiseCursor = (Math.imul(noiseCursor,1664525) + 1013904223)|0;
    return (noiseCursor >>> 0) / 4294967296 * Math.max(0, 0.995-length);
}
try { soundOn = localStorage.getItem(AUDIO_PREF) !== 'off'; } catch {}
const lastSound = new Map();

function updateSoundToggle() {
    if (!soundToggle) return;
    soundToggle.textContent = !AudioType ? 'Без звука' : soundOn ? 'Звук вкл.' : 'Звук выкл.';
    soundToggle.setAttribute('aria-pressed',String(!!AudioType && soundOn));
    soundToggle.title = AudioType ? 'Звук дуэли' : 'Звук недоступен в этом браузере';
}
function openAudio() {
    if (!soundOn || !AudioType || resume || audio?.state === 'running') return;
    try {
        if (!audio || audio.state === 'closed') {
            stopVoices();stopMusic();musicBuffers=[];
            lastSound.clear();
            audio = new AudioType();
            bus = audio.createGain();
            bus.gain.value = MASTER_VOLUME;
            const limiter = audio.createDynamicsCompressor();
            limiter.threshold.value = -18; limiter.knee.value = 9;
            limiter.ratio.value = 6; limiter.attack.value = 0.003; limiter.release.value = 0.12;
            bus.connect(limiter); limiter.connect(audio.destination);
            noise = audio.createBuffer(1, audio.sampleRate, audio.sampleRate);
            const samples = noise.getChannelData(0);
            let seed = 0x7be21f91;
            for (let i=0; i<samples.length; ++i) {
                seed = (Math.imul(seed,1664525) + 1013904223)|0;
                samples[i] = seed / 2147483648;
            }
        }
        // Call synchronously within the trusted event; autoplay may reject the promise.
        resume = Promise.resolve(audio.resume()).then(() => {
            if (audio.state === 'running' && soundOn && pending && performance.now()-pending.at < 190)
                duel_sound(pending.event);
            pending = undefined;syncMusic();
        }).catch(() => { pending = undefined; }).finally(() => { resume = undefined; });
    } catch { resume = undefined; }
}
const FX_PREF='ashes-duel-fx-v1';
const prefersReduced=window.matchMedia?.('(prefers-reduced-motion: reduce)').matches??false;
let fx={shake:!prefersReduced,flashes:!prefersReduced};
try{const saved=JSON.parse(localStorage.getItem(FX_PREF)||'null');
 if(saved&&typeof saved.shake==='boolean'&&typeof saved.flashes==='boolean')fx=saved;}catch{}
export function duel_shake_enabled(){return fx.shake;}
export function duel_flashes_enabled(){return fx.flashes;}
const FRAME_PREF='ashes-duel-frame-readout-v1';
const frameQuery=new URLSearchParams(location.search);
const frameSupported=!(self===top&&frameQuery.has('group-training')&&!frameQuery.has('run')&&!frameQuery.has('visit')&&!frameQuery.has('lease')&&(!frameQuery.has('checkpoint')||!frameQuery.has('ultimate'))&&(!frameQuery.has('armored')||(!frameQuery.has('ultimate')&&(!frameQuery.has('class')||frameQuery.get('class')==='samurai')))&&(!frameQuery.has('class')||['samurai','barbarian','archer','mage'].includes(frameQuery.get('class'))));
let frameEnabled=false,frameReadout,frameElapsed=0,frameCount=0;
try{frameEnabled=frameSupported&&localStorage.getItem(FRAME_PREF)==='on'}catch{}
function resetFrameReadout(){
 frameElapsed=0;frameCount=0;
 if(frameReadout){frameReadout.hidden=!frameEnabled;frameReadout.textContent='Измерение…';}
}
// Bevy Window.scale_factor reports CSS device DPR, but a browser may
// allocate a smaller native backing buffer. Correct UI only; never resize
// the canvas or change input coordinates. Called on window metrics changes.
export function duel_canvas_ui_scale(width,height,backendScale){
 const canvas=document.querySelector('canvas'),rect=canvas?.getBoundingClientRect();
 if(!rect||![width,height,backendScale,rect.width,rect.height].every(v=>Number.isFinite(v)&&v>0))return 0;
 const x=width/rect.width,y=height/rect.height;
 // Resize may temporarily report old physical dimensions with new CSS.
 if(Math.abs(x-y)>Math.max(x,y)*.05)return 0;
 const ratio=((x+y)*.5)/backendScale;
 return Number.isFinite(ratio)?Math.max(.125,Math.min(4,ratio)):0;
}
export function duel_frame_timing(seconds){
 // Actual uncapped elapsed time between Bevy updates, not simulation dt or browser RAF.
 if(!frameEnabled||!frameReadout||document.hidden||!Number.isFinite(seconds)||seconds<=0)return;
 frameElapsed+=seconds;frameCount++;
 if(frameElapsed<1)return;
 const fps=frameCount/frameElapsed,ms=frameElapsed*1000/frameCount;
 frameReadout.textContent=`${fps<10?fps.toFixed(1):Math.round(fps)} FPS · ${ms<1000?Math.round(ms)+'мс':(ms/1000).toFixed(1)+'с'}`;
 frameElapsed=0;frameCount=0;
}
document.addEventListener('visibilitychange',resetFrameReadout);
function installEffects(panel){
 const box=document.createElement('details');box.id='ashes-effects';box.style.cssText='position:absolute;pointer-events:auto;z-index:15;color:#f5e4ce;font:600 11px system-ui';
 const summary=document.createElement('summary');summary.textContent='Эффекты';summary.setAttribute('aria-label','Эффекты');summary.style.cssText='list-style:none;padding:7px 4px;border:1px solid #9c794b;border-radius:4px;background:#211916ed;cursor:pointer;min-height:44px;box-sizing:border-box;display:flex;align-items:center;justify-content:center;flex-direction:column;height:44px';box.append(summary);
 frameReadout=document.createElement('span');frameReadout.style.cssText='font-size:9px;white-space:nowrap;line-height:1.2;color:#dbcbab;max-width:100%;overflow:hidden;text-overflow:ellipsis';frameReadout.title='Частота обновления игры и средний интервал кадра; не измерение частоты дисплея';summary.append(frameReadout);resetFrameReadout();
 const content=document.createElement('div');content.style.cssText='padding:8px;background:#1a1715f2;border:1px solid #9c794b;border-radius:5px;margin-top:3px;box-shadow:0 3px 14px #0008';
 for(const [key,name] of [['shake','Тряска камеры'],['flashes','Вспышки попаданий']]){
  const label=document.createElement('label');label.style.cssText='display:flex;align-items:center;gap:6px;min-height:44px;cursor:pointer';
  const input=document.createElement('input');input.type='checkbox';input.style.cssText='width:18px;height:18px;flex:none;accent-color:#e4b96e';input.checked=fx[key];input.addEventListener('change',()=>{fx[key]=input.checked;try{localStorage.setItem(FX_PREF,JSON.stringify(fx))}catch{}});
  label.append(input,document.createTextNode(name));content.append(label);
 }
 if(is_boss()||is_mini()){
  const label=document.createElement('label');label.style.cssText='display:flex;align-items:center;gap:6px;min-height:44px;cursor:pointer';
  musicInput=document.createElement('input');musicInput.type='checkbox';musicInput.style.cssText='width:18px;height:18px;flex:none;accent-color:#e4b96e';musicInput.checked=musicOn;musicInput.disabled=!AudioType;
  musicInput.addEventListener('change',()=>{musicOn=musicInput.checked;try{localStorage.setItem(MUSIC_PREF,musicOn?'on':'off')}catch{};if(musicOn)openAudio();syncMusic()});
  label.append(musicInput,document.createTextNode('Музыка босса'));content.append(label);
 }
 const fpsLabel=document.createElement('label');fpsLabel.style.cssText='display:flex;align-items:center;gap:6px;min-height:44px;cursor:pointer';
 const fpsInput=document.createElement('input');fpsInput.type='checkbox';fpsInput.style.cssText='width:18px;height:18px;flex:none;accent-color:#e4b96e';fpsInput.checked=frameEnabled;fpsInput.disabled=!frameSupported;
 fpsInput.addEventListener('change',()=>{frameEnabled=fpsInput.checked;resetFrameReadout();try{localStorage.setItem(FRAME_PREF,frameEnabled?'on':'off')}catch{}});
 fpsLabel.append(fpsInput,document.createTextNode(frameSupported?'FPS / время кадра':'FPS недоступен в групповой тренировке'));content.append(fpsLabel);
 box.append(content);
 // Keep menu interactions out of combat input handlers; warnings remain visible.
 for(const type of ['pointerdown','pointerup','click','keydown'])box.addEventListener(type,e=>e.stopPropagation());
 panel.append(box);
}
function applySoundPreference(enabled) {
    soundOn = enabled;
    if (bus && audio?.state !== 'closed') {
        bus.gain.cancelScheduledValues(audio.currentTime);
        bus.gain.setTargetAtTime(soundOn ? MASTER_VOLUME : 0, audio.currentTime, 0.010);
    }
    pending = undefined;
    if (!soundOn) stopVoices();
    syncMusic();updateSoundToggle();
}
function installAudio(panel) {
    soundToggle = document.createElement('button');
    soundToggle.type = 'button'; soundToggle.id = 'ashes-duel-sound';
    soundToggle.setAttribute('aria-label','Звук дуэли');
    soundToggle.disabled = !AudioType;
    updateSoundToggle();
    soundToggle.addEventListener('pointerdown', e => e.stopPropagation());
    soundToggle.addEventListener('click', e => {
        if (!e.isTrusted) return;
        applySoundPreference(!soundOn);
        try { localStorage.setItem(AUDIO_PREF,soundOn ? 'on' : 'off'); } catch {}
        if (soundOn) openAudio();
    });
    panel.append(soundToggle);
    const gesture = e => {
        if (e.isTrusted && !e.repeat && e.target !== soundToggle) openAudio();
    };
    const types = ['pointerdown','pointerup','click','keydown','touchend'];
    const targets = [window];
    try { if (parent !== window && parent.location.origin === location.origin) targets.push(parent); } catch {}
    for (const target of targets) for (const type of types) target.addEventListener(type,gesture,true);
    const sync = e => {
        if(e.key===MUSIC_PREF||e.key===null)try{
            musicOn=localStorage.getItem(MUSIC_PREF)!=='off';if(musicInput)musicInput.checked=musicOn;syncMusic();
        }catch{}
        if (e.key !== AUDIO_PREF && e.key !== null) return;
        try { applySoundPreference(localStorage.getItem(AUDIO_PREF) !== 'off'); } catch {}
    };
    const silenceHidden = () => {
        if (document.hidden) { pending=undefined; stopVoices(); }
        syncMusic();
    };
    window.addEventListener('storage',sync);
    window.addEventListener('pageshow',syncMusic);
    document.addEventListener('visibilitychange',silenceHidden);
    window.addEventListener('pagehide',e=>{
        pending=undefined; stopVoices();stopMusic();
        if (e.persisted) return;
        for (const target of targets) for (const type of types) target.removeEventListener(type,gesture,true);
        window.removeEventListener('storage',sync);
        window.removeEventListener('pageshow',syncMusic);
        document.removeEventListener('visibilitychange',silenceHidden);
        musicBuffers=[];if (audio && audio.state !== 'closed') audio.close().catch(()=>{});
    });
    if (navigator.userActivation?.isActive) openAudio();
}
// Every one-shot ramps from silence, has a scheduled stop, and explicitly
// disconnects its source, filters and envelope on completion.
function env(t, duration, level, attack, source, input=source, filters=[]) {
    const gain = audio.createGain(), a = Math.min(attack,duration*0.4);
    gain.gain.setValueAtTime(0.0001,t);
    gain.gain.exponentialRampToValueAtTime(Math.max(.0002,level),t+a);
    gain.gain.exponentialRampToValueAtTime(0.0001,t+duration);
    input.connect(gain); gain.connect(bus);
    const voice = {source,nodes:[source,...filters,gain],until:t+duration+0.01,priority:layerPriority};
    activeVoices.add(voice);
    source.onended=()=>disposeVoice(voice);
}
function grit(t, length, volume, f0, f1, q=0.9, attack=0.012, highpass=85) {
    if (!reserveVoice()) return;
    const src = audio.createBufferSource(), tone = audio.createBiquadFilter(), hp = audio.createBiquadFilter();
    src.buffer = noise; src.connect(hp); hp.connect(tone);
    hp.type = 'highpass'; hp.frequency.value = highpass;
    tone.type = 'bandpass'; tone.Q.value = q;
    tone.frequency.setValueAtTime(f0,t); tone.frequency.exponentialRampToValueAtTime(f1,t+length);
    env(t,length,volume,attack,src,tone,[hp,tone]);
    src.start(t,sampleOffset(length),length);
    src.stop(t+length+0.006);
}
function tone(t, length, volume, f0, f1=f0, wave='sine', attack=0.005) {
    if (!reserveVoice()) return;
    const osc = audio.createOscillator(); osc.type=wave;
    osc.frequency.setValueAtTime(f0,t); osc.frequency.exponentialRampToValueAtTime(f1,t+length);
    env(t,length,volume,attack,osc); osc.start(t); osc.stop(t+length+0.006);
}
// Acoustic building blocks: separate body, attack, and non-harmonic tails.
function weight(t,strong=false) {
    tone(t,strong ? .19 : .115,strong ? .17 : .11,strong?118:160,strong?46:68,'triangle',.003);
    grit(t+.006,strong ? .20 : .09,strong ? .19 : .12,390,125,1.05,.006,55);
}
function flesh(t,strong=false) {
    weight(t,strong);
    grit(t+.008,strong ? .15 : .07,strong ? .18 : .12,980,240,1.35,.004,100);
    if(strong)grit(t+.035,.10,.08,2240,470,1.7,.006,250);
}
function metal(t,strong=false,parry=false) {
    grit(t,.072,strong ? .24 : .15,parry?5100:3500,1000,1.2,.002,540);
    for(const [hz,length,amp] of (parry?[[1217,.31,.095],[2093,.23,.062],[3491,.16,.037]]:[[724,.19,.085],[1643,.13,.052],[2927,.085,.027]]))
        tone(t,length,amp*(strong?1:.64),hz,hz*.982,'sine',.002);
    if(!parry)weight(t+.005,strong);
}
function cloth(t,heavy=false) {
    grit(t,heavy ? .21 : .12,heavy ? .15 : .10,2200,410,.78,.024,180);
    grit(t+.055,heavy ? .19 : .10,heavy ? .14 : .09,590,115,1.1,.020,85);
}
function blade(t,wide=false) {
    grit(t,wide ? .31 : .18,wide ? .29 : .21,2350,390,1.1,wide ? .050 : .022,160);
    grit(t+(wide ? .095 : .035),wide ? .21 : .11,wide ? .13 : .10,5100,1420,1.6,.010,720);
}
function axe(t,wide=false) {
    grit(t,wide ? .40 : .22,wide ? .26 : .18,910,170,.95,wide ? .072 : .032,90);
    grit(t+(wide ? .11 : .055),wide ? .20 : .11,wide ? .15 : .09,2900,570,1.3,.014,260);
    tone(t+(wide ? .16 : .08),wide ? .16 : .10,.087,188,72,'triangle',.012);
}
function bowSnap(t,charged=false) {
    grit(t,.027,charged ? .20 : .125,4600,1500,1.15,.0015,750);
    tone(t,charged ? .15 : .085,charged ? .14 : .095,charged?268:385,charged?92:136,'triangle',.002);
    grit(t+.013,charged ? .21 : .105,charged ? .19 : .13,3400,630,1.05,.012,380);
}
function arcane(t,strong=false,impact=false) {
    // Inharmonic electrical fizz and glassy resonances, not a musical chord.
    grit(t,strong ? .22 : .12,strong ? .19 : .11,impact?4200:1750,impact?660:510,1.8,.008,240);
    tone(t,strong ? .20 : .11,strong ? .10 : .08,impact?631:473,impact?117:780,'sine',.006);
    tone(t+.018,strong ? .17 : .085,strong ? .067 : .037,impact?1131:917,impact?331:1300,'triangle',.009);
    if(strong)weight(t+.018,false);
}
const SOUND_GROUPS = [
    ['step','miss','link'],
    ['slash','axe-slash','dash','axe-dash','sweep','axe-sweep','dodge','backstep','arrow','arrow-pierce','arrow-volley','magic','magic-lance'],
    ['blade-contact','hit-target','hit-flesh','hit-flesh-heavy','hit-player','hit-player-heavy','heavy-impact','ground-impact','spell-impact','block','parry',
     'ultimate-sword-hit','ultimate-quake-hit','ultimate-arrows-hit','arrow-rain-final','ultimate-star-hit'],
    ['warning','lunge-warning','boss-phase','bastion-guard','cast-warning','bastion-followup','king-root','king-rot','king-rifts','king-core','king-feint','king-cleave',
     'queen-nova','queen-echo','ultimate-sword','ultimate-quake','ultimate-arrows','ultimate-star','victory','defeat']
];
const soundPriorities = new Map(SOUND_GROUPS.flatMap((group,i)=>group.map(name=>[name,i])));
export function duel_sound(event) {
    const priority = soundPriorities.get(event);
    if (priority===undefined || !soundOn || !AudioType || !audio || document.hidden) return;
    if (audio.state !== 'running') { if (resume) pending = {event,at:performance.now()}; return; }
    const now = audio.currentTime;
    const gap = event === 'step' ? .23 : event === 'miss' ? .12 : priority===3 ? .13 : .055;
    if (now - (lastSound.get(event) ?? -1) < gap) return;
    lastSound.set(event,now);
    layerPriority=priority;
    const t = now + .009;
    switch(event) {
        case 'slash': blade(t);break;
        case 'sweep': blade(t,true);break;
        case 'axe-slash': axe(t);break;
        case 'axe-sweep': axe(t,true);break;
        case 'dash': cloth(t);blade(t+.065);break;
        case 'axe-dash': cloth(t,true);axe(t+.055);break;
        case 'dodge': cloth(t,true);grit(t+.14,.12,.12,780,155,1.2,.014);break;
        case 'backstep': cloth(t);grit(t+.058,.065,.09,710,240,.9,.008);break;
        case 'step': grit(t,.075,.075,650,210,.9,.007);tone(t,.055,.045,86,52,'triangle');break;
        case 'miss': grit(t,.072,.062,1450,660,1,.005);break;
        case 'link': grit(t,.049,.043,3200,1750,2,.003);tone(t,.062,.047,568,815,'sine');break;
        case 'arrow': bowSnap(t);break;
        case 'arrow-pierce': bowSnap(t,true);grit(t+.032,.21,.10,1700,320,1.3,.026,270);break;
        case 'arrow-volley': bowSnap(t);grit(t+.032,.092,.096,3250,810,1.4,.010,450);break;
        case 'magic': arcane(t);break;
        case 'magic-lance': arcane(t,true);grit(t+.025,.22,.11,4100,920,1.9,.012,350);break;
        case 'spell-impact': arcane(t,true,true);break;
        case 'blade-contact': grit(t,.105,.14,4350,1300,1.65,.004,620);break;
        case 'hit-flesh': flesh(t);break;
        case 'hit-flesh-heavy': flesh(t,true);break;
        case 'hit-player': weight(t);grit(t,.11,.14,470,165,1.2,.004,80);break;
        case 'hit-player-heavy': flesh(t,true);tone(t+.012,.20,.12,86,38,'sine',.006);break;
        case 'hit-target': metal(t);break;
        case 'heavy-impact': metal(t,true);grit(t+.027,.20,.12,520,120,1.1,.010);break;
        case 'ground-impact': weight(t,true);grit(t,.27,.25,400,80,1.6,.007,45);grit(t+.07,.23,.12,1750,240,1.25,.04,140);break;
        case 'parry': metal(t,true,true);grit(t+.035,.092,.11,5400,1900,2,.004,820);break;
        case 'block': weight(t,true);grit(t,.09,.16,1580,440,1.6,.003,250);tone(t,.12,.075,522,469,'sine');break;
        case 'warning': grit(t,.24,.14,640,1270,1.25,.055);tone(t,.28,.085,114,168,'triangle',.055);break;
        case 'lunge-warning': grit(t,.32,.19,450,2300,1.4,.043);tone(t+.045,.21,.095,94,188,'triangle',.037);break;
        case 'boss-phase': tone(t,.51,.145,92,42,'triangle',.075);grit(t,.45,.12,480,112,1.4,.05);weight(t+.22,true);break;
        case 'bastion-guard': metal(t,false);grit(t+.05,.18,.13,420,820,1.6,.027);break;
        case 'bastion-followup': grit(t,.43,.17,250,1340,1.5,.045);tone(t,.35,.13,93,168,'triangle',.037);break;
        case 'cast-warning': grit(t,.33,.13,850,2390,2,.05,160);tone(t,.30,.095,277,612,'sine',.065);break;
        case 'king-root': tone(t,.66,.135,107,48,'triangle',.07);grit(t+.09,.48,.16,180,90,1.7,.04,45);break;
        case 'king-rot': grit(t,.55,.13,740,240,1.7,.06);tone(t,.42,.12,180,66,'sine',.045);grit(t+.23,.23,.10,1480,330,1.2,.018);break;
        case 'king-rifts': tone(t,.55,.145,84,38,'triangle',.025);grit(t+.08,.28,.17,400,1540,1.9,.04);grit(t+.29,.20,.13,1300,280,1.25,.015);break;
        case 'king-core': grit(t,.14,.12,1280,380,1.6,.02);tone(t+.04,.29,.12,623,1108,'sine',.02);break;
        // Two very short separated metal ticks announce the first half of a chain;
        // the heavy cleave retains its distinct lower, rising warning.
        case 'king-feint': tone(t,.075,.105,450,247,'triangle',.006);grit(t+.015,.055,.10,2400,1050,1.6,.004,460);tone(t+.11,.095,.13,612,309,'triangle',.006);break;
        case 'king-cleave': tone(t,.58,.14,77,118,'triangle',.08);grit(t+.08,.48,.17,590,2290,1.6,.13);break;
        case 'queen-nova': tone(t,.60,.115,338,621,'sine',.115);tone(t+.10,.52,.085,823,1198,'sine',.09);grit(t+.17,.30,.10,1400,600,2.4,.08);break;
        case 'queen-echo': tone(t,.21,.10,817,402,'triangle',.018);grit(t+.02,.14,.09,1880,540,2.1,.017);tone(t+.16,.23,.095,1089,537,'sine',.026);break;
        case 'ultimate-sword': blade(t,true);tone(t,.32,.10,277,1103,'triangle',.09);break;
        case 'ultimate-sword-hit': blade(t);grit(t+.026,.092,.13,4800,1380,1.6,.004,740);break;
        case 'ultimate-quake': axe(t,true);tone(t,.62,.13,91,36,'triangle',.11);break;
        case 'ultimate-quake-hit': weight(t,true);grit(t,.34,.23,450,55,1.5,.008,45);grit(t+.10,.24,.12,1950,280,1.3,.028);break;
        case 'ultimate-arrows': bowSnap(t,true);tone(t+.03,.35,.095,390,1477,'sine',.06);break;
        case 'ultimate-arrows-hit': grit(t,.12,.15,2960,480,1.3,.004);grit(t+.045,.12,.09,1400,370,1.1,.004);weight(t+.022);break;
        case 'arrow-rain-final': grit(t,.31,.23,3700,180,1.35,.012);grit(t+.06,.20,.15,2100,170,1.4,.01);weight(t,true);break;
        case 'ultimate-star': tone(t,.68,.12,162,730,'sine',.095);grit(t+.12,.43,.11,1300,2620,2,.08);break;
        case 'ultimate-star-hit': arcane(t,true,true);tone(t+.02,.38,.16,138,39,'triangle',.012);grit(t+.08,.33,.17,3200,160,1.6,.025);break;
        case 'victory':
            tone(t,.27,.085,245,391,'sine',.025);tone(t+.15,.38,.09,392,587,'triangle',.025);break;
        case 'defeat':
            tone(t,.35,.12,155,81,'triangle',.035);grit(t,.30,.085,380,105,1.2,.055);break;
    }
}
export function duel_status(text, technique) {
    const node = document.getElementById('ashes-duel-status');
    if (node && node.textContent !== text) node.textContent = text;
    const hint = document.getElementById('ashes-duel-technique');
    if (hint && hint.textContent !== technique) hint.textContent = technique;
}
export function duel_controls(gearId, gearLabel) {
    return duel_controls_for_class(gearId, gearLabel, duel_class(), duel_weapon(), duel_technique(), duel_piece("qSkill"));
}
// Existing normal duel still uses its original query class. The group passes
// its actual admitted typed player class, never guesses from the query.
export function duel_controls_for_class(gearId, gearLabel, fighter, weapon="", technique="", qSkill="") {
    if (ui) return ui.touch;
    if (!["samurai","barbarian","archer","mage"].includes(fighter)) return false;
    const barbarian=fighter==="barbarian",archer=fighter==="archer",magician=fighter==="mage";
    const touch = matchMedia('(pointer:coarse)').matches || navigator.maxTouchPoints > 0;
    const panel = document.createElement('div');
    panel.id = 'ashes-duel-overlay';
    panel.className = touch ? 'is-touch' : 'is-desktop';
    panel.innerHTML = `
      <span id="ashes-duel-status" role="status" class="duel-sr-only"></span>
      <span class="duel-version">ALPHA 0.63-DEV</span>
      <span id="ashes-duel-gear"></span>
      <span id="ashes-duel-technique"></span>
      <div class="duel-vigor"><label for="ashes-duel-stamina">Выносливость</label>
        <meter id="ashes-duel-stamina" min="0" max="100" value="100">100%</meter>${barbarian?'<label for="ashes-duel-rage">Ярость</label><meter id="ashes-duel-rage" min="0" max="100" value="0">0%</meter>':''}${magician?'<label for="ashes-duel-mana">Мана</label><meter id="ashes-duel-mana" min="0" max="100" value="100">100%</meter>':''}</div>`;
    const gear = panel.querySelector('#ashes-duel-gear');
    gear.textContent = gearLabel;
    gear.title = gearLabel;
    gear.dataset.gear = gearId || 'standard';
    gear.classList.toggle('duel-sr-only', !gearId);
    const ultimateName = magician?'Падение звезды':archer?'Небесный ливень':barbarian?'Раскол земли':'Лунный разлом';
    const ultimateButton=document.createElement('button');
    ultimateButton.id='ashes-ultimate'; ultimateButton.type='button'; ultimateButton.setAttribute('aria-label','Ульта: '+ultimateName);
    ultimateButton.innerHTML='<small class="ultimate-prefix">✦ '+(touch?'УЛЬТА':'УЛЬТА · F')+'</small><strong>'+ultimateName+'</strong><small class="ultimate-state">Готова</small>';
    const ultimateHint=ultimateButton.querySelector('.ultimate-state');
    ultimateButton.addEventListener('pointerdown',e=>{if(e.pointerType==='mouse'&&e.button!==0)return;e.preventDefault();e.stopPropagation();presses|=1024;});
    ultimateButton.addEventListener('click',e=>{if(e.detail===0)presses|=1024;});
    document.addEventListener('keydown',e=>{if(e.target instanceof HTMLElement&&e.target.closest('#ashes-effects'))return;if(e.code==='KeyF'&&!e.repeat){presses|=1024;}},true);
    panel.append(ultimateButton);
    document.body.append(panel);
    installAudio(panel);
    installEffects(panel);
    document.addEventListener('contextmenu', event => { if (event.target instanceof HTMLCanvasElement || panel.contains(event.target)) event.preventDefault(); });
    const style = document.createElement('style');
    style.textContent = `
      #ashes-ultimate{position:absolute;pointer-events:auto;right:max(12px,env(safe-area-inset-right));bottom:calc(max(10px,env(safe-area-inset-bottom)) + 56px);min-height:48px;min-width:106px;max-width:160px;border:2px solid #e8bb64;border-radius:8px;background:linear-gradient(145deg,#614221,#1c1716);color:#fff1b7;box-shadow:0 3px 20px #c38b3866;padding:6px;touch-action:manipulation;cursor:pointer}
      #ashes-ultimate strong{display:block;font-size:inherit;line-height:1.15} #ashes-ultimate small{display:block;color:#ecd3a4;font-size:10px} #ashes-ultimate .ultimate-prefix{font-weight:800;letter-spacing:.08em;color:#ffe099} #ashes-ultimate .ultimate-state{margin-top:2px}
      #ashes-ultimate[data-ready="false"]{opacity:.64;box-shadow:none;background:#221a1e;border-color:#85716d}
      #ashes-duel-overlay {position:fixed;inset:0;pointer-events:none;z-index:12;color:#f5e4ce;font:600 12px system-ui}
      .duel-sr-only {position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
      .duel-version,.duel-vigor {position:absolute;left:50%;transform:translateX(-50%);width:max-content;
        max-width:90vw;background:#13111be8;border:1px solid #756254;border-radius:20px;padding:3px 9px}
      #ashes-duel-mana{accent-color:#bfa2ff} #ashes-duel-mana::-webkit-meter-optimum-value{background:#a78af6}
      .duel-version {top:max(5px,env(safe-area-inset-top));color:#f4cc9d;letter-spacing:.07em;font-size:10px}
      #ashes-duel-gear:not(.duel-sr-only) {position:absolute;top:calc(max(0px,env(safe-area-inset-top)) + 27px);
        left:50%;transform:translateX(-50%);width:max-content;max-width:calc(24vw - 12px);box-sizing:border-box;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;text-align:center;padding:3px 8px;
        border:1px solid #827356;border-radius:20px;background:#13111be8;color:#ffe8ce;font-size:clamp(9px,2.4vw,11px);}
      #ashes-duel-technique:not(:empty) {position:absolute;top:calc(max(0px,env(safe-area-inset-top)) + 86px);
        left:50%;transform:translateX(-50%);width:max-content;max-width:90vw;text-align:center;padding:3px 8px;
        border:1px solid #827356;border-radius:20px;background:#13111be8;color:#ffe8ce;font-size:clamp(9px,2.4vw,11px);}
      #ashes-duel-sound {position:absolute;top:calc(max(0px,env(safe-area-inset-top)) + 76px);left:max(12px,env(safe-area-inset-left));
        pointer-events:auto;min-width:82px;min-height:44px;padding:2px 6px;
        border:1px solid #9a7e61;border-radius:20px;background:#13111be8;color:#ffe8ce;font:650 11px system-ui;
        cursor:pointer;touch-action:manipulation}
      #ashes-duel-sound[aria-pressed="false"] {color:#b6aaa0;border-color:#665d56}
      #ashes-duel-sound:focus-visible {outline:2px solid #f4cb92;outline-offset:1px}
      .duel-vigor {bottom:calc(max(10px,env(safe-area-inset-bottom)) + 53px);display:flex;align-items:center;gap:7px}
      .is-touch .duel-vigor {bottom:calc(max(10px,env(safe-area-inset-bottom)) + 101px)}
      .duel-vigor meter {width:clamp(72px,18vw,138px);height:11px;accent-color:#e4b46c}
      .duel-vigor meter::-webkit-meter-optimum-value {background:#e4b46c}
      .duel-vigor:has(#ashes-duel-rage){display:grid;grid-template-columns:auto 1fr;gap:3px 7px}
      #ashes-duel-rage::-webkit-meter-optimum-value{background:#e76643}
      .ashes-duel-pad {position:absolute;bottom:max(10px,env(safe-area-inset-bottom));display:grid;gap:4px;
        user-select:none;-webkit-user-select:none;touch-action:none;pointer-events:auto}
      .ashes-duel-pad button {appearance:none;display:flex;flex-direction:column;justify-content:center;align-items:center;
        padding:2px 6px;min-width:44px;min-height:44px;color:#ffe8ce;background:#15131bea;
        border:1px solid #b99275;border-radius:10px;font:650 12px/1.1 system-ui;cursor:pointer;touch-action:none}
      .ashes-duel-pad button small {font:600 10px/1.1 system-ui;color:#f2cfa6;padding-top:3px}
      .ashes-duel-pad button[data-ready="false"] {background:#221c22;border-color:#967a6c}
      .ashes-duel-pad button[data-ready="false"] small {color:#ebc0a3}
      .ashes-duel-pad button[data-cooldown] {border-color:#b76843}
      .ashes-duel-pad button[data-cooldown] small {color:#ffd39e;font-variant-numeric:tabular-nums}
      .ashes-duel-pad button:active {background:#795745}
      .ashes-duel-pad button:focus-visible {outline:2px solid #f4cb92;outline-offset:1px}
      #ashes-duel-joystick {position:absolute;left:calc(max(0px,env(safe-area-inset-left)) + 16px);bottom:calc(max(0px,env(safe-area-inset-bottom)) + 24px);
        width:clamp(104px,31vw,148px);aspect-ratio:1;border:2px solid #e6cca088;border-radius:50%;
        background:radial-gradient(circle,#242b32a8 40%,#131720b8);box-shadow:inset 0 0 0 8px #11192260,0 6px 20px #0006;
        pointer-events:auto;touch-action:none;user-select:none;-webkit-user-select:none}
      #ashes-duel-joystick::before{content:'✦';position:absolute;inset:0;display:grid;place-items:center;color:#e7cda17a;font-size:34px}
      #ashes-duel-stick{position:absolute;left:50%;top:50%;translate:-50% -50%;width:43%;aspect-ratio:1;border-radius:50%;border:1px solid #ead3a6;
        background:radial-gradient(circle at 35% 30%,#e0c995cb,#715d4ccc);box-shadow:0 2px 10px #0006;pointer-events:none}
      .is-touch #ashes-duel-actions {right:calc(max(0px,env(safe-area-inset-right)) + 11px);bottom:calc(max(0px,env(safe-area-inset-bottom)) + 18px);
        grid-template-columns:repeat(2,clamp(50px,14vw,64px)) clamp(64px,17vw,80px);grid-template-rows:clamp(50px,14vw,64px) clamp(64px,17vw,80px);gap:7px;align-items:end}
      .is-touch #ashes-duel-actions button {width:100%;height:100%;min-width:0;min-height:0;padding:2px;font-size:12px;border-radius:50%;background:#15131bce}
      .is-touch #ashes-duel-actions button[data-action="16"]{grid-area:2/3;background:#735034da;font-size:15px;border-color:#e8c898;font-weight:800}
      .is-touch #ashes-duel-actions button[data-action="256"]{grid-area:2/2;background:#24444ad9;border-color:#a6d4cd}
      .is-touch #ashes-duel-actions button[data-action="32"]{grid-area:1/3}
      .is-touch #ashes-duel-actions button[data-action="64"]{grid-area:1/1}
      .is-touch #ashes-duel-actions button[data-action="512"]{grid-area:1/2}
      .is-touch #ashes-duel-actions button[data-action="128"]{grid-area:2/1}
      .is-touch #ashes-duel-actions button[data-ready="false"]{background:#211b24d9}
      .is-touch .duel-version{display:none}
      .is-touch #ashes-duel-gear{display:none}
      .is-touch #ashes-duel-technique:not(:empty){top:calc(max(0px,env(safe-area-inset-top)) + 122px);font-size:10px}
      .is-touch #ashes-duel-sound{top:calc(max(0px,env(safe-area-inset-top)) + 72px);min-width:60px;font-size:10px}
      .is-touch .duel-vigor{bottom:calc(max(0px,env(safe-area-inset-bottom)) + 162px)}
      @media(min-width:560px) and (max-height:500px){
        .is-touch .duel-vigor{bottom:calc(max(0px,env(safe-area-inset-bottom)) + 12px)}
        .is-touch #ashes-duel-technique:not(:empty){top:77px}
      }
      .is-desktop #ashes-duel-actions {left:50%;transform:translateX(-50%);grid-template-columns:repeat(6,minmax(63px,1fr))}
      @media(max-width:350px) {
        #ashes-duel-joystick{left:8px;width:96px}
        .is-touch #ashes-duel-actions{gap:4px;right:7px}
        .is-touch #ashes-duel-actions button{font-size:10px}
      }
      @media(max-width:425px) {
        .is-desktop #ashes-duel-actions {grid-template-columns:repeat(3,minmax(80px,1fr))}
        .is-desktop .duel-vigor {bottom:calc(max(10px,env(safe-area-inset-bottom)) + 101px)}
      }
      /* Matte metal, engraved skill frames. All hit targets and coordinates remain unchanged. */
      .duel-version,.duel-vigor{background:linear-gradient(180deg,#2c211cf2,#100d0cf5);border-color:#9c794b;border-radius:4px;box-shadow:0 3px 14px #0007}
      .duel-vigor meter{accent-color:#83bd78}
      .duel-vigor meter::-webkit-meter-optimum-value{background:linear-gradient(90deg,#46794b,#91ca80)}
      #ashes-duel-rage::-webkit-meter-optimum-value{background:#e76643}
      #ashes-duel-mana::-webkit-meter-optimum-value{background:#a78af6}
      #ashes-duel-overlay #ashes-duel-actions button{background:radial-gradient(ellipse at 42% 25%,#4a3528,#171313 78%);border-color:#b08a55;color:#ffe8cc;box-shadow:0 4px 8px #0009,inset 0 0 0 2px #16110f}
      #ashes-duel-overlay #ashes-duel-actions button[data-action="16"]{background:radial-gradient(ellipse at 42% 25%,#863c2b,#2a1413 78%);border-color:#d28f62}
      #ashes-duel-overlay #ashes-duel-actions button[data-action="64"]{background:radial-gradient(ellipse at 42% 25%,#564027,#201810 78%);border-color:#d6ae6e}
      #ashes-duel-overlay #ashes-duel-actions button[data-action="512"]{background:radial-gradient(ellipse at 42% 25%,#59416e,#22182d 78%);border-color:#bd98dd}
      #ashes-duel-overlay #ashes-duel-actions button[data-action="256"]{background:radial-gradient(ellipse at 42% 25%,#37625b,#142622 78%);border-color:#a1c7ac}
      #ashes-duel-overlay #ashes-duel-actions button[data-ready="false"]{background:#181515e9;color:#b5a69a;border-color:#785c48;box-shadow:inset 0 0 0 2px #100d0c}
      #ashes-duel-overlay #ashes-duel-actions button[data-cooldown] small{color:#ebc184}
      #ashes-duel-joystick{border:2px solid #977749;background:radial-gradient(circle,#382e25ab 35%,#141111b8);box-shadow:inset 0 0 0 7px #130e0daa,0 6px 20px #0006}
      #ashes-duel-stick{background:radial-gradient(circle at 35% 30%,#e0c288cb,#715137cc);border-color:#e4c487}
      #ashes-duel-sound{border-radius:4px;border-color:#9c794b;background:#211916ed}
      /* Keep the boss warning in its own row, and put build state next to the skill bar. */
      #ashes-duel-overlay #ashes-duel-technique:not(:empty){top:auto;bottom:calc(max(10px,env(safe-area-inset-bottom)) + 103px);max-width:92vw}
      #ashes-duel-overlay.is-touch #ashes-duel-technique:not(:empty){top:auto;bottom:calc(max(0px,env(safe-area-inset-bottom)) + 208px)}
      #ashes-duel-overlay.is-touch #ashes-duel-sound{top:calc(max(0px,env(safe-area-inset-top)) + 112px)}
      /* Touch layout: F occupies a real action cell, not a floating overlapping button. */
      #ashes-duel-overlay.is-touch #ashes-ultimate{position:static;grid-area:2/1;right:auto;bottom:auto;
        width:100%;height:100%;min-width:0;min-height:44px;max-width:none;padding:2px;box-sizing:border-box;
        border:2px solid #e8bb64;border-radius:11px;background:linear-gradient(145deg,#614221,#1c1716);box-shadow:0 3px 12px #c38b3855}
      #ashes-duel-overlay.is-touch #ashes-ultimate[data-ready="false"]{background:#221a1e;border-color:#85716d;box-shadow:none}
      #ashes-duel-overlay.is-touch #ashes-ultimate strong{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
      #ashes-duel-overlay.is-touch #ashes-ultimate .ultimate-prefix{font-size:clamp(9px,2.5vw,12px);letter-spacing:0;line-height:1.15;padding:0}
      #ashes-duel-overlay.is-touch #ashes-ultimate .ultimate-state{font-size:clamp(9px,2.7vw,10px);line-height:1.1;white-space:normal;overflow-wrap:anywhere;max-width:100%;min-width:0;text-align:center;padding:0;margin-top:3px}
      #ashes-effects{top:calc(max(0px,env(safe-area-inset-top)) + 155px);left:max(12px,env(safe-area-inset-left));width:82px}
      #ashes-effects > div{position:absolute;top:calc(100% + 3px);left:0;width:180px;max-width:calc(100vw - 28px);box-sizing:border-box}
      #ashes-effects summary:focus-visible,#ashes-effects input:focus-visible{outline:2px solid #f4cb92;outline-offset:1px}
      #ashes-duel-overlay.is-touch #ashes-effects{top:calc(max(0px,env(safe-area-inset-top)) + 112px);left:calc(max(0px,env(safe-area-inset-left)) + 92px)}
      .duel-training-restart{position:absolute;pointer-events:auto;top:calc(max(0px,env(safe-area-inset-top)) + 164px);
        right:max(12px,env(safe-area-inset-right));min-height:44px;min-width:72px;padding:4px 8px;
        border:1px solid #9c794b;border-radius:5px;background:#211916ed;color:#ffe8ce;font:650 11px system-ui;cursor:pointer;touch-action:manipulation}
      #ashes-duel-overlay.is-touch .duel-vigor:has(#ashes-duel-rage),
      #ashes-duel-overlay.is-touch .duel-vigor:has(#ashes-duel-mana){display:grid;grid-template-columns:max-content minmax(0,128px);gap:3px 7px}
      #ashes-duel-overlay.is-touch .duel-vigor meter{min-width:0;width:100%;max-width:128px}
      #ashes-duel-overlay.is-touch .duel-vigor{display:grid;grid-template-columns:max-content minmax(72px,128px);font-size:11px;bottom:calc(max(0px,env(safe-area-inset-bottom)) + 162px)}
      #ashes-duel-overlay.is-touch #ashes-duel-technique:not(:empty){bottom:calc(max(0px,env(safe-area-inset-bottom)) + 213px)}
      @media(max-width:420px){#ashes-duel-overlay.is-touch #ashes-duel-actions button:not([data-action="16"]){font-size:clamp(10px,2.8vw,12px)}}
      @media(max-width:350px){#ashes-duel-overlay.is-touch #ashes-effects > div{width:calc(100vw - 190px);min-width:120px}}
      @media(max-width:559px){
        #ashes-duel-overlay.is-touch #ashes-duel-sound,
        #ashes-duel-overlay.is-touch #ashes-effects{top:calc(max(0px,env(safe-area-inset-top)) + 132px)}
        .duel-training-restart{top:calc(max(0px,env(safe-area-inset-top)) + 184px)}
      }
      @media(min-width:560px) and (max-height:500px){
        #ashes-duel-overlay.is-touch .duel-vigor{
          left:calc(max(0px,env(safe-area-inset-left)) + 174px);right:calc(max(0px,env(safe-area-inset-right)) + 240px);
          width:auto;max-width:240px;margin-inline:auto;transform:none;grid-template-columns:max-content minmax(0,128px);
          bottom:calc(max(0px,env(safe-area-inset-bottom)) + 12px)}
        #ashes-duel-overlay.is-touch #ashes-duel-technique:not(:empty){
          left:calc(max(0px,env(safe-area-inset-left)) + 174px);right:calc(max(0px,env(safe-area-inset-right)) + 240px);
          width:auto;max-width:none;margin-inline:auto;transform:none;bottom:calc(max(0px,env(safe-area-inset-bottom)) + 72px)}
        #ashes-duel-overlay.is-touch #ashes-effects > div{left:86px;width:clamp(128px,calc(100vw - 420px),180px)}
        .duel-training-restart{top:calc(max(0px,env(safe-area-inset-top)) + 112px);left:auto;right:calc(max(0px,env(safe-area-inset-right)) + 192px);transform:none}
      }

    `;
    document.head.append(style);
    const active = new Map(), statuses = new Map();
    const recalc = () => { down = Array.from(active.values()).reduce((a,b)=>a|b,0); };
    let stickFinger = null, stickThumb = null;
    const resetStick = () => { if(stickThumb)stickThumb.style.transform='';stickFinger=null;stickX=stickY=0; };
    const clear = () => { active.clear(); down = presses = 0; resetStick(); };
    window.addEventListener('blur', clear);
    document.addEventListener('visibilitychange', () => { if (document.hidden) clear(); });
    function pad(id, specs, movement) {
        const node = document.createElement('div'); node.className = 'ashes-duel-pad'; node.id = id;
        node.setAttribute('role','group');
        const name=archer?'Эйрин':magician?'мага':barbarian?'варвара':'самурая';
        node.setAttribute('aria-label',movement ? 'Движение '+name : 'Приёмы '+name);
        for (const [label, name, bit, detail] of specs) {
            const b = document.createElement('button'); b.type='button'; b.textContent=label;
            b.setAttribute('aria-label',name); b.dataset.action=String(bit);
            if (movement) b.style.gridArea=detail;
            else {
                const hint = document.createElement('small');
                const tracked = bit === 64 || bit === 256 || bit === 512 || bit === 32;
                hint.textContent = touch ? (tracked ? 'Готов' : '') : detail;
                if (hint.textContent || tracked) b.append(hint);
                if (tracked) statuses.set(bit,{b,hint,key:touch ? '' : detail,name});
            }
            b.addEventListener('pointerdown', e => {
                if (e.pointerType === 'mouse' && e.button !== 0) return;
                e.preventDefault(); e.stopPropagation();
                if (movement || archer && bit===16) {
                    b.setPointerCapture(e.pointerId);
                    active.set(e.pointerId,bit); recalc();
                    if(!movement)presses |= bit;
                } else presses |= bit;
            });
            for (const ev of ['pointerup','pointercancel','lostpointercapture']) {
                b.addEventListener(ev,e => { active.delete(e.pointerId); recalc(); });
            }
            b.addEventListener('click',e => { if (e.detail === 0 && !movement) presses |= bit; });
            node.append(b);
        }
        panel.append(node);
    }
    if (touch) {
        const stick = document.createElement('div');stick.id='ashes-duel-joystick';
        stick.setAttribute('role','group');stick.setAttribute('aria-label','Джойстик движения');
        stickThumb=document.createElement('span');stickThumb.id='ashes-duel-stick';stick.append(stickThumb);panel.append(stick);
        const update = e => {
            const rect=stick.getBoundingClientRect(), radius=rect.width*0.35;
            let x=e.clientX-rect.left-rect.width/2, y=e.clientY-rect.top-rect.height/2;
            const length=Math.hypot(x,y);
            const scale=Math.min(1,radius/Math.max(1,length));
            stickThumb.style.transform='translate('+x*scale+'px,'+y*scale+'px)';
            // Dead zone prevents a centered thumb from drifting; movement stays full-speed.
            stickX=length>rect.width*0.09?x/length:0;
            stickY=length>rect.width*0.09?y/length:0;
        };
        stick.addEventListener('pointerdown',e=>{
            if(stickFinger!==null||(e.pointerType==='mouse'&&e.button!==0))return;
            e.preventDefault();e.stopPropagation();stickFinger=e.pointerId;stick.setPointerCapture(e.pointerId);update(e);
        });
        stick.addEventListener('pointermove',e=>{if(e.pointerId===stickFinger){e.preventDefault();update(e);}});
        const release=e=>{if(e.pointerId!==stickFinger)return;active.delete(e.pointerId);resetStick();recalc();};
        for(const ev of ['pointerup','pointercancel','lostpointercapture'])stick.addEventListener(ev,release);
    }
    // Actual admitted ranged kit controls. All buttons keep the existing input bits.
    const rangedKit=archer?weapon:'';
    const rangedLabels=rangedKit==='crossbow'?{16:['Болт','Рунный болт'],64:['Печать','Печать пробоя'],512:['Каскад','Кристальный каскад']}:rangedKit==='arcane-pistol'?{16:['Искра','Арканная искра'],64:['Импульс','Импульс разлома'],512:['Россыпь','Арканная россыпь']}:{16:['Стрела','Стрела'],64:['Пробой','Пробивная стрела'],512:['Веер','Веер стрел']};
    const baseActions=magician?ACTIONS.map(a=>a[2]===16?['Искра','Искра',16,'ЛКМ / X']:a[2]===32?['Барьер','Барьер',32,'ПКМ / C']:a[2]===64?['Копьё','Копьё молнии',64,'Q']:a[2]===512?['Буря','Буря пепла',512,'E']:a):archer?ACTIONS.map(a=>a[2]===32?['Отскок','Отскок',32,'ПКМ / C']:rangedLabels[a[2]]?[...rangedLabels[a[2]],a[2],a[2]===16?'Удерж. ЛКМ/X':a[2]===64?'Q':'E']:a):barbarian?ACTIONS.map(a=>a[2]===32?['Блок','Блокировать',32,'ПКМ / C']:a[2]===512?['Раскол','Раскол',512,'E']:a):ACTIONS;
    const alternateE=fighter==='samurai'&&technique==='lunar-cleave'?['Дуга','Лунная дуга']:fighter==='barbarian'&&technique==='forward-fracture'?['Разлом','Разлом земли']:fighter==='mage'&&technique==='void-nova'?['Пульс','Пульс пустоты']:fighter==='archer'&&technique==='snare-star'?['Звезда','Ловчая звезда']:null;
    const alternateQ=fighter==='samurai'&&qSkill==='moon-crescent'?['Серп','Лунный серп']:fighter==='barbarian'&&qSkill==='ground-smash'?['Сотряс.','Сотрясение']:fighter==='mage'&&qSkill==='star-charges'?['Звёзды','Три звёздных заряда']:fighter==='archer'&&qSkill==='moon-thread'?['Нить','Нить луны']:null;
    const actions=baseActions.map(a=>a[2]===512&&alternateE?[...alternateE,512,'E']:a[2]===64&&alternateQ?[...alternateQ,64,'Q']:a);
    pad('ashes-duel-actions', is_campaign() ? actions.filter(action => action[2] !== 128) : actions, false);
    if(touch){
        const actionsPad=panel.querySelector('#ashes-duel-actions');
        const restart=actionsPad.querySelector('[data-action="128"]');
        // Training restart is still available, but away from the attack thumb.
        if(restart){restart.classList.add('duel-training-restart');panel.append(restart);}
        actionsPad.append(ultimateButton);
    }
    ui = {touch,statuses,meter:document.getElementById('ashes-duel-stamina'),ultimateButton,ultimateHint,ultimateName};
    return touch;
}
export function duel_hud(stamina, dodge, skill1, skill2, rage, defense, mana) {
    if (!ui) return;
    const pct = Math.round(Math.max(0, Math.min(1, stamina)) * 100);
    if (ui.meter.value !== pct) ui.meter.value = pct;
    const rageMeter=document.getElementById("ashes-duel-rage"); if(rageMeter && rageMeter.value!==rage)rageMeter.value=rage;
    const manaMeter=document.getElementById("ashes-duel-mana");if(manaMeter&&manaMeter.value!==Math.round(mana))manaMeter.value=Math.round(mana);
    for (const [bit, seconds] of [[256,dodge],[64,skill1],[512,skill2],[32,defense]]) {
        const {b,hint,key,name} = ui.statuses.get(bit);
        const remaining = seconds > 0 ? (Math.ceil(seconds * 10) / 10).toFixed(1) : '';
        const status = seconds < 0 ? 'Не готов' : remaining ? remaining.replace('.', ',') + ' с' : 'Готов';
        const label = key ? key + ' · ' + status : status;
        if (hint.textContent !== label) {
            hint.textContent = label;
            b.dataset.ready = String(seconds === 0);
            if (remaining) b.dataset.cooldown = remaining;
            else delete b.dataset.cooldown;
            b.title = name + ': ' + (seconds < 0 ? 'Недоступно' : status);
            b.setAttribute('aria-description', seconds > 0 ? 'Откат навыка: ' + status : status);
        }
    }
}
export function duel_ultimate_hud(state) {
    if (!ui || ui.ultimateState===state) return;
    ui.ultimateState=state;
    const label=state===0?'Готова':state===1?'Потрачена':state===2?'Откат: 1 бой':state===3?'Выполняется':state===5?'В очереди':'Можно подготовить';
    // On the narrow touch action cell, long Russian words extend beyond
    // the hit target. Keep the full status in title/aria-description, while
    // the visible touch text is deliberately short. Desktop remains unchanged.
    const short=state===1?'Нет заряда':state===3?'Идёт':state===4?'Можно нажать':label;
    const visible=ui.touch?short:label;
    ui.ultimateButton.dataset.ready=String(state===0||state===4);
    if(ui.ultimateHint.textContent!==visible)ui.ultimateHint.textContent=visible;
    ui.ultimateButton.title=ui.ultimateName+' · '+label;
    ui.ultimateButton.setAttribute('aria-description', label);
}
// Explicitly opt-in, read-only browser diagnostic stream. No game state is writable.
export function duel_telemetry_enabled() { return window.__ashesTelemetry === true; }
export function duel_telemetry(t,phase,playerHp,enemyHp,px,pz,ex,ez,stamina,playerPose,enemyPose,cue,incoming,miss,reflected,returnedHit,released,ultimateBits,periodic,anchorX,anchorZ,stuck,posture,postureBroken) {
    window.dispatchEvent(new CustomEvent("ashes-combat-telemetry",{detail:{t,phase,playerHp,enemyHp,px,pz,ex,ez,stamina,playerPose,enemyPose,cue,incoming,miss,reflected,returnedHit,released,ultimateBits,periodic,anchorX:Number.isFinite(anchorX)?anchorX:null,anchorZ:Number.isFinite(anchorZ)?anchorZ:null,stuck,posture,postureBroken}}));
}
export function duel_move_x() { return stickX; }
export function duel_move_y() { return stickY; }
export function duel_read_controls() { const bits = down | presses; presses = 0; return bits; }
"#)]
extern "C" {
    pub fn is_samurai() -> bool;
    pub fn is_stalker() -> bool;
    pub fn is_elite() -> bool;
    pub fn is_boss() -> bool;
    pub fn is_shield() -> bool;
    pub fn is_mage() -> bool;
    pub fn is_chapter2() -> bool;
    pub fn is_queen() -> bool;
    pub fn is_mini() -> bool;
    pub fn is_campaign() -> bool;
    pub fn duel_ng() -> u8;
    pub fn duel_hp() -> String;
    pub fn duel_entry_ready() -> bool;
    #[cfg(feature = "group-core")]
    pub fn route_v3_duel_descriptor_read(visit: &str, lease: &str, new_lease: &str) -> String;
    #[cfg(feature = "group-core")]
    pub fn route_v3_duel_requested() -> bool;
    #[cfg(feature = "group-core")]
    pub fn route_v3_duel_bootstrap() -> String;
    #[cfg(feature = "group-core")]
    pub fn route_v3_duel_enable(raw: &str) -> bool;
    #[cfg(feature = "group-core")]
    pub fn route_v3_duel_frozen() -> String;
    #[cfg(feature = "group-core")]
    pub fn route_v3_duel_reject();
    pub fn duel_checkpoint_active() -> bool;
    pub fn duel_checkpoint_resume() -> bool;
    pub fn duel_checkpoint_read() -> String;
    pub fn duel_checkpoint_write(state: &str, force: bool) -> bool;
    pub fn duel_checkpoint_ultimate_spent() -> bool;
    pub fn duel_checkpoint_invalid();
    pub fn duel_checkpoint_pause();
    pub fn duel_checkpoint_can_run() -> bool;
    pub fn duel_gear() -> String;
    pub fn duel_class() -> String;
    pub fn duel_piece(slot: &str) -> String;
    pub fn duel_cards() -> String;
    pub fn duel_weapon() -> String;
    pub fn duel_armor() -> String;
    pub fn duel_technique() -> String;
    pub fn duel_sound(event: &str);
    pub fn duel_music_state(phase: u8);
    pub fn duel_result(won: bool, hp: u8, ultimate_used: bool);
    pub fn duel_ultimate_available() -> bool;
    pub fn duel_ultimate_used();
    pub fn duel_ultimate_hud(state: u8);
    pub fn duel_status(text: &str, technique: &str);
    pub fn duel_controls(gear_id: &str, gear_label: &str) -> bool;
    pub fn duel_controls_for_class(gear_id: &str, gear_label: &str, fighter: &str) -> bool;
    pub fn duel_hud(
        stamina: f32,
        dodge_ready_s: f32,
        skill1_ready_s: f32,
        skill2_ready_s: f32,
        rage: u8,
        defense: f32,
        mana: f32,
    );
    pub fn duel_shake_enabled() -> bool;
    pub fn duel_flashes_enabled() -> bool;
    pub fn duel_frame_timing(seconds: f32);
    pub fn duel_canvas_ui_scale(width: u32, height: u32, backend_scale: f32) -> f32;
    pub fn duel_telemetry_enabled() -> bool;
    #[allow(clippy::too_many_arguments)]
    pub fn duel_telemetry(
        t: f32,
        phase: u8,
        player_hp: u8,
        enemy_hp: u16,
        px: f32,
        pz: f32,
        ex: f32,
        ez: f32,
        stamina: f32,
        player_pose: &str,
        enemy_pose: &str,
        cue: &str,
        incoming: &str,
        miss: bool,
        reflected: bool,
        returned_hit: bool,
        released: &str,
        ultimate_bits: u8,
        periodic: u8,
        anchor_x: f32,
        anchor_z: f32,
        stuck: bool,
        posture: u8,
        posture_broken: bool,
    );
    pub fn duel_read_controls() -> u32;
    pub fn duel_move_x() -> f32;
    pub fn duel_move_y() -> f32;
}

#[cfg(not(target_arch = "wasm32"))]
pub fn is_samurai() -> bool {
    std::env::args().any(|arg| arg == "--samurai")
}
#[cfg(not(target_arch = "wasm32"))]
pub fn is_stalker() -> bool {
    is_samurai() && std::env::args().any(|arg| arg == "--stalker")
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_sound(_: &str) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_music_state(_: u8) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn is_elite() -> bool {
    is_samurai() && !is_stalker() && std::env::args().any(|arg| arg == "--elite")
}
#[cfg(not(target_arch = "wasm32"))]
pub fn is_boss() -> bool {
    is_elite() && std::env::args().any(|arg| arg == "--boss")
}
#[cfg(not(target_arch = "wasm32"))]
pub fn is_campaign() -> bool {
    is_samurai() && std::env::args().any(|arg| arg == "--run")
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_hp() -> String {
    std::env::args()
        .find_map(|arg| arg.strip_prefix("--hp=").map(str::to_owned))
        .unwrap_or_default()
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_entry_ready() -> bool {
    true
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_result(_: bool, _: u8, _: bool) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_ultimate_available() -> bool {
    true
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_ultimate_used() {}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_ultimate_hud(_: u8) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_status(_: &str, _: &str) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_hud(_: f32, _: f32, _: f32, _: f32, _: u8, _: f32, _: f32) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_controls(_: &str, _: &str) -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_controls_for_class(_: &str, _: &str, _: &str) -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_shake_enabled() -> bool {
    true
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_flashes_enabled() -> bool {
    true
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_frame_timing(_: f32) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_telemetry_enabled() -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::too_many_arguments)]
pub fn duel_telemetry(
    _: f32,
    _: u8,
    _: u8,
    _: u16,
    _: f32,
    _: f32,
    _: f32,
    _: f32,
    _: f32,
    _: &str,
    _: &str,
    _: &str,
    _: &str,
    _: bool,
    _: bool,
    _: bool,
    _: &str,
    _: u8,
    _: u8,
    _: f32,
    _: f32,
    _: bool,
    _: u8,
    _: bool,
) {
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_move_x() -> f32 {
    0.0
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_move_y() -> f32 {
    0.0
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_read_controls() -> u32 {
    0
}

#[cfg(not(target_arch = "wasm32"))]
pub fn duel_gear() -> String {
    std::env::args()
        .find_map(|arg| arg.strip_prefix("--gear=").map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn duel_technique() -> String {
    std::env::args()
        .find_map(|arg| arg.strip_prefix("--technique=").map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn duel_weapon() -> String {
    std::env::args()
        .find_map(|arg| arg.strip_prefix("--weapon=").map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn duel_armor() -> String {
    std::env::args()
        .find_map(|arg| arg.strip_prefix("--armor=").map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn duel_ng() -> u8 {
    std::env::args()
        .find_map(|arg| {
            arg.strip_prefix("--ng=")
                .and_then(|n| n.parse::<u8>().ok().filter(|v| *v <= super::duel::MAX_NG))
        })
        .unwrap_or(0)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn is_shield() -> bool {
    is_samurai() && !is_stalker() && !is_elite() && std::env::args().any(|arg| arg == "--shield")
}

#[cfg(not(target_arch = "wasm32"))]
pub fn is_mage() -> bool {
    is_samurai()
        && !is_stalker()
        && !is_elite()
        && !is_shield()
        && std::env::args().any(|arg| arg == "--mage")
}

#[cfg(not(target_arch = "wasm32"))]
pub fn duel_class() -> String {
    std::env::args()
        .find_map(|arg| arg.strip_prefix("--class=").map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn duel_piece(slot: &str) -> String {
    let prefix = format!("--{slot}=");
    std::env::args()
        .find_map(|arg| arg.strip_prefix(&prefix).map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn duel_cards() -> String {
    std::env::args()
        .find_map(|arg| arg.strip_prefix("--cards=").map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn is_chapter2() -> bool {
    std::env::args().any(|arg| arg == "--chapter2")
}
#[cfg(not(target_arch = "wasm32"))]
pub fn is_queen() -> bool {
    is_boss() && is_chapter2() && std::env::args().any(|arg| arg == "--queen")
}

#[cfg(not(target_arch = "wasm32"))]
pub fn is_mini() -> bool {
    is_samurai() && !is_boss() && std::env::args().any(|arg| arg == "--mini")
}
