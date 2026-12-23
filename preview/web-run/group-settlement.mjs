// Future ordinary group parent validation only. Not a reward writer, decoder,
// runtime gate, or proof of ranked/online authority.
import {validateGroupEntry} from './group-entry.mjs';
const int=(x,a,b)=>Number.isInteger(x)&&x>=a&&x<=b;
const poses=['Approach','Windup','Recovery','Stagger','Down'];
// `authority.readValidatedGroupCheckpoint` must read the persisted exact
// token/lease packet AND validate using the trusted configured Rust decoder.
// A JS-parsed packet, iframe event, DEV profile or self-reported summary is
// NOT that decoder. All operations here are synchronous so the eventual
// transaction can recheck the same parent record before committing once.
export function prepareGroupSettlement(event,run,route,authority){
 const visit=run?.visit,entry=visit?.groupEntry,d=event?.data;
 if(!visit?.started||!entry||!authority||!d||!event.source||event.source!==authority.frameSource||
    typeof authority.origin!=='string'||!authority.origin||event.origin!==authority.origin||d.visit!==visit.checkpointToken||d.lease!==visit.lease||
    !['ashes-group-ultimate','ashes-group-terminal'].includes(d.type)||
    !validateGroupEntry(entry,run,visit,route,authority))return null;
 // Exact record, including reward bank and latest visit lease. String equality
 // is deliberately fail-closed; localStorage alone is not cross-tab CAS.
 let basis,s;
 try{
  basis=JSON.stringify(run);
  if(authority.readPersistedRecord()!==basis)return null;
  // The actual configured checkpoint version has not yet been implemented.
  // An explicitly installed future decoder is required, not the legacy one.
  if(!int(authority.configuredCheckpointVersion,7,255)||typeof authority.readValidatedGroupCheckpoint!=='function')return null;
  s=authority.readValidatedGroupCheckpoint(entry,visit.lease);
  if(authority.readPersistedRecord()!==basis||JSON.stringify(run)!==basis)return null;
 }catch{return null;}
 if(!s||s.version!==authority.configuredCheckpointVersion||s.kind!=='ordinary-group'||s.visit!==visit.checkpointToken||s.lease!==visit.lease||
    !validateGroupEntry(s.entry,run,visit,route,authority)||!int(s.playerHp,0,entry.entryHp)||
    typeof s.ultimateUsed!=='boolean'||(!entry.ultimateAvailable&&s.ultimateUsed)||(visit.ultimateUsed&&!s.ultimateUsed)||
    !Array.isArray(s.enemies)||s.enemies.length!==2)return null;
 // Fixed ordinary pair. The group's real max HP formula: 96/112 +12 per NG.
 // This is a structural defense in depth; only the configured Rust decoder
 // can validate real contacts, resources, flights and complete state.
 for(let i=0;i<2;i++){
  const e=s.enemies[i],kind=i===0?'Guard':'Sweeper',max=(i===0?96:112)+12*entry.cycle;
  if(!e||e.id!==i||e.kind!==kind||!int(e.hp,0,max)||!poses.includes(e.pose)||(e.hp===0)!==(e.pose==='Down'))return null;
 }
 const allDown=s.enemies.every(x=>x.hp===0),dead=s.playerHp===0;
 if(allDown&&dead)return null;
 const base={basis,node:entry.node,visit:visit.checkpointToken,lease:visit.lease,entryHp:entry.entryHp,
  remainingHp:s.playerHp,ultimateUsed:s.ultimateUsed};
 if(d.type==='ashes-group-ultimate'){
  // F use is durable only after the actual checkpoint reports it. If the
  // event was lost, terminal validation below recovers consumption.
  if(!s.ultimateUsed||visit.ultimateUsed||dead||allDown)return null;
  return Object.freeze({...base,kind:'ultimate',ultimateRest:true});
 }
 const outcome=allDown?'win':dead?'loss':null;
 if(!outcome||d.outcome!==outcome||d.hp!==s.playerHp||d.ultimateUsed!==s.ultimateUsed)return null;
 // Existing normal victory rule: a blocked charge recovers after victory;
 // unblocked and used starts the next cooldown. Loss grants no path/reward.
 return Object.freeze({...base,kind:outcome,ultimateRest:outcome==='win'?!visit.ultimateBlocked&&s.ultimateUsed:(visit.ultimateBlocked||s.ultimateUsed),
  woundDelta:outcome==='win'?entry.entryHp-s.playerHp:0});
}
