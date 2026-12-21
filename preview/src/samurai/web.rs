#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(inline_js = r#"
let down = 0, presses = 0, ui;
const TOUCH_DIRS = [['↑','Вперёд',1,'1 / 2'],['↓','Назад',2,'2 / 2'],['←','Влево',4,'2 / 1'],['→','Вправо',8,'2 / 3']];
const ACTIONS = [
    ['Удар','Удар',16,'ЛКМ / X'],
    ['Парир.','Парировать',32,'ПКМ / C'],
    ['Кувырок','Уворот',256,'Пробел'],
    ['Рывок','Рывок с ударом',64,'Q'],
    ['Взмах','Круговой взмах',512,'E'],
    ['Заново','Начать заново',128,'R'],
];
export function is_samurai() { return new URLSearchParams(location.search).has('samurai'); }
export function samurai_win() {
    if (parent !== window && location.origin !== 'null') {
        parent.postMessage({type:'ashes-samurai-win'}, location.origin);
    }
}
export function duel_status(text) {
    const node = document.getElementById('ashes-duel-status');
    if (node && node.textContent !== text) node.textContent = text;
}
export function duel_controls() {
    if (ui) return ui.touch;
    const touch = matchMedia('(pointer:coarse)').matches || navigator.maxTouchPoints > 0;
    const panel = document.createElement('div');
    panel.id = 'ashes-duel-overlay';
    panel.className = touch ? 'is-touch' : 'is-desktop';
    panel.innerHTML = `
      <span id="ashes-duel-status" role="status" class="duel-sr-only"></span>
      <span class="duel-version">ALPHA 0.32.2</span>
      <div class="duel-vigor"><label for="ashes-duel-stamina">Выносливость</label>
        <meter id="ashes-duel-stamina" min="0" max="100" value="100">100%</meter></div>`;
    document.body.append(panel);
    document.addEventListener('contextmenu', event => { if (event.target instanceof HTMLCanvasElement || panel.contains(event.target)) event.preventDefault(); });
    const style = document.createElement('style');
    style.textContent = `
      #ashes-duel-overlay {position:fixed;inset:0;pointer-events:none;z-index:12;color:#f5e4ce;font:600 12px system-ui}
      .duel-sr-only {position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
      .duel-version,.duel-vigor {position:absolute;left:50%;transform:translateX(-50%);width:max-content;
        max-width:90vw;background:#13111be8;border:1px solid #756254;border-radius:20px;padding:3px 9px}
      .duel-version {top:max(5px,env(safe-area-inset-top));color:#f4cc9d;letter-spacing:.07em;font-size:10px}
      .duel-vigor {bottom:calc(max(10px,env(safe-area-inset-bottom)) + 53px);display:flex;align-items:center;gap:7px}
      .is-touch .duel-vigor {bottom:calc(max(10px,env(safe-area-inset-bottom)) + 101px)}
      .duel-vigor meter {width:clamp(72px,18vw,138px);height:11px;accent-color:#e4b46c}
      .duel-vigor meter::-webkit-meter-optimum-value {background:#e4b46c}
      .ashes-duel-pad {position:absolute;bottom:max(10px,env(safe-area-inset-bottom));display:grid;gap:4px;
        user-select:none;-webkit-user-select:none;touch-action:none;pointer-events:auto}
      .ashes-duel-pad button {appearance:none;display:flex;flex-direction:column;justify-content:center;align-items:center;
        padding:2px 6px;min-width:44px;min-height:44px;color:#ffe8ce;background:#15131bea;
        border:1px solid #b99275;border-radius:10px;font:650 12px/1.1 system-ui;cursor:pointer;touch-action:none}
      .ashes-duel-pad button small {font:600 10px/1.1 system-ui;color:#f2cfa6;padding-top:3px}
      .ashes-duel-pad button[data-ready="false"] {background:#221c22;border-color:#967a6c}
      .ashes-duel-pad button[data-ready="false"] small {color:#ebc0a3}
      .ashes-duel-pad button:active {background:#795745}
      .ashes-duel-pad button:focus-visible {outline:2px solid #f4cb92;outline-offset:1px}
      #ashes-duel-move {left:max(5px,env(safe-area-inset-left));grid-template-columns:repeat(3,44px)}
      #ashes-duel-move button {font-size:18px}
      .is-touch #ashes-duel-actions {right:max(5px,env(safe-area-inset-right));grid-template-columns:repeat(3,minmax(46px,1fr))}
      .is-touch #ashes-duel-actions button {padding:2px 3px;font-size:11px}
      .is-desktop #ashes-duel-actions {left:50%;transform:translateX(-50%);grid-template-columns:repeat(6,minmax(63px,1fr))}
      @media(max-width:425px) {
        .is-desktop #ashes-duel-actions {grid-template-columns:repeat(3,minmax(80px,1fr))}
        .is-desktop .duel-vigor {bottom:calc(max(10px,env(safe-area-inset-bottom)) + 101px)}
      }
    `;
    document.head.append(style);
    const active = new Map(), statuses = new Map();
    const recalc = () => { down = Array.from(active.values()).reduce((a,b)=>a|b,0); };
    const clear = () => { active.clear(); down = presses = 0; };
    window.addEventListener('blur', clear);
    document.addEventListener('visibilitychange', () => { if (document.hidden) clear(); });
    function pad(id, specs, movement) {
        const node = document.createElement('div'); node.className = 'ashes-duel-pad'; node.id = id;
        node.setAttribute('role','group');
        node.setAttribute('aria-label',movement ? 'Движение самурая' : 'Приёмы самурая');
        for (const [label, name, bit, detail] of specs) {
            const b = document.createElement('button'); b.type='button'; b.textContent=label;
            b.setAttribute('aria-label',name);
            if (movement) b.style.gridArea=detail;
            else {
                const hint = document.createElement('small');
                const tracked = bit === 64 || bit === 256 || bit === 512;
                hint.textContent = touch ? (tracked ? 'Готов' : '') : detail;
                if (hint.textContent || tracked) b.append(hint);
                if (tracked) statuses.set(bit,{b,hint,key:touch ? '' : detail,name});
            }
            b.addEventListener('pointerdown', e => {
                if (e.pointerType === 'mouse' && e.button !== 0) return;
                e.preventDefault(); e.stopPropagation();
                if (movement) {
                    b.setPointerCapture(e.pointerId);
                    active.set(e.pointerId,bit); recalc();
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
    if (touch) pad('ashes-duel-move', TOUCH_DIRS, true);
    pad('ashes-duel-actions', ACTIONS, false);
    ui = {touch,statuses,meter:document.getElementById('ashes-duel-stamina')};
    return touch;
}
export function duel_hud(stamina, dodge, skill1, skill2) {
    if (!ui) return;
    const pct = Math.round(Math.max(0, Math.min(1, stamina)) * 100);
    if (ui.meter.value !== pct) ui.meter.value = pct;
    for (const [bit, seconds] of [[256,dodge],[64,skill1],[512,skill2]]) {
        const {b,hint,key,name} = ui.statuses.get(bit);
        const status = seconds < 0 ? 'Не готов' : seconds > 0 ? Math.ceil(seconds * 10) / 10 + ' с' : 'Готов';
        const label = key ? key + ' · ' + status : status;
        if (hint.textContent !== label) {
            hint.textContent = label;
            b.dataset.ready = String(seconds === 0);
            b.title = name + ': ' + (seconds < 0 ? 'Недоступно' : status);
        }
    }
}
export function duel_read_controls() { const bits = down | presses; presses = 0; return bits; }
"#)]
extern "C" {
    pub fn is_samurai() -> bool;
    pub fn samurai_win();
    pub fn duel_status(text: &str);
    pub fn duel_controls() -> bool;
    pub fn duel_hud(stamina: f32, dodge_ready_s: f32, skill1_ready_s: f32, skill2_ready_s: f32);
    pub fn duel_read_controls() -> u32;
}

#[cfg(not(target_arch = "wasm32"))]
pub fn is_samurai() -> bool {
    std::env::args().any(|arg| arg == "--samurai")
}
#[cfg(not(target_arch = "wasm32"))]
pub fn samurai_win() {}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_status(_: &str) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_hud(_: f32, _: f32, _: f32, _: f32) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_controls() -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_read_controls() -> u32 {
    0
}
