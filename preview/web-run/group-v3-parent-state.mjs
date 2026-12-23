// Source-only V3 parent transaction plans. Caller must hold the shared parent
// Web Lock and use the ACTUAL configured Rust codec from the current iframe.
// This module cannot mount a renderer or grant an unverified reward.
import {devRunKey,devCheckpointKey,groupRouteNode} from './group-route-v3.mjs';
import {validateGroupEntry} from './group-entry.mjs';
import {prepareGroupSettlement} from './group-settlement.mjs';
const token=x=>typeof x==='string'&&/^[a-f0-9]{32}$/.test(x);
const int=(x,a,b)=>Number.isInteger(x)&&x>=a&&x<=b;
const clone=x=>JSON.parse(JSON.stringify(x));
const poses=['Approach','Windup','Recovery','Stagger','Down'];
const packet=x=>typeof x==='string'&&x.length>0&&x.length<=65536;
function exactGroup(run,authority){const v=run?.visit,route=groupRouteNode(run,v?.id);return !!route&&!!v?.groupEntry&&validateGroupEntry(v.groupEntry,run,v,route,authority);}
// All plans include the exact persisted basis; commit rechecks it inside lock.
export function freshV3Lease(run,lease,authority){
 if(!exactGroup(run,authority)||run.visit.started||run.groupPendingLease!=null||!token(lease)||run.visit.lease===lease)return null;
 const next=clone(run);next.visit.lease=lease;next.groupPendingLease=null;
 return {basis:JSON.stringify(run),next,cleanup:run.visit.lease?devCheckpointKey(run.visit.checkpointToken,run.visit.lease):null};
}
export function proposeV3Rotation(run,newLease,raw,authority){
 if(!exactGroup(run,authority)||!run.visit.started||!packet(raw)||!token(newLease)||newLease===run.visit.lease||
    run.groupPendingLease!=null&&run.groupPendingLease!==newLease)return null;
 const next=clone(run);next.groupPendingLease=newLease;
 return {basis:JSON.stringify(run),next,oldKey:devCheckpointKey(run.visit.checkpointToken,run.visit.lease),oldRaw:raw};
}
// A real decode validates physical state and its bound descriptor in Rust;
// this is only an additional parent-side summary shape/range check.
function summary(s,run,lease,authority){
 const v=run.visit,e=v.groupEntry;
 if(!s||s.version!==7||s.kind!=='ordinary-group'||s.visit!==v.checkpointToken||s.lease!==lease||
    !validateGroupEntry(s.entry,run,v,groupRouteNode(run,v.id),authority)||!int(s.playerHp,0,e.entryHp)||
    typeof s.ultimateUsed!=='boolean'||(!e.ultimateAvailable&&s.ultimateUsed)||(v.ultimateUsed&&!s.ultimateUsed)||
    !Array.isArray(s.enemies)||s.enemies.length!==2)return null;
 for(let i=0;i<2;i++){const x=s.enemies[i],max=(i?112:96)+12*e.cycle;if(!x||x.id!==i||x.kind!==(i?'Sweeper':'Guard')||!int(x.hp,0,max)||!poses.includes(x.pose)||(x.hp===0)!==(x.pose==='Down'))return null;}
 if(s.playerHp===0&&s.enemies.every(x=>x.hp===0))return null;
 return s;
}
function decode(raw,run,lease,codec,authority){
 if(!packet(raw)||typeof codec?.validate!=='function')return null;
 try{return summary(JSON.parse(codec.validate(raw,run.visit.checkpointToken,lease)),run,lease,authority);}catch{return null;}
}
export function completeV3Rotation(run,oldRaw,codec,authority){
 if(!exactGroup(run,authority)||!run.visit.started||!token(run.groupPendingLease)||run.groupPendingLease===run.visit.lease)return null;
 const v=run.visit,pending=run.groupPendingLease,old=decode(oldRaw,run,v.lease,codec,authority);if(!old)return null;
 let rebound;
 try{rebound=JSON.parse(codec.rebind(oldRaw,v.checkpointToken,v.lease,pending));}catch{return null;}
 const nextSummary=summary(rebound?.summary,run,pending,authority);
 if(!nextSummary||!packet(rebound.raw)||nextSummary.playerHp!==old.playerHp||nextSummary.ultimateUsed!==old.ultimateUsed||JSON.stringify(nextSummary.enemies)!==JSON.stringify(old.enemies))return null;
 // The rebind must preserve the entire physical packet, not only the summary.
 // Exact wire JSON from Rust includes immutable entry + state; only lease may change.
 try{const before=JSON.parse(oldRaw),after=JSON.parse(rebound.raw);if(before.lease!==v.lease||after.lease!==pending||JSON.stringify({...before,lease:pending})!==JSON.stringify(after))return null;}catch{return null;}
 const next=clone(run);next.visit.lease=pending;next.groupPendingLease=null;next.visit.ultimateUsed=old.ultimateUsed;next.ultimateRest=next.visit.ultimateBlocked||old.ultimateUsed;
 return {basis:JSON.stringify(run),next,oldKey:devCheckpointKey(v.checkpointToken,v.lease),oldRaw,packetKey:devCheckpointKey(v.checkpointToken,pending),packetRaw:rebound.raw,cleanup:devCheckpointKey(v.checkpointToken,v.lease)};
}
export function readyV3(run,raw,codec,authority){
 if(!exactGroup(run,authority)||!token(run.visit.lease)||run.groupPendingLease!=null)return null;
 const v=run.visit,s=decode(raw,run,v.lease,codec,authority);if(!s)return null;
 if(!v.started){
  // Physical fields read only after full Rust validation.
  try{const physical=JSON.parse(raw).state;if(s.playerHp!==v.hp||s.ultimateUsed||s.enemies[0].hp!==96+12*run.cycle||s.enemies[1].hp!==112+12*run.cycle||physical.player.combat_time!==0||physical.flights.length!==0)return null;}catch{return null;}
 }
 const next=clone(run);next.visit.started=true;next.visit.ultimateUsed=s.ultimateUsed;next.ultimateRest=v.ultimateBlocked||s.ultimateUsed;
 return {basis:JSON.stringify(run),next,oldKey:devCheckpointKey(v.checkpointToken,v.lease),oldRaw:raw};
}
// Terminal/F is a wake hint only; derive authoritative outcome and HP from
// actual configured Rust decode, never trust optional child message fields.
export function finishV3(run,event,raw,codec,authority){
 const v=run?.visit,d=event?.data;
 if(!exactGroup(run,authority)||!v.started||run.groupPendingLease!=null||!d||event.origin!==authority.origin||event.source!==authority.frameSource||!event.source||
    d.visit!==v.checkpointToken||d.lease!==v.lease||!['ashes-group-v7-f','ashes-group-v7-terminal'].includes(d.type))return null;
 const s=decode(raw,run,v.lease,codec,authority);if(!s)return null;
 const hint={origin:event.origin,source:event.source,data:{type:d.type==='ashes-group-v7-f'?'ashes-group-ultimate':'ashes-group-terminal',visit:v.checkpointToken,lease:v.lease,
  outcome:s.enemies.every(e=>e.hp===0)?'win':s.playerHp===0?'loss':'in-progress',hp:s.playerHp,ultimateUsed:s.ultimateUsed}};
 const settlement=prepareGroupSettlement(hint,run,groupRouteNode(run,v.id),{...authority,configuredCheckpointVersion:7,readValidatedGroupCheckpoint:()=>s});
 if(!settlement)return null;
 const prepared=typeof authority.prepareCombatDraft==='function'?authority.prepareCombatDraft(settlement):null; // bound current run; actual canonical function, not a second accounting implementation
 if(!prepared?.draft)return null;
 return {basis:settlement.basis,next:prepared.draft,presentation:{view:prepared.view,args:prepared.args,slot:prepared.slot},oldKey:devCheckpointKey(v.checkpointToken,v.lease),oldRaw:raw,
  cleanup:settlement.kind==='ultimate'?null:devCheckpointKey(v.checkpointToken,v.lease)};
}
// Use under one lock for ALL parent writes/lease rotations. Parent actual
// runtime may not fall back if Web Locks unavailable. Old child writes its
// own lease key only; after pending persisted it must stop running.
export function withV3Lock(locks,fn){if(typeof locks?.request!=='function')throw Error('V3 requires Web Locks');return locks.request(devRunKey+'-lock',fn);}
export function commitV3Plan(storage,plan){
 if(!plan||plan.next?.routeVersion!==3||plan.checkpointFamily!==undefined&&plan.checkpointFamily!=='duel-v1')return false;
 const prefix=devRunKey+(plan.checkpointFamily==='duel-v1'?':duel-cp:':':cp:');
 if([plan.oldKey,plan.packetKey,plan.cleanup].some(k=>k&&!k.startsWith(prefix)))return false;
 try{
  if(storage.getItem(devRunKey)!==plan.basis||plan.oldKey&&storage.getItem(plan.oldKey)!==plan.oldRaw)return false;
  if(plan.packetKey)storage.setItem(plan.packetKey,plan.packetRaw);
  if(storage.getItem(devRunKey)!==plan.basis||plan.oldKey&&storage.getItem(plan.oldKey)!==plan.oldRaw)return false;
  storage.setItem(devRunKey,JSON.stringify(plan.next));
 }catch{return false;}
 // Delete the previous lease packet ONLY after successful parent record write.
 // Orphan new packet after quota failure is harmless; retry rebind overwrites it.
 if(plan.cleanup)try{storage.removeItem(plan.cleanup);}catch{}
 return true;
}
