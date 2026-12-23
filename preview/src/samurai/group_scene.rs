//! Feature-gated direct-entry two-opponent training. This plugin never starts
//! the normal Duel Arena, checkpoint bridge, campaign or reward systems.
#[allow(dead_code)] // Same sculpt asset code, only two forms used by this lab.
#[path = "boss_model.rs"]
mod group_sculpt;

use super::{
    duel::{
        dodge_heading,
        group_core::{
            ConfiguredGroupEntry, EnemyKind, EnemyPose, FrameEvents, GroupTraining,
            ScaledGroupEntry, ShieldStance, StandardGroupEntry,
        },
        Cue, FighterClass, Keys, Move, SetPiece, Shot, Weapon, ARENA_HALF_WIDTH, ARENA_Z_MAX,
        ARENA_Z_MIN, HEAVY_CONTACT, LIGHT_CONTACT,
    },
    floor_mesh, web,
};
use bevy::{
    animation::{graph::AnimationNodeIndex, transition::AnimationTransitions, RepeatAnimation},
    asset::LoadState,
    core_pipeline::tonemapping::Tonemapping,
    gltf::Gltf,
    prelude::*,
    render::{mesh::Indices, render_asset::RenderAssetUsages, render_resource::PrimitiveTopology},
    scene::SceneInstanceReady,
};
use std::{collections::HashMap, time::Duration};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(inline_js = r#"
// Embedded harness is a separate gated artifact and exact same-origin parent
// page, never the main campaign iframe or arbitrary DEV query.
const devParams=new URLSearchParams(location.search);
const devToken=devParams.get('visit')||'',devLease=devParams.get('lease')||'',devFighter=devParams.get('class')||'';
const devRunKey='ashes-group-campaign-dev-v1';
const devProfile=devParams.has('entry')?devParams.get('entry'):'full';
const devProfileOf=x=>x?.entryProfile===undefined?'full':x.entryProfile;
const devEntryHp=Object.freeze({samurai:100,barbarian:120,archer:90,mage:85});
const devTokenValid=x=>typeof x==='string'&&/^[a-f0-9]{32}$/.test(x);
export function group_campaign_requested(){
  try{
    return self!==top && parent===top && parent.location.origin===location.origin &&
      /\/group-campaign-dev\/(?:index\.html)?$/.test(parent.location.pathname) &&
      ['samurai','barbarian','archer','mage'].includes(devFighter) && devParams.has('group-campaign-dev') &&
      devTokenValid(devToken)&&devTokenValid(devLease) &&
      [...devParams.keys()].every(k=>['group-campaign-dev','class','visit','lease','entry'].includes(k)) &&
      ['group-campaign-dev','class','visit','lease'].every(k=>devParams.getAll(k).length===1) &&
      devParams.getAll('entry').length<=1 && (!devParams.has('entry')||['wounded','ng2'].includes(devProfile));
  }catch{return false;}
}
const devCPKey=()=> 'ashes-group-campaign-dev-cp-v1:'+devToken+':'+devLease;
function devCurrent(){
  if(!group_campaign_requested())return null;
  try{
    const r=JSON.parse(localStorage.getItem(devRunKey)||'null');
    return r?.version===1&&r.status==='active'&&r.fighter===devFighter&&devProfileOf(r)===devProfile&&r.reward===0&&r.token===devToken&&r.lease===devLease&&typeof r.started==='boolean'?r:null;
  }catch{return null;}
}
// New V7 codec bridge has no renderer activation yet. It is isolated to
// its future standalone parent and a fixed persisted profile. The main map,
// legacy group harness and manual checkpoint routes cannot use these exports.
const v7RunKey='ashes-group-configured-dev-v7';
const v7Descriptor=Object.freeze({kind:'ordinary-group',profile:'wounded-mage-f',fighter:'mage',entryHp:66,maxHp:85,cycle:0,ultimateAvailable:true,loadout:'standard-mage'});
export function group_v7_requested(){
  try{
    const q=devParams;
    return self!==top&&parent===top&&parent.location.origin===location.origin&&
      /\/group-configured-dev\/(?:index\.html)?$/.test(parent.location.pathname)&&
      q.get('group-configured-dev')===''&&q.get('class')==='mage'&&devTokenValid(devToken)&&devTokenValid(devLease)&&
      [...q.keys()].every(k=>['group-configured-dev','class','visit','lease'].includes(k))&&
      ['group-configured-dev','class','visit','lease'].every(k=>q.getAll(k).length===1);
  }catch{return false;}
}
export function group_v7_bridge_allowed(visit,lease,newLease){
  try{
    if(!group_v7_requested()||visit!==devToken||lease!==devLease)return false;
    const r=JSON.parse(localStorage.getItem(v7RunKey)||'null');
    const d=r?.entry;
    if(r?.version!==7||r.status!=='active'||r.token!==visit||r.lease!==lease||
       r.reward!==0||typeof r.started!=='boolean'||typeof r.ultimateUsed!=='boolean'||!d||
       Object.keys(d).length!==Object.keys(v7Descriptor).length||
       Object.entries(v7Descriptor).some(([k,v])=>d[k]!==v))return false;
    if(r.pendingLease!==null&&(!r.started||!devTokenValid(r.pendingLease)||r.pendingLease===lease))return false;
    return newLease===''||(devTokenValid(newLease)&&newLease!==lease&&r.pendingLease===newLease&&r.started);
  }catch{return false;}
}
// Reserved separate DEV descriptor bridge. No page is packaged or renderer
// activated for it yet. The future parent must independently validate the
// actual original frozen descriptor against its authoritative run/route.
const frozenRunKey='ashes-group-frozen-descriptor-dev-v7';
export function group_frozen_descriptor_read(visit,lease,newLease){
  try{
    const q=devParams;
    if(self===top||parent!==top||parent.location.origin!==location.origin||
       !/\/group-configured-descriptor-dev\/(?:index\.html)?$/.test(parent.location.pathname)||
       q.get('group-configured-descriptor-dev')!==''||q.get('visit')!==visit||q.get('lease')!==lease||
       !devTokenValid(visit)||!devTokenValid(lease)||
       [...q.keys()].some(k=>!['group-configured-descriptor-dev','visit','lease'].includes(k))||
       ['group-configured-descriptor-dev','visit','lease'].some(k=>q.getAll(k).length!==1))return '';
    const r=JSON.parse(localStorage.getItem(frozenRunKey)||'null');
    if(r?.version!==7||r.status!=='active'||r.token!==visit||r.lease!==lease||r.reward!==0||
       typeof r.started!=='boolean'||typeof r.ultimateUsed!=='boolean'||!r.entry||r.entry.visitToken!==visit||
       (r.pendingLease!==null&&(!r.started||!devTokenValid(r.pendingLease)||r.pendingLease===lease))||
       (newLease!==''&&(!r.started||!devTokenValid(newLease)||newLease===lease||r.pendingLease!==newLease)))return '';
    return JSON.stringify(r.entry);
  }catch{return '';}
}
const routeV3Key='ashes-group-route-dev-v3';
export function group_route_v3_requested(){
  try{
    const q=devParams;
    return self!==top&&parent===top&&parent.location.origin===location.origin&&
      /\/group-route-v3-dev\/(?:index\.html)?$/.test(parent.location.pathname)&&
      q.get('group-route-v3-dev')===''&&devTokenValid(devToken)&&devTokenValid(devLease)&&
      [...q.keys()].every(k=>['group-route-v3-dev','visit','lease'].includes(k))&&
      ['group-route-v3-dev','visit','lease'].every(k=>q.getAll(k).length===1);
  }catch{return false;}
}
function routeV3Current(){
  try{
    if(!group_route_v3_requested())return null;
    const run=JSON.parse(localStorage.getItem(routeV3Key)||'null'),v=run?.visit,d=v?.groupEntry,l=d?.loadout;
    const pending=run?.groupPendingLease??null;
    if(run?.routeVersion!==3||run.outcome!==null||!Array.isArray(run.path)||run.path.length!==0||
       v?.id!=='north-gate'||v.checkpointToken!==devToken||v.lease!==devLease||
       typeof v.started!=='boolean'||typeof v.ultimateBlocked!=='boolean'||typeof v.ultimateUsed!=='boolean'||
       (v.ultimateUsed&&(!v.started||v.ultimateBlocked))||run.ultimateRest!==(v.ultimateBlocked||v.ultimateUsed)||
       d?.descriptorVersion!==1||d.kind!=='ordinary-group'||d.routeVersion!==3||d.node!=='north-gate'||
       d.visitToken!==devToken||d.routeSeed!==run.routeSeed||d.campaign!==run.campaign||d.cycle!==run.cycle||
       !Array.isArray(d.path)||d.path.length!==0||d.entryHp!==v.hp||d.ultimateAvailable!==!v.ultimateBlocked||
       !l||l.fighter!==run.fighter||l.gear!==run.equipped||l.bossRelic!==run.bossRelic||l.rune!==run.rune||l.technique!==run.technique||
       l.weapon!==run.weapon||l.armor!==run.armor||l.kit?.head!==run.head||l.kit?.hands!==run.hands||l.kit?.feet!==run.feet||
       l.talents!==run.talents||JSON.stringify(l.cards)!==JSON.stringify(run.cards)||
       l.forgeWeapon!==(run.forge?.weapon?.[run.weapon]||0)||l.forgeArmor!==(run.forge?.armor?.[run.armor]||0)||
       (pending!==null&&(!v.started||!devTokenValid(pending)||pending===devLease)))return null;
    return {entry:d,started:v.started,ultimateUsed:v.ultimateUsed,pendingLease:pending};
  }catch{return null;}
}
export function group_route_v3_descriptor_read(visit,lease,newLease){
  const r=routeV3Current();
  if(!r||visit!==devToken||lease!==devLease||(newLease!==''&&(!r.started||!devTokenValid(newLease)||newLease===lease||r.pendingLease!==newLease)))return '';
  return JSON.stringify(r.entry);
}
function group_v7_scene_requested(){return group_v7_requested()||group_route_v3_requested();}
const v7CPKey=()=> (group_route_v3_requested()?routeV3Key+':cp:':'ashes-group-configured-dev-cp-v7:')+devToken+':'+devLease;

function v7Current(){
  if(group_route_v3_requested())return routeV3Current();
  if(!group_v7_bridge_allowed(devToken,devLease,''))return null;
  try{return JSON.parse(localStorage.getItem(v7RunKey));}catch{return null;}
}
export function group_v7_visit(){return devToken;}
export function group_v7_lease(){return devLease;}
export function group_v7_read(){
  const r=v7Current();if(!r)return '!invalid';
  if(!r.started)return r.pendingLease===null?'':'!invalid';
  try{const raw=localStorage.getItem(v7CPKey())||'';return raw.length>0&&raw.length<=65536?raw:'!invalid';}catch{return '!invalid';}
}
let v7Accepted=false,v7Failed=false,v7Latest='',v7LastWrite=-Infinity,v7Terminal=false,v7Used=false;
function v7Post(type){parent.postMessage({type,visit:devToken,lease:devLease},location.origin);}
function v7Fail(){if(!v7Failed&&v7Current())v7Post('ashes-group-v7-invalid');v7Failed=true;return false;}
function v7Flush(){
  const r=v7Current();if(v7Failed||!r||r.pendingLease!==null||!v7Latest||(r.ultimateUsed&&!v7Used))return false;
  try{localStorage.setItem(v7CPKey(),v7Latest);v7LastWrite=performance.now();return true;}catch{return v7Fail();}
}
export function group_v7_offer(raw,used){
  const r=v7Current();if(!r||!raw||raw.length>65536||(r.ultimateUsed&&!used))return v7Fail();
  // Validation-only child during proposed lease: never overwrite old durable
  // raw, never run. Parent invokes actual Rust rebind on the old slot.
  if(r.pendingLease!==null){v7Post('ashes-group-v7-ready');return true;}
  v7Latest=raw;v7Used=used;if(!v7Flush())return false;
  v7Post('ashes-group-v7-ready');return true;
}
export function group_v7_can_run(){
  const r=v7Current();return !!r&&r.pendingLease===null&&!v7Failed&&v7Accepted&&!document.hidden;
}
export function group_v7_frame(raw,terminal,used){
  const r=v7Current();if(!r||!r.started||!v7Accepted||r.pendingLease!==null||v7Failed||!raw||raw.length>65536||r.ultimateUsed&&!used||v7Used&&!used)return false;
  const spent=used&&!v7Used;v7Used=used;v7Latest=raw;
  if((terminal!==0||spent||performance.now()-v7LastWrite>=250)&&!v7Flush())return false;
  if(spent)v7Post('ashes-group-v7-f');
  if(terminal!==0&&!v7Terminal){v7Terminal=true;v7Post('ashes-group-v7-terminal');}
  return true;
}
export function group_v7_invalid(){v7Fail();}
if(group_v7_scene_requested()){
  window.addEventListener('message',e=>{
    if(e.origin===location.origin&&e.source===parent&&e.data?.type==='ashes-group-v7-start'&&
       e.data.visit===devToken&&e.data.lease===devLease&&v7Current()?.started&&v7Current()?.pendingLease===null)v7Accepted=true;
  });
  window.addEventListener('pagehide',()=>{if(v7Latest)v7Flush();});
  document.addEventListener('visibilitychange',()=>{if(document.hidden&&v7Latest)v7Flush();});
}
let devAccepted=false,devFailed=false,devLatest='',devLastWrite=-Infinity,devTerminalSent=false;
function devPost(type,extra={}){
  parent.postMessage({type,visit:devToken,lease:devLease,fighter:devFighter,...(devProfile!=='full'?{entryProfile:devProfile}:{}),...extra},location.origin);
}
function devFail(){
  if(!devFailed&&devCurrent())devPost('ashes-group-dev-invalid');
  devFailed=true;return false;
}
export function group_campaign_entry_hp(){
  return devCurrent()?devEntryHp[devFighter]-(devProfile==='wounded'?19:0):0;
}
export function group_campaign_entry_cycle(){
  return devCurrent()?(devProfile==='ng2'?2:0):255;
}
export function group_campaign_read(){
  const r=devCurrent();if(!r)return '!invalid';
  if(!r.started)return '';
  try{
    const raw=localStorage.getItem(devCPKey())||'';
    if(raw.length>100000)return '!invalid';
    const e=JSON.parse(raw);
    return e?.token===devToken&&e?.lease===devLease&&devProfileOf(e)===devProfile&&typeof e.state==='string'&&e.state.length>0&&e.state.length<=65536?e.state:'!invalid';
  }catch{return '!invalid';}
}
function devFlush(){
  if(devFailed||!devCurrent()||!devLatest)return false;
  try{
    localStorage.setItem(devCPKey(),JSON.stringify({token:devToken,lease:devLease,state:devLatest,...(devProfile!=='full'?{entryProfile:devProfile}:{})}));
    devLastWrite=performance.now();return true;
  }catch{return devFail();}
}
export function group_campaign_offer(raw){
  if(!devCurrent()||raw.length>65536)return devFail();
  devLatest=raw;if(!devFlush())return false;
  devPost('ashes-group-dev-ready');return true;
}
export function group_campaign_can_run(){
  if(!devCurrent())return false;
  return !devFailed&&devAccepted&&!document.hidden;
}
export function group_campaign_frame(raw,terminal,hp){
  if(!devCurrent()||devFailed||raw.length>65536)return devFail();
  devLatest=raw;
  if((terminal!==0||performance.now()-devLastWrite>=250)&&!devFlush())return false;
  if(terminal!==0&&!devTerminalSent){
    devTerminalSent=true;
    devPost('ashes-group-dev-terminal',{outcome:terminal===1?'win':'loss',hp});
  }
  return true;
}
export function group_campaign_invalid(){devFail();}
if(group_campaign_requested()){
  window.addEventListener('message',e=>{
    if(e.origin===location.origin&&e.source===parent&&e.data?.type==='ashes-group-dev-start'&&
       e.data.visit===devToken&&e.data.lease===devLease&&e.data.fighter===devFighter&&devProfileOf(e.data)===devProfile&&devCurrent()?.started)devAccepted=true;
  });
  window.addEventListener('pagehide',()=>{if(devLatest)devFlush();});
  document.addEventListener('visibilitychange',()=>{if(document.hidden&&devLatest)devFlush();});
}
function fixedLongbowQuery(q){
  return self===top && q.get('group-training')==='' && q.get('class')==='archer' && q.get('longbow')==='' &&
    (!q.has('checkpoint')||q.get('checkpoint')==='') &&
    [...q.keys()].every(k=>['group-training','class','longbow','checkpoint'].includes(k)) &&
    ['group-training','class','longbow'].every(k=>q.getAll(k).length===1) && q.getAll('checkpoint').length<=1;
}
export function group_longbow_requested(){return fixedLongbowQuery(new URLSearchParams(location.search));}
function fixedMaulQuery(q){
  return self===top && q.get('group-training')==='' && q.get('class')==='barbarian' && q.get('maul')==='' &&
    [...q.keys()].every(k=>['group-training','class','maul'].includes(k)) &&
    ['group-training','class','maul'].every(k=>q.getAll(k).length===1);
}
export function group_maul_requested(){return fixedMaulQuery(new URLSearchParams(location.search));}
export function requested() {
  if(group_campaign_requested()||group_v7_scene_requested())return true;
  const q = new URLSearchParams(location.search);
  // Fixed configured visual fixture is deliberately stricter than the legacy
  // training gate; no arbitrary loadout/cycle/HP/F, no embedded campaign.
  if(q.has('longbow'))return fixedLongbowQuery(q);
  if(q.has('maul'))return fixedMaulQuery(q);
  // Direct local development entry only; never let a campaign iframe select it.
  return self===top && q.has('group-training') && !q.has('run') && !q.has('visit') &&
    !q.has('lease') && (!q.has('checkpoint') || !q.has('ultimate')) && (!q.has('armored') || (!q.has('ultimate') && (!q.has('class') || q.get('class')==='samurai'))) &&
    (!q.has('class') || ['samurai','barbarian','archer','mage'].includes(q.get('class')));
}
export function group_armored_requested(){
  return requested() && new URLSearchParams(location.search).has('armored');
}
export function group_ultimate_requested(){
  const q=new URLSearchParams(location.search);return group_v7_scene_requested()||(requested()&&q.has("ultimate"));
}
// Explicit local-only training slot, separate from campaign keys. No automatic
// replay, checkpoint upload, cross-tab ownership, or reward bridge.
export function group_checkpoint_requested(){
  return requested() && new URLSearchParams(location.search).has('checkpoint');
}
const checkpointQuery=new URLSearchParams(location.search);
const groupCheckpointKey='ashes-group-training-dev-v1:'+
  (checkpointQuery.has('longbow')?'archer-longbow':checkpointQuery.has('armored')?'armored-samurai':(checkpointQuery.get('class')||'samurai'));
let checkpointAction=0;
export function group_checkpoint_read(){
  if(!group_checkpoint_requested())return '';
  try{return localStorage.getItem(groupCheckpointKey)||'';}catch{return '!storage-unavailable';}
}
export function group_checkpoint_write(raw){
  if(!group_checkpoint_requested())return false;
  try{localStorage.setItem(groupCheckpointKey,raw);return true;}catch{return false;}
}
export function group_checkpoint_clear(){
  if(!group_checkpoint_requested())return false;
  try{localStorage.removeItem(groupCheckpointKey);return true;}catch{return false;}
}
export function group_checkpoint_take_action(){
  const action=checkpointAction;checkpointAction=0;return action;
}
export function group_checkpoint_ui(state,ready){
  if(!group_checkpoint_requested())return;
  const panel=document.getElementById('ashes-duel-overlay');if(!panel)return;
  let section=document.getElementById('group-dev-checkpoint');
  if(!section){
    section=document.createElement('section');section.id='group-dev-checkpoint';
    section.style.cssText='position:absolute;pointer-events:auto;z-index:18;right:10px;top:104px;max-width:180px;background:#171919ee;color:#fff4d8;border:1px solid #aa8b52;border-radius:6px;padding:5px;text-align:right;font:600 11px system-ui';
    section.innerHTML='<small id="group-dev-checkpoint-state"></small><br><button id="group-dev-checkpoint-action" style="padding:6px;background:#4b3822;color:#fff3d4;border:1px solid #b39461;border-radius:4px;cursor:pointer"></button>';
    for(const ev of ['pointerdown','pointerup','mousedown','mouseup'])section.addEventListener(ev,e=>e.stopPropagation());
    section.querySelector('button').addEventListener('click',e=>{e.stopPropagation();checkpointAction=Number(e.currentTarget.dataset.action)||0;});
    panel.append(section);
  }
  const b=section.querySelector('button'),msg=section.querySelector('small');
  section.dataset.state=String(state);
  msg.textContent=state===3?'Снимок недействителен / недоступен':state===2?'DEV · бой на паузе':'DEV · отдельный снимок';
  b.textContent=state===3?'Сбросить снимок':state===2?'Продолжить':'Сохранить / пауза (K)';
  b.dataset.action=state===3?'3':state===2?'2':'1';
  b.disabled=!ready;
}
export function group_controls_ready(){
  const panel=document.getElementById('ashes-duel-overlay');
  if(!panel)return;
  if(!group_ultimate_requested())panel.querySelector('#ashes-ultimate')?.remove();
  if(group_campaign_requested()||group_v7_scene_requested()){
    panel.querySelector('.duel-training-restart')?.remove();
    panel.querySelector('#ashes-duel-actions button[data-action="128"]')?.remove();
  }
  panel.querySelector('.duel-version')?.remove();
  const gear=panel.querySelector('#ashes-duel-gear');
  if(group_longbow_requested()&&gear)gear.textContent='Длинный лук · фиксированный DEV';
  if(group_maul_requested()&&gear)gear.textContent='Боевой молот · фиксированный DEV';
  else gear?.remove();
  const sound=panel.querySelector('#ashes-duel-sound');
  if(sound&&!panel.classList.contains('is-touch')&&!group_ultimate_requested())sound.style.top='95px';
}
export function group_status(status, hp, hp0, hp1, stamina, q, e, dodge, clock, active, pose, x, z, x0, z0, x1, z1, hit0, hit1, incoming, modelReady, target0, target1, rage, released, flights, impacts, misses, missing, releaseX, releaseY, releaseZ, defense, rendered,mana,spellX,spellZ,spellRadius,spellHit0,spellHit1,spellActive,spellContact,ultimateDev,ultimateReady,ultimateUsed,pulseBits,pulseHit0,pulseHit1,ultimateX,ultimateZ,ultimateElapsed,armoredDev,shieldPose,shieldLeft,shieldBlocks,shieldBreaks,shieldSocketReady,maxHp0,maxHp1,weapon,shotRange,longbowGeometryReady) {
  const statusEl=document.getElementById('ashes-duel-status');
  if(statusEl)statusEl.textContent=status;
  const panel=document.getElementById('ashes-duel-overlay');
  if(panel){panel.dataset.groupReady=String(modelReady);panel.dataset.playerHp=String(hp);panel.dataset.hpGuard=String(hp0);panel.dataset.hpSweeper=String(hp1);panel.dataset.maxHpGuard=String(maxHp0);panel.dataset.maxHpSweeper=String(maxHp1);panel.dataset.groupWeapon=weapon;panel.dataset.shotRange=String(shotRange);panel.dataset.longbowGeometryReady=String(longbowGeometryReady);}
  if(window.__ashesGroupTelemetry===true)window.dispatchEvent(new CustomEvent('ashes-group-telemetry',{detail:{
    status,hp,hp0,hp1,stamina,q,e,dodge,clock,active,pose,x,z,x0,z0,x1,z1,hit0,hit1,incoming,modelReady,target0,target1,rage,released,flights,impacts,misses,missing,releaseX,releaseY,releaseZ,defense,rendered,mana,spellX,spellZ,spellRadius,spellHit0,spellHit1,spellActive,spellContact,ultimateDev,ultimateReady,ultimateUsed,pulseBits,pulseHit0,pulseHit1,ultimateX,ultimateZ,ultimateElapsed,armoredDev,shieldPose,shieldLeft,shieldBlocks,shieldBreaks,shieldSocketReady,maxHp0,maxHp1,weapon,shotRange,longbowGeometryReady
  }}));
}
"#)]
extern "C" {
    pub fn requested() -> bool;
    fn group_ultimate_requested() -> bool;
    fn group_longbow_requested() -> bool;
    fn group_maul_requested() -> bool;
    fn group_armored_requested() -> bool;
    fn group_controls_ready();
    fn group_checkpoint_requested() -> bool;
    fn group_campaign_requested() -> bool;
    fn group_v7_bridge_allowed(visit: &str, lease: &str, new_lease: &str) -> bool;
    fn group_frozen_descriptor_read(visit: &str, lease: &str, new_lease: &str) -> String;
    fn group_v7_requested() -> bool;
    fn group_route_v3_requested() -> bool;
    fn group_route_v3_descriptor_read(visit: &str, lease: &str, new_lease: &str) -> String;
    fn group_v7_visit() -> String;
    fn group_v7_lease() -> String;
    fn group_v7_read() -> String;
    fn group_v7_offer(raw: &str, used: bool) -> bool;
    fn group_v7_can_run() -> bool;
    fn group_v7_frame(raw: &str, terminal: u8, used: bool) -> bool;
    fn group_v7_invalid();
    fn group_campaign_read() -> String;
    fn group_campaign_entry_hp() -> u8;
    fn group_campaign_entry_cycle() -> u8;
    fn group_campaign_offer(raw: &str) -> bool;
    fn group_campaign_can_run() -> bool;
    fn group_campaign_frame(raw: &str, terminal: u8, hp: u8) -> bool;
    fn group_campaign_invalid();
    fn group_checkpoint_read() -> String;
    fn group_checkpoint_write(raw: &str) -> bool;
    fn group_checkpoint_clear() -> bool;
    fn group_checkpoint_take_action() -> u8;
    fn group_checkpoint_ui(state: u8, ready: bool);
    fn group_status(
        status: &str,
        hp: u8,
        hp0: u16,
        hp1: u16,
        stamina: f32,
        q: f32,
        e: f32,
        dodge: f32,
        clock: f32,
        active: i32,
        pose: &str,
        x: f32,
        z: f32,
        x0: f32,
        z0: f32,
        x1: f32,
        z1: f32,
        hit0: u16,
        hit1: u16,
        incoming: &str,
        model_ready: bool,
        target0: &str,
        target1: &str,
        rage: u8,
        released: &str,
        flights: u32,
        impacts: u32,
        misses: u8,
        missing: bool,
        release_x: f32,
        release_y: f32,
        release_z: f32,
        defense: f32,
        rendered: u32,
        mana: f32,
        spell_x: f32,
        spell_z: f32,
        spell_radius: f32,
        spell_hit0: u16,
        spell_hit1: u16,
        spell_active: bool,
        spell_contact: bool,
        ultimate_dev: bool,
        ultimate_ready: bool,
        ultimate_used: bool,
        pulse_bits: u8,
        pulse_hit0: u16,
        pulse_hit1: u16,
        ultimate_x: f32,
        ultimate_z: f32,
        ultimate_elapsed: f32,
        armored_dev: bool,
        shield_pose: &str,
        shield_left: f32,
        shield_blocks: u8,
        shield_breaks: u8,
        shield_socket_ready: bool,
        max_hp0: u16,
        max_hp1: u16,
        weapon: &str,
        shot_range: f32,
        longbow_geometry_ready: bool,
    );
}
#[cfg(not(target_arch = "wasm32"))]
pub fn requested() -> bool {
    if std::env::args().any(|a| a == "--maul") {
        return web::duel_class() == "barbarian"
            && std::env::args().any(|a| a == "--group-training")
            && std::env::args().skip(1).all(|a| {
                matches!(
                    a.as_str(),
                    "--group-training" | "--class=barbarian" | "--maul"
                )
            });
    }
    if std::env::args().any(|a| a == "--longbow") {
        return web::duel_class() == "archer"
            && std::env::args().any(|a| a == "--group-training")
            && std::env::args().skip(1).all(|a| {
                matches!(
                    a.as_str(),
                    "--group-training" | "--class=archer" | "--longbow"
                )
            });
    }
    std::env::args().any(|a| a == "--group-training")
        && (!std::env::args().any(|a| a == "--armored")
            || (!std::env::args().any(|a| a == "--ultimate")
                && matches!(web::duel_class().as_str(), "" | "samurai")))
        && matches!(
            web::duel_class().as_str(),
            "" | "samurai" | "barbarian" | "archer" | "mage"
        )
}
/// Gated generated WASM-module exports for a future standalone V7 parent.
/// Caller must invoke from its exact same-origin child module, after Wasm
/// initialization. Empty string means invalid; never produces a fake summary.
/// No parent storage or renderer state mutation in either export.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn group_v7_validate_fixed_mage(raw: &str, visit: &str, lease: &str) -> String {
    if !group_v7_bridge_allowed(visit, lease, "") {
        return String::new();
    }
    super::duel::group_core::FixedV7MageBridge::validate_json(raw, visit, lease).unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn group_v7_rebind_fixed_mage(raw: &str, visit: &str, old: &str, new: &str) -> String {
    if !group_v7_bridge_allowed(visit, old, new) {
        return String::new();
    }
    super::duel::group_core::FixedV7MageBridge::rebind_json(raw, visit, old, new)
        .unwrap_or_default()
}

/// Codec-only generalized admission; reads the persisted descriptor in the
/// exact reserved same-origin DEV path, never takes an arbitrary query build.
/// Unimplemented visual combinations fail closed, not standard substitution.
#[cfg(target_arch = "wasm32")]
fn frozen_descriptor_bridge(
    visit: &str,
    lease: &str,
    new: &str,
) -> Option<super::duel::group_core::FrozenGroupBridge> {
    let descriptor = group_frozen_descriptor_read(visit, lease, new);
    let b = super::duel::group_core::FrozenGroupBridge::parse(&descriptor, visit)?;
    b.visual_supported().then_some(b)
}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn group_v7_validate_frozen(raw: &str, visit: &str, lease: &str) -> String {
    frozen_descriptor_bridge(visit, lease, "")
        .and_then(|b| b.validate_json(raw, visit, lease))
        .unwrap_or_default()
}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn group_v7_rebind_frozen(raw: &str, visit: &str, old: &str, new: &str) -> String {
    frozen_descriptor_bridge(visit, old, new)
        .and_then(|b| b.rebind_json(raw, visit, old, new))
        .unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
fn route_v3_bridge(
    visit: &str,
    lease: &str,
    new: &str,
) -> Option<super::duel::group_core::FrozenGroupBridge> {
    let d = group_route_v3_descriptor_read(visit, lease, new);
    let b = super::duel::group_core::FrozenGroupBridge::parse_route_v3(&d, visit)?;
    b.visual_supported().then_some(b)
}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn group_v7_validate_route_v3(raw: &str, visit: &str, lease: &str) -> String {
    route_v3_bridge(visit, lease, "")
        .and_then(|b| b.validate_json(raw, visit, lease))
        .unwrap_or_default()
}
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn group_v7_rebind_route_v3(raw: &str, visit: &str, old: &str, new: &str) -> String {
    route_v3_bridge(visit, old, new)
        .and_then(|b| b.rebind_json(raw, visit, old, new))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn group_maul_requested() -> bool {
    requested() && std::env::args().any(|a| a == "--maul")
}
#[cfg(not(target_arch = "wasm32"))]
fn group_longbow_requested() -> bool {
    requested() && std::env::args().any(|a| a == "--longbow")
}
#[cfg(not(target_arch = "wasm32"))]
fn group_ultimate_requested() -> bool {
    requested() && std::env::args().any(|a| a == "--ultimate")
}
#[cfg(not(target_arch = "wasm32"))]
fn group_armored_requested() -> bool {
    requested() && std::env::args().any(|a| a == "--armored")
}
#[cfg(not(target_arch = "wasm32"))]
fn group_campaign_entry_hp() -> u8 {
    0
}
#[cfg(not(target_arch = "wasm32"))]
fn group_campaign_entry_cycle() -> u8 {
    255
}
#[cfg(not(target_arch = "wasm32"))]
fn group_campaign_requested() -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
fn group_v7_requested() -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
fn group_route_v3_requested() -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
fn group_v7_can_run() -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
fn group_v7_invalid() {}
#[cfg(not(target_arch = "wasm32"))]
fn group_campaign_can_run() -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
fn group_campaign_invalid() {}
#[cfg(not(target_arch = "wasm32"))]
fn group_checkpoint_requested() -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
fn group_checkpoint_clear() -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
fn group_checkpoint_take_action() -> u8 {
    0
}
#[cfg(not(target_arch = "wasm32"))]
fn group_checkpoint_ui(_: u8, _: bool) {}
#[cfg(not(target_arch = "wasm32"))]
fn group_controls_ready() {}
#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::too_many_arguments)]
fn group_status(
    _: &str,
    _: u8,
    _: u16,
    _: u16,
    _: f32,
    _: f32,
    _: f32,
    _: f32,
    _: f32,
    _: i32,
    _: &str,
    _: f32,
    _: f32,
    _: f32,
    _: f32,
    _: f32,
    _: f32,
    _: u16,
    _: u16,
    _: &str,
    _: bool,
    _: &str,
    _: &str,
    _: u8,
    _: &str,
    _: u32,
    _: u32,
    _: u8,
    _: bool,
    _: f32,
    _: f32,
    _: f32,
    _: f32,
    _: u32,
    _: f32,
    _: f32,
    _: f32,
    _: f32,
    _: u16,
    _: u16,
    _: bool,
    _: bool,
    _: bool,
    _: bool,
    _: bool,
    _: u8,
    _: u16,
    _: u16,
    _: f32,
    _: f32,
    _: f32,
    _: bool,
    _: &str,
    _: f32,
    _: u8,
    _: u8,
    _: bool,
    _: u16,
    _: u16,
    _: &str,
    _: f32,
    _: bool,
) {
}

pub struct GroupScenePlugin;
impl Plugin for GroupScenePlugin {
    fn build(&self, app: &mut App) {
        // V3 intentionally does not carry a class query. Resolve the real
        // admitted GroupArena first and install the real Eirin nock plugin
        // from its typed single player, not a URL default.
        app.init_resource::<GroupArena>();
        if app.world().resource::<GroupArena>().core.player().class == FighterClass::Archer {
            app.add_plugins(crate::bow_visual::BowVisualPlugin);
        }
        app.add_systems(Startup, setup).add_systems(
            Update,
            (
                load_rigs,
                drive,
                animate,
                update_visuals,
                armored_warning,
                sync_arrows,
                mage_fx,
                ultimate_fx,
                update_hud,
            )
                .chain(),
        );
    }
}

#[derive(Resource)]
struct GroupArena {
    core: GroupTraining,
    started: bool,
    ready: [bool; 3],
    model_failed: bool,
    mobile: bool,
    moved: [bool; 2],
    flash: [f32; 2],
    events: FrameEvents,
    message: String,
    message_left: f32,
    strafing: bool,
    release_position: Vec3,
    generation: u64,
    spell_flash: Option<([f32; 2], f32)>,
    ultimate_dev: bool,
    armored_dev: bool,
    shield_socket_ready: bool,
    longbow_dev: bool,
    maul_dev: bool,
    longbow_geometry_ready: bool,
    checkpoint: DevCheckpoint,
    campaign_dev: bool,
    campaign_v7: bool,
    #[cfg(target_arch = "wasm32")]
    route_v3_bridge: Option<super::duel::group_core::FrozenGroupBridge>,
    campaign_entry: Option<ScaledGroupEntry>,
    campaign_failed: bool,
    campaign_offered: bool,
    campaign_terminal_sent: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum DevCheckpoint {
    Off = 0,
    Ready = 1,
    Paused = 2,
    Invalid = 3,
}

fn load_dev_checkpoint(
    core: GroupTraining,
    armored: bool,
    longbow: bool,
) -> (GroupTraining, DevCheckpoint) {
    if !group_checkpoint_requested() {
        return (core, DevCheckpoint::Off);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let raw = group_checkpoint_read();
        if raw.is_empty() {
            return (core, DevCheckpoint::Ready);
        }
        let restored = if longbow {
            GroupTraining::decode_configured_checkpoint(&raw, &ConfiguredGroupEntry::longbow_dev())
        } else {
            GroupTraining::decode_dev_checkpoint(&raw, core.player().class, armored)
        };
        if let Some(restored) = restored {
            return (restored, DevCheckpoint::Paused);
        }
    }
    let _ = (armored, longbow);
    (core, DevCheckpoint::Invalid)
}

fn save_dev_checkpoint(core: &GroupTraining, armored: bool, longbow: bool) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let raw = if longbow {
            core.encode_configured_checkpoint(&ConfiguredGroupEntry::longbow_dev())
        } else {
            core.encode_dev_checkpoint(core.player().class, armored)
        };
        raw.is_some_and(|raw| group_checkpoint_write(&raw))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (core, armored, longbow);
        false
    }
}

fn load_campaign_core(core: GroupTraining, entry: ScaledGroupEntry) -> (GroupTraining, bool) {
    // Construct exactly one player at the fixed persisted-entry HP; never
    // use a clamped query or a snapshot's claimed starting health.
    let Some(fresh) = GroupTraining::from_scaled_entry(entry) else {
        return (core, true);
    };
    #[cfg(target_arch = "wasm32")]
    {
        let raw = group_campaign_read();
        if raw.is_empty() {
            return (fresh, false);
        }
        if let Some(restored) = GroupTraining::decode_scaled_checkpoint(&raw, entry) {
            return (restored, false);
        }
    }
    (fresh, true)
}
fn load_v7_core(core: GroupTraining) -> (GroupTraining, bool) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = core;
        use super::duel::group_core::FixedV7MageBridge as Bridge;
        let fresh = Bridge::fresh();
        let raw = group_v7_read();
        if raw.is_empty() {
            return (fresh, false);
        }
        if let Some((restored, _)) = Bridge::decode(&raw, &group_v7_visit(), &group_v7_lease()) {
            return (restored, false);
        }
        (fresh, true)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        (core, true)
    }
}
#[cfg(target_arch = "wasm32")]
fn load_route_v3_core(
    core: GroupTraining,
    bridge: Option<&super::duel::group_core::FrozenGroupBridge>,
) -> (GroupTraining, bool) {
    let Some(b) = bridge else {
        return (core, true);
    };
    let raw = group_v7_read();
    if raw.is_empty() {
        return (b.fresh(), false);
    }
    if let Some((g, _)) = b.decode(&raw, &group_v7_visit(), &group_v7_lease()) {
        return (g, false);
    }
    (core, true)
}
#[cfg(target_arch = "wasm32")]
fn route_v3_matches(arena: &GroupArena) -> bool {
    arena.route_v3_bridge.as_ref().is_some_and(|bridge| {
        bridge.matches_descriptor(&group_route_v3_descriptor_read(
            &group_v7_visit(),
            &group_v7_lease(),
            "",
        ))
    })
}
#[cfg(target_arch = "wasm32")]
fn route_v3_encode(arena: &GroupArena) -> Option<String> {
    let bridge = arena.route_v3_bridge.as_ref()?;
    if !route_v3_matches(arena) {
        return None;
    }
    bridge.encode(&arena.core, &group_v7_visit(), &group_v7_lease())
}

