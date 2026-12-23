"""Generate compact animation-only glTF from the licensed compatible base rig.
No skin/mesh bytes duplicated. Keyframes sample the existing motions and
compose deliberate preparation, contact, follow-through and recovery poses.
All clips use normalized seconds; Rust aligns the contact to the real action.
"""
from pathlib import Path
import copy, json, struct
import numpy as np
from scipy.spatial.transform import Rotation as R, Slerp

root=Path(__file__).resolve().parents[1]
src=root/'assets/models/characters/samurai/samurai.glb'
data=src.read_bytes(); n=struct.unpack_from('<I',data,12)[0]
g=json.loads(data[20:20+n]); raw=data[28+n:]
nodes=g['nodes']; names={n.get('name'):i for i,n in enumerate(nodes)}
parents={c:i for i,n in enumerate(nodes) for c in n.get('children',[])}
joints=g['skins'][0]['joints']
paths=[(i,'rotation') for i in joints if nodes[i]['name']!='root']+[(names['pelvis'],'translation')]
def read(i):
 a=g['accessors'][i];v=g['bufferViews'][a['bufferView']];size={'SCALAR':1,'VEC3':3,'VEC4':4}[a['type']]
 return np.frombuffer(raw,dtype='<f4',count=a['count']*size,offset=v.get('byteOffset',0)+a.get('byteOffset',0)).reshape(-1,size).copy()
anims={}
for a in g['animations']:
 channels={}
 for c in a['channels']:
  s=a['samplers'][c['sampler']]
  t=read(s['input'])[:,0];v=read(s['output'])
  key=(c['target']['node'],c['target']['path'])
  if key not in paths:continue
  channels[key]=(t,v,Slerp(t,R.from_quat(v)) if key[1]=='rotation' and len(t)>1 else None)
 anims[a['name']]=(max(t[-1] for t,v,_ in channels.values()),channels)
def sample(clip,u):
 dur,ch=anims[clip];out={}
 for i,path in paths:
  k=(i,path)
  if k not in ch:out[k]=np.array(nodes[i].get(path,[0,0,0,1] if path=='rotation' else [0,0,0]),dtype=float);continue
  t,v,f=ch[k];x=np.clip(u*dur,t[0],t[-1])
  out[k]=f([x]).as_quat()[0] if f is not None else (v[0] if len(t)==1 else np.array([np.interp(x,t,v[:,j]) for j in range(v.shape[1])]))
 return out
idle=sample('Idle',0.0)
def blend(a,b,t):
 out={}
 for k in paths:
  av,bv=a[k],b[k]
  if k[1]=='rotation':
   if np.dot(av,bv)<0:bv=-bv
   q=av*(1-t)+bv*t
   out[k]=q/np.linalg.norm(q)
  else:out[k]=av*(1-t)+bv*t
 return out
def local(p,i,key):
 return p.get((i,key),np.array(nodes[i].get(key,[0,0,0,1] if key=='rotation' else [0,0,0])))
def world(p,i):
 if i in parents:pp,pr=world(p,parents[i])
 else:pp,pr=np.zeros(3),R.identity()
 return pp+pr.apply(local(p,i,'translation')),pr*R.from_quat(local(p,i,'rotation'))
def aim_staff(p,dir,name='hand_r'):
 p=copy.deepcopy(p);i=names[name];_,r=world(p,i);_,par=world(p,parents[i]);cur=r.apply([0,0,1]);d=np.array(dir,dtype=float);d/=np.linalg.norm(d)
 axis=np.cross(cur,d);angle=np.arctan2(np.linalg.norm(axis),np.dot(cur,d))
 if np.linalg.norm(axis)>1e-6:
  q=R.from_rotvec(axis/np.linalg.norm(axis)*angle)*r
  p[(i,'rotation')]=(par.inv()*q).as_quat()
 return p
