/* Execute the exact inline controls constructor with disposable mocked DOM.
 * Checks class labels/hold mechanics, not real WebGL/browser layout. The
 * actual group plugin selects BowVisualPlugin from its typed admitted core. */
'use strict';
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm'),assert=require('node:assert/strict');
const web=fs.readFileSync(path.join(__dirname,'../src/samurai/web.rs'),'utf8');
const core=fs.readFileSync(path.join(__dirname,'../src/samurai/group_scene.rs'),'utf8');
const actions=web.slice(web.indexOf('const ACTIONS = ['),web.indexOf('];',web.indexOf('const ACTIONS = ['))+2);
const query=web.match(/export function duel_class\(\) \{[^\n]+\}/)[0]+"\n"+web.match(/export function duel_weapon\(\) \{[^\n]+\}/)[0]+"\n"+web.match(/export function duel_technique\(\) \{[^\n]+\}/)[0]+"\n"+web.match(/export function duel_piece\(slot\) \{[\s\S]*?\n\}/)[0];
const controls=web.slice(web.indexOf('export function duel_controls(gearId'),web.indexOf('export function duel_hud(stamina')).replace(/^export /gm,'');
function construct(search,explicit,touch=false){
 const all=[];
 function element(tag){
  const n={tag,children:[],attrs:{},dataset:{},style:{},events:{},classList:{toggle(){},add(){}},textContent:'',innerHTML:'',
   append(...kids){for(const k of kids){if(k.parent)k.parent.children=k.parent.children.filter(x=>x!==k);k.parent=n;n.children.push(k);}},
   setAttribute(k,v){n.attrs[k]=v;},addEventListener(k,f){n.events[k]=f;},setPointerCapture(){},
   querySelector(sel){
    const find=x=>sel.startsWith('#')?x.id===sel.slice(1):sel.startsWith('[data-action=')?x.dataset.action===sel.match(/"([^"]+)"/)[1]:x.selector===sel;
    const walk=x=>x.children.find(y=>find(y))||x.children.map(walk).find(Boolean);
    let result=walk(n);if(result)return result;
    if(sel==='#ashes-duel-gear'||sel==='.ultimate-state'){result=element('span');result.selector=sel;if(sel.startsWith('#'))result.id=sel.slice(1);n.append(result);return result;}
    return null;
   }
  };all.push(n);return n;
 }
 const body=element('body'),head=element('head');
 const sandbox={URLSearchParams,location:{search},matchMedia:()=>({matches:touch}),navigator:{maxTouchPoints:touch?1:0},
  document:{body,head,createElement:element,addEventListener(){},getElementById:id=>all.find(n=>n.id===id)||element('meter')},
  window:{addEventListener(){}},installAudio(){},installEffects(){},is_campaign:()=>false};
 vm.createContext(sandbox);
 vm.runInContext('let ui=null,down=0,presses=0,stickX=0,stickY=0,routeV3Entry=null;'+actions+'\n'+query.replace(/^export /gm,'')+'\n'+controls+'\nglobalThis.bits=()=>({down,presses});',sandbox);
 if(explicit===null)sandbox.duel_controls('standard','group');else sandbox.duel_controls_for_class('standard','group',explicit);
 return {all,body,sandbox};
}
const v3='?group-route-v3-dev=&visit=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa&lease=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb';
for(const touch of [false,true]){
 const actual=construct(v3,'archer',touch);
 assert.equal(actual.sandbox.duel_class(),'samurai','V3 intentionally has no query class');
 const ult=actual.all.find(n=>n.id==='ashes-ultimate'),pad=actual.all.find(n=>n.id==='ashes-duel-actions');
 assert.equal(ult.attrs['aria-label'],'Ульта: Небесный ливень');
 assert.equal(pad.attrs['aria-label'],'Приёмы Эйрин');
 const action=bit=>actual.all.find(n=>n.dataset.action===String(bit));
 assert.equal(action(16).attrs['aria-label'],'Стрела');assert.equal(action(32).attrs['aria-label'],'Отскок');assert.equal(action(64).attrs['aria-label'],'Пробивная стрела');assert.equal(action(512).attrs['aria-label'],'Веер стрел');
 const event={pointerType:'touch',pointerId:5,preventDefault(){},stopPropagation(){}};
 action(16).events.pointerdown(event);assert.equal(actual.sandbox.bits().down,16);action(16).events.pointerup(event);assert.equal(actual.sandbox.bits().down,0);
 // New alternate kits use the normal query adapter; strict group does not
 // derive weapon from arbitrary URL parameters.
 for(const [weapon,names] of [['crossbow',['Рунный болт','Печать пробоя','Кристальный каскад']],['arcane-pistol',['Арканная искра','Импульс разлома','Арканная россыпь']]]){
  const normal=construct('?class=archer&weapon='+weapon,null,touch),forged=construct(v3+'&weapon='+weapon,'archer',touch);
  assert.deepEqual([16,64,512].map(bit=>normal.all.find(n=>n.dataset.action===String(bit)).attrs['aria-label']),names);
  assert.deepEqual([16,64,512].map(bit=>forged.all.find(n=>n.dataset.action===String(bit)).attrs['aria-label']),['Стрела','Пробивная стрела','Веер стрел']);
 }
 for(const [fighter,technique,name,base] of [['samurai','lunar-cleave','Лунная дуга','Круговой взмах'],['barbarian','forward-fracture','Разлом земли','Раскол'],['mage','void-nova','Пульс пустоты','Буря пепла'],['archer','snare-star','Ловчая звезда','Веер стрел']]){
  const normal=construct('?class='+fighter+'&technique='+technique,null,touch),forged=construct(v3+'&technique='+technique,fighter,touch);
  assert.equal(normal.all.find(n=>n.dataset.action==='512').attrs['aria-label'],name);
  assert.equal(forged.all.find(n=>n.dataset.action==='512').attrs['aria-label'],base);
 }
 for(const [fighter,qSkill,technique,qName,eName] of [['samurai','moon-crescent','lunar-cleave','Лунный серп','Лунная дуга'],['barbarian','ground-smash','forward-fracture','Сотрясение','Разлом земли']]){
  const normal=construct('?class='+fighter+'&qSkill='+qSkill+'&technique='+technique,null,touch),forged=construct(v3+'&qSkill='+qSkill+'&technique='+technique,fighter,touch);
  assert.equal(normal.all.find(n=>n.dataset.action==='64').attrs['aria-label'],qName);
  assert.equal(normal.all.find(n=>n.dataset.action==='512').attrs['aria-label'],eName);
  assert.equal(forged.all.find(n=>n.dataset.action==='64').attrs['aria-label'],'Рывок с ударом');
 }
 for(const [fighter,qSkill,name,base] of [["mage","star-charges","Три звёздных заряда","Копьё молнии"],["archer","moon-thread","Нить луны","Пробивная стрела"]]){
  const normal=construct('?class='+fighter+'&qSkill='+qSkill,null,touch),forged=construct(v3+'&qSkill='+qSkill,fighter,touch);
  assert.equal(normal.all.find(n=>n.dataset.action==='64').attrs['aria-label'],name);
  assert.equal(forged.all.find(n=>n.dataset.action==='64').attrs['aria-label'],base);
 }
 // Normal/legacy query-wrapper behavior preserved for all classes.
 for(const [fighter,ultimate,first] of [['archer','Небесный ливень','Стрела'],['mage','Падение звезды','Искра'],['barbarian','Раскол земли','Удар'],['samurai','Лунный разлом','Удар']]){
  const old=construct('?class='+fighter,null,touch),typed=construct(v3,fighter,touch);
  const oldU=old.all.find(n=>n.id==='ashes-ultimate'),newU=typed.all.find(n=>n.id==='ashes-ultimate');
  assert.equal(oldU.attrs['aria-label'],'Ульта: '+ultimate);assert.equal(newU.attrs['aria-label'],oldU.attrs['aria-label']);
  assert.deepEqual(typed.all.filter(n=>n.dataset.action).map(n=>n.attrs['aria-label']),old.all.filter(n=>n.dataset.action).map(n=>n.attrs['aria-label']));
  const panel=typed.all.find(n=>n.id==='ashes-duel-overlay');
  assert.equal(panel.innerHTML.includes('id="ashes-duel-mana"'),fighter==='mage');
  assert.equal(panel.innerHTML.includes('id="ashes-duel-rage"'),fighter==='barbarian');
 }
}
assert.equal(construct(v3,'invalid').all.some(n=>n.id==='ashes-duel-overlay'),false);
const plugin=core.slice(core.indexOf('impl Plugin for GroupScenePlugin'),core.indexOf('#[derive(Resource)]\nstruct GroupArena'));
assert(plugin.includes('app.init_resource::<GroupArena>();'));
assert(plugin.includes('app.world().resource::<GroupArena>().core.player().class == FighterClass::Archer'));
assert(!plugin.includes('web::duel_class()'));
assert(core.includes('web::duel_controls_for_class('));
console.log('PASS actual inline explicit typed controls (V3 no query class) all four classes desktop/touch, Archer hold/release, old query parity; source typed real BowVisualPlugin registration. No browser/WASM claim.');
