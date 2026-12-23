/* TEST-ONLY parent-side structural summary for future group campaign design.
 * Never authorize a reward from this helper alone. The Rust child must also
 * decode the complete snapshot against a trusted encounter/loadout; token
 * ownership and one-shot persisted visit consumption remain separate.
 * Do not import in production web-run/index.html yet.
 */
'use strict';
const object=x=>x!==null&&typeof x==='object'&&!Array.isArray(x);
const intIn=(x,a,b)=>Number.isInteger(x)&&x>=a&&x<=b;
const finiteIn=(x,a,b)=>Number.isFinite(x)&&x>=a&&x<=b;
const pair=x=>Array.isArray(x)&&x.length===2&&x.every(Number.isFinite);
const tokenValid=s=>typeof s==='string'&&/^[a-f0-9]{32}$/.test(s);

// Existing V1 parent's conditions verbatim. This function is a compatibility
// oracle only: no new class/loadout/geometry requirement added to old V1.
function legacyV1(snapshot,visit) {
  const d=snapshot?.duel;
  if(snapshot?.version!==1||!d||typeof d!=="object"||!Number.isInteger(d.player_hp)||d.player_hp<0||d.player_hp>visit.hp||
    !Number.isInteger(d.target_hp)||d.target_hp<0||!Number.isFinite(d.combat_time)||d.combat_time<0||
    typeof d.ultimate_used!=="boolean"||typeof d.won!=="boolean"||typeof d.lost!=="boolean"||
    d.won!==(d.target_hp===0)||d.lost!==(d.player_hp===0)||(d.won&&d.lost)||
    (visit.ultimateBlocked&&d.ultimate_used)||(visit.ultimateUsed&&!d.ultimate_used))return null;
  return {kind:'duel-v1',playerHp:d.player_hp,ultimateUsed:d.ultimate_used,outcome:d.won?'win':d.lost?'loss':'in-progress'};
}

const profiles=Object.freeze({
  samurai:Object.freeze({class:'Samurai',hp:100,weapon:'Katana'}),
  barbarian:Object.freeze({class:'Barbarian',hp:120,weapon:'Axe'}),
  archer:Object.freeze({class:'Archer',hp:90,weapon:'Recurve'}),
  mage:Object.freeze({class:'Mage',hp:85,weapon:'RuneStaff'}),
});

