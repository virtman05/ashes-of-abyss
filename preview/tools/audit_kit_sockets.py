import json,struct,pathlib,numpy as np
from scipy.spatial.transform import Rotation
root=pathlib.Path(__file__).resolve().parents[1] / 'assets/models/characters'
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
 print('\n',f)
 for j in [23,47,56,61]:
  name=nodes[j]['name'];inv=np.linalg.inv(world(j));allvs=[]
  print(name,'axis basis world',np.round(world(j)[:3,:3],3),'pos',np.round(world(j)[:3,3],3))
  for i,node in enumerate(nodes):
   if 'mesh' not in node:continue
   nm=node.get('name','')
   if not any(k in nm for k in ['Ranger_Body','Ranger_Arms','Ranger_Bracers','Ranger_Legs','Ranger_Feet','SamuraiArmor_lowerarm']):continue
   vs=[]
   for prim in g['meshes'][node['mesh']]['primitives']:
    attr=prim['attributes'];pos=accessor(attr['POSITION'])
    if 'skin' in node:
     ids=accessor(attr['JOINTS_0']);weights=accessor(attr['WEIGHTS_0']);jointid=g['skins'][node['skin']]['joints'].index(j)
     mask=np.sum(np.where(ids==jointid,weights,0),axis=1)>.25
     pos=pos[mask]
    elif parents.get(i)!=j:continue
    if not len(pos):continue
    p=np.c_[pos,np.ones(len(pos))]@(inv@world(i)).T;vs.append(p[:,:3]);allvs.append(p[:,:3])
   if vs:
    p=np.concatenate(vs);print(nm,len(p),'min',np.round(p.min(0),3),'max',np.round(p.max(0),3))
  p=np.concatenate(allvs)
  for lo,hi in ([(.04,.08),(.08,.14),(.14,.20),(.20,.24)] if 'arm' in name else [(.08,.14),(.14,.22),(.22,.30),(.30,.39)]):
   q=p[(p[:,1]>=lo)&(p[:,1]<=hi)]
   if len(q):print('slice',lo,hi,'n',len(q),'xminmax',np.round([q[:,0].min(),q[:,0].max()],3),'zminmax',np.round([q[:,2].min(),q[:,2].max()],3))
