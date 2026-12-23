"""Diagnostic exact roof surface attachment. No runtime asset changes."""
import json,struct,pathlib,numpy as np
from scipy.spatial.transform import Rotation,Slerp
root=pathlib.Path(__file__).resolve().parents[1] / 'assets/models/characters'
def glb(fn):
 b=(root/fn).read_bytes();n=struct.unpack_from('<I',b,12)[0];g=json.loads(b[20:20+n]);data=b[28+n:]
 def access(i):
  a=g['accessors'][i];v=g['bufferViews'][a['bufferView']];ct={5126:'<f4',5123:'<u2',5125:'<u4',5121:'u1'}[a['componentType']];dim={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4,'MAT4':16}[a['type']];sz=np.dtype(ct).itemsize
  return np.ndarray((a['count'],dim),dtype=ct,buffer=data,offset=v.get('byteOffset',0)+a.get('byteOffset',0),strides=(v.get('byteStride',dim*sz),sz))
 return g,access
g,acc=glb('archer/eirin.glb');nodes=g['nodes'];parents={c:i for i,v in enumerate(nodes) for c in v.get('children',[])};names={v['name']:i for i,v in enumerate(nodes)};head=names['Head']
def pose(tracks={},time=0):
 cache={}
 def world(i):
  if i in cache:return cache[i]
  v=nodes[i];ps=[np.array(v.get(k,d))for k,d in [('translation',[0,0,0]),('rotation',[0,0,0,1]),('scale',[1,1,1])]]
  for k,key in enumerate(['translation','rotation','scale']):
   if (i,key) in tracks:
    T,Y,S=tracks[(i,key)];t=np.clip(time,T[0],T[-1]);ps[k]=S(t).as_quat() if S else np.array([np.interp(t,T,Y[:,x]) for x in range(Y.shape[1])])
  m=np.eye(4);m[:3,:3]=Rotation.from_quat(ps[1]).as_matrix()@np.diag(ps[2]);m[:3,3]=ps[0];cache[i]=world(parents[i])@m if i in parents else m;return cache[i]
 return world
world=pose();mesh=names['Ranger_Hood'];skin=g['skins'][nodes[mesh]['skin']];joints=skin['joints'];ibm=acc(skin['inverseBindMatrices']).reshape(-1,4,4).transpose(0,2,1)
ps=[];js=[];ws=[];tris=[]
for prm in g['meshes'][nodes[mesh]['mesh']]['primitives']:
 a=prm['attributes'];p=acc(a['POSITION']);ids=acc(prm['indices']).ravel() if 'indices' in prm else np.arange(len(p));tris.append(ids.reshape(-1,3)+sum(len(x)for x in ps));ps.append(np.c_[p,np.ones(len(p))]);js.append(acc(a['JOINTS_0']));w=acc(a['WEIGHTS_0']).astype(float);ws.append(w/w.sum(1,keepdims=True))
ps=np.concatenate(ps);js=np.concatenate(js);ws=np.concatenate(ws);tris=np.concatenate(tris)
bind=(ps@(np.linalg.inv(world(head))@world(mesh)).T)[:,:3]
T=bind[tris]
def contact(x,z):
 a=T[:,0];u=T[:,1]-a;v=T[:,2]-a;det=u[:,0]*v[:,2]-u[:,2]*v[:,0];qx=x-a[:,0];qz=z-a[:,2];keep=np.abs(det)>1e-10
 s=np.zeros(len(det));t=np.zeros(len(det));s[keep]=(qx*v[:,2]-qz*v[:,0])[keep]/det[keep];t[keep]=(u[:,0]*qz-u[:,2]*qx)[keep]/det[keep];hit=keep&(s>=-1e-6)&(t>=-1e-6)&(s+t<=1+1e-6);ys=a[:,1]+s*u[:,1]+t*v[:,1];k=np.where(hit)[0][ys[hit].argmax()]
 return tris[k],np.array([1-s[k]-t[k],s[k],t[k]])
contacts=[contact(x,z)for rings in [[(.010,.035),(.036,.061),(.068,.052),(.106,.025)],[(.006,.008),(.031,.021),(.067,.023),(.112,.005)]] for z,w in rings for x in [-w,0,w]]
ids=np.array([v for v,b in contacts]);bary=np.array([b for v,b in contacts]);bindContact=(bind[ids]*bary[:,:,None]).sum(1)
def deform(W):
 mats=np.array([np.linalg.inv(W(head))@W(j)@ibm[k] for k,j in enumerate(joints)])
 v=ps[ids];j=js[ids];w=ws[ids]
 # [contact, triangle vertex, joint influence, transformed xyzw]
 transformed=np.einsum('...ij,...j->...i',mats[j],v[:,:,None,:])
 deformed=(transformed*w[:,:,:,None]).sum(2)[:,:,:3]
 return (deformed*bary[:,:,None]).sum(1)
bindErr=np.abs(deform(world)-bindContact).max()
print('bind reconstruction max',bindErr,'m')
assert bindErr<.002
wanted={'Idle','Walk','Run','Dodge','HitReaction','Death','CombatRoll','BladeRoll','AxeRoll','MageRoll','CombatSlash1','CombatSweep','BowFocus','BowPierce','BowVolley','BowStrafe','BowStrafePierce','BowStrafeVolley','CombatBackstep','UltimateRain','MageQuick','MageArea','AxeSlam','UltimateMoon','UltimateQuake','UltimateStar'}
overall=np.zeros(3);perContact=np.zeros((len(contacts),3));count=0
for asset in ['archer/eirin.glb','samurai/combat-clips.glb']:
 ag,aa=glb(asset)
 for a in ag['animations']:
  if a['name'] not in wanted:continue
  tracks={};duration=0
  for c in a['channels']:
   sam=a['samplers'][c['sampler']];T=aa(sam['input']).ravel();Y=aa(sam['output']);path=c['target']['path'];name=ag['nodes'][c['target']['node']]['name']
   if name not in names or path not in ['translation','rotation','scale']:continue
   tracks[(names[name],path)]=(T,Y,Slerp(T,Rotation.from_quat(Y)) if path=='rotation' else None);duration=max(duration,T[-1])
  mx=np.zeros(3)
  for t in np.linspace(0,duration,25):
   d=deform(pose(tracks,t))-bindContact;mx=np.maximum(mx,np.max(np.abs(d),axis=0));perContact=np.maximum(perContact,np.abs(d));count+=1
  overall=np.maximum(overall,mx)
  print(a['name'],'max head-relative roof contact Δ xyz m',np.round(mx,4))
print('samples',count,'overall',np.round(overall,4),'m');print('per-contact bind xyz and max displacement');
for xyz,delta in zip(bindContact,perContact):print(np.round(xyz,4),np.round(delta,4))