// Current supported DEV profiles only. Map descriptor is a closed enum chosen
// outside the checkpoint, not a kind guessed from JSON or iframe message.
// Full or fixed wounded (maxHP−19) cycle0; fixed NG+2 full only. No arbitrary gear/runes/talents/F.
// A future group campaign must supply a real configured expected Rust loadout.
function fixedGroupHeader(snapshot,visit,expected) {
  if(!Object.hasOwn(profiles,expected.fighter)||expected.ultimateAvailable!==false)return null;
  const p=profiles[expected.fighter], armored=expected.kind==='group-v5-armored',scaled=expected.kind==='group-v6-ng2';
  const cycle=scaled?2:0;
  if(expected.cycle!==cycle)return null;
  if(armored&&expected.fighter!=='samurai')return null;
  if(!armored&&!scaled&&expected.kind!=='group-v4-ordinary')return null;
  const profile=expected.entryProfile===undefined?'full':expected.entryProfile;
  if(scaled?profile!=='ng2':(!['full','wounded'].includes(profile)||armored&&profile!=='full'))return null;
  const entryHp=p.hp-(profile==='wounded'?19:0);
  if(expected.entryHp!==entryHp||visit.hp!==entryHp||visit.ultimateUsed!==false||typeof visit.ultimateBlocked!=='boolean')return null;
  if(!object(snapshot)||snapshot.version!==(scaled?6:armored?5:4)||Object.hasOwn(snapshot,'duel')||!object(snapshot.player))return null;
  if(scaled?snapshot.cycle!==2:snapshot.cycle!==undefined&&snapshot.cycle!==0)return null;
  const d=snapshot.player;
  if(d.class!==p.class||d.start_hp!==entryHp||!intIn(d.player_hp,0,entryHp)||!finiteIn(d.combat_time,0,172800)||
     d.gear!=='Standard'||d.boss_relic!=='None'||d.rune!=='None'||d.talents!==0||d.cards!==0||
     d.technique!=='None'||d.weapon!==p.weapon||d.armor!=='Ronin'||d.forge_weapon!==0||d.forge_armor!==0||
     !object(d.kit)||['head','hands','feet'].some(k=>d.kit[k]!=='Plain')||
     d.cycle!==0||d.practice_phase!==1||['stalker','shield','mage','elite','boss','chapter2','queen','mini'].some(k=>d[k]!==false)||
     d.ultimate_available!==false||d.ultimate_requested!==false||d.ultimate_used!==false||
     d.won!==false||d.target_hp!==96||d.target?.pose!=='Idle'||d.lost!==(d.player_hp===0)||
     !pair(d.player_location)||d.mark_left!==0||d.archer_mark_left!==0||
     d.rune_stacks!==0||d.rune_left!==0||d.rune_ticks!==0||d.rune_flash!==false||d.periodic_damage!==0||d.released_shot!==null)return null;
  const kinds=armored?['ShieldBearer','Sweeper']:['Guard','Sweeper'];
  const maxima=armored?[124,112]:[96+12*cycle,112+12*cycle];
  if(!Array.isArray(snapshot.enemies)||snapshot.enemies.length!==2||
     !pair(snapshot.facing)||!Array.isArray(snapshot.flights)||
     !intIn(snapshot.next_attacker,0,1)||!finiteIn(snapshot.grace,0,Math.fround(.60))||
     !(snapshot.active===null||intIn(snapshot.active,0,1)))return null;
  if(snapshot.active!==null&&(snapshot.next_attacker!==1-snapshot.active||snapshot.grace!==0))return null;
  for(let i=0;i<2;i++){
    const e=snapshot.enemies[i],poses=['Approach','Windup','Recovery','Stagger','Down'];
    if(!object(e)||e.kind!==kinds[i]||!intIn(e.hp,0,maxima[i])||!poses.includes(e.pose)||
       (e.hp===0)!==(e.pose==='Down')||!pair(e.position)||!pair(e.heading)||
       !Number.isFinite(e.elapsed)||e.elapsed<0||!Number.isFinite(e.recovery_for)||e.recovery_for<0||
       typeof e.recovery_contacted!=='boolean'||(e.recovery_contacted&&e.pose!=='Recovery')||
       ['Windup','Recovery'].includes(e.pose)!==(snapshot.active===i))return null;
    // The Rust V4 decoder defaults a missing shield field to Absent. V5 must
    // have a real ShieldBearer and a genuine local Guard/Open/Neutral pose.
    if(kinds[i]!=='ShieldBearer'){
      if(e.shield!==undefined&&e.shield!=='Absent')return null;
    }else if(e.shield!=='Neutral'){
      const st=e.shield;
      if(!object(st)||Object.keys(st).length!==1||e.hp<=0||e.pose!=='Approach'||snapshot.active===i)return null;
      if(!(finiteIn(st.Guard,Number.MIN_VALUE,Math.fround(1.60))||finiteIn(st.Open,Number.MIN_VALUE,Math.fround(.60))))return null;
    }
  }
  const bothDead=snapshot.enemies.every(e=>e.hp===0), deadPlayer=d.player_hp===0;
  if(bothDead&&deadPlayer)return null;
  const outcome=bothDead?'win':deadPlayer?'loss':'in-progress';
  if(outcome!=='in-progress'&&(snapshot.flights.length!==0||snapshot.cast_center!==null))return null;
  if(bothDead&&snapshot.active!==null)return null;
  return {kind:expected.kind,playerHp:d.player_hp,ultimateUsed:false,outcome};
}

function checkpointSummary(snapshot,visit,expected) {
  if(!object(visit)||!object(expected))return null;
  if(expected.kind==='duel-v1')return legacyV1(snapshot,visit);
  if(['group-v4-ordinary','group-v5-armored','group-v6-ng2'].includes(expected.kind))return fixedGroupHeader(snapshot,visit,expected);
  return null; // fail closed; never autodetect version/kind from saved data.
}

// Test-only packet envelope reader mirrors current token and size checks.
// Lease is deliberately outside it: current storage persists token only;
// the live lease is separately checked using persisted run + message source.
function parseGroupPacket(raw,visit,expected){
  if(!object(visit)||!object(expected)||!['group-v4-ordinary','group-v5-armored','group-v6-ng2'].includes(expected.kind)||!tokenValid(visit.checkpointToken)||typeof raw!=='string'||raw.length>100000)return null;
  try{
    const e=JSON.parse(raw);
    if(!object(e)||e.token!==visit.checkpointToken||typeof e.state!=='string'||e.state.length>65536||
       (e.entryProfile===undefined?'full':e.entryProfile)!==(expected.entryProfile===undefined?'full':expected.entryProfile))return null;
    return checkpointSummary(JSON.parse(e.state),visit,expected);
  }catch{return null;}
}
module.exports={checkpointSummary,parseGroupPacket,legacyV1};