fn campaign_can_run(v7: bool) -> bool {
    if v7 {
        group_v7_can_run()
    } else {
        group_campaign_can_run()
    }
}
fn campaign_invalid(v7: bool) {
    if v7 {
        group_v7_invalid()
    } else {
        group_campaign_invalid()
    }
}
fn offer_campaign_core(arena: &GroupArena) -> bool {
    let (core, entry, v7) = (&arena.core, arena.campaign_entry, arena.campaign_v7);
    #[cfg(target_arch = "wasm32")]
    {
        if group_route_v3_requested() {
            return route_v3_encode(arena)
                .is_some_and(|raw| group_v7_offer(&raw, core.player().ultimate_used));
        }
        if v7 {
            use super::duel::group_core::FixedV7MageBridge as Bridge;
            return Bridge::encode(core, &group_v7_visit(), &group_v7_lease())
                .is_some_and(|raw| group_v7_offer(&raw, core.player().ultimate_used));
        }
        entry
            .and_then(|e| core.encode_scaled_checkpoint(e))
            .is_some_and(|raw| group_campaign_offer(&raw))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (core, entry, v7);
        false
    }
}
fn write_campaign_core(arena: &GroupArena) -> bool {
    let (core, entry, v7) = (&arena.core, arena.campaign_entry, arena.campaign_v7);
    #[cfg(target_arch = "wasm32")]
    {
        // Only actual two bodies/player determine the terminal result.
        let terminal = if core.won() {
            1
        } else if core.lost() {
            2
        } else {
            0
        };
        if group_route_v3_requested() {
            return route_v3_encode(arena)
                .is_some_and(|raw| group_v7_frame(&raw, terminal, core.player().ultimate_used));
        }
        if v7 {
            use super::duel::group_core::FixedV7MageBridge as Bridge;
            return Bridge::encode(core, &group_v7_visit(), &group_v7_lease())
                .is_some_and(|raw| group_v7_frame(&raw, terminal, core.player().ultimate_used));
        }
        entry
            .and_then(|e| core.encode_scaled_checkpoint(e))
            .is_some_and(|raw| group_campaign_frame(&raw, terminal, core.player().player_hp))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (core, entry, v7);
        false
    }
}

