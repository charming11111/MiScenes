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
    Thread cueWorker;
    public void BeforeDictation(bool overlap=false){
        if(Environment.GetEnvironmentVariable("MI_CUES")!="1"||MicTone.Volume()==0)return;
        cue=true;cueRequest=Elapsed();
        cueWorker=new Thread(()=>tones.Signal(true)){IsBackground=true};
        cueWorker.Start();
        // The remote is already streaming to PCM memory. Keep the loud attack outside the communications session.
        if(!overlap)cueWorker.Join(815);
    }
    public void StartCue(){
        if(cueWorker!=null){
            Play();
            cueWorker.Join();
            return;
        }
        // The input is buffered independently. Do not add cue duration to the speech path.
        var playback=new Thread(Play){IsBackground=true};
        playback.Start();
        cue=true;cueRequest=Elapsed();tones.Signal(true);
        playback.Join();
    }
    long cueRequest=-1;
    long energy, firstPcm, switched, invoked, playing;
    readonly Stopwatch timing=Stopwatch.StartNew();
    long keyUp=-1,drained=-1,stopped=-1,downCue=-1;
    public void Stopped(){if(keyUp>=0)stopped=timing.ElapsedMilliseconds-keyUp;}
    int samples,clipped;
    // Fixed 0.1 dB bins keep diagnostic work bounded even for long recordings.
    readonly int[] levels=new int[911];
    int windows;
    double Percentile(int rank){
        if(windows==0)return 0;
        for(int i=0;i<levels.Length;i++){
            rank-=levels[i];if(rank<0)return (i-910)/10.0;
        }
        return 0;
    }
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
                levels[910+(int)Math.Round(100*Math.Log10(Math.Max(1,energy/3200.0)/1073741824.0))]++;
                windows++;
                samples=0;energy=0;
            }
        }
    }
    string Stats(){

        return String.Format(System.Globalization.CultureInfo.InvariantCulture,
            " launchToPcmMs={0} switchMs={1} invokeMs={2} playMs={3} clipped={4} windows={5} p10dB={6:F1} p90dB={7:F1}",
            firstPcm,switched,invoked,playing,clipped,windows,Percentile(windows/10),Percentile(windows*9/10));
    }
    volatile bool bad;
    public volatile bool Manual;
    public AudioBridge(ManualResetEvent end){released=end;}
    static readonly string PairFile=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"mic-cable.txt");
    public static readonly string[] Pairs={"CABLE","CABLE-A","CABLE-B","CABLE-C","CABLE-D"};
    public static string Pair(){
        if(!File.Exists(PairFile))return "CABLE";
        var name=File.ReadAllText(PairFile).Trim();
        if(!Pairs.Contains(name))throw new InvalidDataException();
        return name;
    }
    public static void SavePair(string name){
        if(!Pairs.Contains(name))throw new InvalidDataException();
        if(name!="CABLE"){Cable(false,name);Cable(true,name);}
        var tmp=PairFile+Guid.NewGuid()+".tmp";
        File.WriteAllText(tmp,name);
        if(File.Exists(PairFile))File.Replace(tmp,PairFile,null);else File.Move(tmp,PairFile);
    }
    public static bool Available(string pair){
        try{Cable(true,pair);Cable(false,pair);return true;}catch{return false;}
    }
    public static bool SignalTest(string pair){
        if(!Pairs.Contains(pair))return false;
        using(var lease=new CaptureLease())
        using(var input=new WaveInEvent{DeviceNumber=Cable(true,pair),WaveFormat=new WaveFormat(16000,16,1),BufferMilliseconds=40})
        using(var output=new WaveOutEvent{DeviceNumber=Cable(false,pair),DesiredLatency=80}){
            byte[] data=new byte[16000];int matches=0;
            for(int i=0;i<8000;i++){
                short x=(short)(2400*Math.Sin(2*Math.PI*800*i/16000.0));
                data[2*i]=(byte)x;data[2*i+1]=(byte)(x>>8);
            }
            input.DataAvailable+=(s,e)=>{
                double si=0,co=0;
                for(int i=0;i<e.BytesRecorded/2;i++){
                    double x=BitConverter.ToInt16(e.Buffer,2*i);
                    si+=x*Math.Sin(Math.PI*i/10);co+=x*Math.Cos(Math.PI*i/10);
                }
                if(Math.Sqrt(si*si+co*co)>e.BytesRecorded*40)Interlocked.Increment(ref matches);
            };
            using(var source=new RawSourceWaveStream(new MemoryStream(data),input.WaveFormat)){
                output.Init(source);input.StartRecording();Thread.Sleep(90);output.Play();
                Thread.Sleep(720);input.StopRecording();
                return matches>=4;
            }
        }
    }
    public static bool HasCable(bool input){try{Cable(input);return true;}catch{return false;}}
    static int Cable(bool input,string pair=null){
        pair=pair??Pair();
        int count=input?WaveIn.DeviceCount:WaveOut.DeviceCount;
        return Enumerable.Range(0,count).Single(i=>(input?WaveIn.GetCapabilities(i).ProductName:WaveOut.GetCapabilities(i).ProductName)
            .StartsWith(pair+(input?" Output (VB-Audio":" Input (VB-Audio"),StringComparison.OrdinalIgnoreCase));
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
    public int Open(bool route=true,bool fixedInput=false){
        try{
            if(route&&!diagnostic&&!fixedInput)tones.Prepare();
            new Thread(Decode){IsBackground=true}.Start();
            var pair=Pair();player.DeviceNumber=Cable(false,pair);
            player.Init(pcm);
            string id;
            using(var e=new MMDeviceEnumerator()){
                using(var d=e.EnumerateAudioEndPoints(DataFlow.Capture,DeviceState.Active)
                        .Single(x=>x.FriendlyName.StartsWith(pair+" Output (VB-Audio",StringComparison.OrdinalIgnoreCase))){
                    id=d.ID;
                }
            }
            if(!ready.WaitOne(1900)||bad||bytes==0)return codecError?11:12;
            if(!route)return 0;
            lease=new CaptureLease();
            if(!fixedInput){lease.Switch(id);switched=Elapsed();}else lease.Watch();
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
    static bool RealSession(){
        return File.Exists(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"MiScenes","capture.pending"));
    }
    public int Test(bool wait){
        if(!wait&&RealSession())return 18;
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
            if(!wait&&RealSession())return 18;
            reader.StartRecording();
            Play();
            var watch=Stopwatch.StartNew();
            while(!released.WaitOne(15)&&watch.ElapsedMilliseconds<65000)if(!wait&&RealSession())return 18;
            while(!wait&&pcm.BufferedBytes>0&&watch.ElapsedMilliseconds<66000){
                if(RealSession()){player.Stop();return 18;}
                Thread.Sleep(10);
            }
            bool good=released.WaitOne(0)&&Drain();
            reader.StopRecording();
            Console.WriteLine("frames={0} pcm={1} peak={2} cable={3} voicedMs={4}",frames,bytes,peak,received,voiced/32);
            return good&&received>100&&bytes==frames*240&&voiced>=bytes*0.95?0:12;
        }
    }
    public void Dispose(){
        if(cueWorker!=null)cueWorker.Join();
        try{player.Dispose();}catch{}
        if(lease!=null)lease.Dispose();
        if(cue){Thread.Sleep(30);if(keyUp>=0)downCue=timing.ElapsedMilliseconds-keyUp;tones.Signal(false);}
        tones.Close();
        try{
            string dir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"MiScenes");
            Directory.CreateDirectory(dir);
            string report=String.Format("{0:s} codec=libsbc frames={1} pcm={2} peak={3} released={4} error={5} switched={6} restoreError={7}",DateTime.Now,frames,bytes,peak,Manual,bad,switched>0,CaptureLease.Failed)+Stats()+" cueRequestMs="+cueRequest+" queuedMs="+queuedAtRelease+" drainMs="+drained+" stopMs="+stopped+" endSignalMs="+downCue+" cues="+MicTone.Status;
            File.WriteAllText(Path.Combine(dir,diagnostic?"test-status.txt":"bridge-status.txt"),report);
            if(!diagnostic && cue){
                var path=Path.Combine(dir,"cue-history.txt");
                string[] old=File.Exists(path)?File.ReadAllLines(path):new string[0];
                File.WriteAllLines(path,old.Skip(Math.Max(0,old.Length-11)).Concat(new[]{DateTime.Now.ToString("s")+" "+MicTone.Status}));
            }
        }catch{}
    }
}
