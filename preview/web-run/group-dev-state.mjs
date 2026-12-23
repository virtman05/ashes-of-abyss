// Test-only standalone parent transaction state. No production campaign keys.
import {parseGroupPacket} from './validator.mjs';
export const runKey='ashes-group-campaign-dev-v1';
export const cpKey=(token,lease)=>'ashes-group-campaign-dev-cp-v1:'+token+':'+lease;
export const validToken=s=>typeof s==='string'&&/^[a-f0-9]{32}$/.test(s);
const hpByClass=Object.freeze({samurai:100,barbarian:120,archer:90,mage:85});
export const profileOf=x=>x?.entryProfile===undefined?'full':x.entryProfile;
export function descriptorFor(fighter,entryProfile='full'){
  return typeof fighter==='string'&&Object.hasOwn(hpByClass,fighter)&&['full','wounded','ng2'].includes(entryProfile)?
    {kind:entryProfile==='ng2'?'group-v6-ng2':'group-v4-ordinary',fighter,entryHp:hpByClass[fighter]-(entryProfile==='wounded'?19:0),cycle:entryProfile==='ng2'?2:0,ultimateAvailable:false,entryProfile}:null;
}
export function createEncounter(token,lease,fighter='archer',entryProfile='full'){
  if(!validToken(token)||!validToken(lease)||!descriptorFor(fighter,entryProfile))return null;
  return {version:1,status:'active',fighter,token,lease,started:false,reward:0,...(entryProfile!=='full'?{entryProfile}: {})};
}
export function validRecord(r){
  return r?.version===1&&!!descriptorFor(r.fighter,profileOf(r))&&validToken(r.token)&&validToken(r.lease)&&typeof r.started==='boolean'&&
    ['active','win','loss','abandoned'].includes(r.status)&&r.reward===(r.status==='win'?1:0)&&(!['win','loss'].includes(r.status)||r.started);
}
export function owns(r,token,lease,fighter,entryProfile='full'){return validRecord(r)&&r.status==='active'&&r.token===token&&r.lease===lease&&r.fighter===fighter&&profileOf(r)===entryProfile;}
export function readSummary(raw,r){
  if(!validRecord(r)||typeof raw!=='string')return null;
  try{
    const p=JSON.parse(raw);
    if(p?.lease!==r.lease||profileOf(p)!==profileOf(r))return null;
    const descriptor=descriptorFor(r.fighter,profileOf(r));
    return parseGroupPacket(raw,{hp:descriptor.entryHp,checkpointToken:r.token,ultimateBlocked:false,ultimateUsed:false},descriptor);
  }catch{return null;}
}
export function readyRecord(r,raw){
  if(!validRecord(r)||r.status!=='active')return null;
  const summary=readSummary(raw,r);
  if(!summary)return null;
  if(!r.started){
    const s=JSON.parse(JSON.parse(raw).state),d=descriptorFor(r.fighter,profileOf(r));
    if(summary.outcome!=='in-progress'||summary.playerHp!==d.entryHp||s.player.combat_time!==0||
       s.enemies[0].hp!==96+12*d.cycle||s.enemies[1].hp!==112+12*d.cycle||s.flights.length!==0)return null;
  }
  return {...r,started:true};
}
export function resultRecord(r,message,raw){
  if(!owns(r,message?.visit,message?.lease,message?.fighter,profileOf(message))||!r.started||message.type!=='ashes-group-dev-terminal')return null;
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
