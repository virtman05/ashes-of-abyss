// Source-only future campaign contract. Not imported by the ordinary map or
// DEV harness yet; this module neither mounts a group nor grants a reward.
const token=x=>typeof x==='string'&&/^[a-f0-9]{32}$/.test(x);
const seed=x=>typeof x==='string'&&/^[a-f0-9]{8}$/.test(x);
const int=(x,min,max)=>Number.isInteger(x)&&x>=min&&x<=max;
const exact=(a,b)=>{if(a===b)return true;if(!a||!b||typeof a!=='object'||typeof b!=='object'||Array.isArray(a)!==Array.isArray(b))return false;const keys=Object.keys(a);return keys.length===Object.keys(b).length&&keys.every(k=>Object.hasOwn(b,k)&&exact(a[k],b[k]));};
const freeze=o=>{for(const x of Object.values(o))if(x&&typeof x==='object')freeze(x);return Object.freeze(o);};
const ids=['fighter','equipped','bossRelic','rune','technique','weapon','armor','head','hands','feet','talents','cards'];
// Actual map normalize/nextChoices/hp/maxHp/rankOf are the authority. Passing a
// raw browser query or replacing them with a permissive validator is invalid.
function project(run,visit,route,authority,initial,kind="ordinary-group"){
 if(!run||Object.hasOwn(run,"qSkill")||run.technique==="snare-star"||!visit||!route||!authority||route.kind!==kind||route.id!==visit.id||
    run.routeVersion!==(authority.groupRouteVersion===3?3:2)||!seed(run.routeSeed)||run.outcome!==null||!int(run.campaign,1,2)||!int(run.cycle,0,4)||
    !run.visit||!exact(visit,run.visit)||!token(visit.checkpointToken)||typeof run.ultimateRest!=='boolean'||typeof visit.started!=='boolean'||typeof visit.ultimateBlocked!=='boolean'||typeof visit.ultimateUsed!=='boolean')return null;
 if(authority.groupRouteVersion===3){
  const canonical=kind==='duel-v1'?authority.duelRouteNode?.(run,visit.id):authority.groupRouteNode?.(run,visit.id);
  if(canonical?.kind!==kind||canonical.id!==route.id)return null;
 }
 if((visit.started&&!token(visit.lease))||(!visit.started&&visit.lease!==null&&!token(visit.lease))||
    (visit.ultimateUsed&&(!visit.started||visit.ultimateBlocked)))return null;
 if(initial&&(visit.started||visit.ultimateUsed||visit.ultimateBlocked!==run.ultimateRest))return null;
 if(!initial&&run.ultimateRest!==(visit.ultimateBlocked||visit.ultimateUsed))return null;
 // A normalized run's active combat fields must be unchanged by the real map
 // sanitizer. Do not silently clamp an invalid entry hp, loadout or route.
 const base={...run,visit:null};
 // Mutable lease proposal is validated by the V3 parent, not the frozen build.
 delete base.groupPendingLease;delete base.duelPendingLease;
 const clean=authority.normalize(base);
 if(!clean||!['routeVersion','routeSeed','campaign','cycle','path','wounds',...ids].every(k=>exact(base[k],clean[k]))||
    !exact(base.forge,clean.forge)||!authority.nextChoices(clean).includes(visit.id)||
    visit.hp!==authority.hp(clean)||!int(visit.hp,1,authority.maxHp(clean)))return null;
 const weapon=authority.rankOf(clean,'weapon'),armor=authority.rankOf(clean,'armor');
 if(!int(weapon,0,3)||!int(armor,0,3))return null;
 // Frozen selected combat ranks, not unrelated bank inventory/dust. Include
 // the exact selected IDs and card sequence; Rust will compare decoded masks.
 return freeze({descriptorVersion:1,kind,routeVersion:clean.routeVersion,routeSeed:clean.routeSeed,
  campaign:clean.campaign,path:[...clean.path],node:visit.id,visitToken:visit.checkpointToken,cycle:clean.cycle,
  entryHp:visit.hp,maxHp:authority.maxHp(clean),ultimateAvailable:!visit.ultimateBlocked,
  loadout:{fighter:clean.fighter,gear:clean.equipped,bossRelic:clean.bossRelic,rune:clean.rune,technique:clean.technique,
   weapon:clean.weapon,armor:clean.armor,kit:{head:clean.head,hands:clean.hands,feet:clean.feet},
   talents:clean.talents,cards:[...clean.cards],forgeWeapon:weapon,forgeArmor:armor}});
}
export function freezeGroupEntry(run,visit,route,authority){return project(run,visit,route,authority,true);}
// On restore, compare against the original persisted descriptor AND current
// live parent identity. The lease rotates independently; do not freeze it.
export function validateGroupEntry(entry,run,visit,route,authority){
 const expected=project(run,visit,route,authority,false);
 return !!expected&&exact(entry,expected);
}
// V3 ordinary duel entry uses the same immutable build contract, but its
// trusted route metadata and family are disjoint from configured V7 group.
export function freezeDuelEntry(run,visit,route,authority){return authority?.groupRouteVersion===3?project(run,visit,route,authority,true,'duel-v1'):null;}
export function validateDuelEntry(entry,run,visit,route,authority){
 const expected=authority?.groupRouteVersion===3?project(run,visit,route,authority,false,'duel-v1'):null;
 return !!expected&&exact(entry,expected);
}
// Explicitly separate supported historical checkpoint families. Future exact
// configured-group checkpoint version must be implemented in Rust first;
// don't accept a V1 Duel or fixed DEV V4/6 by guessing from its saved shape.
// V5 is the gated armored profile, not an ordinary pair either.
export function checkpointFamilyMatches(kind,version){
 return (kind==='duel-v1'&&version===1)||(kind==='group-v4-ordinary'&&version===4)||
        (kind==='group-v5-armored'&&version===5)||(kind==='group-v6-ng2'&&version===6);
 // No configured ordinary-group version currently wired into the parent.
}