# One-second clips. The keyframe fraction for impact matches the Rust action timer.
# The rotating roll keeps all of the original continuous pelvis motion, but reduces
# the exaggerated initial hop and avoids burying the pelvis inside the ground.
def retime(clip, keys):
 return [(t,idle if src_u is None else sample(clip,src_u)) for t,src_u in keys]
clips={}
roll=[]
for t in np.linspace(0,1,31):
 u=np.interp(t,[0,.12,.43,.68,1],[0,.16,.43,.67,1]);p=sample('Dodge',u)
 if t<.12:p=blend(idle,p,t/.12)
 if t>.85:p=blend(p,idle,(t-.85)/.15)
 k=(names['pelvis'],'translation');p[k]=p[k].copy();p[k][2]=np.clip(p[k][2],.18,.94)
 roll.append((float(t),p))
clips['CombatRoll']=roll
# Each class rolls with the same full-body contact clock, but weapon arms and
# torso differ. The pelvis remains the original true somersault; no speed cheat.
for name,shift,twist in [('BladeRoll',.035,.13),('AxeRoll',-.035,.27),('MageRoll',.06,-.25)]:
 frames=[]
 for t,p in roll:
  v=copy.deepcopy(p);w=np.sin(np.pi*t)**2
  arms=sample('Dodge',float(np.clip(t+shift*w,0,1)))
  for k in paths:
   node=nodes[k[0]]['name']
   if k[1]=='rotation' and node.startswith(('upperarm','lowerarm','hand','clavicle')):
    v[k]=blend(p,arms,w*.75)[k]
   if k[1]=='rotation' and node in ('spine_01','spine_02','spine_03'):
    v[k]=(R.from_quat(v[k])*R.from_rotvec([0,twist*w,.10*w])).as_quat()
  frames.append((t,v))
 clips[name]=frames

clips['CombatSlash1']=retime('Light1',[(0,None),(.14,.02),(.26,.17),(.41,.48),(.56,.60),(.80,.86),(1,None)])
clips['CombatSlash2']=retime('Light2',[(0,None),(.15,.03),(.27,.20),(.391,.61),(.56,.74),(.82,.93),(1,None)])
clips['CombatSlash3']=retime('Light3',[(0,None),(.15,.0),(.347,.10),(.50,.20),(.65,.27),(.84,.80),(1,None)])
clips['CombatDash']=retime('Dash',[(0,None),(.19,.07),(.38,.12),(.56,.20),(.65,.23),(.82,.85),(1,None)])
# Commit one broad circular slash, not a sped-up multi-hit combo.
clips['CombatSweep']=retime('Light3',[(0,None),(.20,.0),(.40,.035),(.596,.10),(.74,.20),(.83,.27),(.92,.82),(1,None)])
clips['AxeSlam']=retime('HeavyCombo',[(0,None),(.20,.54),(.43,.60),(.53,.63),(.596,.70),(.76,.80),(1,None)])
# The axe has a deliberate diagonal windup, reverse follow-through and overhead chop.
clips['AxeSlash1']=retime('HeavyCombo',[(0,None),(.22,.04),(.41,.19),(.64,.30),(.82,.43),(1,None)])
clips['AxeSlash2']=retime('Light2',[(0,None),(.20,.09),(.391,.61),(.66,.88),(1,None)])
clips['AxeSlash3']=retime('HeavyCombo',[(0,None),(.16,.54),(.347,.70),(.58,.80),(.82,.92),(1,None)])
# Recovery-link cuts use a reverse slash from an already extended stance.
clips['LinkSlash']=retime('Light2',[(0,.86),(.10,.15),(.41,.61),(.70,.80),(1,None)])
# Casting uses the actual rig, feet and torso. Point the staff along the launched
# spell, raise it for the charge, or direct it towards the ground for the circle.
charge=aim_staff(sample('Light1',.10),[.25,.95,.20])
fire=aim_staff(sample('Parry',.19),[.0,.12,1.0])
plant=aim_staff(sample('Parry',.24),[.0,-.8,.60])
ward=aim_staff(sample('Parry',.30),[.90,.35,.12])
clips['MageQuick']=[(0,idle),(.23,blend(idle,charge,.45)),(.45,charge),(.563,fire),(.74,fire),(1,idle)]
clips['MagePower']=[(0,idle),(.18,blend(idle,charge,.65)),(.37,charge),(.55,charge),(.671,fire),(.80,fire),(1,idle)]
clips['MageArea']=[(0,idle),(.20,charge),(.47,charge),(.596,plant),(.77,plant),(1,idle)]
clips['MageWard']=[(0,idle),(.10,ward),(.78,ward),(1,idle)]
# The blade presents an angled defence; the axe braces with a wider planted
# stance instead of copying the sword parry.
guard=sample('Parry',.19)
brace=blend(guard,sample('HeavyCombo',.32),.48)
clips['BladeGuard']=[(0,idle),(.10,sample('Parry',.08)),(.22,guard),(.56,guard),(.78,sample('Parry',.75)),(1,idle)]
clips['AxeGuard']=[(0,idle),(.10,blend(idle,brace,.7)),(.25,brace),(.70,brace),(.88,blend(brace,idle,.5)),(1,idle)]
# Readable heavier reaction, different from the generic light flinch.
clips['HeavyRecoil']=[(0,idle),(.12,sample('HitReaction',.24)),(.40,sample('HitReaction',.60)),
 (.66,blend(sample('HitReaction',.60),sample('Dodge',.10),.28)),(.82,sample('HitReaction',.86)),(1,idle)]