impl Default for GroupArena {
    fn default() -> Self {
        let ultimate_dev = group_ultimate_requested();
        let armored_dev = group_armored_requested();
        let longbow_dev = group_longbow_requested();
        let maul_dev = group_maul_requested();
        let (core, checkpoint) = load_dev_checkpoint(
            selected_core(
                FighterClass::from_query(&web::duel_class()),
                ultimate_dev,
                armored_dev,
                longbow_dev,
                maul_dev,
            ),
            armored_dev,
            longbow_dev,
        );
        let route_v3 = group_route_v3_requested();
        let campaign_v7 = group_v7_requested() || route_v3;
        #[cfg(target_arch = "wasm32")]
        let route_v3_bridge = if route_v3 {
            route_v3_bridge(&group_v7_visit(), &group_v7_lease(), "")
        } else {
            None
        };
        let campaign_dev = group_campaign_requested() || campaign_v7;
        // JS binds class/profile to persisted token + lease and returns a
        // fixed entry HP, never an arbitrary URL or saved snapshot value.
        let campaign_entry = if campaign_dev && !campaign_v7 {
            let class = FighterClass::from_query(&web::duel_class());
            let hp = group_campaign_entry_hp();
            match group_campaign_entry_cycle() {
                0 => StandardGroupEntry::new(class, hp).map(ScaledGroupEntry::from_standard),
                2 => ScaledGroupEntry::ng2_full(class).filter(|entry| entry.entry_hp() == hp),
                _ => None,
            }
        } else {
            None
        };
        let (core, campaign_failed) = if route_v3 {
            #[cfg(target_arch = "wasm32")]
            {
                load_route_v3_core(core, route_v3_bridge.as_ref())
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                (core, true)
            }
        } else if campaign_v7 {
            load_v7_core(core)
        } else {
            match campaign_entry {
                Some(entry) => load_campaign_core(core, entry),
                None => (core, campaign_dev),
            }
        };
        let started = core.player().combat_time > 0.;
        Self {
            core,
            started,
            ready: [false; 3],
            model_failed: false,
            mobile: false,
            moved: [false; 2],
            flash: [0.; 2],
            events: FrameEvents::default(),
            message: String::new(),
            message_left: 0.,
            strafing: false,
            release_position: Vec3::ZERO,
            generation: 0,
            spell_flash: None,
            ultimate_dev,
            armored_dev,
            shield_socket_ready: false,
            longbow_dev,
            maul_dev,
            longbow_geometry_ready: false,
            checkpoint,
            campaign_dev,
            campaign_v7,
            #[cfg(target_arch = "wasm32")]
            route_v3_bridge,
            campaign_entry,
            campaign_failed,
            campaign_offered: false,
            campaign_terminal_sent: false,
        }
    }
}
fn selected_core(
    class: FighterClass,
    ultimate_dev: bool,
    armored_dev: bool,
    longbow_dev: bool,
    maul_dev: bool,
) -> GroupTraining {
    if maul_dev {
        return GroupTraining::from_configured_entry(&ConfiguredGroupEntry::maul_dev());
    }
    if longbow_dev {
        return GroupTraining::from_configured_entry(&ConfiguredGroupEntry::longbow_dev());
    }
    if armored_dev {
        return GroupTraining::armored_dev_core();
    }
    let core = if class == FighterClass::Archer {
        GroupTraining::archer_core()
    } else if class == FighterClass::Mage {
        GroupTraining::mage_core()
    } else {
        GroupTraining::with_class(class).unwrap_or_default()
    };
    if ultimate_dev {
        core.with_test_ultimate()
    } else {
        core
    }
}
#[derive(Component)]
struct UltimateZone {
    index: Option<usize>,
    ttl: f32,
    generation: u64,
}
#[derive(Component)]
struct GroupMageGem;
#[derive(Component)]
struct MageImpact;
#[derive(Component)]
struct MageWard;
#[derive(Component)]
struct GroupArrow {
    generation: u64,
    wave: u64,
    index: u8,
    height: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct GroupActor(u8); // 0 player; enemy IDs 1 and 2, never query order.
#[derive(Component)]
struct Marker(u8);
#[derive(Component)]
struct Threat(u8);
#[derive(Component)]
struct SweepPreview;
#[derive(Component)]
struct ArmoredWarning;
#[derive(Component)]
struct GroupCamera;
#[derive(Component)]
struct Stat(u8);
#[derive(Component)]
struct HpFill(u8);
#[derive(Component)]
struct Message;
#[derive(Component)]
struct NativeControls;
#[derive(Resource)]
struct LoadRigs(Handle<Gltf>, Handle<Gltf>, Option<Handle<Gltf>>);
#[derive(Clone)]
struct Binding {
    graph: Handle<AnimationGraph>,
    indices: HashMap<&'static str, (AnimationNodeIndex, Handle<AnimationClip>)>,
}
#[derive(Component)]
struct PendingRig {
    id: u8,
    binding: Binding,
}
#[derive(Component)]
struct GroupRig {
    id: u8,
    binding: Binding,
    current: &'static str,
    looping: bool,
}
#[derive(Resource)]
struct MarkerMaterials {
    normal: [Handle<StandardMaterial>; 3],
    hit: Handle<StandardMaterial>,
}

fn color(id: u8) -> Color {
    match id {
        0 => Color::srgb(0.28, 0.84, 0.77),
        1 => Color::srgb(1.0, 0.47, 0.19),
        _ => Color::srgb(0.76, 0.48, 1.0),
    }
}
fn pt(p: [f32; 2]) -> Vec3 {
    Vec3::new(p[0], 0., p[1])
}
fn xy(v: Vec3) -> [f32; 2] {
    [v.x, v.z]
}
fn heading_rotation(p: [f32; 2]) -> Quat {
    Quat::from_rotation_y(p[0].atan2(p[1]))
}
fn world_material(
    materials: &mut Assets<StandardMaterial>,
    col: Color,
    alpha: bool,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: col,
        unlit: true,
        alpha_mode: if alpha {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        },
        cull_mode: None,
        ..default()
    })
}
// This filled fan is the exact mathematical guard contact arc, not a generic
// line that disagrees with EnemyKind::hits. Wide edge is real danger.
fn guard_sector() -> Mesh {
    sector_mesh(EnemyKind::Guard.radius(), 0.35)
}
fn armored_sector() -> Mesh {
    // Exact angular boundary; radius is just a short visual floor cue.
    sector_mesh(1.45, 0.25)
}
fn sector_mesh(radius: f32, min_dot: f32) -> Mesh {
    let half = min_dot.acos();
    let mut positions = vec![[0., 0., 0.]];
    let mut indices = Vec::new();
    for i in 0..=32 {
        let a = -half + 2. * half * i as f32 / 32.;
        positions.push([a.sin() * radius, 0., a.cos() * radius]);
        if i > 0 {
            indices.extend([0, i as u32, (i + 1) as u32]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; positions.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U32(indices))
}

fn ultimate_sector() -> Mesh {
    let half = 0.18_f32.acos();
    let mut positions = vec![[0., 0., 0.]];
    let mut indices = Vec::new();
    for i in 0..=48 {
        let a = -half + 2. * half * i as f32 / 48.;
        positions.push([a.sin(), 0., a.cos()]);
        if i > 0 {
            indices.extend([0, i as u32, (i + 1) as u32]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; positions.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U32(indices))
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
    mut arena: ResMut<GroupArena>,
) {
    let fighter = match arena.core.player().class {
        FighterClass::Samurai => "samurai",
        FighterClass::Barbarian => "barbarian",
        FighterClass::Archer => "archer",
        FighterClass::Mage => "mage",
    };
    arena.mobile =
        web::duel_controls_for_class("standard", "Групповая тренировка · без наград", fighter);
    group_controls_ready();
    commands.insert_resource(ClearColor(Color::srgb(0.095, 0.10, 0.13)));
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.83, 0.87, 1.),
        brightness: 170.,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            illuminance: 4800.,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(-4., 8., 5.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        GroupCamera,
        Camera3d::default(),
        Msaa::Off,
        Tonemapping::None,
        Transform::from_xyz(0., 6.2, 12.).looking_at(Vec3::new(0., 0.7, 1.4), Vec3::Y),
    ));
    let floor = mats.add(StandardMaterial {
        base_color: Color::srgb(0.67, 0.68, 0.74),
        base_color_texture: Some(assets.load("textures/arena/stone-slabs.jpg")),
        perceptual_roughness: 0.94,
        ..default()
    });
    commands.spawn((
        Name::new("Group training arena stone slabs"),
        Mesh3d(meshes.add(floor_mesh::slab_mesh())),
        MeshMaterial3d(floor),
        Transform::IDENTITY,
    ));
    // Four low boundaries exactly outside the collision clamp, no hidden obstacles.
    let trim = mats.add(StandardMaterial {
        base_color: Color::srgb(0.21, 0.17, 0.14),
        metallic: 0.12,
        perceptual_roughness: 0.8,
        ..default()
    });
    let cube = meshes.add(Cuboid::new(1., 1., 1.));
    let depth = ARENA_Z_MAX - ARENA_Z_MIN;
    for (x, z, sx, sz) in [
        (
            -ARENA_HALF_WIDTH - 0.12,
            (ARENA_Z_MAX + ARENA_Z_MIN) * 0.5,
            0.19,
            depth + 0.38,
        ),
        (
            ARENA_HALF_WIDTH + 0.12,
            (ARENA_Z_MAX + ARENA_Z_MIN) * 0.5,
            0.19,
            depth + 0.38,
        ),
        (0., ARENA_Z_MIN - 0.12, ARENA_HALF_WIDTH * 2. + 0.38, 0.19),
        (0., ARENA_Z_MAX + 0.12, ARENA_HALF_WIDTH * 2. + 0.38, 0.19),
    ] {
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(trim.clone()),
            Transform::from_xyz(x, 0.03, z).with_scale(Vec3::new(sx, 0.12, sz)),
        ));
    }

    let ring = meshes.add(Torus::new(0.46, 0.51));
    let normal = std::array::from_fn(|i| world_material(&mut mats, color(i as u8), false));
    let hit = world_material(&mut mats, Color::srgb(1., 0.91, 0.57), false);
    for id in 0..3 {
        let p = if id == 0 {
            arena.core.player().player_location
        } else {
            arena.core.enemies()[id as usize - 1].position
        };
        let aim = if id == 0 {
            arena.core.facing()
        } else {
            arena.core.enemies()[id as usize - 1].heading
        };
        let root = commands
            .spawn((
                GroupActor(id),
                Name::new(match id {
                    0 => "Authoritative melee player",
                    1 => "Enemy 1: thrust guard",
                    _ => "Enemy 2: sweeper",
                }),
                Transform::from_translation(pt(p)).with_rotation(heading_rotation(aim)),
                Visibility::Inherited,
            ))
            .id();
        if id == 0 && arena.core.player().class == FighterClass::Archer {
            commands
                .entity(root)
                .insert(crate::character::PlayerCharacter);
        }
        commands.spawn((
            Marker(id),
            Mesh3d(ring.clone()),
            MeshMaterial3d(normal[id as usize].clone()),
            Transform::from_translation(pt(p) + Vec3::Y * 0.055),
            Visibility::Inherited,
        ));
    }
    commands.insert_resource(MarkerMaterials { normal, hit });
    let danger = world_material(&mut mats, Color::srgba(1., 0.19, 0.05, 0.48), true);
    let sweep_disk = meshes.add(Cylinder::new(EnemyKind::Sweeper.radius(), 0.016));
    commands.spawn((
        Threat(1),
        Name::new("Guard exact locked directional warning"),
        Mesh3d(meshes.add(guard_sector())),
        MeshMaterial3d(danger.clone()),
        Transform::IDENTITY,
        Visibility::Hidden,
    ));
    commands.spawn((
        Threat(2),
        Name::new("Sweeper exact radial warning"),
        Mesh3d(sweep_disk),
        MeshMaterial3d(danger),
        Transform::IDENTITY,
        Visibility::Hidden,
    ));
    if arena.armored_dev {
        commands.spawn((
            ArmoredWarning,
            Name::new("Shield front defense sector"),
            Mesh3d(meshes.add(armored_sector())),
            MeshMaterial3d(world_material(
                &mut mats,
                Color::srgba(0.25, 0.62, 1., 0.48),
                true,
            )),
            Transform::IDENTITY,
            Visibility::Hidden,
        ));
    }
    let mage = arena.core.player().class == FighterClass::Mage;
    if mage {
        commands.insert_resource(super::MagicAssets {
            mesh: meshes.add(Sphere::new(0.13)),
            material: mats.add(StandardMaterial {
                base_color: Color::srgb(0.57, 0.42, 1.0),
                emissive: Color::srgb(0.72, 0.38, 1.0).to_linear(),
                unlit: true,
                ..default()
            }),
        });
        commands.spawn((
            MageImpact,
            Name::new("Mage exact ground impact"),
            Mesh3d(meshes.add(Cylinder::new(arena.core.player().heavy_radius(), 0.016))),
            MeshMaterial3d(world_material(
                &mut mats,
                Color::srgba(0.64, 0.31, 1., 0.38),
                true,
            )),
            Transform::IDENTITY,
            Visibility::Hidden,
        ));
        commands.spawn((
            MageWard,
            Name::new("Mage active timed ward"),
            Mesh3d(meshes.add(Sphere::new(0.85))),
            MeshMaterial3d(world_material(
                &mut mats,
                Color::srgba(0.45, 0.65, 1., 0.17),
                true,
            )),
            Transform::IDENTITY,
            Visibility::Hidden,
        ));
    }
    let friendly = world_material(
        &mut mats,
        if mage {
            Color::srgba(0.72, 0.45, 1.0, 0.86)
        } else {
            Color::srgba(0.34, 0.83, 0.78, 0.84)
        },
        true,
    );
    let e_radius = arena.core.player().heavy_radius();
    commands.spawn((
        SweepPreview,
        Mesh3d(meshes.add(Torus::new(e_radius - 0.08, e_radius))),
        MeshMaterial3d(friendly),
        Transform::IDENTITY,
        Visibility::Hidden,
    ));

    if arena.ultimate_dev {
        let class = arena.core.player().class;
        let mesh = meshes.add(if class == FighterClass::Samurai {
            ultimate_sector()
        } else {
            Mesh::from(Cylinder::new(1., 0.012))
        });
        let tint = match class {
            FighterClass::Samurai => Color::srgba(0.50, 0.83, 1., 0.57),
            FighterClass::Barbarian => Color::srgba(1., 0.48, 0.17, 0.60),
            FighterClass::Archer => Color::srgba(0.93, 0.81, 0.30, 0.52),
            FighterClass::Mage => Color::srgba(0.72, 0.38, 1., 0.60),
        };
        let contact = world_material(&mut mats, tint, true);
        let warning = world_material(&mut mats, Color::srgba(0.76, 0.84, 1., 0.16), true);
        commands.spawn((
            UltimateZone {
                index: None,
                ttl: 0.,
                generation: 0,
            },
            Name::new("Actual ultimate threat preview"),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(warning),
            Transform::IDENTITY,
            Visibility::Hidden,
        ));
        for i in 0..class.ultimate_times().len() {
            commands.spawn((
                UltimateZone {
                    index: Some(i),
                    ttl: 0.,
                    generation: 0,
                },
                Name::new("Actual ultimate pulse contact area"),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(contact.clone()),
                Transform::IDENTITY,
                Visibility::Hidden,
            ));
        }
    }

    commands.insert_resource(LoadRigs(
        assets.load("models/characters/samurai/samurai.glb"),
        assets.load("models/characters/samurai/combat-clips.glb"),
        (arena.core.player().class == FighterClass::Archer)
            .then(|| assets.load("models/characters/archer/eirin.glb")),
    ));
    let font = assets.load::<Font>("fonts/Carlito-Regular.ttf");
    let font_at = |size| TextFont {
        font: font.clone(),
        font_size: size,
        ..default()
    };
    commands
        .spawn((
            Node {
                width: Val::Percent(100.),
                padding: UiRect::all(Val::Px(7.)),
                column_gap: Val::Px(7.),
                justify_content: JustifyContent::SpaceBetween,
                position_type: PositionType::Absolute,
                ..default()
            },
            GlobalZIndex(2),
        ))
        .with_children(|row| {
            for id in 0..3 {
                row.spawn((
                    Node {
                        flex_grow: 1.,
                        flex_basis: Val::Percent(31.),
                        max_width: Val::Percent(32.),
                        padding: UiRect::all(Val::Px(7.)),
                        row_gap: Val::Px(4.),
                        flex_direction: FlexDirection::Column,
                        border: UiRect::all(Val::Px(1.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.08, 0.10, 0.93)),
                    BorderColor(color(id)),
                    BorderRadius::all(Val::Px(7.)),
                ))
                .with_children(|card| {
                    card.spawn((
                        Stat(id),
                        Text::new(""),
                        font_at(if arena.mobile { 13. } else { 18. }),
                        TextColor(color(id)),
                        TextLayout::new_with_justify(JustifyText::Center),
                    ));
                    card.spawn((
                        Node {
                            width: Val::Percent(100.),
                            height: Val::Px(7.),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.20, 0.19, 0.22)),
                    ))
                    .with_children(|back| {
                        back.spawn((
                            HpFill(id),
                            Node {
                                width: Val::Percent(100.),
                                height: Val::Px(7.),
                                ..default()
                            },
                            BackgroundColor(color(id)),
                        ));
                    });
                });
            }
        });
    commands
        .spawn((
            Node {
                width: Val::Percent(100.),
                top: Val::Px(if arena.mobile { 69. } else { 78. }),
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(2),
        ))
        .with_children(|col| {
            col.spawn((
                Message,
                Text::new("Групповая тренировка DEV · загрузка моделей"),
                font_at(if arena.mobile { 16. } else { 24. }),
                TextColor(Color::srgb(1., 0.83, 0.53)),
                TextLayout::new_with_justify(JustifyText::Center),
                Node {
                    max_width: Val::Percent(95.),
                    padding: UiRect::axes(Val::Px(12.), Val::Px(4.)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.06, 0.07, 0.09, 0.9)),
            ));
        });
    #[cfg(not(target_arch = "wasm32"))]
    commands.spawn((
        NativeControls,
        Text::new("WASD · X удар · Q рывок · E круг · C парирование · Space уворот · R заново"),
        font_at(17.),
        TextColor(Color::srgb(0.95, 0.85, 0.65)),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(16.),
            left: Val::Px(16.),
            ..default()
        },
    ));
}

