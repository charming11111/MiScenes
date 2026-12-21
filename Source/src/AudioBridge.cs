using System;
using System.IO;
using System.Linq;
using System.Threading;
using System.Diagnostics;
using NAudio.Wave;
using NAudio.CoreAudioApi;

// Transport only. The foreground app adapter owns the dictation UI.
internal sealed class AudioBridge : IDisposable {
    readonly ManualResetEvent released,ready=new ManualResetEvent(false),done=new ManualResetEvent(false);
    readonly BufferedWaveProvider pcm=new BufferedWaveProvider(new WaveFormat(16000,16,1)){
        BufferDuration=TimeSpan.FromSeconds(5),ReadFully=true
    };
    readonly WaveOutEvent player=new WaveOutEvent{DesiredLatency=90,NumberOfBuffers=3};
    CaptureLease lease;
    int frames,bytes,peak,queuedAtRelease;
    bool diagnostic, cue;
    readonly MicTone.Session tones=new MicTone.Session();
    public void StartCue(){
        // The input is buffered independently. Do not add cue duration to the speech path.
        var playback=new Thread(Play){IsBackground=true};
        playback.Start();
        cue=true;tones.Signal(true);
        playback.Join();
    }
    long energy, firstPcm, switched, invoked, playing;
    readonly Stopwatch timing=Stopwatch.StartNew();
    long keyUp=-1,drained=-1,stopped=-1,downCue=-1;
    public void Stopped(){if(keyUp>=0)stopped=timing.ElapsedMilliseconds-keyUp;}
    int samples,clipped;
    readonly System.Collections.Generic.List<double> levels=new System.Collections.Generic.List<double>();
    static long Elapsed(){
        long start;
        return long.TryParse(Environment.GetEnvironmentVariable("MI_LAUNCH_MS"),out start)?DateTime.UtcNow.Ticks/10000-62135596800000L-start:0;
    }
    public void Invoked(){invoked=Elapsed();}
    void Measure(byte[] buf,int n){
        if(bytes==0)firstPcm=Elapsed();
        for(int i=0;i+1<n;i+=2){
            int x=Math.Abs((int)BitConverter.ToInt16(buf,i));
            peak=Math.Max(peak,x);
            if(x>=32760)clipped++;
            energy+=x*x;
            if(++samples==3200){
                levels.Add(10*Math.Log10(Math.Max(1,energy/3200.0)/1073741824.0));
                samples=0;energy=0;
            }
        }
    }
    string Stats(){
        var a=levels.ToArray();Array.Sort(a);
        return String.Format(System.Globalization.CultureInfo.InvariantCulture,
            " launchToPcmMs={0} switchMs={1} invokeMs={2} playMs={3} clipped={4} windows={5} p10dB={6:F1} p90dB={7:F1}",
            firstPcm,switched,invoked,playing,clipped,a.Length,a.Length>0?a[a.Length/10]:0,a.Length>0?a[a.Length*9/10]:0);
    }
    volatile bool bad;
    public volatile bool Manual;
    public AudioBridge(ManualResetEvent end){released=end;}
    static int Cable(bool input){
        int count=input?WaveIn.DeviceCount:WaveOut.DeviceCount;
        return Enumerable.Range(0,count).Single(i=>(input?WaveIn.GetCapabilities(i).ProductName:WaveOut.GetCapabilities(i).ProductName)
            .StartsWith(input?"CABLE Output (VB-Audio":"CABLE Input (VB-Audio",StringComparison.OrdinalIgnoreCase));
    }
    public static int CableStatus(){
        try{
            try{Cable(false);Cable(true);return 0;}catch{}
            using(var mm=new MMDeviceEnumerator()){
                var names=mm.EnumerateAudioEndPoints(DataFlow.All,DeviceState.All)
                    .Select(x=>{try{return x.FriendlyName??"";}catch{return "";}}).ToArray();
                return names.Any(x=>x.IndexOf("VB-Audio Virtual Cable",StringComparison.OrdinalIgnoreCase)>=0)?2:1;
            }
        }catch{return 3;}
    }
    public static void CheckCable(){
        try{
            string prefs=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"settings.json");
            if(File.Exists(prefs)&&System.Text.RegularExpressions.Regex.IsMatch(File.ReadAllText(prefs),"\"computer_mic\"\\s*:\\s*true"))return;
            bool owner;
            using(var gate=new Mutex(true,@"Local\MiScenes_VBCableCheck",out owner)){
                if(!owner||CableStatus()==0)return;
                Thread.Sleep(1800);
                int state=CableStatus();
                if(state==0)return;
                bool download=state==1;
                string msg=download?"未检测到 VB-CABLE。遥控器内置麦克风需要这张虚拟声卡。\n\n请下载 Windows 版，完整解压，以管理员身份运行 VBCABLE_Setup_x64.exe，点击 Install Driver。按提示重启后检查默认扬声器和麦克风。\n\n现在打开 VB-Audio 官网下载页吗？":"未能确认虚拟声卡可用。请检查 CABLE Input（双声道）和 CABLE Output 是否启用，保留原名称。刚安装驱动可先重启。\n\n打开声音设置吗？";
                msg+="\n\n选“否”继续使用按键。若只用电脑麦克风，可在软件设置中关闭遥控器麦克风。";
                if(System.Windows.Forms.MessageBox.Show(msg,"小米遥控器 · 麦克风设置",System.Windows.Forms.MessageBoxButtons.YesNo,System.Windows.Forms.MessageBoxIcon.Information)==System.Windows.Forms.DialogResult.Yes)
                    Process.Start(new ProcessStartInfo(download?"https://vb-audio.com/Cable/":"ms-settings:sound"){UseShellExecute=true});
            }
        }catch{}
    }
    volatile bool codecError;
    void Decode(){
        try{
            using(var decoder=new MiSbc())
            using(var src=Console.OpenStandardInput()){
                for(;;){
                    int first=src.ReadByte();
                    if(first==1){
                        keyUp=timing.ElapsedMilliseconds;
                        queuedAtRelease=pcm.BufferedBytes/32;
                        Manual=true;
                        break;
                    }
                    decoder.ReadFrame(src,first);
                    var buf=decoder.Pcm;
                    pcm.AddSamples(buf,0,buf.Length);
                    Measure(buf,buf.Length);
                    bytes+=buf.Length;
                    if(++frames==1)ready.Set();
                }
            }
        }catch(DllNotFoundException){codecError=bad=true;}
         catch(BadImageFormatException){codecError=bad=true;}
         catch(EntryPointNotFoundException){codecError=bad=true;}
         catch{bad=true;}
        finally{done.Set();ready.Set();released.Set();}
    }
    public int Open(bool route=true){
        try{
            if(route&&!diagnostic)tones.Prepare();
            new Thread(Decode){IsBackground=true}.Start();
            player.DeviceNumber=Cable(false);
            player.Init(pcm);
            string id;
            using(var e=new MMDeviceEnumerator()){
                using(var d=e.EnumerateAudioEndPoints(DataFlow.Capture,DeviceState.Active)
                        .Single(x=>x.FriendlyName.StartsWith("CABLE Output (VB-Audio",StringComparison.OrdinalIgnoreCase))){
                    id=d.ID;
                }
            }
            if(!ready.WaitOne(1900)||bad||bytes==0)return codecError?11:12;
            if(!route)return 0;
            lease=new CaptureLease();
            lease.Switch(id);switched=Elapsed();
            return 0;
        }catch(Exception ex){Console.Error.WriteLine(ex.GetType().Name+" "+ex.Message);return 11;}
    }
    public bool Cancelled {get{return bad;}}
    public void Play(){Thread.Sleep(65);try{player.Play();playing=Elapsed();}catch{bad=true;released.Set();}}
    public bool Drain(){
        if(!Manual||!done.WaitOne(1200)||bad||bytes==0)return false;
        var t=Stopwatch.StartNew();
        while(pcm.BufferedBytes>0&&t.ElapsedMilliseconds<5500)Thread.Sleep(15);
        // Account for the three queued 30 ms buffers plus the virtual cable.
        Thread.Sleep(155);
        if(keyUp>=0)drained=timing.ElapsedMilliseconds-keyUp;
        return pcm.BufferedBytes==0 && !bad;
    }
    public int Test(bool wait){
        diagnostic=true;
        int result=Open(wait);
        if(result!=0)return result;
        if(wait)Thread.Sleep(10000);
        int received=0, voiced=0;
        using(var reader=new WaveInEvent{DeviceNumber=Cable(true),WaveFormat=new WaveFormat(16000,16,1),BufferMilliseconds=40}){
            reader.DataAvailable+=(s,e)=>{
                int high=0;
                for(int i=0;i+1<e.BytesRecorded;i+=2)high=Math.Max(high,Math.Abs((int)BitConverter.ToInt16(e.Buffer,i)));
                if(high>100)voiced+=e.BytesRecorded;
                received=Math.Max(received,high);
            };
            reader.StartRecording();
            Play();
            bool good=released.WaitOne(65000)&&Drain();
            reader.StopRecording();
            Console.WriteLine("frames={0} pcm={1} peak={2} cable={3} voicedMs={4}",frames,bytes,peak,received,voiced/32);
            return good&&received>100&&bytes==frames*240&&voiced>=bytes*0.95?0:12;
        }
    }
    public void Dispose(){
        try{player.Dispose();}catch{}
        if(lease!=null)lease.Dispose();
        if(cue){Thread.Sleep(30);if(keyUp>=0)downCue=timing.ElapsedMilliseconds-keyUp;tones.Signal(false);}
        tones.Close();
        try{
            string dir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"MiScenes");
            Directory.CreateDirectory(dir);
            string report=String.Format("{0:s} codec=libsbc frames={1} pcm={2} peak={3} released={4} error={5} switched={6} restoreError={7}",DateTime.Now,frames,bytes,peak,Manual,bad,lease!=null,CaptureLease.Failed)+Stats()+" queuedMs="+queuedAtRelease+" drainMs="+drained+" stopMs="+stopped+" endSignalMs="+downCue+" cues="+MicTone.Status;
            File.WriteAllText(Path.Combine(dir,diagnostic?"test-status.txt":"bridge-status.txt"),report);
            if(!diagnostic && cue){
                var path=Path.Combine(dir,"cue-history.txt");
                string[] old=File.Exists(path)?File.ReadAllLines(path):new string[0];
                File.WriteAllLines(path,old.Skip(Math.Max(0,old.Length-11)).Concat(new[]{DateTime.Now.ToString("s")+" "+MicTone.Status}));
            }
        }catch{}
    }
}
