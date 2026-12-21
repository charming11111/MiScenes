# Python 3 + NumPy. The FFmpeg reference is needed for development tests only.
import numpy as np, ctypes as c, subprocess as sp, sys, time
from pathlib import Path
dll=Path(sys.argv[1]).resolve()
ff=sys.argv[2]
lib=c.CDLL(str(dll))
lib.mi_open.restype=c.c_void_p
lib.mi_close.argtypes=[c.c_void_p]
lib.mi_close.restype=None
lib.mi_frame.argtypes=[c.c_void_p,c.c_char_p,c.c_int,c.c_void_p,c.c_int]
def ffmpeg(args,b):
 return sp.check_output([ff,"-v","error"]+args.split(),input=b)
def reference(encoded):
 return ffmpeg("-probesize 32 -analyzeduration 1 -f sbc -raw_packet_size 57 -blocksize 57 -i pipe:0 -flush_packets 1 -f s16le -ac 1 -ar 16000 pipe:1",encoded)
def native(encoded):
 handle=lib.mi_open()
 assert handle
 try:
  buf=c.create_string_buffer(240)
  out=bytearray()
  for i in range(0,len(encoded),57):
   block=encoded[i:i+57]
   n=lib.mi_frame(handle,block,len(block),buf,240)
   assert n==240,(i,n)
   out.extend(buf.raw)
  return bytes(out)
 finally:lib.mi_close(handle)
def data():
 t=np.arange(16000*3)/16000
 yield 'silence',np.zeros_like(t)
 yield 'sine',0.25*np.sin(2*np.pi*440*t)
 yield 'sweep',0.5*np.sin(2*np.pi*(75*t+1250*t*t))
 yield 'noise',np.random.default_rng(1234).uniform(-0.45,0.45,len(t))
 yield 'burst',np.where((t%0.5)<0.2,0.975*np.sin(2*np.pi*1000*t),0)
 for name in ['zh','en','en2','mix']:
  f=Path(sys.argv[3])/(name+'.wav')
  x=np.frombuffer(ffmpeg('-i pipe:0 -f s16le -ac 1 -ar 16000 pipe:1',f.read_bytes()),'<i2')/32768
  yield name,x
  yield name+'_quiet',x*.05
 yield '60s',np.tile(np.sin(2*np.pi*455*t)*0.3,20)
total=0
for name,x in data():
 raw=(x*32767).astype('<i2').tobytes()
 compressed=ffmpeg('-f s16le -ar 16000 -ac 1 -i pipe:0 -c:a sbc -msbc 1 -f sbc pipe:1',raw)
 assert len(compressed)%57==0
 if name=='sine':
  (Path(sys.argv[3])/'tone.msbc').write_bytes(compressed[:57*400])
 t0=time.perf_counter()
 a=reference(compressed)
 t1=time.perf_counter()
 b=native(compressed)
 t2=time.perf_counter()
 assert len(a)==len(b)==len(compressed)//57*240
 total+=len(compressed)//57
 y,z=[np.frombuffer(p,'<i2').astype(float) for p in (a,b)]
 diff=np.abs(y-z)
 print(name,len(a)//240,"maxerr",int(diff.max()),"rms",round(np.mean(diff**2)**.5,4),"different",np.count_nonzero(diff),"clip",*(np.sum(abs(p)>=32767) for p in (y,z)),"ff/native ms",round(1000*(t1-t0),2),round(1000*(t2-t1),2))
 if name=='silence':assert not z.any()
 assert a==b, name
 if (dll.parent/'MiVoice.exe').exists() and '--managed' in sys.argv:
  assert sp.check_output([dll.parent/'MiVoice.exe','--decode-test'],input=compressed)==b
print('frames',total,'samples',total*120)