fn load_rigs(
    mut commands: Commands,
    pending: Option<Res<LoadRigs>>,
    assets: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    roots: Query<(Entity, &GroupActor)>,
    mut arena: ResMut<GroupArena>,
) {
    let Some(pending) = pending else {
        return;
    };
    for handle in [&pending.0, &pending.1].into_iter().chain(pending.2.iter()) {
        if matches!(assets.load_state(handle.id()), LoadState::Failed(_)) {
            arena.model_failed = true;
            commands.remove_resource::<LoadRigs>();
            return;
        }
        if !assets.is_loaded_with_dependencies(handle.id()) {
            return;
        }
    }
    let (Some(model), Some(combat)) = (gltfs.get(&pending.0), gltfs.get(&pending.1)) else {
        return;
    };
    let Some(scene) = model
        .default_scene
        .as_ref()
        .or_else(|| model.scenes.first())
    else {
        arena.model_failed = true;
        commands.remove_resource::<LoadRigs>();
        return;
    };
    const BASE: [&str; 5] = ["Idle", "Walk", "Run", "Death", "HitReaction"];
    const ACT: [&str; 14] = [
        "CombatSlash1",
        "CombatSlash2",
        "CombatSlash3",
        "CombatDash",
        "CombatSweep",
        "BladeRoll",
        "BladeGuard",
        "HeavyRecoil",
        "AxeSlash1",
        "AxeSlash2",
        "AxeSlash3",
        "AxeRoll",
        "AxeGuard",
        "AxeSlam",
    ];
    let mut names: Vec<_> = BASE
        .into_iter()
        .filter_map(|n| model.named_animations.get(n).map(|h| (n, h.clone())))
        .collect();
    names.extend(
        ACT.into_iter()
            .filter_map(|n| combat.named_animations.get(n).map(|h| (n, h.clone()))),
    );
    if names.len() != BASE.len() + ACT.len() {
        arena.model_failed = true;
        commands.remove_resource::<LoadRigs>();
        return;
    }
    if arena.core.player().class == FighterClass::Mage {
        const MAGE: [&str; 5] = ["MageQuick", "MagePower", "MageArea", "MageWard", "MageRoll"];
        let before = names.len();
        names.extend(
            MAGE.into_iter()
                .filter_map(|n| combat.named_animations.get(n).map(|h| (n, h.clone()))),
        );
        if names.len() != before + MAGE.len() {
            arena.model_failed = true;
            commands.remove_resource::<LoadRigs>();
            return;
        }
    }
    if arena.ultimate_dev && arena.core.player().class != FighterClass::Archer {
        let clip = match arena.core.player().class {
            FighterClass::Samurai => "UltimateMoon",
            FighterClass::Barbarian => "UltimateQuake",
            _ => "UltimateStar",
        };
        let Some(h) = combat.named_animations.get(clip) else {
            arena.model_failed = true;
            commands.remove_resource::<LoadRigs>();
            return;
        };
        names.push((clip, h.clone()));
    }
    let (graph, nodes) = AnimationGraph::from_clips(names.iter().map(|(_, h)| h.clone()));
    let binding = Binding {
        graph: graphs.add(graph),
        indices: names
            .into_iter()
            .zip(nodes)
            .map(|((n, h), node)| (n, (node, h)))
            .collect(),
    };
    let archer_binding = if let Some(h) = &pending.2 {
        let Some(gltf) = gltfs.get(h) else {
            return;
        };
        let Some(scene) = gltf.default_scene.as_ref().or_else(|| gltf.scenes.first()) else {
            arena.model_failed = true;
            commands.remove_resource::<LoadRigs>();
            return;
        };
        let mut names: Vec<_> = BASE
            .into_iter()
            .filter_map(|n| gltf.named_animations.get(n).map(|h| (n, h.clone())))
            .collect();
        const BOW: [&str; 9] = [
            "CombatRoll",
            "CombatBackstep",
            "HeavyRecoil",
            "BowFocus",
            "BowPierce",
            "BowVolley",
            "BowStrafe",
            "BowStrafePierce",
            "BowStrafeVolley",
        ];
        names.extend(
            BOW.into_iter()
                .filter_map(|n| combat.named_animations.get(n).map(|h| (n, h.clone()))),
        );
        if names.len() != BASE.len() + BOW.len() {
            arena.model_failed = true;
            commands.remove_resource::<LoadRigs>();
            return;
        }
        if arena.ultimate_dev {
            let Some(h) = combat.named_animations.get("UltimateRain") else {
                arena.model_failed = true;
                commands.remove_resource::<LoadRigs>();
                return;
            };
            names.push(("UltimateRain", h.clone()));
        }
        let (graph, nodes) = AnimationGraph::from_clips(names.iter().map(|(_, h)| h.clone()));
        let binding = Binding {
            graph: graphs.add(graph),
            indices: names
                .into_iter()
                .zip(nodes)
                .map(|((n, h), node)| (n, (node, h)))
                .collect(),
        };
        Some((scene.clone(), binding))
    } else {
        None
    };
    for (root, actor) in &roots {
        let (chosen_scene, chosen_binding) = if actor.0 == 0 {
            archer_binding
                .as_ref()
                .map(|(s, b)| (s, b))
                .unwrap_or((scene, &binding))
        } else {
            (scene, &binding)
        };
        let child = commands
            .spawn((
                PendingRig {
                    id: actor.0,
                    binding: chosen_binding.clone(),
                },
                SceneRoot(chosen_scene.clone()),
                Visibility::Hidden,
            ))
            .observe(rig_ready)
            .id();
        commands.entity(root).add_child(child);
    }
    commands.remove_resource::<LoadRigs>();
}

