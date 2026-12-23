// Test-only standalone parent transaction state. No production campaign keys.
import {parseGroupPacket} from './validator.mjs';
export const runKey='ashes-group-campaign-dev-v1';
export const cpKey=(token,lease)=>'ashes-group-campaign-dev-cp-v1:'+token+':'+lease;
export const validToken=s=>typeof s==='string'&&/^[a-f0-9]{32}$/.test(s);
export const descriptor=Object.freeze({kind:'group-v4-ordinary',fighter:'archer',entryHp:90,cycle:0,ultimateAvailable:false});
export function createEncounter(token,lease){
  if(!validToken(token)||!validToken(lease))return null;
  return {version:1,status:'active',fighter:'archer',token,lease,started:false,reward:0};
}
export function validRecord(r){
  return r?.version===1&&r.fighter==='archer'&&validToken(r.token)&&validToken(r.lease)&&typeof r.started==='boolean'&&
    ['active','win','loss','abandoned'].includes(r.status)&&r.reward===(r.status==='win'?1:0)&&(!['win','loss'].includes(r.status)||r.started);
}
export function owns(r,token,lease){return validRecord(r)&&r.status==='active'&&r.token===token&&r.lease===lease;}
export function readSummary(raw,r){
  if(!validRecord(r)||typeof raw!=='string')return null;
  try{
    const p=JSON.parse(raw);
    if(p?.lease!==r.lease)return null;
    return parseGroupPacket(raw,{hp:90,checkpointToken:r.token,ultimateBlocked:false,ultimateUsed:false},descriptor);
  }catch{return null;}
}
export function readyRecord(r,raw){
  if(!validRecord(r)||r.status!=='active')return null;
  const summary=readSummary(raw,r);
  if(!summary)return null;
  if(!r.started){
    const s=JSON.parse(JSON.parse(raw).state);
    if(summary.outcome!=='in-progress'||summary.playerHp!==90||s.player.combat_time!==0||
       s.enemies[0].hp!==96||s.enemies[1].hp!==112||s.flights.length!==0)return null;
  }
  return {...r,started:true};
}
export function resultRecord(r,message,raw){
  if(!owns(r,message?.visit,message?.lease)||!r.started||message.fighter!=='archer'||message.type!=='ashes-group-dev-terminal')return null;
  const summary=readSummary(raw,r);
  if(!summary||summary.outcome==='in-progress'||summary.outcome!==message.outcome||summary.playerHp!==message.hp)return null;
  return {...r,status:summary.outcome,reward:summary.outcome==='win'?1:0};
}
export function rotateRecord(r,newLease,raw){
  if(!validRecord(r)||r.status!=='active'||!validToken(newLease)||newLease===r.lease)return null;
  if(r.started&&!readSummary(raw,r))return null;
  // Old lease cannot overwrite this new slot. Parent only writes run record;
  // child only writes its specific checkpoint lease key. Copy exact raw core.
  let nextRaw=null;
  if(r.started){
    const e=JSON.parse(raw);
    nextRaw=JSON.stringify({...e,lease:newLease});
  }
  return {record:{...r,lease:newLease},raw:nextRaw};
}
