"""Small standard-library regression check for the packaged animation asset."""
from pathlib import Path
import math,json,struct
root=Path(__file__).resolve().parents[1]/'assets/models/characters'
def read(p):
 b=p.read_bytes()
 assert b[:4]==b'glTF' and struct.unpack_from('<I',b,8)[0]==len(b)
 n=struct.unpack_from('<I',b,12)[0]
 return json.loads(b[20:20+n]),b[28+n:]
def paths(j):
 result={}
 def walk(i,parent):
  node=j['nodes'][i];path=parent+(node['name'],);result[i]=path
  for c in node.get('children',[]):walk(c,path)
 for i in j['scenes'][j['scene']]['nodes']:walk(i,())
 return result
def floats(j,b,i):
 a=j['accessors'][i];v=j['bufferViews'][a['bufferView']];n={'SCALAR':1,'VEC3':3,'VEC4':4}[a['type']]
 off=v.get('byteOffset',0)+a.get('byteOffset',0)
 return list(struct.iter_unpack('<'+'f'*n,b[off:off+a['count']*n*4]))
j,b=read(root/'samurai/combat-clips.glb')
assert not j.get('meshes')
path=paths(j)
required={'CombatRoll','BladeRoll','AxeRoll','MageRoll','BladeGuard','AxeGuard','HeavyRecoil','CombatSlash1','CombatSlash2','CombatSlash3','CombatDash','CombatSweep','AxeSlam','MageQuick','MagePower','MageArea','MageWard','BowFocus','CombatBackstep','AxeSlash1','AxeSlash2','AxeSlash3','LinkSlash','BowPierce','BowVolley','BowStrafe','BowStrafePierce','BowStrafeVolley','UltimateMoon','UltimateQuake','UltimateRain','UltimateStar'}
required |= {'SnareStarCast','CoffinChop','ObsidianCleave','ExecutionerSweep','BastionBrace','BastionCharge','BastionSlam','BastionStuck','BastionSweep','QueenSeal','QueenEcho','QueenNova','QueenMeteor','QueenLunge','QueenOpen','EaterRitual','EaterMeteor','HunterPounce','PostureBreak','BladeVictory','BossCollapse'}
assert {a['name'] for a in j['animations']}==required
targets={path[c['target']['node']] for a in j['animations'] for c in a['channels']}
for ref in ['samurai/samurai.glb','archer/eirin.glb']:
 r,_=read(root/ref)
 assert targets<=set(paths(r).values()),ref
for a in j['animations']:
 for s in a['samplers']:
  t=[x[0] for x in floats(j,b,s['input'])]
  v=floats(j,b,s['output'])
  assert t[0]==0 and t[-1]==1 and all(x<y for x,y in zip(t,t[1:]))
  assert len(v)==len(t)
  if len(v[0])==4:
   assert all(abs(sum(x*x for x in q)-1)<1e-4 for q in v)
for roll_name in ['CombatRoll','BladeRoll','AxeRoll','MageRoll']:
 roll=next(a for a in j['animations'] if a['name']==roll_name)
 pelvis=next(c for c in roll['channels'] if j['nodes'][c['target']['node']]['name']=='pelvis' and c['target']['path']=='rotation')
 q=floats(j,b,roll['samplers'][pelvis['sampler']]['output'])
 angles=[2*math.degrees(math.acos(min(1,abs(sum(x*y for x,y in zip(q[0],r)))))) for r in q]
 assert max(angles)>150,roll_name
 assert angles[-1]<1,roll_name
print(f'PASS: {len(required)} authored clips, matching rig paths for Samurai and Eirin, normalized curves, continuous complete roll.')

# Check the actual exported animated bone/sockets, not just clip names.
# The sculpt/weapon geometry is mounted on lowerarm_l (shield along +Z)
# and hand_r (shaft along +Z). FK evaluates their world positions/orientation.
parents={c:i for i,n in enumerate(j['nodes']) for c in n.get('children',[])}
names={n['name']:i for i,n in enumerate(j['nodes'])}
def qmul(a,b):
 x,y,z,w=a;u,v,k,s=b
 return (w*u+x*s+y*k-z*v,w*v-x*k+y*s+z*u,w*k+x*v-y*u+z*s,w*s-x*u-y*v-z*k)
def rotate(q,v):
 x,y,z,w=q
 return qmul(qmul(q,(*v,0)),(-x,-y,-z,w))[:3]
def plus(a,b):return tuple(x+y for x,y in zip(a,b))
def frame(clip,at):
 a=next(x for x in j['animations'] if x['name']==clip)
 values={}
 for c in a['channels']:
  s=a['samplers'][c['sampler']]
  t=[x[0] for x in floats(j,b,s['input'])]
  i=min(range(len(t)),key=lambda i:abs(t[i]-at))
  assert abs(t[i]-at)<1e-5,(clip,at)
  values[(c['target']['node'],c['target']['path'])]=floats(j,b,s['output'])[i]
 def fk(i):
  n=j['nodes'][i]; pp,pr=fk(parents[i]) if i in parents else ((0,0,0),(0,0,0,1))
  assert not n.get('matrix') and all(abs(x-1)<1e-6 for x in n.get('scale',[1,1,1]))
  return plus(pp,rotate(pr,values.get((i,'translation'),n.get('translation',(0,0,0))))),qmul(pr,values.get((i,'rotation'),n.get('rotation',(0,0,0,1))))
 return lambda name:fk(names[name])
