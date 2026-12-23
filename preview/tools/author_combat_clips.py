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
def aim_staff(p,dir):
 p=copy.deepcopy(p);i=names['hand_r'];_,r=world(p,i);_,par=world(p,parents[i]);cur=r.apply([0,0,1]);d=np.array(dir,dtype=float);d/=np.linalg.norm(d)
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