# Archer uses the real bow IK for the hands; a planted stance changes the legs and torso.
bow=sample('Parry',.20)
# The normal shot now has visible loading, a separated release snap and recovery,
# not the same static aiming pose for the whole animation.
quick_load=blend(bow,sample('Parry',.07),.35)
quick_release=blend(bow,sample('Light1',.48),.25)
quick_recoil=blend(bow,sample('Light1',.64),.25)
clips['BowFocus']=[(0,idle),(.13,quick_load),(.36,bow),(.64,bow),
 (.74,quick_release),(.82,quick_recoil),(.92,bow),(1,idle)]
# Hand IK draws the actual bow; author distinctly larger torso/leg motion and recoil.
bow_power=blend(sample('Parry',.20),sample('HeavyCombo',.54),.65)
bow_loose=blend(sample('Parry',.20),sample('Light1',.50),.45)
bow_volley=blend(sample('Parry',.20),sample('Light2',.18),.60)
bow_recoil=blend(sample('Parry',.20),sample('Light2',.65),.62)
clips['BowPierce']=[(0,idle),(.16,bow_volley),(.38,bow_power),(.69,bow_power),(.74,bow_loose),(.83,bow_recoil),(1,idle)]
# First release .54 / 1.28 = .422; then .625 and .828. Rust maps these
# three contacts piecewise so the quick-draw talent remains synchronized.
clips['BowVolley']=[(0,idle),(.14,bow_volley),(.34,bow_power),(.422,bow_loose),(.47,bow_recoil),(.55,bow_volley),(.625,bow_loose),(.67,bow_recoil),(.75,bow_power),(.828,bow_loose),(.90,bow_recoil),(1,idle)]
# Moving shots keep the same torso choreography and add the real locomotion legs.
def clip_pose(keys,t):
 for (a,p),(b,q) in zip(keys,keys[1:]):
  if t<=b:return blend(p,q,(t-a)/(b-a))
 return keys[-1][1]