def socket(clip,t,joint,offset):
 p,r=frame(clip,t)(joint)
 return plus(p,rotate(r,offset)),rotate(r,(0,0,1))
for clip,t in [('BastionBrace',0),('BastionBrace',.28),('BastionCharge',.68),('BastionSlam',.60),('BastionStuck',.70)]:
 p,normal=socket(clip,t,'lowerarm_l',(0,.11,.14))
 assert normal[2]>.95 and abs(p[0])<.20 and p[2]>.25,(clip,t,p,normal)
# The maul center contacts just above the floor; on the stuck cue the
# head center is partly embedded, rather than disappearing below ground.
slam,_=socket('BastionSlam',.60,'hand_r',(0,.04,.68*.82))
stuck,_=socket('BastionStuck',.70,'hand_r',(0,.04,.68*.82))
assert .07<slam[1]<.28 and -.04<stuck[1]<slam[1],(slam,stuck)
_,charge=socket('BastionCharge',.68,'hand_r',(0,0,0))
assert charge[2]>.95
# Three meteor animations pulse at game contacts 1.15, 1.75, 2.35 over 2.73s.
_,first=socket('QueenMeteor',1.15/2.73,'hand_r',(0,0,0))
_,second=socket('QueenMeteor',1.75/2.73,'hand_r',(0,0,0))
_,third=socket('QueenMeteor',2.35/2.73,'hand_r',(0,0,0))
assert first[1]<-.4 and second[2]>.9 and third[1]<-.8
_,nova=socket('QueenNova',.64,'hand_r',(0,0,0))
assert nova[0]<-.95
for joint in ['hand_l','hand_r']:
 _,claw=socket('HunterPounce',.58,joint,(0,0,0))
 assert claw[2]>.95
print('PASS: exported shield bracing/charge, grounded maul/stuck head, three meteor contact poses, Queen nova direction and Hunter claw sockets.')

# Broken posture lowers torso visibly while both feet remain grounded and
# the clip returns to neutral. No new geometry or root transform.
stand=frame('PostureBreak',0)
for t in (.22,.43,.66,.80):
 low=frame('PostureBreak',t)
 assert low('pelvis')[0][1] < stand('pelvis')[0][1]-.34
 assert low('neck_01')[0][1] < stand('neck_01')[0][1]-.36
 for foot in ('foot_l','foot_r'):
  assert .02<low(foot)[0][1]<.18,(t,foot,low(foot)[0])
 assert socket('PostureBreak',t,'hand_r',(0,.04,.68*.82))[0][1]>.10
end=frame('PostureBreak',1)
assert all(abs(x-y)<1e-5 for x,y in zip(end('pelvis')[0],stand('pelvis')[0]))
print('PASS: grounded low posture break, clear two-second hold, weapon floor clearance and neutral recovery.')

# Terminal clips carry no actor-root curve. The blade relaxes with grounded
# feet, and the enemy goes from standing to a low held collapse.
for clip in ('BladeVictory','BossCollapse'):
 a=next(x for x in j['animations'] if x['name']==clip)
 assert all(j['nodes'][c['target']['node']]['name']!='root' for c in a['channels'])
for t in (0,.18,.38,.72,1):
 p=frame('BladeVictory',t)
 for foot in ('foot_l','foot_r'):
  assert .02<p(foot)[0][1]<.18,(t,foot,p(foot)[0])
 _,blade=socket('BladeVictory',.38,'hand_r',(0,0,0))
 assert blade[1]<-.6
assert frame('BossCollapse',0)('neck_01')[0][1]>1.3
for t in (.83,1):
 p=frame('BossCollapse',t)
 assert .02<p('pelvis')[0][1]<.14 and .08<p('neck_01')[0][1]<.24
print('PASS: terminal-only grounded blade settlement and held boss collapse, no actor-root motion.')

# Snare is a planted non-projectile cast. Both feet and pelvis remain
# stationary at every authored key, and the casting hand rises then points
# toward the ground at the contact frame. No body-root translation.
snare=next(a for a in j['animations'] if a['name']=='SnareStarCast')
assert all(j['nodes'][c['target']['node']]['name']!='root' for c in snare['channels'])
ready=frame('SnareStarCast',0)
for t in (.16,.36,.52,.66,.75,.88,1):
 pose=frame('SnareStarCast',t)
 for bone in ('foot_l','foot_r','pelvis'):
  assert math.dist(pose(bone)[0],ready(bone)[0])<1e-5,(t,bone,pose(bone)[0],ready(bone)[0])
wrist_load=frame('SnareStarCast',.36)('hand_r')[0]
wrist_contact=frame('SnareStarCast',.66)('hand_r')[0]
left_contact=frame('SnareStarCast',.66)('hand_l')[0]
assert wrist_load[1]>wrist_contact[1]+.25,(wrist_load,wrist_contact)
assert wrist_contact[2]>ready('hand_r')[0][2]+.20,(wrist_contact,ready('hand_r')[0])
assert left_contact[1]<wrist_load[1]-.40,(left_contact,wrist_load)
_,palm=socket('SnareStarCast',.66,'hand_r',(0,0,0))
assert palm[1]<-.70 and palm[2]>.5,palm
print('PASS: Eirin Snare Star distinct gathered/raised/ground-mark pose and planted feet/pelvis.')
