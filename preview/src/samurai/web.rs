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
export function is_samurai() { return new URLSearchParams(location.search).has('samurai'); }
export function duel_class() { const c=new URLSearchParams(location.search).get("class");return ["barbarian","archer","mage"].includes(c)?c:"samurai"; }
export function duel_piece(slot) { return new URLSearchParams(location.search).get(slot) || ""; }
export function duel_cards() { return new URLSearchParams(location.search).get("cards") || ""; }
export function duel_weapon() { return new URLSearchParams(location.search).get("weapon") || ""; }
export function duel_armor() { return new URLSearchParams(location.search).get("armor") || ""; }
export function duel_technique() { return new URLSearchParams(location.search).get("technique") || ""; }
export function duel_gear() { return new URLSearchParams(location.search).get("gear") || ""; }
export function is_stalker() { return is_samurai() && new URLSearchParams(location.search).has('stalker'); }
export function is_elite() { return is_samurai() && !is_stalker() && new URLSearchParams(location.search).has('elite'); }
export function is_boss() { return is_elite() && new URLSearchParams(location.search).has("boss"); }
export function is_shield() { return is_samurai() && !is_stalker() && !is_elite() && new URLSearchParams(location.search).has('shield'); }
export function is_mage() { return is_samurai() && !is_stalker() && !is_elite() && !is_shield() && new URLSearchParams(location.search).has('mage'); }
export function is_chapter2(){return is_samurai() && new URLSearchParams(location.search).has("chapter2");}
export function is_mini(){return is_samurai() && !is_boss() && new URLSearchParams(location.search).has("mini");}
export function is_queen(){return is_boss() && is_chapter2() && new URLSearchParams(location.search).has("queen");}
export function is_campaign() { return is_samurai() && new URLSearchParams(location.search).has('run'); }
export function duel_ng() {
    const raw = new URLSearchParams(location.search).get('ng') || '';
    return /^[0-4]$/.test(raw) ? Number(raw) : 0;
}
export function duel_hp() { return new URLSearchParams(location.search).get('hp') || ''; }
// A single live visit owns a versioned checkpoint. The parent stores a fresh
// lease on each iframe load; an older tab must not overwrite progress or rewards.
const checkpointKey='ashes-harness-combat-v1', runKey='ashes-harness-run-v4';
const visitParams=new URLSearchParams(location.search);
const visitToken=visitParams.get('visit')||'', visitLease=visitParams.get('lease')||'';
const identity=()=>({visit:visitToken,lease:visitLease});
const context=()=>({stalker:is_stalker(),elite:is_elite(),boss:is_boss(),shield:is_shield(),mage:is_mage(),chapter2:is_chapter2(),queen:is_queen(),mini:is_mini(),fighter:duel_class(),ng:duel_ng(),...identity()});
const hasParent=()=>parent!==window && location.origin!=='null';
const validToken=s=>/^[a-f0-9]{32}$/.test(s);
export function duel_checkpoint_active(){return is_campaign()&&hasParent();}
export function duel_checkpoint_resume(){return visitParams.get('resume')==='1';}
let latestCheckpoint='', checkpointPaused=false, checkpointFailed=false, lastCheckpointWrite=-1;
function currentVisit(){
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
    checkpointFailed=true;
    showCheckpoint('Сохранение боя недоступно или этот забег открыт в другой вкладке. Бой остановлен. Перезагрузи страницу, чтобы восстановить последнюю сохранённую позицию.','Перезагрузить',()=>{try{parent.location.reload()}catch{location.reload()}});
    return false;
}
function flushCheckpoint(){
    if(!duel_checkpoint_active()||!latestCheckpoint||checkpointFailed)return !checkpointFailed;
    try{
        if(!currentVisit())return failCheckpoint();
        localStorage.setItem(checkpointKey,JSON.stringify({token:visitToken,state:latestCheckpoint}));
        lastCheckpointWrite=performance.now();return true;
    }catch{return failCheckpoint();}
}
export function duel_checkpoint_read(){
    try{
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
    latestCheckpoint=state;
    return force||performance.now()-lastCheckpointWrite>=250?flushCheckpoint():true;
}
export function duel_checkpoint_invalid(){
    checkpointFailed=true;
    if(hasParent())parent.postMessage({type:'ashes-samurai-checkpoint-invalid',...context()},location.origin);
    showCheckpoint('Сохранение несовместимо или повреждено. Старый бой нельзя возобновить с полным здоровьем.','Перезагрузить',()=>{try{parent.location.reload()}catch{location.reload()}});
}
export function duel_checkpoint_pause(){
    checkpointPaused=true;
    showCheckpoint('Бой восстановлен без лечения. Время остановлено: оцени позицию врага и опасные зоны.','Продолжить бой',()=>{
        checkpointPaused=false;down=presses=0;stickX=stickY=0;
        document.getElementById('ashes-checkpoint-panel')?.remove();
        document.querySelector('canvas')?.focus();
    });
}
export function duel_checkpoint_can_run(){return !checkpointPaused&&!checkpointFailed&&!document.hidden;}
if(duel_checkpoint_active()){
    window.addEventListener('pagehide',flushCheckpoint);
    window.addEventListener('beforeunload',flushCheckpoint);
    document.addEventListener('visibilitychange',()=>{if(document.hidden)flushCheckpoint();});
    window.addEventListener('storage',e=>{
        if(e.key===runKey&&!currentVisit()&&!checkpointFailed&&latestCheckpoint)failCheckpoint();
    });
}
let entryOffered=false,entryAccepted=false;
export function duel_entry_ready() {
    if (!is_campaign() || !hasParent()) return true;
    if (!entryOffered && ui && document.querySelector('canvas')) {
        entryOffered=true;
        window.addEventListener('message', event => {
            if (event.origin===location.origin && event.source===parent && event.data?.type==='ashes-samurai-start'
                && event.data.visit===visitToken && event.data.lease===visitLease && currentVisit()) entryAccepted=true;
        });
        // Wait for the loaded actors and browser render, not just iframe load or WASM import.
        requestAnimationFrame(()=>requestAnimationFrame(()=>{
            if(!checkpointFailed)parent.postMessage({type:'ashes-samurai-ready',...context()},location.origin);
        }));
    }
    return entryAccepted;
}
export function duel_ultimate_available() { return !is_campaign() || visitParams.get('ult') !== '0'; }
export function duel_ultimate_used() {
    if (!is_campaign() || !hasParent()) return;
    parent.postMessage({type:'ashes-samurai-ultimate',...context()},location.origin);
}
export function duel_result(won, hp, ultimateUsed) {
    if (!hasParent() || (!won && !is_campaign())) return;
    const result=won?{type:'ashes-samurai-win',...context(),hp,ultimateUsed}:{type:'ashes-samurai-loss',...context()};
    parent.postMessage(result,location.origin);
}

const AUDIO_PREF = 'ashes-duel-audio';
const AudioType = window.AudioContext || window.webkitAudioContext;
let soundOn = true, audio, bus, noise, soundToggle, resume, pending;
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
            audio = new AudioType();
            bus = audio.createGain();
            bus.gain.value = 0.53;
            const limiter = audio.createDynamicsCompressor();
            limiter.threshold.value = -17; limiter.knee.value = 10;
            limiter.ratio.value = 5; limiter.attack.value = 0.003; limiter.release.value = 0.10;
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
            pending = undefined;
        }).catch(() => {}).finally(() => { resume = undefined; });
    } catch { resume = undefined; }
}
const FX_PREF='ashes-duel-fx-v1';
const prefersReduced=window.matchMedia?.('(prefers-reduced-motion: reduce)').matches??false;
let fx={shake:!prefersReduced,flashes:!prefersReduced};
try{const saved=JSON.parse(localStorage.getItem(FX_PREF)||'null');
 if(saved&&typeof saved.shake==='boolean'&&typeof saved.flashes==='boolean')fx=saved;}catch{}
