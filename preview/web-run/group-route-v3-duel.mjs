// Source-only next ordinary V1 visit contract. No renderer activation, no
// normal/public storage access, no query-derived HP/build or rewards.
import {freezeDuelEntry,validateDuelEntry} from './group-entry.mjs';
const token=x=>typeof x==='string'&&/^[a-f0-9]{32}$/.test(x);
// Explicit canonical mixed-route spine; never admit arbitrary query-derived flags.
const routes=Object.freeze([
 Object.freeze({id:'shield-watch',kind:'duel-v1',label:'Железный бастион · дозор',path:Object.freeze(['north-gate','road-market'])}),
 Object.freeze({id:'supply-watch',kind:'duel-v1',label:'Дозор стражей · подножие руин',path:Object.freeze(['north-gate','road-market','shield-watch','wood-market'])}),
]);
export function duelRouteNode(run,id){
 return run?.routeVersion===3&&Array.isArray(run.path)?routes.find(n=>n.id===id&&n.path.length===run.path.length&&n.path.every((v,i)=>v===run.path[i]))??null:null;
}
export function devDuelCheckpointKey(visit,lease){return token(visit)&&token(lease)?'ashes-group-route-dev-v3:duel-cp:'+visit+':'+lease:null;}
export function enterDevDuel(run,id,checkpointToken,authority){
 const node=duelRouteNode(run,id);
 if(!node||authority.groupRouteVersion!==3||run.visit||run.outcome||run.groupPendingLease!=null||run.duelPendingLease!=null||!token(checkpointToken)||!authority.nextChoices(run).includes(id))return null;
 const draft=JSON.parse(JSON.stringify(run));draft.pendingCard=null;
 draft.visit={id,hp:authority.hp(draft),started:false,ultimateBlocked:draft.ultimateRest,ultimateUsed:false,checkpointToken,lease:null};
 const entry=freezeDuelEntry(draft,draft.visit,node,authority);if(!entry)return null;
 draft.visit.duelEntry=entry;return draft;
}
export function exactDevDuel(run,authority){const v=run?.visit,route=duelRouteNode(run,v?.id);return !!route&&!!v?.duelEntry&&!Object.hasOwn(v,'groupEntry')&&validateDuelEntry(v.duelEntry,run,v,route,authority);}
// Future parent mounting must use strict gate only, never normal &run query.
export function devDuelUrl(run,authority){return exactDevDuel(run,authority)&&token(run.visit.lease)?'../arena/index.html?'+new URLSearchParams({'route-v3-duel':'',visit:run.visit.checkpointToken,lease:run.visit.lease}):null;}
// Actual codec adapter contract. These functions prepare detached records only;
// the live parent must hold its Web Lock, recheck raw basis, commit one write,
// and clean only the dedicated old duel slot after durable success.
const copy=x=>JSON.parse(JSON.stringify(x));
const int=(x,a,b)=>Number.isInteger(x)&&x>=a&&x<=b;
const same=(a,b)=>a===b||!!a&&!!b&&typeof a==='object'&&typeof b==='object'&&Array.isArray(a)===Array.isArray(b)&&Object.keys(a).length===Object.keys(b).length&&Object.keys(a).every(k=>Object.hasOwn(b,k)&&same(a[k],b[k]));
const packet=x=>typeof x==='string'&&x.length>0&&x.length<=65536;
function summary(s,run,lease,authority){
 const v=run.visit,e=v.duelEntry,max=authority.enemyHpFor?.(v.id,run);
 if(!s||s.kind!=='duel-v1-dev'||s.version!==1||s.visit!==v.checkpointToken||s.lease!==lease||
    !validateDuelEntry(s.entry,run,v,duelRouteNode(run,v.id),authority)||!int(s.playerHp,0,e.entryHp)||!int(max,1,65535)||!int(s.targetHp,0,max)||
    typeof s.ultimateUsed!=='boolean'||(!e.ultimateAvailable&&s.ultimateUsed)||(v.ultimateUsed&&!s.ultimateUsed)||
    typeof s.won!=='boolean'||typeof s.lost!=='boolean'||s.won!==(s.targetHp===0)||s.lost!==(s.playerHp===0)||s.won&&s.lost||
    !Number.isFinite(s.combatTime)||s.combatTime<0||s.combatTime>172800)return null;
 return s;
}
function decode(raw,run,lease,codec,authority){if(!packet(raw)||typeof codec?.validate!=='function')return null;try{return summary(JSON.parse(codec.validate(raw,run.visit.checkpointToken,lease)),run,lease,authority);}catch{return null;}}
const planBase=(run,next)=>({checkpointFamily:'duel-v1',basis:JSON.stringify(run),next});
export function freshDuelLease(run,lease,authority){
 if(!exactDevDuel(run,authority)||run.visit.started||run.duelPendingLease!=null||run.groupPendingLease!=null||!token(lease)||run.visit.lease===lease)return null;
 const next=copy(run);next.visit.lease=lease;next.duelPendingLease=null;
 return {...planBase(run,next),cleanup:run.visit.lease?devDuelCheckpointKey(run.visit.checkpointToken,run.visit.lease):null};
}
export function proposeDuelRotation(run,lease,raw,authority){
 if(!exactDevDuel(run,authority)||!run.visit.started||!packet(raw)||!token(lease)||lease===run.visit.lease||run.groupPendingLease!=null||run.duelPendingLease!=null&&run.duelPendingLease!==lease)return null;
 const next=copy(run);next.duelPendingLease=lease;
 return {...planBase(run,next),oldKey:devDuelCheckpointKey(run.visit.checkpointToken,run.visit.lease),oldRaw:raw};
}
export function completeDuelRotation(run,raw,codec,authority){
 if(!exactDevDuel(run,authority)||!run.visit.started||!token(run.duelPendingLease)||run.duelPendingLease===run.visit.lease||run.groupPendingLease!=null)return null;
 const v=run.visit,pending=run.duelPendingLease,old=decode(raw,run,v.lease,codec,authority);if(!old)return null;
 let b;try{b=JSON.parse(codec.rebind(raw,v.checkpointToken,v.lease,pending));}catch{return null;}
 const s=summary(b?.summary,run,pending,authority);if(!s||!packet(b.raw)||['playerHp','targetHp','ultimateUsed','won','lost','combatTime'].some(k=>s[k]!==old[k]))return null;
 // V1 physical payload is an exact immutable string in the lease envelope.
 try{const before=JSON.parse(raw),after=JSON.parse(b.raw);if(before.kind!=='duel-v1-dev'||before.lease!==v.lease||after.lease!==pending||before.state!==after.state||!same({...before,lease:pending},after))return null;}catch{return null;}
 const next=copy(run);next.visit.lease=pending;next.duelPendingLease=null;next.visit.ultimateUsed=s.ultimateUsed;next.ultimateRest=v.ultimateBlocked||s.ultimateUsed;
 return {...planBase(run,next),oldKey:devDuelCheckpointKey(v.checkpointToken,v.lease),oldRaw:raw,packetKey:devDuelCheckpointKey(v.checkpointToken,pending),packetRaw:b.raw,cleanup:devDuelCheckpointKey(v.checkpointToken,v.lease)};
}
export function readyDuel(run,raw,codec,authority){
 if(!exactDevDuel(run,authority)||!token(run.visit.lease)||run.duelPendingLease!=null||run.groupPendingLease!=null)return null;
 const v=run.visit,s=decode(raw,run,v.lease,codec,authority);if(!s)return null;
 if(!v.started&&(s.playerHp!==v.hp||s.targetHp!==authority.enemyHpFor(v.id,run)||s.combatTime!==0||s.ultimateUsed||s.won||s.lost))return null;
 const next=copy(run);next.visit.started=true;next.visit.ultimateUsed=s.ultimateUsed;next.ultimateRest=v.ultimateBlocked||s.ultimateUsed;
 return {...planBase(run,next),oldKey:devDuelCheckpointKey(v.checkpointToken,v.lease),oldRaw:raw};
}
// Wake hints from future V3-specific child only, never V1 public messages.
export function finishDuel(run,event,raw,codec,authority){
 const v=run?.visit,d=event?.data,basis=JSON.stringify(run);
 if(!exactDevDuel(run,authority)||!v.started||run.duelPendingLease!=null||run.groupPendingLease!=null||!d||event.origin!==authority.origin||!event.source||event.source!==authority.frameSource||
    d.visit!==v.checkpointToken||d.lease!==v.lease||!['ashes-v3-duel-f','ashes-v3-duel-terminal'].includes(d.type)||authority.readPersistedRecord?.()!==basis)return null;
 const s=decode(raw,run,v.lease,codec,authority);if(!s||authority.readPersistedRecord()!==basis)return null;
 const kind=d.type==='ashes-v3-duel-f'?(s.ultimateUsed&&!v.ultimateUsed&&!s.won&&!s.lost?'ultimate':null):s.won?'win':s.lost?'loss':null;
 if(!kind)return null;
 const settlement={basis,kind,node:v.id,visit:v.checkpointToken,lease:v.lease,entryHp:v.hp,remainingHp:s.playerHp,ultimateUsed:s.ultimateUsed,
    ultimateRest:kind==='win'?!v.ultimateBlocked&&s.ultimateUsed:v.ultimateBlocked||s.ultimateUsed,woundDelta:kind==='win'?v.hp-s.playerHp:0};
 const prepared=authority.prepareCombatDraft?.(settlement);if(!prepared?.draft)return null;
 return {...planBase(run,prepared.draft),presentation:{view:prepared.view,args:prepared.args,slot:prepared.slot},oldKey:devDuelCheckpointKey(v.checkpointToken,v.lease),oldRaw:raw,cleanup:kind==='ultimate'?null:devDuelCheckpointKey(v.checkpointToken,v.lease)};
}