# Preserve exact release keys and sample the legs densely. Longer skills take
# multiple complete gait cycles rather than sliding through a single stride.
for name,source,cycles in [('BowStrafe','BowFocus',1),('BowStrafePierce','BowPierce',2),('BowStrafeVolley','BowVolley',3)]:
 frames=[];keys=clips[source]
 times=sorted(set([float(t) for t,_ in keys]+[float(t) for t in np.linspace(0,1,25)]))
 # Avoid float-rounding duplicate key times in the glTF f32 accessor.
 times=sorted(set(float(np.float32(t)) for t in times))
 for t in times:
  v=clip_pose(keys,t);legs=sample('Walk',float((t*cycles)%1))
  for key in paths:
   if nodes[key[0]]['name'].startswith(('thigh','calf','foot','ball')) or nodes[key[0]]['name']=='pelvis':
    v[key]=legs[key]
  frames.append((t,v))
 clips[name]=frames
# Backstep reads as a short push-off, quick foot exchange and braced landing,
# distinct from the roll's complete pelvis rotation.
def back_pose(walk_u, crouch):
 p=copy.deepcopy(bow);legs=sample('Walk',walk_u);low=sample('Dodge',.10)
 for k in paths:
  if nodes[k[0]]['name'].startswith(('thigh','calf','foot','ball')) or k==(names['pelvis'],'translation'):
   p[k]=blend(legs,low,crouch)[k]
 return p
clips['CombatBackstep']=[(0,bow),(.15,back_pose(.80,.45)),(.35,back_pose(.55,.10)),
 (.62,back_pose(.25,.05)),(.80,back_pose(.05,.40)),(1,idle)]

# New full-body choreography: contact poses line up with the exact normalized
# gameplay contact times; no damage timed from arbitrary playback speed.
clips['UltimateMoon']=[
 (0,idle),(.14,sample('Light1',.12)),(.296,sample('Light1',.48)),
 (.39,sample('Light2',.20)),(.514,sample('Light2',.61)),
 (.62,sample('Light3',.01)),(.732,sample('Light3',.10)),
 (.86,sample('Light3',.55)),(1,idle)]
clips['UltimateQuake']=[
 (0,idle),(.14,sample('HeavyCombo',.35)),(.37,sample('HeavyCombo',.54)),
 (.53,sample('HeavyCombo',.62)),(.581,sample('HeavyCombo',.70)),
 (.70,sample('HeavyCombo',.79)),(1,idle)]
sky=blend(sample('HeavyCombo',.35),sample('Parry',.30),.50)
sky_release=blend(sample('Light1',.48),sample('Parry',.30),.55)
clips['UltimateRain']=[(0,idle),(.12,bow_volley),(.24,sky),(.33,sky),(.369,sky_release),
 (.41,bow_recoil),(.47,sky),(.523,sky_release),(.57,bow_recoil),(.63,sky),
 (.678,sky_release),(.72,bow_recoil),(.79,sky),(.832,sky_release),(.90,bow_recoil),(1,idle)]
clips['UltimateStar']=[(0,idle),(.17,blend(idle,charge,.65)),(.35,charge),
 (.415,fire),(.50,charge),(.64,charge),(.713,plant),(.82,plant),(.94,blend(plant,idle,.65)),(1,idle)]

# Boss-only keyframes. All use the same compatible joints, but these poses
# author the physical shield, weapon and staff orientation rather than
# borrowing a generic sword attack. The rig faces world +Z and its limb
# bones are local +Y. Construct an orthogonal local frame from the desired
# limb direction and outward weapon/shield normal, preserving bone lengths.
def joint_frame(p,name,axis,front):
 i=names[name];_,par=world(p,parents[i])
 y=np.asarray(axis,dtype=float);y/=np.linalg.norm(y)
 z=np.asarray(front,dtype=float);z-=y*np.dot(y,z);z/=np.linalg.norm(z)
 x=np.cross(y,z)
 p[(i,'rotation')]=(par.inv()*R.from_matrix(np.column_stack([x,y,z]))).as_quat()