fn rig_ready(
    trigger: Trigger<SceneInstanceReady>,
    mut commands: Commands,
    pending: Query<&PendingRig>,
    scene_spawner: Res<SceneSpawner>,
    mut players: Query<&mut AnimationPlayer>,
    names: Query<&Name>,
    rig_joints: Query<(), super::visual::RigJointFilter>,
    mesh_materials: Query<&MeshMaterial3d<StandardMaterial>>,
    local_transforms: Query<&Transform>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut arena: ResMut<GroupArena>,
    assets: Res<AssetServer>,
) {
    let scene = trigger.entity();
    let Ok(data) = pending.get(scene) else {
        return;
    };
    let sculpt = match data.id {
        1 if arena.armored_dev => Some(group_sculpt::Sculpt::new(
            group_sculpt::Form::IronBastion,
            &mut meshes,
            &mut mats,
            &assets,
        )),
        1 => Some(group_sculpt::Sculpt::new(
            group_sculpt::Form::CoffinGuard,
            &mut meshes,
            &mut mats,
            &assets,
        )),
        2 => Some(group_sculpt::Sculpt::new(
            group_sculpt::Form::BoneExecutioner,
            &mut meshes,
            &mut mats,
            &assets,
        )),
        _ => None,
    };
    let mut count = 0;
    let player_kit = arena.core.player().kit;
    let kit_visuals = (data.id == 0).then(|| {
        super::visual::VisualKit::new(
            player_kit,
            arena.core.player().class == FighterClass::Archer,
            &mut meshes,
            &mut mats,
        )
    });
    let mut kit_mounts = [0usize; 3];
    let mut kit_socket_bits = 0u8;
    let expected_socket_bits = u8::from(player_kit.head != SetPiece::Plain)
        | (if player_kit.hands != SetPiece::Plain {
            0b00110
        } else {
            0
        })
        | (if player_kit.feet != SetPiece::Plain {
            0b11000
        } else {
            0
        });
    let expected_mounts = [
        usize::from(player_kit.head != SetPiece::Plain),
        2 * usize::from(player_kit.hands != SetPiece::Plain),
        2 * usize::from(player_kit.feet != SetPiece::Plain),
    ];
    // Typed actual weapon, not the top-level fixed Longbow query. Same
    // real Eirin node and nock logic for generalized V3 equipment.
    let longbow_visual = data.id == 0
        && arena.core.player().class == FighterClass::Archer
        && arena.core.player().weapon == Weapon::Longbow;
    let mut longbow_nodes = 0;
    let mut longbow_limbs = 0;
    let mut barbarian_weapon_mounts = 0;
    for entity in scene_spawner.iter_instance_entities(trigger.event().instance_id) {
        if let Some(sculpt) = &sculpt {
            if mesh_materials.get(entity).is_ok() {
                commands.entity(entity).insert(Visibility::Hidden);
            } else if let Ok(name) = names.get(entity) {
                sculpt.mount(&mut commands, entity, name.as_str());
            }
        }
        if data.id == 1
            && arena.armored_dev
            && names.get(entity).is_ok_and(|n| n.as_str() == "hand_l")
        {
            // Actual animated left-hand socket, not a floating marker.
            let iron = mats.add(StandardMaterial {
                base_color: Color::srgb(0.20, 0.27, 0.32),
                metallic: 0.72,
                perceptual_roughness: 0.45,
                ..default()
            });
            let rim = mats.add(StandardMaterial {
                base_color: Color::srgb(0.82, 0.56, 0.19),
                metallic: 0.65,
                perceptual_roughness: 0.38,
                ..default()
            });
            let face = commands
                .spawn((
                    Name::new("Shield plate on left hand"),
                    Mesh3d(meshes.add(Cuboid::new(0.62, 0.84, 0.10))),
                    MeshMaterial3d(iron),
                    Transform::from_xyz(0., 0.07, 0.14),
                ))
                .id();
            commands.entity(entity).add_child(face);
            for (x, y, w, h) in [
                (0., 0.40, 0.65, 0.055),
                (0., -0.40, 0.65, 0.055),
                (-0.31, 0., 0.055, 0.80),
                (0.31, 0., 0.055, 0.80),
            ] {
                let edge = commands
                    .spawn((
                        Name::new("Shield bronze edge"),
                        Mesh3d(meshes.add(Cuboid::new(w, h, 0.12))),
                        MeshMaterial3d(rim.clone()),
                        Transform::from_xyz(x, y, 0.),
                    ))
                    .id();
                commands.entity(face).add_child(edge);
            }
            arena.shield_socket_ready = true;
        }
        if longbow_visual {
            let player = arena.core.player();
            let name = names.get(entity).map(|n| n.as_str()).unwrap_or("");
            if let Some(scale) =
                super::visual::longbow_node_scale(player.class, player.weapon, name)
            {
                if let Ok(local) = local_transforms.get(entity) {
                    let mut shape = *local;
                    shape.scale *= scale;
                    commands.entity(entity).insert(shape);
                    longbow_nodes += 1;
                }
            }
            if let Some(color) = super::visual::longbow_limb_tint(player.class, player.weapon, name)
            {
                if let Ok(mesh) = mesh_materials.get(entity) {
                    if let Some(mut tint) = mats.get(&mesh.0).cloned() {
                        tint.base_color = color;
                        commands
                            .entity(entity)
                            .insert(MeshMaterial3d(mats.add(tint)));
                        longbow_limbs += 1;
                    }
                }
            }
        }
        if data.id == 0 && arena.core.player().class == FighterClass::Barbarian {
            let name = names.get(entity).map(|n| n.as_str()).unwrap_or("");
            if name.starts_with("Samurai_Blade")
                || name.starts_with("SamuraiArmor_Head")
                || name.starts_with("SamuraiArmor_spine")
                || name.starts_with("SamuraiArmor_upperarm")
            {
                commands.entity(entity).insert(Visibility::Hidden);
            }
            if name.starts_with("Ranger_Body")
                || name.starts_with("Ranger_Legs")
                || name.starts_with("Ranger_Bracers")
            {
                if let Ok(mesh) = mesh_materials.get(entity) {
                    if let Some(mut tint) = mats.get(&mesh.0).cloned() {
                        tint.base_color = Color::srgb(0.58, 0.40, 0.24);
                        commands
                            .entity(entity)
                            .insert(MeshMaterial3d(mats.add(tint)));
                    }
                }
            }
            if name == "hand_r"
                && rig_joints.contains(entity)
                && super::visual::mount_barbarian_weapon(
                    &mut commands,
                    entity,
                    arena.core.player().weapon,
                    &mut meshes,
                    &mut mats,
                )
            {
                barbarian_weapon_mounts += 1;
            }
        }
        if data.id == 0 && arena.core.player().class == FighterClass::Mage {
            let name = names.get(entity).map(|n| n.as_str()).unwrap_or("");
            if name.starts_with("Samurai_Blade") || name.starts_with("SamuraiArmor_Head") {
                commands.entity(entity).insert(Visibility::Hidden);
            }
            if name.starts_with("Ranger_Body")
                || name.starts_with("Ranger_Legs")
                || name.starts_with("SamuraiArmor_spine")
            {
                if let Ok(mesh) = mesh_materials.get(entity) {
                    if let Some(mut tint) = mats.get(&mesh.0).cloned() {
                        tint.base_color = Color::srgb(0.38, 0.24, 0.58);
                        commands
                            .entity(entity)
                            .insert(MeshMaterial3d(mats.add(tint)));
                    }
                }
            }
            // A glTF render primitive is also named Head, but it is
            // not an animated bone and its origin is at the feet.
            if name == "Head" && rig_joints.contains(entity) {
                let cloth = mats.add(StandardMaterial {
                    base_color: Color::srgb(0.24, 0.12, 0.34),
                    cull_mode: None,
                    perceptual_roughness: 0.91,
                    ..default()
                });
                commands.entity(entity).with_children(|c| {
                    c.spawn((
                        Name::new("Mage open hood"),
                        Mesh3d(meshes.add(super::visual::mage_hood_mesh())),
                        MeshMaterial3d(cloth),
                        Transform::IDENTITY,
                    ));
                });
                info!("Mage open hood mounted on animated Head (group)");
            }
            if matches!(name, "thigh_l" | "thigh_r") {
                let cloth = mats.add(StandardMaterial {
                    base_color: Color::srgb(0.32, 0.18, 0.44),
                    cull_mode: None,
                    perceptual_roughness: 0.91,
                    ..default()
                });
                commands.entity(entity).with_children(|c| {
                    c.spawn((
                        Name::new("Mage split robe panel"),
                        Mesh3d(meshes.add(super::visual::mage_cloth_panel())),
                        MeshMaterial3d(cloth),
                        Transform::from_xyz(0.0, 0.0, 0.087),
                    ));
                });
            }
            if name == "hand_r" {
                let grip = mats.add(StandardMaterial {
                    base_color: Color::srgb(0.30, 0.19, 0.11),
                    ..default()
                });
                let gem = mats.add(StandardMaterial {
                    base_color: Color::srgb(0.67, 0.36, 1.0),
                    emissive: Color::srgb(0.64, 0.31, 1.0).to_linear(),
                    ..default()
                });
                let focus = false;
                let shaft = meshes.add(Cuboid::new(0.045, 0.045, if focus { 0.35 } else { 0.96 }));
                let orb = meshes.add(Sphere::new(if focus { 0.125 } else { 0.085 }));
                commands.entity(entity).with_children(|c| {
                    c.spawn((
                        Name::new("Mage staff"),
                        Mesh3d(shaft),
                        MeshMaterial3d(grip),
                        Transform::from_xyz(0.0, 0.04, if focus { 0.12 } else { 0.40 }),
                    ));
                    c.spawn((
                        GroupMageGem,
                        Name::new("Mage focus gem"),
                        Mesh3d(orb),
                        MeshMaterial3d(gem),
                        Transform::from_xyz(0.0, 0.04, if focus { 0.32 } else { 0.92 }),
                    ));
                });
                info!(
                    "Player magic focus mounted: {}",
                    if focus { "orb" } else { "staff" }
                );
            }
        }
        if let Some(kit) = &kit_visuals {
            let name = names.get(entity).map(|n| n.as_str()).unwrap_or("");
            if rig_joints.contains(entity) && kit.mount(&mut commands, entity, name) {
                let (slot, bit) = match name {
                    "Head" => (0, 0b00001),
                    "lowerarm_l" => (1, 0b00010),
                    "lowerarm_r" => (1, 0b00100),
                    "calf_l" => (2, 0b01000),
                    "calf_r" => (2, 0b10000),
                    _ => unreachable!("VisualKit only mounts known sockets"),
                };
                kit_mounts[slot] += 1;
                kit_socket_bits |= bit;
            }
            // Same material lookup/tint as normal duel, on original skinned
            // shell. Mounts above are actual additional geometry, not tint-only.
            let p = arena.core.player();
            let piece = super::visual::equipment_piece_for_node(p.armor, p.kit, name);
            if piece != SetPiece::Plain {
                if let Ok(mesh) = mesh_materials.get(entity) {
                    if let Some(mut tint) = mats.get(&mesh.0).cloned() {
                        tint.base_color =
                            super::visual::equipment_piece_tint(piece, tint.base_color);
                        commands
                            .entity(entity)
                            .insert(MeshMaterial3d(mats.add(tint)));
                    }
                }
            }
        }
        let Ok(mut anim) = players.get_mut(entity) else {
            continue;
        };
        let idle = data.binding.indices["Idle"].0;
        anim.stop_all();
        let mut transitions = AnimationTransitions::new();
        transitions.play(&mut anim, idle, Duration::ZERO).repeat();
        commands.entity(entity).insert((
            AnimationGraphHandle(data.binding.graph.clone()),
            transitions,
            GroupRig {
                id: data.id,
                binding: data.binding.clone(),
                current: "Idle",
                looping: true,
            },
        ));
        count += 1;
    }
    if longbow_visual {
        arena.longbow_geometry_ready = longbow_nodes == 1
            && longbow_limbs > 0
            && arena.core.player().weapon == Weapon::Longbow;
        if arena.longbow_geometry_ready {
            info!("Group Longbow geometry mounted on real Eirin node ({longbow_limbs} limbs); shared bow socket retained");
        }
    }
    if data.id == 0 {
        info!(
            "Group selected kit sockets actual {:?}/{:05b} expected {:?}/{:05b}",
            kit_mounts, kit_socket_bits, expected_mounts, expected_socket_bits
        );
    }
    if data.id == 0 && arena.core.player().class == FighterClass::Barbarian {
        info!(
            "Group actual {:?} animated hand_r mounts: {barbarian_weapon_mounts}",
            arena.core.player().weapon
        );
    }
    if count == 0
        || (data.id == 0
            && arena.core.player().class == FighterClass::Barbarian
            && barbarian_weapon_mounts != 1)
        || (data.id == 1 && arena.armored_dev && !arena.shield_socket_ready)
        || (longbow_visual && !arena.longbow_geometry_ready)
        || (data.id == 0
            && (kit_mounts != expected_mounts || kit_socket_bits != expected_socket_bits))
    {
        arena.model_failed = true;
        return;
    }
    arena.ready[data.id as usize] = true;
    commands.entity(scene).insert(Visibility::Inherited);
    info!(
        "Group rig {} ready ({} animation player{})",
        data.id,
        count,
        if count == 1 { "" } else { "s" }
    );
}

