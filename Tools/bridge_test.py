import subprocess as sp,time,sys,re
from pathlib import Path
app=Path(sys.argv[1]).resolve()
voice=app/'MiVoice.exe'
fixture=Path(__file__).with_name('tone.msbc')
def state():return sp.check_output([voice,'--defaults'])
before=state()
sound=fixture.read_bytes()*19
assert len(sound)==7600*57
def case(n,mode,pace=False):
 p=sp.Popen([voice,'--guard-test' if mode=='kill' else '--bridge-test'],stdin=sp.PIPE,stdout=sp.PIPE,stderr=sp.DEVNULL,bufsize=0)
 t=time.monotonic()
 try:
  for i in range(n):
   if pace:time.sleep(max(0,t+i*.0075-time.monotonic()))
   p.stdin.write(sound[i*57:i*57+57])
  if mode=='bad':p.stdin.write(b'\xad\x00')
  if mode in ['ok','kill']:p.stdin.write(b'\x01')
  p.stdin.close()
  if mode=='kill':
   time.sleep(.6)
   assert state()!=before
   p.terminate()
  status=p.wait(10)
 finally:
  if p.poll() is None:p.terminate()
 time.sleep(.5 if mode=='kill' else .07)
 result=p.stdout.read().decode(errors="replace").strip()
 print(n,mode,status,result,'restored',state()==before,flush=True)
 assert state()==before
 if mode=='ok':assert status==0 and ('frames=%d pcm=%d '%(n,n*240)) in result
 elif mode!='kill':assert status==12
case(7600,'ok',True)
for n in [18,30,80,133,200,340]:case(n,'ok')
case(0,'bad')
case(150,'bad')
case(80,'disconnect')
case(150,'kill')
case(150,'ok')