def shield_pose(base,crouch,charge_forward=False):
 p=copy.deepcopy(base)
 # Lower center of mass from actual planted stance; brace the shield across
 # the chest rather than allowing it to trail behind the sword swing.
 p=blend(p,sample('Parry',.19),crouch)
 joint_frame(p,'upperarm_l',[.12,-.58,.81],[0,0,1])
 joint_frame(p,'lowerarm_l',[-.88,.47,.02],[0,0,1])
 # Hand/maul stay alike through charge; shield is physically leading.
 joint_frame(p,'upperarm_r',[-.25,-.68,.73 if charge_forward else -.45],[0,0,1])
 joint_frame(p,'lowerarm_r',[-.2,.25,.95 if charge_forward else .25],[1,0,0])
 return aim_staff(p,[.10,.10,1.] if charge_forward else [-.2,.85,-.35])
braced=shield_pose(idle,.66)
leading=shield_pose(sample('Walk',.30),.48,True)
driving=shield_pose(sample('Walk',.61),.38,True)
impact=shield_pose(sample('Walk',.83),.54,True)
ready=shield_pose(sample('Walk',.95),.46)
deep_brace=shield_pose(idle,.75)
clips['BastionBrace']=[(0,braced),(.05,braced),(.28,deep_brace),(.70,deep_brace),(.93,braced),(1,braced)]
clips['BastionCharge']=[(0,braced),(.16,braced),(.36,leading),(.55,driving),(.68,impact),(.80,ready),(1,braced)]
# Heavy overhead maul; shield remains frontal while the right arm swings.
def shield_only(base):
 p=copy.deepcopy(base)
 joint_frame(p,'upperarm_l',[.16,-.7,.69],[0,0,1])
 joint_frame(p,'lowerarm_l',[-.91,.40,.03],[0,0,1])
 return p
maul_up=aim_staff(shield_only(sample('HeavyCombo',.54)),[.15,.85,-.45])
maul_down=aim_staff(shield_only(sample('HeavyCombo',.70)),[.05,-.43,.90])
maul_sunk=aim_staff(copy.deepcopy(maul_down),[.05,-.61,.79])
# Anchor impact is 60% of this authored motion; held recovery retains sunk
# maul until the actual 2.8-second gameplay opening expires.
clips['BastionSlam']=[(0,braced),(.23,maul_up),(.47,maul_up),(.60,maul_down),(.74,maul_down),(.87,ready),(1,braced)]
clips['BastionStuck']=[(0,maul_down),(.12,maul_sunk),(.70,maul_sunk),(.83,ready),(1,braced)]
swing_start=aim_staff(shield_only(sample('Light2',.18)),[-.85,.25,-.35])
swing_end=aim_staff(shield_only(sample('Light2',.61)),[.88,.10,.46])
clips['BastionSweep']=[(0,braced),(.22,swing_start),(.48,swing_start),(.62,swing_end),(.80,ready),(1,braced)]

# Ash Queen: graceful slow windup, open off-hand, floor-directed spear of
# ash, radial sweep and three separate visible meteor release accents. Her
# staff is on hand_r and is aligned in world space, not swung as a katana.
def queen_pose(base,left,right,staff):
 p=copy.deepcopy(base)
 joint_frame(p,'upperarm_l',left,[0,0,1])
 joint_frame(p,'lowerarm_l',[left[0],left[1]+.65,left[2]+.12],[0,0,1])
 joint_frame(p,'upperarm_r',right,[0,0,1])
 # Staff arm bent at elbow to retain leverage.
 joint_frame(p,'lowerarm_r',[right[0]*.45,right[1]+.75,right[2]+.18],[0,0,1])
 return aim_staff(p,staff)
