/* Exact inline HUD function in isolated mocked DOM, not game/browser proof. */
'use strict';
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),assert=require('node:assert/strict');
const text=fs.readFileSync(path.join(__dirname,'../src/samurai/web.rs'),'utf8');
const start=text.indexOf('export function duel_ultimate_hud(state)'),end=text.indexOf('export function duel_telemetry_enabled',start);
assert(start>=0&&end>start);
const src=text.slice(start,end).replace(/^export /gm,'');
const full=['Готова','Потрачена','Откат: 1 бой','Выполняется','Можно подготовить','В очереди'];
const short=['Готова','Нет заряда','Откат: 1 бой','Идёт','Можно нажать','В очереди'];
for(const touch of [false,true]){
 let writes=0,txt='',title='',attrs={},ready='';
 const ui={touch,ultimateName:'Падение звезды',ultimateHint:{get textContent(){return txt},set textContent(v){txt=v;writes++}},ultimateButton:{dataset:{get ready(){return ready},set ready(v){ready=v;writes++}},get title(){return title},set title(v){title=v;writes++},setAttribute(k,v){attrs[k]=v;writes++}}};
 const sandbox={ui};vm.createContext(sandbox);vm.runInContext(src+'\nglobalThis.hud=duel_ultimate_hud;',sandbox);
 for(let i=0;i<6;i++){
  sandbox.hud(i);assert.equal(txt,(touch?short:full)[i]);assert.equal(attrs['aria-description'],full[i]);assert.equal(title,'Падение звезды · '+full[i]);assert.equal(ready,String(i===0||i===4));
  const n=writes;for(let j=0;j<60;j++)sandbox.hud(i);assert.equal(writes,n,'identical state cannot dirty DOM');
 }
}
console.log('PASS six exact HUD states, concise touch-only text, desktop labels intact, title/aria full, ready semantics unchanged and 60 repeated states no DOM writes');
