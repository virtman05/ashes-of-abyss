'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),path=require('node:path');
const root=path.join(__dirname,'..');
const src=fs.readFileSync(path.join(root,'src/samurai/group_scene.rs'),'utf8');
const start=src.indexOf('function fixedLongbowQuery('),end=src.indexOf('export function group_armored_requested()',start);
assert(start>=0&&end>start);
const js=src.slice(start,end).replaceAll('export function','function');
function query(search,embedded=false){const self={},top=embedded?{}:self,context={self,top,URLSearchParams,location:{search},group_campaign_requested:()=>false,group_v7_scene_requested:()=>false};return vm.runInNewContext(js+'\n[requested(),group_maul_requested(),group_longbow_requested()]',context);}
assert.deepEqual(Array.from(query('?group-training&class=barbarian&maul')),[true,true,false]);
for(const q of ['?group-training&class=samurai&maul','?group-training&class=barbarian&maul&checkpoint','?group-training&class=barbarian&maul&ultimate','?group-training&class=barbarian&maul&hp=1','?group-training&class=barbarian&maul&weapon=axe','?group-training&class=barbarian&maul&maul','?group-training&class=barbarian&maul&visit=abc','?group-training&class=barbarian&maul&longbow'])assert.equal(query(q)[0],false,q);
assert.equal(query('?group-training&class=barbarian&maul',true)[0],false);
assert.deepEqual(Array.from(query('?group-training&class=archer&longbow&checkpoint')),[true,false,true]);
assert.deepEqual(Array.from(query('?group-training&class=barbarian')),[true,false,false]);
const parent=fs.readFileSync(path.join(root,'web-run/group-route-v3-live-adapter.js'),'utf8'),start2=parent.indexOf('const supportedVisual='),end2=parent.indexOf('function currentV3',start2);const ctx={defaultWeapon:f=>({samurai:'katana',barbarian:'axe',archer:'recurve',mage:'staff'})[f]};const allow=vm.runInNewContext(parent.slice(start2,end2)+'\nsupportedVisual',ctx);const gear=(fighter,weapon,armor='ronin',head='plain')=>({loadout:{fighter,weapon,armor,kit:{head,hands:'plain',feet:'plain'}}});
assert.equal(allow(gear('barbarian','maul')),true);assert.equal(allow(gear('barbarian','axe')),true);assert.equal(allow(gear('barbarian','maul','guard')),false);assert.equal(allow(gear('barbarian','maul','ronin','guard')),false);assert.equal(allow(gear('samurai','maul')),false);assert.equal(allow(gear('mage','orb')),false);assert.equal(allow(gear('archer','longbow')),true);
console.log('PASS actual group Maul query/parent whitelist functions, no arbitrary loadout/HP/checkpoint/ultimate or unsupported visual');