q_ready=queen_pose(idle,[.55,-.65,.18],[-.44,-.45,.37],[.0,.95,.1])
q_high=queen_pose(blend(idle,sample('Parry',.19),.20),[.55,.63,.40],[-.5,.60,.28],[.1,.99,-.1])
q_cast=queen_pose(blend(idle,sample('Parry',.19),.45),[.2,.03,.98],[-.38,-.16,.65],[0,-.55,.83])
q_echo=queen_pose(blend(idle,sample('Light2',.21),.30),[.8,.22,.46],[-.2,.25,.92],[0,-.20,.98])
q_spread=queen_pose(blend(idle,sample('Parry',.19),.32),[.99,.1,.1],[-.99,.1,.1],[-.99,.08,.08])
q_low=queen_pose(blend(idle,sample('Parry',.19),.67),[.65,-.50,.50],[-.42,-.50,.60],[.0,-.95,.31])
clips['QueenSeal']=[(0,q_ready),(.18,q_ready),(.42,q_high),(.56,q_high),(.66,q_cast),(.81,q_cast),(1,q_ready)]
clips['QueenEcho']=[(0,q_cast),(.21,q_high),(.44,q_high),(.66,q_echo),(.81,q_low),(1,q_ready)]
clips['QueenNova']=[(0,q_ready),(.22,q_low),(.43,q_high),(.52,q_high),(.64,q_spread),(.78,q_spread),(1,q_ready)]
clips['QueenMeteor']=[(0,q_ready),(.15,q_high),(.35,q_high),(.42124542,q_cast),(.48,q_high),(.57,q_high),(.64102564,q_echo),(.72,q_high),(.80,q_high),(.86080586,q_low),(.95,q_ready),(1,q_ready)]
q_step=queen_pose(blend(idle,sample('Walk',.25),.65),[.68,-.46,.3],[-.50,-.45,.5],[.0,.75,.66])
q_lunge=queen_pose(blend(idle,sample('Walk',.68),.70),[.50,-.28,.6],[-.15,-.34,.9],[0,.05,.99])
clips['QueenLunge']=[(0,q_ready),(.20,q_high),(.36,q_step),(.58,q_lunge),(.75,q_step),(1,q_ready)]
clips['QueenOpen']=[(0,q_low),(.18,q_low),(.55,q_low),(.78,q_step),(1,q_ready)]
# Ash Eater has hunched inward ritual, unlike Queen's raised arms.
eater_crouch=queen_pose(sample('Parry',.19),[.10,.40,.92],[-.10,.35,.92],[0,.85,.53])
eater_cast=queen_pose(blend(sample('Parry',.19),sample('Light2',.64),.25),[.72,.05,.65],[-.35,-.3,.80],[0,-.4,.91])
clips['EaterRitual']=[(0,idle),(.18,eater_crouch),(.47,eater_crouch),(.66,eater_cast),(.81,eater_cast),(1,idle)]
clips['EaterMeteor']=[(0,idle),(.18,eater_crouch),(.35,eater_crouch),(.42124542,eater_cast),(.48,eater_crouch),(.55,eater_crouch),(.64102564,eater_cast),(.71,eater_crouch),(.80,eater_crouch),(.86080586,eater_cast),(.95,eater_crouch),(1,idle)]
# Hunter lunges with clawing arms at ground level, not a sword dash.
hunter_crouch=blend(sample('Parry',.19),sample('Dodge',.10),.30)
hunter_leap=blend(sample('Dash',.18),sample('Light2',.45),.38)
joint_frame(hunter_leap,'upperarm_l',[.32,-.32,.89],[0,0,1])
joint_frame(hunter_leap,'upperarm_r',[-.31,-.26,.91],[0,0,1])
joint_frame(hunter_leap,'lowerarm_l',[.02,.08,.99],[0,1,0])
joint_frame(hunter_leap,'lowerarm_r',[-.04,.10,.99],[0,1,0])
hunter_leap=aim_staff(aim_staff(hunter_leap,[.12,.08,1.]),[-.12,.08,1.],'hand_l')
clips['HunterPounce']=[(0,idle),(.18,hunter_crouch),(.37,hunter_crouch),(.58,hunter_leap),(.68,hunter_leap),(.82,hunter_crouch),(1,idle)]