fn nearest(core: &GroupTraining) -> Option<usize> {
    let p = pt(core.player().player_location);
    core.enemies()
        .iter()
        .enumerate()
        .filter(|(_, e)| e.alive())
        .min_by(|(_, a), (_, b)| {
            p.distance_squared(pt(a.position))
                .total_cmp(&p.distance_squared(pt(b.position)))
        })
        .map(|(i, _)| i)
}
fn drive(
    time: Res<Time>,
    mut arena: ResMut<GroupArena>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    camera: Query<&Transform, With<GroupCamera>>,
    mut bow: Option<ResMut<crate::bow_visual::BowVisualInput>>,
    release: Option<Res<crate::bow_visual::BowVisualPose>>,
    mage_gem: Query<&GlobalTransform, With<GroupMageGem>>,
) {
    let mage = arena.core.player().class == FighterClass::Mage;
    let archer = arena.core.player().class == FighterClass::Archer;
    let visual_kit = super::ranged_visual_kit(arena.core.player().weapon);
    if let Some(b) = bow.as_mut() {
        b.kit = visual_kit;
    }
    let touch = web::duel_read_controls();
    let has = |mask| touch & mask != 0;
    let input = |names: [KeyCode; 2], mask| keyboard.any_pressed(names) || has(mask);
    let walk = Vec3::new(
        i32::from(input([KeyCode::KeyD, KeyCode::ArrowRight], 8)) as f32
            - i32::from(input([KeyCode::KeyA, KeyCode::ArrowLeft], 4)) as f32,
        0.,
        i32::from(input([KeyCode::KeyS, KeyCode::ArrowDown], 2)) as f32
            - i32::from(input([KeyCode::KeyW, KeyCode::ArrowUp], 1)) as f32,
    );
    let mut stick = Vec3::new(web::duel_move_x(), 0., web::duel_move_y());
    if stick != Vec3::ZERO {
        if let Ok(cam) = camera.get_single() {
            let right = cam.right();
            let forward = cam.forward();
            let right = Vec3::new(right.x, 0., right.z).normalize_or_zero();
            let forward = Vec3::new(forward.x, 0., forward.z).normalize_or_zero();
            stick = right * stick.x - forward * stick.z;
        }
    }
    let walk = if stick != Vec3::ZERO { stick } else { walk }.normalize_or_zero();
    let f = arena.ultimate_dev && (keyboard.just_pressed(KeyCode::KeyF) || has(1024));
    let keys = Keys {
        light: (if archer {
            keyboard.pressed(KeyCode::KeyX) || mouse.pressed(MouseButton::Left)
        } else {
            keyboard.just_pressed(KeyCode::KeyX) || mouse.just_pressed(MouseButton::Left)
        }) || has(16),
        dash: keyboard.just_pressed(KeyCode::KeyQ) || has(64),
        heavy: keyboard.just_pressed(KeyCode::KeyE) || has(512),
        parry: keyboard.just_pressed(KeyCode::KeyC)
            || mouse.just_pressed(MouseButton::Right)
            || has(32),
        dodge: keyboard.just_pressed(KeyCode::Space) || has(256),
    };
    let checkpoint_action = if arena.checkpoint == DevCheckpoint::Off {
        0
    } else {
        group_checkpoint_take_action()
    };
    let rigs_ready = !arena.model_failed && arena.ready.iter().all(|v| *v);
    if arena.campaign_dev {
        #[cfg(target_arch = "wasm32")]
        if group_route_v3_requested() && !route_v3_matches(&arena) {
            arena.campaign_failed = true;
        }
        if arena.campaign_failed || arena.model_failed {
            campaign_invalid(arena.campaign_v7);
            return;
        }
        if !rigs_ready {
            return;
        }
        if !arena.campaign_offered {
            arena.campaign_offered = offer_campaign_core(&arena);
            if !arena.campaign_offered {
                arena.campaign_failed = true;
                campaign_invalid(arena.campaign_v7);
            }
            return;
        }
        if !campaign_can_run(arena.campaign_v7) {
            arena.events = FrameEvents::default();
            if let Some(b) = bow.as_mut() {
                let target = nearest(&arena.core)
                    .map(|i| pt(arena.core.enemies()[i].position))
                    .unwrap_or(pt(arena.core.player().player_location) + pt(arena.core.facing()));
                **b = super::archer_bow(arena.core.player(), target);
            }
            return;
        }
        if arena.core.won() || arena.core.lost() {
            if !arena.campaign_terminal_sent {
                arena.campaign_terminal_sent = write_campaign_core(&arena);
                if !arena.campaign_terminal_sent {
                    arena.campaign_failed = true;
                    campaign_invalid(arena.campaign_v7);
                }
            }
            return;
        }
    }
    if !arena.campaign_dev
        && (keyboard.just_pressed(KeyCode::KeyR)
            || has(128)
            || (rigs_ready && checkpoint_action == 3 && arena.checkpoint == DevCheckpoint::Invalid))
    {
        if arena.checkpoint != DevCheckpoint::Off {
            if !group_checkpoint_clear() {
                arena.checkpoint = DevCheckpoint::Invalid;
                return;
            }
            arena.checkpoint = DevCheckpoint::Ready;
        }
        arena.core = selected_core(
            arena.core.player().class,
            arena.ultimate_dev,
            arena.armored_dev,
            arena.longbow_dev,
            arena.maul_dev,
        );
        arena.generation = arena.generation.wrapping_add(1);
        arena.release_position = Vec3::ZERO;
        arena.strafing = false;
        arena.spell_flash = None;
        if let Some(b) = bow.as_mut() {
            **b = crate::bow_visual::BowVisualInput {
                kit: visual_kit,
                ..Default::default()
            };
        }
        arena.started = false;
        arena.events = FrameEvents::default();
        arena.flash = [0.; 2];
        arena.moved = [false; 2];
        arena.message.clear();
        arena.message_left = 0.;
        return;
    }
    if arena.model_failed || !arena.ready.iter().all(|v| *v) {
        return;
    }
    if arena.checkpoint != DevCheckpoint::Off {
        let save = checkpoint_action == 1 || keyboard.just_pressed(KeyCode::KeyK);
        if arena.checkpoint == DevCheckpoint::Ready && save {
            // Previous complete frame; no input, timer advance or contact replay.
            arena.checkpoint =
                if save_dev_checkpoint(&arena.core, arena.armored_dev, arena.longbow_dev) {
                    DevCheckpoint::Paused
                } else {
                    DevCheckpoint::Invalid
                };
            arena.events = FrameEvents::default();
            return;
        }
        if matches!(
            arena.checkpoint,
            DevCheckpoint::Paused | DevCheckpoint::Invalid
        ) {
            arena.events = FrameEvents::default();
            // The authored pose/socket remains driven by the restored action while
            // physics is frozen; visual wave entities rebuild by stable IDs.
            if let Some(b) = bow.as_mut() {
                let target = nearest(&arena.core)
                    .map(|i| pt(arena.core.enemies()[i].position))
                    .unwrap_or(pt(arena.core.player().player_location) + pt(arena.core.facing()));
                **b = super::archer_bow(arena.core.player(), target);
            }
            if arena.checkpoint == DevCheckpoint::Paused && checkpoint_action == 2 {
                arena.checkpoint = DevCheckpoint::Ready;
            }
            // Continue click itself is never interpreted as an attack.
            return;
        }
    }
    arena.started |= walk != Vec3::ZERO
        || keys.light
        || keys.dash
        || keys.heavy
        || keys.parry
        || keys.dodge
        || f;
    if !arena.started || arena.core.won() || arena.core.lost() {
        arena.events = FrameEvents::default();
        if let Some(b) = bow.as_mut() {
            **b = crate::bow_visual::BowVisualInput {
                kit: visual_kit,
                ..Default::default()
            };
        }
        return;
    }
    let dt = time.delta_secs().min(0.05);
    if dt <= 0. {
        return;
    }
    for f in &mut arena.flash {
        *f = (*f - dt).max(0.);
    }
    arena.message_left = (arena.message_left - dt).max(0.);
    if let Some((_, time)) = arena.spell_flash.as_mut() {
        *time = (*time - dt).max(0.);
    }
    let p = pt(arena.core.player().player_location);
    let old_pose = arena.core.player().player.pose;
    let enemy_dir = nearest(&arena.core)
        .map(|i| (pt(arena.core.enemies()[i].position) - p).normalize_or_zero())
        .unwrap_or(Vec3::NEG_Z);
    let old_facing = pt(arena.core.facing());
    let aim = if keys.dodge
        && arena.core.player().dodge_left <= 0.
        && arena.core.player().player.can_dodge()
    {
        pt(dodge_heading(xy(walk), xy(enemy_dir), xy(old_facing)))
    } else if (archer || mage) && (keys.light || keys.dash || keys.heavy || keys.parry) {
        enemy_dir
    } else if walk != Vec3::ZERO {
        walk
    } else if keys.light || keys.dash || keys.heavy || keys.parry {
        enemy_dir
    } else {
        old_facing
    };
    arena.core.locomotion(walk != Vec3::ZERO);
    let activated = f && !keys.dodge && arena.core.activate_test_ultimate();
    if activated {
        web::duel_sound(match arena.core.player().class {
            FighterClass::Samurai => "ultimate-sword",
            FighterClass::Barbarian => "ultimate-quake",
            FighterClass::Archer => "ultimate-arrows",
            FighterClass::Mage => "ultimate-star",
        });
    } else {
        arena.core.begin_input(keys, xy(aim));
    }
    let action = arena.core.player().player;
    let position = arena.core.controller_position(xy(walk), dt);
    let previous = [
        arena.core.enemies()[0].position,
        arena.core.enemies()[1].position,
    ];
    let actual_nock = if mage {
        mage_gem.get_single().ok().map(GlobalTransform::translation)
    } else {
        release.as_ref().and_then(|r| r.release.map(|p| p.position))
    };
    let events = if archer || mage {
        arena
            .core
            .resolve_after_move_with_socket(dt, position, actual_nock.map(|p| (xy(p), p.y)))
    } else {
        arena.core.resolve_after_move(dt, position)
    };
    arena.strafing = archer && walk != Vec3::ZERO;
    if let Some(b) = bow.as_mut() {
        let target = nearest(&arena.core)
            .map(|i| pt(arena.core.enemies()[i].position))
            .unwrap_or(pt(position) + enemy_dir);
        **b = super::archer_bow(arena.core.player(), target);
    }
    if let Some((_, shot)) = events.release {
        if let Some(p) = actual_nock {
            arena.release_position = p;
        }
        web::duel_sound(match shot {
            Shot::Normal
                if mage || visual_kit == crate::bow_visual::RangedVisualKit::ArcaneFocus =>
            {
                "magic"
            }
            Shot::Pierce
                if mage || visual_kit == crate::bow_visual::RangedVisualKit::ArcaneFocus =>
            {
                "magic-lance"
            }
            Shot::Volley if visual_kit == crate::bow_visual::RangedVisualKit::ArcaneFocus => {
                "magic"
            }
            Shot::Normal if visual_kit == crate::bow_visual::RangedVisualKit::Crossbow => {
                "arrow-pierce"
            }
            Shot::Normal => "arrow",
            Shot::Pierce => "arrow-pierce",
            Shot::Volley => "arrow-volley",
        });
    }
    if events.release_missing {
        warn!("Group ranged real socket unavailable on contact");
    }
    if let Some((c, _)) = events.spell_impact {
        arena.spell_flash = Some((c, 0.32));
        web::duel_sound("spell-impact");
    }

    let moved = std::array::from_fn(|i| {
        pt(previous[i]).distance_squared(pt(arena.core.enemies()[i].position)) > 0.000001
    });
    arena.moved = moved;
    if action.pose != old_pose {
        match action.pose {
            Move::Light(_) => {
                web::duel_sound(if arena.core.player().class == FighterClass::Barbarian {
                    "axe-slash"
                } else {
                    "slash"
                })
            }
            Move::Dash => {
                web::duel_sound(if arena.core.player().class == FighterClass::Barbarian {
                    "axe-dash"
                } else {
                    "dash"
                })
            }
            Move::Dodge => web::duel_sound("dodge"),
            Move::Backstep => web::duel_sound("backstep"),
            Move::Heavy => {
                web::duel_sound(if arena.core.player().class == FighterClass::Barbarian {
                    "axe-sweep"
                } else if mage {
                    "magic"
                } else {
                    "sweep"
                })
            }
            Move::Parry => web::duel_sound(if mage { "magic" } else { "warning" }),
            _ => {}
        }
    }
    if events.ultimate_pulses != 0 {
        web::duel_sound(match arena.core.player().class {
            FighterClass::Samurai => "ultimate-sword-hit",
            FighterClass::Barbarian => "ultimate-quake-hit",
            FighterClass::Archer if events.ultimate_pulses & 8 != 0 => "arrow-rain-final",
            FighterClass::Archer => "ultimate-arrows-hit",
            FighterClass::Mage => "ultimate-star-hit",
        });
    }
    if events.warning.is_some() {
        web::duel_sound("warning");
    }
    if events.shield_breaks[0] > 0 {
        arena.message = "Щит разбит · окно контратаки".into();
        arena.message_left = 1.1;
        web::duel_sound("parry");
    } else if events.shield_blocks[0] > 0 {
        arena.message = "Щит блокирует фронт · E или обойти".into();
        arena.message_left = 1.1;
        web::duel_sound("block");
    }
    if events.hits != [0, 0] {
        for i in 0..2 {
            if events.hits[i] > 0 {
                arena.flash[i] = 0.22;
            }
        }
        if events.ultimate_pulses == 0 {
            web::duel_sound(if events.hits.iter().any(|d| *d >= 25) {
                "heavy-impact"
            } else {
                "hit-target"
            });
        }
        if events.shield_breaks[0] == 0 && events.shield_blocks[0] == 0 {
            arena.message = format!("Урон: Страж {} · Палач {}", events.hits[0], events.hits[1]);
        }
        arena.message_left = 1.1;
    } else if events.shield_blocks[0] == 0
        && (events.player_contact.is_some() || events.missed_waves > 0)
    {
        arena.message = "Промах".into();
        arena.message_left = 0.6;
        web::duel_sound("miss");
    }
    if let Some(c) = events.incoming {
        arena.message = match c.cue {
            Cue::DodgeAvoided => "Уклонение!".into(),
            Cue::Parry => "Парирование!".into(),
            Cue::Block(d) => format!("Блок! Урон {d}"),
            Cue::Hurt(d) => format!(
                "{} · получен урон {d}",
                if c.index == 0 {
                    "Страж"
                } else {
                    "Палач"
                }
            ),
            Cue::Loss => "Поражение".into(),
            _ => "Атака прошла мимо".into(),
        };
        arena.message_left = 1.15;
        match c.cue {
            Cue::Parry => web::duel_sound("parry"),
            Cue::Block(_) => web::duel_sound("block"),
            Cue::Hurt(_) | Cue::Loss => web::duel_sound("hit-player"),
            _ => {}
        }
    }
    arena.events = events;
    if arena.campaign_dev {
        let ok = write_campaign_core(&arena);
        if !ok {
            arena.campaign_failed = true;
            campaign_invalid(arena.campaign_v7);
        }
        if ok && (arena.core.won() || arena.core.lost()) {
            arena.campaign_terminal_sent = true;
        }
    }
}

