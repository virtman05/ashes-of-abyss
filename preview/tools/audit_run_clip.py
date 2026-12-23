"""Read-only GLB FK measurement. NumPy/SciPy are diagnostic only, never runtime dependencies."""
import hashlib,json,struct,pathlib,sys,numpy as np
from scipy.spatial.transform import Rotation,Slerp
for fn in sys.argv[1:]:
 p=pathlib.Path(fn);b=p.read_bytes();L=struct.unpack_from('<I',b,12)[0];j=json.loads(b[20:20+L]);bn=28+L
 par={c:i for i,n in enumerate(j['nodes'])for c in n.get('children',[])};names={n.get('name'):i for i,n in enumerate(j['nodes'])}
 def acc(i):
  a=j['accessors'][i];v=j['bufferViews'][a['bufferView']];d={'SCALAR':1,'VEC3':3,'VEC4':4}[a['type']]
  assert a['componentType']==5126 and 'byteStride' not in v and 'sparse' not in a
  return np.frombuffer(b,dtype='<f4',count=a['count']*d,offset=bn+v.get('byteOffset',0)+a.get('byteOffset',0)).reshape(-1,d)
 print(p.name,hashlib.sha256(b).hexdigest())
 for anim in [a for a in j['animations']if a['name'] in ['Walk','Run']]:
  tracks={};duration=0
  for c in anim['channels']:
   sm=anim['samplers'][c['sampler']];assert sm.get('interpolation','LINEAR')=='LINEAR';T=acc(sm['input']).ravel();Y=acc(sm['output']);duration=max(duration,T[-1]);path=c['target']['path'];tracks[(c['target']['node'],path)]=(T,Y,Slerp(T,Rotation.from_quat(Y)) if path=='rotation' else None)
  tt=np.linspace(0,duration,241);data={name:[]for name in ['ball_l','ball_r','pelvis']}
  for t in tt:
   cache={}
   def W(i):
    if i in cache:return cache[i]
    n=j['nodes'][i];m=np.eye(4);ps=[np.array(n.get(k,d))for k,d in [('translation',[0,0,0]),('rotation',[0,0,0,1]),('scale',[1,1,1])]]
    for k,path in enumerate(['translation','rotation','scale']):
     if (i,path) in tracks:
      T,Y,S=tracks[(i,path)];u=np.clip(t,T[0],T[-1]);ps[k]=S(u).as_quat() if S else np.array([np.interp(u,T,Y[:,x])for x in range(Y.shape[1])])
    m[:3,:3]=Rotation.from_quat(ps[1]).as_matrix()@np.diag(ps[2]);m[:3,3]=ps[0];cache[i]=W(par[i])@m if i in par else m;return cache[i]
   for name in data:data[name].append(W(names[name])[:3,3])
  print(' ',anim['name'],'duration',float(duration))
  for name in ['ball_l','ball_r']:
   y=np.array(data[name]);dz=np.gradient(y[:,2],tt);near=(y[:,1]<y[:,1].min()+.045)&(dz<0);print('   ',name,'ground threshold',round(float(y[:,1].min()+.045),4),'samples',near.sum(),'median backward speed',round(float(-np.median(dz[near])),4),'m/s')
  pelvis=np.array(data['pelvis']);print('    pelvis forward travel span',round(float(np.ptp(pelvis[:,2])),4),'metres')
