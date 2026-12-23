/* Reproducible solo practice controller. Uses opt-in read-only game telemetry and
 * actual keyboard events; no game state writes, simulated health, clock changes,
 * reloads, or campaign rewards. A failed fight remains a failed fight. */
'use strict';
const fs=require('node:fs');
const {chromium}=require('playwright');
const assert=require('node:assert/strict');
const out=process.env.BASTION_OUT||__dirname;
const url=process.env.BASTION_URL||'http://127.0.0.1:8263/preview/';
const weapon=process.env.BASTION_WEAPON||'longbow';
const wall=Number(process.env.BASTION_WALL_MS||9000000);
const stopFile=out+'/STOP';
let stopRequested=false;
process.on('SIGINT',()=>{stopRequested=true;});
process.on('SIGTERM',()=>{stopRequested=true;});
const screen=process.env.BASTION_SCREEN||'480x360';
const [width,height]=screen.split('x').map(Number);
fs.mkdirSync(out,{recursive:true});
const stream=fs.createWriteStream(out+'/events.jsonl');
const log=(kind,data)=>{const r={wall:new Date().toISOString(),kind,...data};stream.write(JSON.stringify(r)+'\n');if(['start','phase','progress','damage-in','result','failure','error'].includes(kind))console.log(JSON.stringify(r));};
const actions=['KeyQ','KeyE','KeyF','KeyC','Space'];
const free=s=>['Idle','Walk','Run'].includes(s.playerPose);
const safeEnemy=s=>['Open','Idle','Walk','Retreat','Recovery','Recover','Hit','Stagger'].includes(s.enemyPose);
const unit=(x,z)=>{let d=Math.hypot(x,z)||1;return [x/d,z/d];};
const norm=(a,b)=>Math.hypot(a,b);
function steer(s,preferred,needAnchor){
 const [rx,rz]=unit(s.px-s.ex,s.pz-s.ez);
 const distance=norm(s.px-s.ex,s.pz-s.ez);
 // Enumerate the legal keyboard directions with a one-second lookahead.
 // Reward separation, a consistent tangent, and room beyond the immediate step.
 const dirs=[[0,0],[1,0],[1,1],[0,1],[-1,1],[-1,0],[-1,-1],[0,-1],[1,-1]];
 let selected,best=-Infinity;
 for (let [dx,dz] of dirs) {
   [dx,dz]=unit(dx,dz);
   const x=s.px+dx*2.7,z=s.pz+dz*2.7;
   const box=Math.min(6.6-Math.abs(x),z+7.4,6.45-z);
   const oldBox=Math.min(6.6-Math.abs(s.px),s.pz+7.4,6.45-s.pz);
   const nextD=norm(x-s.ex,z-s.ez);
   const tangent=dx*(-rz)*preferred+dz*rx*preferred;
   const goal=s.stuck&&distance<4.2?2.45:5.0;
   let score=-Math.abs(nextD-goal)*1.5+tangent*.8+Math.min(2,box)*.65;
   if(box<0)score+=box*6;
   if(oldBox<1.6)score+=(box-oldBox)*1.3;
   if(distance<3.6&&!s.stuck)score+=Math.min(4.5,nextD)*2.1;
   if(s.enemyPose==='Lunge'||s.enemyPose==='Cleave'||s.enemyPose==='AreaWindup')score+=tangent*1.3+Math.min(nextD,6.5)*.8;
   if(needAnchor){const now=norm(s.px-s.anchorX,s.pz-s.anchorZ),next=norm(x-s.anchorX,z-s.anchorZ);score+=(next-now)*5;}
   if(nextD<1.4)score-=50;
   if(score>best){best=score;selected=[dx,dz];}
 }
 const [dx,dz]=selected;return {keys:[dx>.1?'KeyD':dx<-.1?'KeyA':null,dz>.1?'KeyS':dz<-.1?'KeyW':null].filter(Boolean),dx,dz,distance};
}
(async()=>{
  const options={headless:true};if(process.env.CHROMIUM_SPARTICUZ==='1'){const C=require('@sparticuz/chromium').default;options.executablePath=await C.executablePath();options.args=C.args;}else if(process.env.CHROMIUM_PATH)options.executablePath=process.env.CHROMIUM_PATH;
  const browser=await chromium.launch(options);
  const c=await browser.newContext({viewport:{width,height},deviceScaleFactor:1});
  await c.addInitScript(()=>{window.__ashesTelemetry=true;window.bastionSequence=0;window.bastionFrame=null;window.bastionBuffer=[];window.addEventListener('ashes-combat-telemetry',e=>{window.bastionFrame=e.detail;window.bastionSequence++;window.bastionBuffer.push(e.detail);if(window.bastionBuffer.length>3000)window.bastionBuffer.shift();});});
  const p=await c.newPage(),errors=[];
  p.on('response',r=>{if(r.status()>=400){errors.push(r.status()+' '+r.url());log('error',{message:errors.at(-1)});}});
  p.on('pageerror',e=>{if(!e.message.startsWith('Using exceptions for control flow')){errors.push(e.message);log('error',{message:e.message});}});
  const held=new Set();
  const toggle=async(k,on,s,reason)=>{if(held.has(k)===on)return;if(on){await p.keyboard.down(k);held.add(k);}else{await p.keyboard.up(k);held.delete(k);}log('input',{t:s?.t,key:k,down:on,reason});};
  let prev=null,seq=0,enemySince=0,phase=0,preferred=1,nextProgress=5,nextScreenshot=60,lastT=0,staleAt=Date.now(),pending=null,latest=null,startAt=Date.now(),lastSkill=-100;
  const stats={damageOut:0,damageIn:0,projectiles:0,hitEvents:0,reflected:0,returns:0,dodges:0,inputs:0};
  try{
    await p.goto(new URL('arena/index.html?quality=low&samurai&class=archer&mini&shield&weapon='+weapon,url).href);
    assert(await p.evaluate(()=>top===self),'only standalone practice allowed');
    await p.locator('canvas').focus();
    await p.keyboard.down('KeyD');held.add('KeyD');
    const start=Date.now();
    while(Date.now()-startAt<wall&&!stopRequested&&!fs.existsSync(stopFile)){
      const packet=await p.evaluate((previous)=>({s:window.bastionFrame,seq:window.bastionSequence,frames:window.bastionBuffer.slice(-Math.min(window.bastionBuffer.length,Math.max(0,window.bastionSequence-previous))),ready:Object.fromEntries([['KeyQ',64],['KeyE',512],['KeyC',32],['Space',256]].map(([k,a])=>[k,document.querySelector('[data-action="'+a+'"]')?.dataset.ready==='true'])),f:document.querySelector('#ashes-ultimate')?.dataset.ready==='true',status:document.querySelector('#ashes-duel-technique')?.textContent||''}),seq);
      const s=packet.s;if(!s){if(Date.now()-start>180000)throw Error('no model/telemetry within three minutes');await p.waitForTimeout(100);continue;}
      if(packet.seq===seq){if(Date.now()-staleAt>180000)throw Error('telemetry stalled for three minutes');await p.waitForTimeout(50);continue;}
      staleAt=Date.now();seq=packet.seq;latest=s;lastT=s.t;
      for(const row of packet.frames){
        if(!prev){log('start',{s:row,weapon,url,viewport:screen});}
        if(!prev||row.enemyPose!==prev.enemyPose){enemySince=row.t;log('enemy-pose',{t:row.t,pose:row.enemyPose,phase:row.phase});}
        if(row.phase!==phase){phase=row.phase;log('phase',{s:row});}
        if(row.released){stats.projectiles++;log('release',{t:row.t,shot:row.released});}
        if(row.reflected){stats.reflected++;log('reflect',{t:row.t});}
        if(row.returnedHit)stats.returns++;
        if(prev&&row.playerPose==='Dodge'&&prev.playerPose!=='Dodge')stats.dodges++;
        if(prev&&row.enemyHp<prev.enemyHp){stats.damageOut+=prev.enemyHp-row.enemyHp;stats.hitEvents++;log('damage-out',{t:row.t,from:prev.enemyHp,to:row.enemyHp,cue:row.cue,incoming:row.incoming});}
        if(prev&&row.playerHp<prev.playerHp){stats.damageIn+=prev.playerHp-row.playerHp;log('damage-in',{s:row,from:prev.playerHp});}
        prev=row;
      }
      if(s.playerHp<=0||s.enemyHp<=0){log('result',{win:s.enemyHp<=0&&s.playerHp>0,s,stats,errors,wallSeconds:(Date.now()-startAt)/1000});await p.screenshot({path:out+'/terminal.png',timeout:30000}).catch(()=>{});return;}
      if(s.t>=nextProgress){log('progress',{s,stats,status:packet.status,wallSeconds:(Date.now()-startAt)/1000});nextProgress+=5;}
      if(s.t>=nextScreenshot){nextScreenshot+=60;await p.screenshot({path:out+'/t'+Math.floor(s.t)+'.png',timeout:30000}).catch(()=>{});}
      if(pending&&s.t>pending.t+.001){await toggle(pending.key,false,s,'one observed frame elapsed');pending=null;}
      const anchor=s.anchorX!==null&&s.anchorZ!==null&&norm(s.px-s.anchorX,s.pz-s.anchorZ)<3.8;
      const move=steer(s,preferred,anchor);
      // Reverse tangent only when its preferred route runs into a wall.
      if((s.px>6.1&&move.dx>0)||(s.px<-6.1&&move.dx<0)||(s.pz>6.1&&move.dz>0)||(s.pz<-7&&move.dz<0))preferred*=-1;
      const d=move.distance, age=s.t-enemySince;
      const defense=s.enemyPose==='Lunge'&&d<4&&age>.27 || s.enemyPose==='Cleave'&&d<3.8&&age>.27 || s.enemyPose==='Windup'&&d<2.55&&age>.2 || s.enemyPose==='AreaWindup'&&anchor&&age>.25;
      let skill=null,reason=''; const usable=free(s)||s.playerPose==='Shoot(Normal)'||s.playerPose==='Backstep';
      if(!pending&&usable){
        if(defense&&packet.ready.Space&&s.stamina>=26){skill='Space';reason='evade active telegraph';}
        else if(defense&&!anchor&&packet.ready.KeyC&&s.stamina>=22&&Math.min(6.95-Math.abs(s.px),s.pz+7.75,6.85-s.pz)>1.9){skill='KeyC';reason='defensive backstep from direct threat';}
        else if(!defense&&d<2.65&&packet.f&&free(s)&&s.enemyPose==='Open'&&s.stuck&&age<.45){skill='KeyF';reason='ultimate in exposed core window';}
        else if(!defense&&d<8.5&&packet.ready.KeyQ&&s.stamina>=38&&s.t-lastSkill>.65&&(s.enemyPose==='Guard'||safeEnemy(s))){skill='KeyQ';reason='pierce guard or open recovery';}
        else if(!defense&&d<7.6&&packet.ready.KeyE&&s.stamina>=42&&s.t-lastSkill>.65&&safeEnemy(s)){skill='KeyE';reason='volley in safe/open window';}
      }
      const holdX=!skill&&!defense&&s.enemyPose!=='Guard'&&d<=8.4&&!anchor&&s.playerPose!=='Dodge'&&s.playerPose!=='Backstep';
      await toggle('KeyX',holdX,s,holdX?'ordinary shot at unguarded target':'avoid reflection, hazard, or skill overlap');
      for(const k of ['KeyW','KeyA','KeyS','KeyD'])await toggle(k,move.keys.includes(k),s,'tangent/range/arena edge steering');
      if(skill){await toggle(skill,true,s,reason);pending={key:skill,t:s.t};stats.inputs++;if(['KeyQ','KeyE','KeyF'].includes(skill))lastSkill=s.t;}
      await p.waitForTimeout(45);
    }
    log('result',{win:false,partial:true,reason:stopRequested||fs.existsSync(stopFile)?'requested stop':'wall time limit',s:latest,stats,errors,wallSeconds:(Date.now()-startAt)/1000});
    await p.screenshot({path:out+'/partial.png',timeout:30000}).catch(()=>{});
  }catch(e){log('failure',{message:String(e),s:latest,stats,errors});process.exitCode=1;await p.screenshot({path:out+'/failure.png',timeout:30000}).catch(()=>{});}
  finally{for(const k of held)await p.keyboard.up(k).catch(()=>{});await browser.close();stream.end();}
})().catch(err=>{console.error(err);process.exitCode=1});