fn action_phase(t: f32, duration: f32, contact: f32, at: f32) -> f32 {
    if t <= contact {
        t / contact.max(0.001) * at
    } else {
        at + (t - contact) / (duration - contact).max(0.001) * (1. - at)
    }
}
fn animate(
    arena: Res<GroupArena>,
    clips: Res<Assets<AnimationClip>>,
    mut rigs: Query<(
        &mut GroupRig,
        &mut AnimationPlayer,
        &mut AnimationTransitions,
    )>,
) {
    for (mut rig, mut player, mut transitions) in &mut rigs {
        let (name, looping, phase) = if rig.id == 0 {
            let a = arena.core.player().player;
            let axe = arena.core.player().class == FighterClass::Barbarian;
            let archer = arena.core.player().class == FighterClass::Archer;
            let mage = arena.core.player().class == FighterClass::Mage;
            match a.pose {
                Move::Idle | Move::Walk | Move::Run => {
                    (if a.pose == Move::Idle { "Idle" } else { "Run" }, true, 0.)
                }
                Move::Light(i) => {
                    let (n, c) = match i {
                        1 => (if axe { "AxeSlash1" } else { "CombatSlash1" }, 0.41),
                        2 => (if axe { "AxeSlash2" } else { "CombatSlash2" }, 0.391),
                        _ => (if axe { "AxeSlash3" } else { "CombatSlash3" }, 0.347),
                    };
                    (
                        n,
                        false,
                        action_phase(a.elapsed, a.duration(), LIGHT_CONTACT, c),
                    )
                }
                Move::Dash => (
                    "CombatDash",
                    false,
                    action_phase(a.elapsed, a.duration(), 0.235, 0.56),
                ),
                Move::Heavy => (
                    if mage {
                        "MageArea"
                    } else if axe {
                        "AxeSlam"
                    } else {
                        "CombatSweep"
                    },
                    false,
                    action_phase(a.elapsed, a.duration(), HEAVY_CONTACT, 0.596),
                ),
                Move::Shoot(shot) if mage => (
                    if shot == Shot::Normal {
                        "MageQuick"
                    } else {
                        "MagePower"
                    },
                    false,
                    action_phase(
                        a.elapsed,
                        a.duration(),
                        a.shot_contact(shot),
                        if shot == Shot::Normal { 0.563 } else { 0.671 },
                    ),
                ),
                Move::Shoot(shot) if archer => {
                    let name = if arena.core.player().weapon == Weapon::ArcanePistol {
                        match shot {
                            Shot::Normal => "MageQuick",
                            Shot::Pierce => "MagePower",
                            Shot::Volley => "MageArea",
                        }
                    } else {
                        match (arena.strafing, shot) {
                            (true, Shot::Normal) => "BowStrafe",
                            (true, Shot::Pierce) => "BowStrafePierce",
                            (true, Shot::Volley) => "BowStrafeVolley",
                            (false, Shot::Normal) => "BowFocus",
                            (false, Shot::Pierce) => "BowPierce",
                            (false, Shot::Volley) => "BowVolley",
                        }
                    };
                    let at = a.shot_contact(shot);
                    let last = a.last_shot_contact(shot);
                    let span = (last - at).max(0.001);
                    let phase = match shot {
                        Shot::Volley => {
                            if a.elapsed <= at {
                                0.422 * a.elapsed / at
                            } else if a.elapsed <= last {
                                0.422 + 0.406 * (a.elapsed - at) / span
                            } else {
                                0.828
                                    + 0.171 * (a.elapsed - last) / (a.duration() - last).max(0.001)
                            }
                        }
                        _ => action_phase(
                            a.elapsed,
                            a.duration(),
                            at,
                            if arena.core.player().weapon == Weapon::ArcanePistol {
                                if shot == Shot::Normal {
                                    0.563
                                } else {
                                    0.671
                                }
                            } else {
                                0.74
                            },
                        ),
                    };
                    (name, false, phase)
                }
                Move::Ultimate(class) => (
                    match class {
                        FighterClass::Samurai => "UltimateMoon",
                        FighterClass::Barbarian => "UltimateQuake",
                        FighterClass::Archer => "UltimateRain",
                        FighterClass::Mage => "UltimateStar",
                    },
                    false,
                    a.elapsed / a.duration(),
                ),
                Move::Backstep if archer => ("CombatBackstep", false, a.elapsed / a.duration()),
                Move::Dodge => (
                    if mage {
                        "MageRoll"
                    } else if archer {
                        "CombatRoll"
                    } else if axe {
                        "AxeRoll"
                    } else {
                        "BladeRoll"
                    },
                    false,
                    a.elapsed / a.duration(),
                ),
                Move::Parry => (
                    if mage {
                        "MageWard"
                    } else if axe {
                        "AxeGuard"
                    } else {
                        "BladeGuard"
                    },
                    false,
                    a.elapsed / a.duration(),
                ),
                Move::Hit => ("HeavyRecoil", false, a.elapsed / a.duration()),
                Move::Down => ("Death", false, 0.92),
                _ => ("Idle", true, 0.),
            }
        } else {
            let i = rig.id as usize - 1;
            let e = arena.core.enemies()[i];
            let (n, at) = if e.kind != EnemyKind::Sweeper {
                ("CombatSlash1", 0.41)
            } else {
                ("AxeSlam", 0.596)
            };
            match (e.pose, e.shield_stance()) {
                (EnemyPose::Approach, ShieldStance::Guard(_)) => ("BladeGuard", false, 0.46),
                (EnemyPose::Approach, ShieldStance::Open(left)) => {
                    ("HeavyRecoil", false, 1. - left / 0.60)
                }
                (pose, _) => match pose {
                    EnemyPose::Approach => (if arena.moved[i] { "Walk" } else { "Idle" }, true, 0.),
                    EnemyPose::Windup => (n, false, e.elapsed / e.kind.warning() * at),
                    EnemyPose::Recovery if e.recovery_contacted => (
                        n,
                        false,
                        at + (1. - at) * e.elapsed / e.recovery_for().max(0.001),
                    ),
                    EnemyPose::Recovery => (
                        "HitReaction",
                        false,
                        e.elapsed / e.recovery_for().max(0.001),
                    ),
                    EnemyPose::Stagger => ("HeavyRecoil", false, e.elapsed / 0.38),
                    EnemyPose::Down => ("Death", false, 0.92),
                },
            }
        };
        let (node, asset) = &rig.binding.indices[name];
        let node = *node;
        let duration = clips.get(asset).map(AnimationClip::duration).unwrap_or(1.);
        if rig.current != name || rig.looping != looping {
            let active = transitions
                .play(
                    &mut player,
                    node,
                    Duration::from_millis(if looping { 100 } else { 65 }),
                )
                .set_weight(1.);
            if looping {
                active.repeat().set_speed(1.0);
            } else {
                active
                    .set_repeat(RepeatAnimation::Never)
                    .set_speed(if name == "Death" { 1.0 } else { 0. });
            }
            rig.current = name;
            rig.looping = looping;
        }
        if !looping && name != "Death" {
            if let Some(active) = player.animation_mut(node) {
                active.set_seek_time(phase.clamp(0., 0.999) * duration);
            }
        }
    }
}

