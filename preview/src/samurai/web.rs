#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(inline_js = r#"
let down = 0, presses = 0;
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
    const status = document.createElement('span');
    status.id = 'ashes-duel-status';
    status.setAttribute('role','status');
    status.style.cssText = 'position:fixed;left:0;top:0;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap;pointer-events:none';
    document.body.append(status);
    document.addEventListener('contextmenu', event => { if (event.target instanceof HTMLCanvasElement) event.preventDefault(); });
    const active = new Map();
    function clear() { active.clear(); down = presses = 0; }
    window.addEventListener('blur', clear);
    document.addEventListener('visibilitychange', () => { if (document.hidden) clear(); });
    if (!(matchMedia('(pointer:coarse)').matches || navigator.maxTouchPoints > 0)) return false;
    const style = document.createElement('style');
    style.textContent = `
      .ashes-duel-pad { position:fixed; bottom:max(10px,env(safe-area-inset-bottom)); z-index:12; display:grid;
        gap:5px; user-select:none; -webkit-user-select:none; touch-action:none }
      .ashes-duel-pad button { appearance:none; padding:0; min-width:44px; min-height:44px; color:#f3dcc3;
        background:#15131bcc; border:1px solid #b98f73; border-radius:11px; font:600 12px system-ui; touch-action:none }
      .ashes-duel-pad button:active { background:#795745 }
      #ashes-duel-move { left:max(10px,env(safe-area-inset-left)); grid-template-columns:repeat(3,44px) }
      #ashes-duel-actions { right:max(10px,env(safe-area-inset-right)); grid-template-columns:repeat(2,minmax(56px,1fr)) }
    `;
    document.head.append(style);
    function recalc() { down = Array.from(active.values()).reduce((a,b)=>a|b,0); }
    function pad(id, specs) {
        const node = document.createElement('div'); node.className = 'ashes-duel-pad'; node.id = id;
        for (const [label, name, bit, cell] of specs) {
            const b = document.createElement('button'); b.type='button'; b.textContent=label;
            b.setAttribute('aria-label',name);
            if (cell) b.style.gridArea=cell;
            b.addEventListener('pointerdown', e => {
                e.preventDefault(); b.setPointerCapture(e.pointerId);
                if (bit < 16) { active.set(e.pointerId,bit); recalc(); } else presses |= bit;
            });
            for (const ev of ['pointerup','pointercancel','lostpointercapture']) {
                b.addEventListener(ev,e => { active.delete(e.pointerId); recalc(); });
            }
            b.addEventListener('click',e => { if (e.detail === 0 && bit >= 16) presses |= bit; });
            node.append(b);
        }
        document.body.append(node);
    }
    pad('ashes-duel-move', [['↑','Вперёд',1,'1 / 2'],['↓','Назад',2,'2 / 2'],['←','Влево',4,'2 / 1'],['→','Вправо',8,'2 / 3']]);
    pad('ashes-duel-actions', [['Удар','Удар',16],['Парир.','Парировать',32],['Рывок','Рывок с ударом',64],['Заново','Начать заново',128]]);
    return true;
}
export function duel_read_controls() { const bits = down | presses; presses = 0; return bits; }
"#)]
extern "C" {
    pub fn is_samurai() -> bool;
    pub fn samurai_win();
    pub fn duel_status(text: &str);
    pub fn duel_controls() -> bool;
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
pub fn duel_controls() -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
pub fn duel_read_controls() -> u32 {
    0
}