# Other minibosses have distinct weapon-appropriate signature motions:
# coffin guardian overhead axe; obsidian greatblade held out to the side;
# skeletal executioner draws back and lunges with the axe cheek forward.
coffin_load=aim_staff(blend(sample('HeavyCombo',.54),sample('Parry',.19),.26),[-.05,.90,-.43])
coffin_strike=aim_staff(sample('HeavyCombo',.70),[.05,-.45,.89])
clips['CoffinChop']=[(0,idle),(.18,coffin_load),(.45,coffin_load),(.60,coffin_strike),(.78,coffin_strike),(1,idle)]
knight_load=aim_staff(sample('Light3',.01),[-.91,.20,-.35])
knight_middle=aim_staff(sample('Light3',.06),[-.50,.08,.86])
knight_release=aim_staff(sample('Light3',.10),[.60,.07,.80])
knight_end=aim_staff(sample('Light3',.27),[.96,.14,-.12])
clips['ObsidianCleave']=[(0,idle),(.18,knight_load),(.40,knight_load),(.52,knight_middle),(.63,knight_release),(.76,knight_end),(1,idle)]
bone_load=aim_staff(blend(sample('Light2',.18),sample('Parry',.19),.44),[-.72,.39,-.56])
bone_contact=aim_staff(sample('Light2',.61),[.23,.04,.97])
bone_follow=aim_staff(sample('Light2',.74),[.88,.28,-.38])
clips['ExecutionerSweep']=[(0,idle),(.20,bone_load),(.43,bone_load),(.63,bone_contact),(.81,bone_follow),(1,idle)]

# Stance break: actual low, grounded brace, not the generic 0.4-second
# recoil stretched to 2.4s. Distinct fall, two breathing poses, recovery.
posture_low = aim_staff(sample('Dodge', .60), [0., -.32, .95])
posture_breathe = aim_staff(blend(posture_low, sample('Dodge', .63), .22), [0., -.25, .97])
posture_rise = aim_staff(blend(posture_low, sample('Parry', .28), .72), [0., -.16, .99])
clips['PostureBreak']=[
 (0,idle),(.10,sample('HitReaction',.28)),(.22,posture_low),
 (.43,posture_breathe),(.66,posture_low),(.80,posture_breathe),
 (.91,posture_rise),(1,idle)]
 
# Terminal celebration only: settle the existing strike, then lower the
# blade beside the body. No new windup, attack or translated actor root.
settled = sample('Light1', .65)
blade_rest = aim_staff(blend(idle, settled, .2), [-.58, -.64, .48])
clips['BladeVictory']=[(0,settled),(.18,sample('Light1', .78)),
 (.38,blade_rest),(.72,blade_rest),(1,idle)]
# The enemy's licensed death motion is retimed into a readable fall, then
# grounded hold; actual game HP/result are already terminal.
clips['BossCollapse']=retime('Death',[(0,0),(.18,.15),(.39,.30),
 (.62,.50),(.83,.75),(1,1)])

# Eirin's ground Snare Star: keep the exact idle pelvis and both feet.
# Left hand cradles a held bow/prop; free right hand gathers a star at
# chest, arcs above shoulder, then brands the chosen ground point.
# All of this is an authored stationary gesture, never an arrow release.
def snare_pose(turn, pitch, upper, lower, palm):
 p=copy.deepcopy(idle)
 for joint,weight in [('spine_01',.25),('spine_02',.35),('spine_03',.40)]:
  k=(names[joint],'rotation')
  p[k]=(R.from_quat(p[k])*R.from_rotvec([pitch*weight,turn*weight,0.])).as_quat()
 # Bow stays down and off the casting arm, exposing the open-hand action.
 joint_frame(p,'upperarm_l',[.34,-.85,.40],[0,0,1])
 joint_frame(p,'lowerarm_l',[.05,-.36,.93],[0,0,1])
 joint_frame(p,'upperarm_r',upper,[0,0,1])
 joint_frame(p,'lowerarm_r',lower,[0,0,1])
 return aim_staff(p,palm,'hand_r')