fn update_visuals(
    arena: Res<GroupArena>,
    time: Res<Time>,
    marker_materials: Res<MarkerMaterials>,
    mut actors: Query<
        (&GroupActor, &mut Transform),
        (
            Without<GroupCamera>,
            Without<Marker>,
            Without<Threat>,
            Without<SweepPreview>,
        ),
    >,
    mut markers: Query<
        (
            &Marker,
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (
            Without<GroupActor>,
            Without<Threat>,
            Without<SweepPreview>,
            Without<GroupCamera>,
        ),
    >,
    mut threats: Query<
        (&Threat, &mut Transform, &mut Visibility),
        (
            Without<GroupActor>,
            Without<Marker>,
            Without<SweepPreview>,
            Without<GroupCamera>,
        ),
    >,
    mut sweep: Query<
        (&mut Transform, &mut Visibility),
        (
            With<SweepPreview>,
            Without<GroupActor>,
            Without<Marker>,
            Without<Threat>,
            Without<GroupCamera>,
        ),
    >,
    mut camera: Query<
        &mut Transform,
        (
            With<GroupCamera>,
            Without<GroupActor>,
            Without<Marker>,
            Without<Threat>,
            Without<SweepPreview>,
        ),
    >,
) {
    let p = pt(arena.core.player().player_location);
    let selected = nearest(&arena.core);
    for (actor, mut tr) in &mut actors {
        let (position, heading, scale) = if actor.0 == 0 {
            (p, arena.core.facing(), Vec3::ONE)
        } else {
            let enemy = arena.core.enemies()[actor.0 as usize - 1];
            (
                pt(enemy.position),
                enemy.heading,
                if actor.0 == 1 {
                    Vec3::new(1.07, 1.08, 1.07)
                } else {
                    Vec3::new(1.08, 1.15, 1.08)
                },
            )
        };
        tr.translation = position;
        tr.rotation = heading_rotation(heading);
        tr.scale = scale;
    }
    for (id, mut tr, mut vis, mut mat) in &mut markers {
        let i = id.0 as usize;
        let (position, alive) = if i == 0 {
            (p, !arena.core.lost())
        } else {
            (
                pt(arena.core.enemies()[i - 1].position),
                arena.core.enemies()[i - 1].alive(),
            )
        };
        tr.translation = position + Vec3::Y * 0.055;
        *vis = if alive {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let active = i > 0 && arena.core.active() == Some(i - 1);
        let lock = i > 0 && selected == Some(i - 1);
        tr.scale = Vec3::new(
            if active || lock { 1.22 } else { 1. },
            0.55,
            if active || lock { 1.22 } else { 1. },
        );
        mat.0 = if i > 0 && arena.flash[i - 1] > 0. {
            marker_materials.hit.clone()
        } else {
            marker_materials.normal[i].clone()
        };
    }
    for (id, mut tr, mut vis) in &mut threats {
        let i = id.0 as usize - 1;
        let enemy = arena.core.enemies()[i];
        let active = enemy.pose == EnemyPose::Windup && !arena.core.won() && !arena.core.lost();
        *vis = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        tr.translation = pt(enemy.position) + Vec3::Y * 0.028;
        tr.rotation = heading_rotation(enemy.heading);
    }
    if let Ok((mut tr, mut vis)) = sweep.get_single_mut() {
        let a = arena.core.player().player;
        *vis = if a.pose == Move::Heavy
            && a.elapsed < HEAVY_CONTACT
            && !arena.core.won()
            && !arena.core.lost()
        {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        tr.translation = arena.core.spell_center().map(pt).unwrap_or(p) + Vec3::Y * 0.067;
        tr.scale = Vec3::new(1., 0.45, 1.);
    }
    if let Ok(mut cam) = camera.get_single_mut() {
        let mut sum = Vec3::ZERO;
        let mut total = 0.;
        let mut spread = 0_f32;
        for e in arena.core.enemies().iter().filter(|e| e.alive()) {
            let d = pt(e.position) - p;
            sum += d.clamp_length_max(6.);
            total += 1.;
            spread = spread.max(d.length());
        }
        let focus = p + sum * (if total > 0. { 0.30 / total } else { 0. });
        let zoom = ((spread - 3.) / 7.).clamp(0., 1.);
        let desired = focus + Vec3::new(0.0, 6.2 + zoom * 1.6, 8.1 + zoom * 1.5);
        let dt = time.delta_secs().min(0.1);
        cam.translation = cam.translation.lerp(desired, 1. - (-6. * dt).exp());
        let target = Transform::from_translation(cam.translation)
            .looking_at(focus + Vec3::Y * 0.8, Vec3::Y)
            .rotation;
        cam.rotation = cam.rotation.slerp(target, 1. - (-7. * dt).exp());
    }
}

fn sync_arrows(
    mut commands: Commands,
    arena: Res<GroupArena>,
    assets: Option<Res<crate::bow_visual::BowVisualAssets>>,
    magic: Option<Res<super::MagicAssets>>,
    mut visuals: Query<(Entity, &GroupArrow, &mut Transform)>,
) {
    let mage = arena.core.player().class == FighterClass::Mage;
    let kit = super::ranged_visual_kit(arena.core.player().weapon);
    let alternative = assets.as_ref().and_then(|a| a.alternate_projectile(kit));
    let (mesh, material) = if let Some((mesh, material)) = alternative.as_ref() {
        (mesh.clone(), material.clone())
    } else if let Some(magic) = magic.as_ref() {
        (magic.mesh.clone(), magic.material.clone())
    } else if let Some(assets) = assets.as_ref() {
        (assets.arrow_mesh.clone(), assets.arrow_material.clone())
    } else {
        return;
    };
    let mut existing = HashMap::new();
    for (entity, id, mut tr) in &mut visuals {
        let live = (id.generation == arena.generation)
            .then(|| arena.core.flights().iter().find(|w| w.id == id.wave))
            .flatten()
            .and_then(|w| w.arrows.iter().find(|a| a.index == id.index));
        if let Some(a) = live {
            tr.translation = pt(a.position) + Vec3::Y * id.height;
            tr.rotation = Quat::from_rotation_arc(Vec3::Z, pt(a.heading));
            existing.insert((id.wave, id.index), entity);
        } else {
            commands.entity(entity).despawn();
        }
    }
    for w in arena.core.flights() {
        for a in &w.arrows {
            if existing.contains_key(&(w.id, a.index)) {
                continue;
            }
            // The released arrow starts at the actual sampled socket height. The
            // physical core is planar: rendering follows its exact XZ trajectory.
            let height = w.release_height;
            commands.spawn((
                Name::new(match kit {
                    crate::bow_visual::RangedVisualKit::Crossbow => {
                        "Group fantasy crossbow dart Flight"
                    }
                    crate::bow_visual::RangedVisualKit::ArcaneFocus => {
                        "Group arcane focus bolt Flight"
                    }
                    _ if mage => "Group Mage real projectile",
                    _ => "Group Eirin real projectile",
                }),
                GroupArrow {
                    generation: arena.generation,
                    wave: w.id,
                    index: a.index,
                    height,
                },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(pt(a.position) + Vec3::Y * height)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Z, pt(a.heading)))
                    .with_scale(if alternative.is_some() {
                        super::ranged_kit_scale(kit, w.shot)
                    } else if mage && w.shot == Shot::Pierce {
                        Vec3::new(1.28, 1.28, 3.84)
                    } else {
                        Vec3::ONE
                    }),
            ));
        }
    }
}

fn mage_fx(
    arena: Res<GroupArena>,
    mut impact: Query<(&mut Transform, &mut Visibility), (With<MageImpact>, Without<MageWard>)>,
    mut ward: Query<(&mut Transform, &mut Visibility), (With<MageWard>, Without<MageImpact>)>,
) {
    if let Ok((mut tr, mut vis)) = impact.get_single_mut() {
        if let Some((center, _)) = arena
            .spell_flash
            .filter(|(_, t)| *t > 0. && !arena.core.won() && !arena.core.lost())
        {
            tr.translation = pt(center) + Vec3::Y * 0.095;
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    if let Ok((mut tr, mut vis)) = ward.get_single_mut() {
        let a = arena.core.player().player;
        let active = a.pose == Move::Parry
            && (0.05..=0.40).contains(&a.elapsed)
            && !arena.core.won()
            && !arena.core.lost();
        tr.translation = pt(arena.core.player().player_location) + Vec3::Y * 0.84;
        *vis = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

fn ultimate_fx(
    arena: Res<GroupArena>,
    time: Res<Time>,
    mut q: Query<(&mut UltimateZone, &mut Transform, &mut Visibility)>,
) {
    if !arena.ultimate_dev {
        return;
    }
    let player = arena.core.player();
    let class = player.class;
    let active =
        matches!(player.player.pose, Move::Ultimate(_)) && !arena.core.lost() && !arena.core.won();
    let pos = if matches!(class, FighterClass::Archer | FighterClass::Mage) {
        player.ultimate_center
    } else {
        player.player_location
    };
    let yaw = heading_rotation(arena.core.facing());
    for (mut zone, mut tr, mut vis) in &mut q {
        if zone.generation != arena.generation {
            zone.generation = arena.generation;
            zone.ttl = 0.;
        }
        if let Some(i) = zone.index {
            if arena.events.ultimate_pulses & (1 << i) != 0 {
                zone.ttl = 0.32;
                let radius = player.ultimate_radius(i);
                tr.translation = pt(pos) + Vec3::Y * (0.092 + 0.002 * i as f32);
                tr.rotation = yaw;
                tr.scale = Vec3::new(radius, 1., radius);
            } else {
                zone.ttl = (zone.ttl - time.delta_secs().min(0.05)).max(0.);
            }
            *vis = if zone.ttl > 0. {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        } else {
            let next = class
                .ultimate_times()
                .iter()
                .enumerate()
                .find(|(_, (at, _))| *at > player.player.elapsed)
                .map(|(i, _)| i);
            if active {
                if let Some(i) = next {
                    let radius = player.ultimate_radius(i);
                    tr.translation = pt(pos) + Vec3::Y * 0.085;
                    tr.rotation = yaw;
                    tr.scale = Vec3::new(radius, 1., radius);
                    *vis = Visibility::Inherited;
                    continue;
                }
            }
            *vis = Visibility::Hidden;
        }
    }
}

fn armored_warning(
    arena: Res<GroupArena>,
    mut warning: Query<(&mut Transform, &mut Visibility), With<ArmoredWarning>>,
) {
    if let Ok((mut tr, mut vis)) = warning.get_single_mut() {
        let e = arena.core.enemies()[0];
        *vis = if e.alive()
            && matches!(e.shield_stance(), ShieldStance::Guard(_))
            && !arena.core.lost()
        {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        tr.translation = pt(e.position) + Vec3::Y * 0.04;
        tr.rotation = heading_rotation(e.heading);
    }
}

fn update_hud(
    arena: Res<GroupArena>,
    mut stats: Query<(&Stat, &mut Text), (Without<Message>, Without<NativeControls>)>,
    mut bars: Query<(&HpFill, &mut Node)>,
    mut message: Query<&mut Text, (With<Message>, Without<Stat>, Without<NativeControls>)>,
    mut controls: Query<&mut Text, (With<NativeControls>, Without<Stat>, Without<Message>)>,
    rendered: Query<(), With<GroupArrow>>,
) {
    if arena.checkpoint != DevCheckpoint::Off {
        group_checkpoint_ui(
            arena.checkpoint as u8,
            !arena.model_failed && arena.ready.iter().all(|v| *v),
        );
    }
    let player = arena.core.player();
    let enemies = arena.core.enemies();
    let hp = [u16::from(player.player_hp), enemies[0].hp, enemies[1].hp];
    let max = [
        u16::from(player.max_hp()),
        arena.core.enemy_max_hp(0),
        arena.core.enemy_max_hp(1),
    ];
    for (id, mut label) in &mut stats {
        let i = id.0 as usize;
        let name = match i {
            0 if player.class == FighterClass::Archer && player.weapon == Weapon::Longbow => {
                "Лучница · Длинный лук"
            }
            0 => player.class.name(),
            1 if arena.armored_dev => "Бастион",
            1 => "Страж",
            _ => "Палач",
        };
        let value = format!("{name}\n{}/{}", hp[i], max[i]);
        if label.0 != value {
            label.0 = value;
        }
    }
    for (id, mut bar) in &mut bars {
        let i = id.0 as usize;
        bar.width = Val::Percent(100. * hp[i] as f32 / max[i] as f32);
    }
    let warning = arena
        .core
        .active()
        .filter(|&i| enemies[i].pose == EnemyPose::Windup);
    let text = if arena.campaign_dev && arena.campaign_failed {
        "DEV · сохранение недоступно · бой остановлен".into()
    } else if arena.model_failed {
        "Ошибка загрузки моделей · бой не начат".into()
    } else if !arena.ready.iter().all(|v| *v) {
        "Групповая тренировка DEV · загрузка моделей".into()
    } else if arena.core.won() && arena.campaign_dev {
        "DEV · оба противника побеждены".into()
    } else if arena.core.lost() && arena.campaign_dev {
        "DEV · поражение".into()
    } else if arena.core.won() {
        "Победа над обоими · без наград · R заново".into()
    } else if arena.core.lost() {
        "Поражение · R заново".into()
    } else if !arena.started && arena.armored_dev {
        "Бастион DEV · фронт заблокирован, E ломает щит".into()
    } else if !arena.started {
        "Тренировка DEV · начни движение или атаку".into()
    } else if warning == Some(0) {
        if arena.armored_dev {
            "Бастион · выпад по сектору · вбок или C".into()
        } else {
            "Страж · выпад по сектору · вбок или C".into()
        }
    } else if warning == Some(1) {
        "Палач · круговая атака · выйди или уворот".into()
    } else if arena.armored_dev && matches!(enemies[0].shield_stance(), ShieldStance::Guard(_)) {
        "Бастион держит щит · сломай E или обойди".into()
    } else if arena.armored_dev && matches!(enemies[0].shield_stance(), ShieldStance::Open(_)) {
        "Щит разбит · окно контратаки".into()
    } else if arena.message_left > 0. {
        arena.message.clone()
    } else if player.class == FighterClass::Mage {
        "X / Q — магия · E — закреплённый круг · C барьер".into()
    } else if player.class == FighterClass::Archer {
        "X / Q — стрелы · E — три волны · C отскок".into()
    } else {
        "X / Q — одна цель · E — круг по обеим".into()
    };
    if let Ok(mut label) = message.get_single_mut() {
        if label.0 != text {
            label.0 = text.clone();
        }
    }
    if let Ok(mut label) = controls.get_single_mut() {
        label.0=format!("WASD · X удар · Q {:.1}с · E {:.1}с · C {:.1}с · Space {:.1}с · Выносл. {:.0} · R заново",
        player.dash_left,player.heavy_left,player.parry_left,player.dodge_left,player.stamina);
    }
    if arena.ultimate_dev {
        web::duel_ultimate_hud(if matches!(player.player.pose, Move::Ultimate(_)) {
            3
        } else if player.ultimate_used {
            1
        } else {
            0
        });
    }
    web::duel_hud(
        player.stamina / 100.,
        player.dodge_left,
        player.dash_left,
        player.heavy_left,
        player.rage,
        player.parry_left,
        player.mana,
    );
    let [x, z] = player.player_location;
    let [x0, z0] = enemies[0].position;
    let [x1, z1] = enemies[1].position;
    group_status(
        &text,
        player.player_hp,
        enemies[0].hp,
        enemies[1].hp,
        player.stamina,
        player.dash_left,
        player.heavy_left,
        player.dodge_left,
        player.combat_time,
        arena.core.active().map_or(-1, |i| i as i32),
        &format!("{:?}", player.player.pose),
        x,
        z,
        x0,
        z0,
        x1,
        z1,
        arena.events.hits[0],
        arena.events.hits[1],
        &arena
            .events
            .incoming
            .map(|c| format!("{}:{:?}", c.index, c.cue))
            .unwrap_or_default(),
        arena.ready.iter().all(|v| *v),
        &format!("{:?}", enemies[0].pose),
        &format!("{:?}", enemies[1].pose),
        player.rage,
        &arena
            .events
            .release
            .map(|(id, shot)| format!("{id}:{shot:?}"))
            .unwrap_or_default(),
        arena
            .core
            .flights()
            .iter()
            .map(|w| w.arrows.len() as u32)
            .sum(),
        arena.events.impacts.len() as u32,
        arena.events.missed_waves,
        arena.events.release_missing,
        arena.release_position.x,
        arena.release_position.y,
        arena.release_position.z,
        player.parry_left,
        rendered.iter().count() as u32,
        player.mana,
        arena
            .events
            .spell_impact
            .map(|(c, _)| c)
            .or_else(|| arena.core.spell_center())
            .unwrap_or([0., 0.])[0],
        arena
            .events
            .spell_impact
            .map(|(c, _)| c)
            .or_else(|| arena.core.spell_center())
            .unwrap_or([0., 0.])[1],
        player.heavy_radius(),
        arena.events.spell_hits[0],
        arena.events.spell_hits[1],
        arena.core.spell_center().is_some() || arena.events.spell_impact.is_some(),
        arena.events.spell_impact.is_some(),
        arena.ultimate_dev,
        player.ultimate_available,
        player.ultimate_used,
        arena.events.ultimate_pulses,
        arena.events.ultimate_hits[0],
        arena.events.ultimate_hits[1],
        player.ultimate_center[0],
        player.ultimate_center[1],
        if matches!(player.player.pose, Move::Ultimate(_)) {
            player.player.elapsed
        } else {
            0.
        },
        arena.armored_dev,
        match enemies[0].shield_stance() {
            ShieldStance::Absent => "Absent",
            ShieldStance::Neutral => "Neutral",
            ShieldStance::Guard(_) => "Guard",
            ShieldStance::Open(_) => "Open",
        },
        match enemies[0].shield_stance() {
            ShieldStance::Guard(t) | ShieldStance::Open(t) => t,
            _ => 0.,
        },
        arena.events.shield_blocks[0],
        arena.events.shield_breaks[0],
        arena.shield_socket_ready,
        max[1],
        max[2],
        &format!("{:?}", player.weapon),
        player.shot_range(),
        arena.longbow_geometry_ready,
    );
}
