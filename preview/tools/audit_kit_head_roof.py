import json,struct,pathlib,numpy as np
from scipy.spatial.transform import Rotation
root=pathlib.Path(__file__).resolve().parents[1] / 'assets/models/characters'
rings={'Guard':[(.010,.035),(.036,.061),(.068,.052),(.106,.025)],'Wind':[(.006,.008),(.031,.021),(.067,.023),(.112,.005)]}
for f in ['samurai/samurai.glb','archer/eirin.glb']:
 b=(root/f).read_bytes();n=struct.unpack_from('<I',b,12)[0];g=json.loads(b[20:20+n]);data=b[28+n:];nodes=g['nodes'];parents={c:i for i,v in enumerate(nodes) for c in v.get('children',[])}
 def local(i):
  v=nodes[i]
  if 'matrix' in v:return np.array(v['matrix']).reshape(4,4).T
  m=np.eye(4);m[:3,:3]=Rotation.from_quat(v.get('rotation',[0,0,0,1])).as_matrix()@np.diag(v.get('scale',[1,1,1]));m[:3,3]=v.get('translation',[0,0,0]);return m
 def world(i):return world(parents[i])@local(i) if i in parents else local(i)
 def accessor(i):
  a=g['accessors'][i];v=g['bufferViews'][a['bufferView']];ct={5126:'<f4',5123:'<u2',5125:'<u4',5121:'u1'}[a['componentType']];dim={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4,'MAT4':16}[a['type']];sz=np.dtype(ct).itemsize
  return np.ndarray((a['count'],dim),dtype=ct,buffer=data,offset=v.get('byteOffset',0)+a.get('byteOffset',0),strides=(v.get('byteStride',dim*sz),sz))
 meshname='Ranger_Hood' if 'archer' in f else 'SamuraiArmor_Head';i=next(i for i,v in enumerate(nodes)if v.get('name')==meshname);tris=[];weights=[]
 for prm in g['meshes'][nodes[i]['mesh']]['primitives']:
  p=accessor(prm['attributes']['POSITION']);p=np.c_[p,np.ones(len(p))]@(np.linalg.inv(world(0))@world(i)).T;p=p[:,:3]
  ids=accessor(prm['indices']).ravel() if 'indices' in prm else np.arange(len(p));tris.append(p[ids.reshape(-1,3)])
  if 'skin' in nodes[i]:
   a=prm['attributes'];js=accessor(a['JOINTS_0']);ws=accessor(a['WEIGHTS_0']).astype(float);ws/=ws.sum(axis=1,keepdims=True);j=g['skins'][nodes[i]['skin']]['joints'].index(0);wt=np.sum(np.where(js==j,ws,0),axis=1);weights.append(wt[ids.reshape(-1,3)])
  else:weights.append(np.ones((len(ids)//3,3)))
 tri=np.concatenate(tris);weight=np.concatenate(weights)
 # Project x/z onto each mesh triangle; intersect vertical ray and take topmost y.
 def roof(x,z):
  a=tri[:,0];u=tri[:,1]-a;v=tri[:,2]-a;det=u[:,0]*v[:,2]-u[:,2]*v[:,0]
  qx=x-a[:,0];qz=z-a[:,2]
  keep=np.abs(det)>1e-10
  s=np.zeros(len(det));t=np.zeros(len(det));s[keep]=(qx*v[:,2]-qz*v[:,0])[keep]/det[keep];t[keep]=(u[:,0]*qz-u[:,2]*qx)[keep]/det[keep]
  hit=keep&(s>=-1e-6)&(t>=-1e-6)&(s+t<=1+1e-6)
  if not hit.any():return None
  ys=a[:,1]+s*u[:,1]+t*v[:,1];k=np.where(hit)[0][ys[hit].argmax()];w=weight[k,0]+s[k]*(weight[k,1]-weight[k,0])+t[k]*(weight[k,2]-weight[k,0]);return (round(float(ys[k]),4),round(float(w),3))
 print(f,meshname,len(tri),'triangles')
 for kind,rr in rings.items():
  print(kind)
  for z,w in rr:
   vals=[roof(-w,z),roof(0,z),roof(w,z)]
   print('z',z,'w',w,'roof y L/C/R',vals)
