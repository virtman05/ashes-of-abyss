// Source-only contract, not an ordinary map/renderer gate. The production
// index.html still uses its existing v1/v2 parser and original storage keys.
import {freezeGroupEntry,validateGroupEntry,validateDuelEntry} from './group-entry.mjs';
import {duelRouteNode} from './group-route-v3-duel.mjs';
export const devRunKey='ashes-group-route-dev-v3';
const token=x=>typeof x==='string'&&/^[a-f0-9]{32}$/.test(x);
const seed=x=>typeof x==='string'&&/^[a-f0-9]{8}$/.test(x);
export function devCheckpointKey(visit,lease){return token(visit)&&token(lease)?devRunKey+':cp:'+visit+':'+lease:null;}
const visitFields=['id','hp','started','ultimateBlocked','ultimateUsed','checkpointToken','lease'];
const groupNode=Object.freeze({id:'north-gate',kind:'ordinary-group',label:'Схватка у каменных ворот',enemyKinds:Object.freeze(['Guard','Sweeper'])});
// One deterministic replacement of the existing first guard node, only in
// the future gated routeVersion3. All other paths use the canonical v2 graph.
export function groupRouteNode(run,id){return run?.routeVersion===3&&id===groupNode.id?groupNode:null;}
// Adapt real map callbacks. Do not copy graph/loot definitions. The base
// normalizer must never be given an unknown v3 and silently downgrade to v1.
export function devRouteAuthority(base){
 const authority={...base,groupRouteVersion:3,groupRouteNode,duelRouteNode,
  normalize:raw=>normalizeDevRun(raw,base,authority),
  nextChoices:r=>r?.routeVersion===3?base.nextChoices({...r,routeVersion:2}):[]};
 return authority;
}
function normalizeDevRun(raw,base,authority){
 if(!raw||raw.routeVersion!==3||!seed(raw.routeSeed)||!Array.isArray(raw.path))return null;
 const normalized=base.normalize({...raw,routeVersion:2});
 if(!normalized||normalized.routeVersion!==2||JSON.stringify(normalized.path)!==JSON.stringify(raw.path))return null;
 normalized.routeVersion=3;
 // Mutable rotation proposal is intentionally outside immutable visit fields.
 // Only a started, exact group record may hold a distinct pending lease.
 if(Object.hasOwn(raw,'groupPendingLease')){
  const pending=raw.groupPendingLease;
  if(pending!==null&&(!raw.visit?.started||!groupRouteNode(raw,raw.visit.id)||!token(pending)||pending===raw.visit.lease))return null;
  normalized.groupPendingLease=pending;
 }
 if(Object.hasOwn(raw,'duelPendingLease')){
  const pending=raw.duelPendingLease;
  if(pending!==null&&(!raw.visit?.started||!duelRouteNode(raw,raw.visit.id)||!token(pending)||pending===raw.visit.lease||raw.groupPendingLease!=null))return null;
  normalized.duelPendingLease=pending;
 }
 if(!raw.visit)return normalized;
 const duel=duelRouteNode(raw,raw.visit.id);
 if(duel){
  if(raw.groupPendingLease!=null||!normalized.visit||!raw.visit.duelEntry||Object.keys(raw.visit).length!==visitFields.length+1||
     visitFields.some(k=>!Object.hasOwn(raw.visit,k)||raw.visit[k]!==normalized.visit[k])||
     !validateDuelEntry(raw.visit.duelEntry,raw,raw.visit,duel,authority))return null;
  normalized.visit.duelEntry=JSON.parse(JSON.stringify(raw.visit.duelEntry));return normalized;
 }
 const route=groupRouteNode(raw,raw.visit.id);
 if(!route){
  // Ordinary non-group visits retain existing v2 normalization only if they
  // have no group descriptor to strip or reinterpret as a V1 Duel.
  return Object.hasOwn(raw.visit,'groupEntry')||Object.hasOwn(raw.visit,'duelEntry')||!normalized.visit?null:normalized;
 }
 // An active group visit must retain its exact original descriptor through
 // normalization. Missing/corrupt state never becomes a new/healed visit.
 if(raw.duelPendingLease!=null||!normalized.visit||!raw.visit.groupEntry||Object.keys(raw.visit).length!==visitFields.length+1||
    visitFields.some(k=>!Object.hasOwn(raw.visit,k)||raw.visit[k]!==normalized.visit[k])||
    !validateGroupEntry(raw.visit.groupEntry,raw,raw.visit,route,authority))return null;
 normalized.visit.groupEntry=JSON.parse(JSON.stringify(raw.visit.groupEntry));
 return normalized;
}
// Caller supplies a *fresh* base emptyRun and seed, never a production run.
// This helper reads/writes no storage; future gated parent decides when to
// create the separate key, and never reads the production key as fallback.
export function newDevRun(routeSeed,base){
 if(!seed(routeSeed))return null;
 const authority=devRouteAuthority(base);
 return authority.normalize({...base.emptyRun(),routeVersion:3,routeSeed});
}
// Return a detached next draft. Actual parent must durably save the single
// record before mounting child and then claim a lease under transaction lock.
export function enterDevGroup(run,id,checkpointToken,authority){
 if(!run||run.routeVersion!==3||authority.groupRouteVersion!==3||run.visit||run.outcome||!token(checkpointToken)||
    !authority.nextChoices(run).includes(id)||!groupRouteNode(run,id))return null;
 const draft=JSON.parse(JSON.stringify(run));
 draft.pendingCard=null;
 draft.visit={id,hp:authority.hp(draft),started:false,ultimateBlocked:draft.ultimateRest,ultimateUsed:false,checkpointToken,lease:null};
 const entry=freezeGroupEntry(draft,draft.visit,groupNode,authority);
 if(!entry)return null;
 draft.visit.groupEntry=entry;
 return draft;
}