export function duel_shake_enabled(){return fx.shake;}
export function duel_flashes_enabled(){return fx.flashes;}
function installEffects(panel){
 const box=document.createElement('details');box.id='ashes-effects';box.style.cssText='position:absolute;pointer-events:auto;top:calc(max(0px,env(safe-area-inset-top)) + 155px);left:max(12px,env(safe-area-inset-left));z-index:15;color:#f5e4ce;font:600 11px system-ui;max-width:180px';
 const summary=document.createElement('summary');summary.textContent='Эффекты';summary.style.cssText='list-style:none;padding:7px 9px;border:1px solid #9c794b;border-radius:4px;background:#211916ed;cursor:pointer;min-height:26px;box-sizing:border-box';box.append(summary);
 const content=document.createElement('div');content.style.cssText='padding:8px;background:#1a1715f2;border:1px solid #9c794b;border-radius:5px;margin-top:3px;box-shadow:0 3px 14px #0008';
 for(const [key,name] of [['shake','Тряска камеры'],['flashes','Вспышки попаданий']]){
  const label=document.createElement('label');label.style.cssText='display:flex;align-items:center;gap:6px;min-height:35px';
  const input=document.createElement('input');input.type='checkbox';input.checked=fx[key];input.addEventListener('change',()=>{fx[key]=input.checked;try{localStorage.setItem(FX_PREF,JSON.stringify(fx))}catch{}});
  label.append(input,document.createTextNode(name));content.append(label);
 }
 box.append(content);
 // Keep menu interactions out of combat input handlers; warnings remain visible.
 for(const type of ['pointerdown','pointerup','click','keydown'])box.addEventListener(type,e=>e.stopPropagation());
 panel.append(box);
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
        soundOn = !soundOn;
        try { localStorage.setItem(AUDIO_PREF,soundOn ? 'on' : 'off'); } catch {}
        if (bus) {
            bus.gain.cancelScheduledValues(audio.currentTime);
            bus.gain.setTargetAtTime(soundOn ? 0.53 : 0, audio.currentTime, 0.013);
        }
        pending = undefined;
        updateSoundToggle();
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
    window.addEventListener('pagehide',e=>{
        if (e.persisted) return;
        for (const target of targets) for (const type of types) target.removeEventListener(type,gesture,true);
        if (audio && audio.state !== 'closed') audio.close().catch(()=>{});
    });
    if (navigator.userActivation?.isActive) openAudio();
}
function env(t, duration, level, attack, source) {
    const gain = audio.createGain(), a = Math.min(attack,duration*0.4);
    gain.gain.setValueAtTime(0.0001,t);
    gain.gain.exponentialRampToValueAtTime(level,t+a);
    gain.gain.exponentialRampToValueAtTime(0.0001,t+duration);
    source.connect(gain); gain.connect(bus);
}
function grit(t, length, volume, f0, f1, q=0.9, attack=0.012, highpass=85) {
    const src = audio.createBufferSource(), tone = audio.createBiquadFilter(), hp = audio.createBiquadFilter();
    src.buffer = noise; src.connect(hp); hp.connect(tone);
    hp.type = 'highpass'; hp.frequency.value = highpass;
    tone.type = 'bandpass'; tone.Q.value = q;
    tone.frequency.setValueAtTime(f0,t); tone.frequency.exponentialRampToValueAtTime(f1,t+length);
    env(t,length,volume,attack,tone);
    src.start(t, Math.random()*0.22, length);
}
function tone(t, length, volume, f0, f1=f0, wave='sine', attack=0.005) {
    const osc = audio.createOscillator(); osc.type=wave;
    osc.frequency.setValueAtTime(f0,t); osc.frequency.exponentialRampToValueAtTime(f1,t+length);
    env(t,length,volume,attack,osc); osc.start(t); osc.stop(t+length+0.006);
}
function metal(t, strong) {
    grit(t,0.12,strong?0.34:0.22,3400,1500,1.05,0.005,460);
    for (const [hz,duration,amp] of [[831,0.24,0.096],[1439,0.20,0.064],[2331,0.16,0.041],[3307,0.12,0.026]]) {
        tone(t,duration,amp*(strong?1:0.5),hz,hz*0.99);
    }
}
export function duel_sound(event) {
    if (!soundOn || !AudioType || !audio) return;
    if (audio.state !== 'running') { if (resume) pending = {event,at:performance.now()}; return; }
    const now = audio.currentTime;
    if (now - (lastSound.get(event) ?? -1) < (event === 'step' ? 0.23 : 0.055)) return;
    lastSound.set(event,now);
    const t = now + 0.009;
    switch (event) {
        case 'king-root': tone(t,.8,.17,92,42,'triangle'); grit(t+.10,.60,.13,220,85,1.5,.04); break;
        case 'king-rot': tone(t,.8,.14,180,68,'triangle'); grit(t+.15,.65,.16,980,240,1.4,.08); break;
        case 'king-rifts': tone(t,.7,.15,70,25,'triangle'); grit(t+.10,.60,.19,360,1200,1.5,.06); break;
        case 'king-core': tone(t,.32,.11,220,330,'sine'); tone(t+.14,.45,.13,330,660,'triangle'); break;
        case 'king-cleave':
            tone(t,0.72,0.20,70,102,'triangle',0.10);grit(t+0.12,0.52,0.18,320,1230,1.8,0.16);break;
        case 'ultimate-sword': tone(t,.24,.14,220,990,'triangle'); tone(t+.18,.36,.15,660,220,'sawtooth'); break;
        case 'ultimate-sword-hit': grit(t,.18,.27,2500,270,2,.006); tone(t,.18,.11,700,140,'triangle'); break;
        case 'ultimate-quake': tone(t,.7,.17,90,35,'triangle'); grit(t,.46,.13,250,65,1.3,.04); break;
        case 'ultimate-quake-hit': grit(t,.40,.30,420,50,1.8,.008); tone(t,.5,.26,62,32,'triangle'); break;
        case 'ultimate-arrows': tone(t,.35,.12,360,1440,'triangle'); tone(t+.18,.42,.09,540,1600,'sine'); break;
        case 'ultimate-arrows-hit': grit(t,.15,.22,3400,500,1.2,.004); tone(t,.20,.10,880,440,'triangle'); break;
        case 'ultimate-star': tone(t,.85,.14,110,440,'sine'); tone(t+.16,.7,.11,220,880,'triangle'); break;
        case 'ultimate-star-hit': tone(t,.52,.22,140,35,'triangle'); grit(t,.45,.27,2500,100,2,.02); break;
        case 'queen-nova':
            tone(t,0.70,0.13,340,510,'sine',0.13);tone(t+0.10,0.59,0.10,510,765,'sine',0.09);break;
        case 'queen-echo':
            tone(t,0.23,0.13,620,410,'triangle',0.025);tone(t+0.14,0.30,0.10,830,550,'sine',0.035);break;
        case 'magic': tone(t,0.22,0.16,550,170,'sine',0.02);grit(t+0.035,0.18,0.19,1800,680,1.3,0.035);break;
        case 'arrow': grit(t,0.12,0.28,2700,620,0.95,0.004); tone(t,0.09,0.12,290,140,'triangle'); break;
        case 'arrow-pierce': grit(t,.26,.34,1600,390,1.3,.008); tone(t,.21,.15,175,580,'triangle'); break;
        case 'arrow-volley': grit(t,.16,.22,3100,740,1.1,.008); tone(t,.15,.075,440,660,'triangle'); tone(t+.035,.12,.055,660,880); break;
        case 'arrow-rain-final': grit(t,.35,.30,1800,120,1.7,.008); tone(t,.42,.18,360,90,'triangle'); tone(t,.2,.08,880,440); break;
        case 'bastion-followup': grit(t,.40,.22,240,1000,1.6,.035); tone(t,.35,.17,95,170,'triangle'); break;
        case 'backstep': grit(t,.13,.20,1800,290,1.2,.009); tone(t,.13,.08,230,110,'triangle'); break;
        case 'miss': grit(t,.085,.075,1500,650,.9,.008); break;
        case 'link': tone(t,0.12,0.08,660,990,'triangle',0.009); break;
        case 'axe-slash': grit(t,0.26,0.32,720,170,1.3,0.035); tone(t+0.12,0.14,0.10,125,70,'triangle'); break;
        case 'slash':
            grit(t,0.235,0.34,2050,390,1.25,0.032,110); grit(t+0.043,0.11,0.12,3650,1210,0.85,0.016,660); break;
        case 'dash':
            grit(t,0.31,0.37,960,270,0.90,0.025); grit(t+0.075,0.15,0.16,3000,890,1.2,0.022,560); break;
        case 'sweep':
            grit(t,0.41,0.49,1710,215,1.0,0.060); grit(t+0.075,0.29,0.17,3540,680,1.5,0.045,470); break;
        case 'hit-target': metal(t,false); tone(t,0.13,0.21,132,59,'triangle'); break;
        case 'hit-flesh': grit(t,.12,.25,720,160,1.15,.008); tone(t,.10,.12,145,78,'triangle'); break;
        case 'hit-flesh-heavy': grit(t,.24,.31,510,100,1.2,.006); tone(t,.21,.23,90,35,'triangle'); break;
        case 'hit-player-heavy': grit(t,.25,.36,440,110,1.2,.007); tone(t,.24,.27,112,42,'triangle'); break;
        case 'heavy-impact': metal(t,true); grit(t,0.27,0.36,570,98,1.15,0.012); tone(t,0.28,0.30,98,41,'triangle',0.009); break;
        case 'spell-impact': tone(t,0.25,0.18,580,128,'sine',0.025); grit(t+0.02,0.14,0.22,2200,640,1.5,0.018); break;
        case 'hit-player': grit(t,0.18,0.32,720,240,1.2,0.012); tone(t,0.16,0.26,108,49,'triangle'); break;
        case 'parry': metal(t,true); metal(t+0.032,false); break;
        case 'dodge':
            grit(t,0.27,0.25,920,175,0.95,0.033); grit(t+0.115,0.15,0.18,410,155,1.1); break;
        case 'warning':
            grit(t,0.27,0.16,530,1210,1.6,0.043); tone(t,0.28,0.11,101,154,'triangle',0.066); break;
        case 'lunge-warning':
            grit(t,0.32,0.21,430,1800,1.4,0.065); tone(t,0.22,0.12,83,142,'triangle',0.056);
            tone(t+0.13,0.24,0.09,143,194,'sine',0.059); break;
        case 'step':
            grit(t,0.10,0.11,645,190,1.2,0.009); tone(t,0.066,0.067,78,50,'triangle'); break;
        case 'victory':
            for (const [offset,hz] of [[0,195.998],[0.12,293.665],[0.26,391.995]]) {
                tone(t+offset,0.36,0.083,hz,hz,'triangle',0.014); tone(t+offset,0.22,0.036,hz*2.013);
            } break;
        case 'defeat':
            tone(t,0.37,0.14,146.83,134,'triangle',0.033);
            tone(t+0.14,0.42,0.11,97.999,69.296,'sine',0.036);
    }
}
export function duel_status(text, technique) {
    const node = document.getElementById('ashes-duel-status');
    if (node && node.textContent !== text) node.textContent = text;
    const hint = document.getElementById('ashes-duel-technique');
    if (hint && hint.textContent !== technique) hint.textContent = technique;
}
export function duel_controls(gearId, gearLabel) {
    if (ui) return ui.touch;
    const barbarian=duel_class()==="barbarian",archer=duel_class()==="archer",magician=duel_class()==="mage";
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
    gear.dataset.gear = gearId || 'standard';
    gear.classList.toggle('duel-sr-only', !gearId);
    const ultimateName = magician?'Падение звезды':archer?'Небесный ливень':barbarian?'Раскол земли':'Лунный разлом';
    const ultimateButton=document.createElement('button');
    ultimateButton.id='ashes-ultimate'; ultimateButton.type='button'; ultimateButton.setAttribute('aria-label','Ульта: '+ultimateName);
    ultimateButton.innerHTML='<small class="ultimate-prefix">✦ '+(touch?'УЛЬТА':'УЛЬТА · F')+'</small><strong>'+ultimateName+'</strong><small class="ultimate-state">Готова</small>';
    const ultimateHint=ultimateButton.querySelector('.ultimate-state');
    ultimateButton.addEventListener('pointerdown',e=>{if(e.pointerType==='mouse'&&e.button!==0)return;e.preventDefault();e.stopPropagation();presses|=1024;});
    ultimateButton.addEventListener('click',e=>{if(e.detail===0)presses|=1024;});
    document.addEventListener('keydown',e=>{if(e.code==='KeyF'&&!e.repeat){presses|=1024;}},true);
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
      .is-touch #ashes-ultimate{bottom:calc(max(0px,env(safe-area-inset-bottom)) + 178px);min-width:72px;max-width:110px;min-height:58px;font-size:10px}
      @media(min-width:560px) and (max-height:500px){.is-touch #ashes-ultimate{bottom:calc(max(0px,env(safe-area-inset-bottom)) + 152px)}}
      #ashes-duel-overlay {position:fixed;inset:0;pointer-events:none;z-index:12;color:#f5e4ce;font:600 12px system-ui}
      .duel-sr-only {position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
      .duel-version,.duel-vigor {position:absolute;left:50%;transform:translateX(-50%);width:max-content;
        max-width:90vw;background:#13111be8;border:1px solid #756254;border-radius:20px;padding:3px 9px}
      #ashes-duel-mana{accent-color:#bfa2ff} #ashes-duel-mana::-webkit-meter-optimum-value{background:#a78af6}
      .duel-version {top:max(5px,env(safe-area-inset-top));color:#f4cc9d;letter-spacing:.07em;font-size:10px}
      #ashes-duel-gear:not(.duel-sr-only) {position:absolute;top:calc(max(0px,env(safe-area-inset-top)) + 27px);
        left:50%;transform:translateX(-50%);width:max-content;max-width:90vw;text-align:center;padding:3px 8px;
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
      @media(min-width:560px) and (max-height:500px){
        #ashes-duel-overlay.is-touch #ashes-duel-technique:not(:empty){bottom:calc(max(0px,env(safe-area-inset-bottom)) + 50px)}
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
        node.setAttribute('aria-label',movement ? 'Движение самурая' : 'Приёмы самурая');
        for (const [label, name, bit, detail] of specs) {
            const b = document.createElement('button'); b.type='button'; b.textContent=label;
            b.setAttribute('aria-label',name); b.dataset.action=String(bit);
            if (movement) b.style.gridArea=detail;
            else {
                const hint = document.createElement('small');
                const tracked = bit === 64 || bit === 256 || bit === 512 || ((archer||magician) && bit === 32);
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
    const actions=magician?ACTIONS.map(a=>a[2]===16?['Искра','Искра',16,'ЛКМ / X']:a[2]===32?['Барьер','Барьер',32,'ПКМ / C']:a[2]===64?['Копьё','Копьё молнии',64,'Q']:a[2]===512?['Буря','Буря пепла',512,'E']:a):archer?ACTIONS.map(a=>a[2]===16?['Стрела','Стрела',16,'Удерж. ЛКМ/X']:a[2]===32?['Отскок','Отскок',32,'ПКМ / C']:a[2]===64?['Пробой','Пробивная стрела',64,'Q']:a[2]===512?['Веер','Веер стрел',512,'E']:a):barbarian?ACTIONS.map(a=>a[2]===32?['Блок','Блокировать',32,'ПКМ / C']:a[2]===512?['Раскол','Раскол',512,'E']:a):ACTIONS;
    pad('ashes-duel-actions', is_campaign() ? actions.filter(action => action[2] !== 128) : actions, false);
    ui = {touch,statuses,meter:document.getElementById('ashes-duel-stamina'),ultimateButton,ultimateHint,ultimateName};
    return touch;
}
export function duel_hud(stamina, dodge, skill1, skill2, rage, defense, mana) {
    if (!ui) return;
    const pct = Math.round(Math.max(0, Math.min(1, stamina)) * 100);
    if (ui.meter.value !== pct) ui.meter.value = pct;
    const rageMeter=document.getElementById("ashes-duel-rage"); if(rageMeter && rageMeter.value!==rage)rageMeter.value=rage;
    const manaMeter=document.getElementById("ashes-duel-mana");if(manaMeter)manaMeter.value=Math.round(mana);
    for (const [bit, seconds] of [[256,dodge],[64,skill1],[512,skill2],...(["archer","mage"].includes(duel_class())?[[32,defense]]:[])]) {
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
    if (!ui) return;
    const label=state===0?'Готова':state===1?'Потрачена':state===2?'Откат: 1 бой':state===3?'Выполняется':state===5?'В очереди':'Можно подготовить';
    ui.ultimateButton.dataset.ready=String(state===0||state===4);
    if(ui.ultimateHint.textContent!==label)ui.ultimateHint.textContent=label;
    ui.ultimateButton.title=ui.ultimateName+' · '+label;
    ui.ultimateButton.setAttribute('aria-description', label);
}
// Explicitly opt-in, read-only browser diagnostic stream. No game state is writable.
export function duel_telemetry_enabled() { return window.__ashesTelemetry === true; }
export function duel_telemetry(t,phase,playerHp,enemyHp,px,pz,ex,ez,stamina,playerPose,enemyPose,cue,incoming,miss,reflected,returnedHit,released,ultimateBits,periodic,anchorX,anchorZ,stuck) {
    window.dispatchEvent(new CustomEvent("ashes-combat-telemetry",{detail:{t,phase,playerHp,enemyHp,px,pz,ex,ez,stamina,playerPose,enemyPose,cue,incoming,miss,reflected,returnedHit,released,ultimateBits,periodic,anchorX:Number.isFinite(anchorX)?anchorX:null,anchorZ:Number.isFinite(anchorZ)?anchorZ:null,stuck}}));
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
    pub fn duel_result(won: bool, hp: u8, ultimate_used: bool);
    pub fn duel_ultimate_available() -> bool;
    pub fn duel_ultimate_used();
    pub fn duel_ultimate_hud(state: u8);
    pub fn duel_status(text: &str, technique: &str);
    pub fn duel_controls(gear_id: &str, gear_label: &str) -> bool;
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
pub fn duel_shake_enabled() -> bool {
    true
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_flashes_enabled() -> bool {
    true
}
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