snare_gather=snare_pose(-.20,-.06,[-.34,-.66,.68],[.30,.79,.53],[.0,.90,.38])
snare_raise=snare_pose(-.30,-.10,[-.66,.48,.58],[-.17,.77,.62],[-.22,.93,.29])
snare_mark=snare_pose(.21,.16,[-.32,-.33,.89],[-.15,-.43,.89],[.05,-.78,.62])
snare_recoil=snare_pose(.08,.08,[-.55,-.58,.60],[-.30,-.72,.62],[-.28,-.85,.45])
clips['SnareStarCast']=[(0,idle),(.16,snare_gather),(.36,snare_raise),(.52,snare_raise),
 (.66,snare_mark),(.75,snare_recoil),(.88,blend(snare_recoil,idle,.65)),(1,idle)]

# The few dozen samples per clip only include skeleton curves. Keep the scene
# root/names unchanged so Bevy hashes precisely the same AnimationTargetId.
newnodes=[]
for i,n in enumerate(nodes):
 v={k:copy.deepcopy(n[k]) for k in ['name','translation','rotation','scale','children','matrix'] if k in n}
 newnodes.append(v)
# Remove non-rig node branches: they carry no animations and no assets.
keep=set(joints)|{74}
for i in list(keep):
 while i in parents:i=parents[i];keep.add(i)
for i,n in enumerate(newnodes):
 n['children']=[c for c in n.get('children',[]) if c in keep]
 if not n['children']:n.pop('children',None)
buf=bytearray();views=[];access=[]
def append(v,typ):
 v=np.array(v,dtype='<f4');off=len(buf);buf.extend(v.tobytes());idx=len(views)
 views.append({'buffer':0,'byteOffset':off,'byteLength':v.nbytes})
 a={'bufferView':idx,'componentType':5126,'count':int(v.shape[0]),'type':typ}
 if typ=='SCALAR':a['min']=[float(v.min())];a['max']=[float(v.max())]
 access.append(a);return len(access)-1
out=[]
for name,keys in clips.items():
 time=append([t for t,p in keys],'SCALAR');channels=[];samplers=[]
 for i,path in paths:
  vs=[p[(i,path)].copy() for t,p in keys]
  # preserve quaternion hemisphere continuity; no discontinuous flips
  if path=='rotation':
   for j in range(1,len(vs)):
    if np.dot(vs[j-1],vs[j])<0:vs[j]=-vs[j]
  o=append(vs,'VEC4' if path=='rotation' else 'VEC3')
  samplers.append({'input':time,'output':o,'interpolation':'LINEAR'})
  channels.append({'sampler':len(samplers)-1,'target':{'node':i,'path':path}})
 out.append({'name':name,'channels':channels,'samplers':samplers})
j={'asset':{'version':'2.0','generator':'Ashes combat clip authoring'},'scene':0,'scenes':[{'nodes':[74]}],'nodes':newnodes,'buffers':[{'byteLength':len(buf)}],'bufferViews':views,'accessors':access,'animations':out}
body=json.dumps(j,separators=(',',':'),ensure_ascii=False).encode();body+=b' '*(-len(body)%4)
outbin=bytes(buf)+b'\0'*(-len(buf)%4)
res=struct.pack('<4sII',b'glTF',2,12+8+len(body)+8+len(outbin))+struct.pack('<II',len(body),0x4e4f534a)+body+struct.pack('<II',len(outbin),0x004e4942)+outbin
dest=root/'assets/models/characters/samurai/combat-clips.glb';dest.write_bytes(res)
print('authored',len(clips),'clips;',len(res),'bytes; no geometry')
