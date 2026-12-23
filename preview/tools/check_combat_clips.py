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
