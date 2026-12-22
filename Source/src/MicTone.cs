using System;
using System.IO;
using System.Drawing;
using System.Windows.Forms;
using System.Threading;
using NAudio.CoreAudioApi;
using NAudio.Wave;
internal static class MicTone {
    internal static bool CueDrained(long now, long empty, int buffered) {
        return buffered == 0 && empty >= 0 && now - empty >= 135;
    }
    static string FileName=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"cue-volume.txt");
    public static int Volume(){
        int v;
        try{if(int.TryParse(File.ReadAllText(FileName),out v)&&v>=0&&v<=100)return v;}catch{}
        return 70;
    }
    static readonly string StyleFile=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"cue-style.txt");
    static bool UseCodex(){
        try{return File.ReadAllText(StyleFile).Trim()=="codex";}catch{return false;}
    }
    static string FindSounds(){
        foreach(var p in System.Diagnostics.Process.GetProcessesByName("Codex")){
            using(p)try{
                string dir=Path.GetDirectoryName(p.MainModule.FileName);
                foreach(var folder in new[]{Path.Combine(dir,"skydive"),Path.Combine(dir,"resources","skydive")}){
                    if(File.Exists(Path.Combine(folder,"startUpdated.wav")) && File.Exists(Path.Combine(folder,"endUpdated.wav")))return folder;
                }
            }catch{}
        }
        return null;
    }
    public static byte[] Samples(bool start,int volume,bool codex){
        if(codex)try{
            string folder=FindSounds();
            if(folder!=null)using(var wav=new WaveFileReader(Path.Combine(folder,start?"startUpdated.wav":"endUpdated.wav"))){
                var fmt=wav.WaveFormat;
                if(fmt.SampleRate==48000 && fmt.Channels==2 && fmt.BitsPerSample==16 &&
                   (fmt.Encoding==WaveFormatEncoding.Pcm||fmt.Encoding==WaveFormatEncoding.Extensible) &&
                   wav.Length>0 && wav.Length<=192000 && wav.Length%4==0){
                    var data=new byte[(int)wav.Length];
                    int offset=0;
                    while(offset<data.Length){
                        int n=wav.Read(data,offset,data.Length-offset);
                        if(n<=0)throw new EndOfStreamException();
                        offset+=n;
                    }
                    // The original end cue peaks early at ~220 Hz. Let the output
                    // resume after muting, then compensate without clipping.
                    int lead=start?0:48000*4*60/1000;
                    var output=new byte[data.Length+lead];
                    int peak=1;
                    for(int i=0;i<data.Length;i+=2)peak=Math.Max(peak,Math.Abs((int)BitConverter.ToInt16(data,i)));
                    double gain=Math.Min(start?1.0:1.18,32000.0/peak)*volume/100.0;
                    for(int i=0;i<data.Length;i+=2){
                        int v=(int)Math.Round(BitConverter.ToInt16(data,i)*gain);
                        output[lead+i]=(byte)v;output[lead+i+1]=(byte)(v>>8);
                    }
                    Status+=start?" codex":" codex-end+1.4";
                    return output;
                }
            }
        }catch{}
        Status+=" original";
        return Wave(start,volume);
    }
    public static void Edit(){
        System.Windows.Forms.Application.EnableVisualStyles();
        using(var f=new Form{Text="遥控器麦克风 · 提示音音量",StartPosition=FormStartPosition.CenterScreen,FormBorderStyle=FormBorderStyle.FixedDialog,MaximizeBox=false,MinimizeBox=false,ClientSize=new Size(418,254),Font=new Font("Microsoft YaHei UI",10),BackColor=Color.White}){
            var label=new Label{Bounds=new Rectangle(22,19,380,30)};
            var bar=new TrackBar{Bounds=new Rectangle(15,54,388,48),Minimum=0,Maximum=100,TickFrequency=10,LargeChange=10,Value=Volume()};
            Action update=()=>{label.Text="提示音音量     "+bar.Value+" %";};
            bar.ValueChanged+=(s,e)=>update();update();
            var style=new CheckBox{Text="使用本机 Codex 的开始和结束音效",Bounds=new Rectangle(22,99,382,34),Checked=UseCodex()};
            var note=new Label{Bounds=new Rectangle(22,140,390,45),Text="找不到音效时使用原提示音。系统静音时不播放。",ForeColor=Color.SlateGray};
            var preview=new Button{Text="试听两声",Bounds=new Rectangle(22,195,110,38)};
            var cancel=new Button{Text="取消",DialogResult=DialogResult.Cancel,Bounds=new Rectangle(195,195,94,38)};
            var save=new Button{Text="保存",Bounds=new Rectangle(299,195,94,38),BackColor=Color.RoyalBlue,ForeColor=Color.White,FlatStyle=FlatStyle.Flat};
            preview.Click+=(s,e)=>{
                Environment.SetEnvironmentVariable("MI_CUES","1");
                Play(true,bar.Value,style.Checked);Thread.Sleep(225);Play(false,bar.Value,style.Checked);
            };
            save.Click+=(s,e)=>{
                try{
                    File.WriteAllText(StyleFile,style.Checked?"codex":"original");File.WriteAllText(FileName,bar.Value.ToString());f.Close();
                }catch(Exception ex){MessageBox.Show(ex.Message);}
            };
            f.Controls.AddRange(new Control[]{label,bar,style,note,preview,cancel,save});f.CancelButton=cancel;f.ShowDialog();
        }
    }
    // Hold one endpoint and one shared-mode session across both cues.
    // Some HDMI sinks gate all-zero PCM. Keep the pre-roll below -72 dBFS.
    static byte[] Primer(int ms,int volume){
        var p=new byte[ms*192];
        var rnd=new Random(173);
        for(int i=0;i<p.Length;i+=4){
            int n=rnd.Next(-8,9)*volume/100;
            p[i]=p[i+2]=(byte)n;p[i+1]=p[i+3]=(byte)(n>>8);
        }
        return p;
    }
    public static int Pair(){
        try{
            int volume=Volume();
            if(volume==0)return 1;
            bool local=UseCodex();
            using(var e=new MMDeviceEnumerator())
            using(var d=e.GetDefaultAudioEndpoint(DataFlow.Render,Role.Multimedia))
            using(var player=new WasapiOut(d,AudioClientShareMode.Shared,false,40)){
                if(d.FriendlyName.IndexOf("VB-Audio",StringComparison.OrdinalIgnoreCase)>=0||d.AudioEndpointVolume.Mute)return 1;
                var buffer=new BufferedWaveProvider(new WaveFormat(48000,16,2)){ReadFully=true};
                player.Init(buffer);
                ProtectCue(d);
                buffer.AddSamples(Primer(210,volume),0,210*192);
                player.Play();
                var warm=System.Diagnostics.Stopwatch.StartNew();
                Status+=" fullCue=4 volume="+volume;
                byte[] first=Samples(true,volume,local),last=Samples(false,volume,local);
                foreach(bool start in new[]{true,false}){
                    if(Console.ReadLine()!=(start?"up":"down"))return 1;
                    using(var current=e.GetDefaultAudioEndpoint(DataFlow.Render,Role.Multimedia))
                        if(current.ID!=d.ID)return 1;
                    if(!start)for(int i=0;i<20 && d.AudioEndpointVolume.Mute;i++)Thread.Sleep(20);
                    if(!start)Thread.Sleep(180);
                    Status+=" warmMs="+warm.ElapsedMilliseconds;
                    if(d.AudioEndpointVolume.Mute||player.PlaybackState!=PlaybackState.Playing)return 1;
                    var data=start?first:last;
                    int sourcePeak=0;
                    for(int n=0;n<data.Length;n+=2)sourcePeak=Math.Max(sourcePeak,Math.Abs((int)BitConverter.ToInt16(data,n)));
                    Status+=" source="+sourcePeak+" master="+d.AudioEndpointVolume.MasterVolumeLevelScalar.ToString("F2");
                    int lead=start?Math.Max(55,290-(int)warm.ElapsedMilliseconds-buffer.BufferedBytes/192):320;
                    var pre=Primer(lead,volume);
                    buffer.AddSamples(pre,0,pre.Length);
                    buffer.AddSamples(data,0,data.Length);
                    var tail=Primer(135,volume);
                    buffer.AddSamples(tail,0,tail.Length);
                    var timer=System.Diagnostics.Stopwatch.StartNew();
                    float peak=0;
                    // Acknowledgement allows the parent to mute or exit.
                    // Do not acknowledge until the whole cue has drained.
                    long empty=-1;
                    while(timer.ElapsedMilliseconds<2200){
                        if(player.PlaybackState!=PlaybackState.Playing)return 1;
                        if(buffer.BufferedBytes==0&&empty<0)empty=timer.ElapsedMilliseconds;
                        if(CueDrained(timer.ElapsedMilliseconds,empty,buffer.BufferedBytes))break;
                        Thread.Sleep(10);
                        try{peak=Math.Max(peak,d.AudioMeterInformation.MasterPeakValue);}catch{}
                    }
                    if(!CueDrained(timer.ElapsedMilliseconds,empty,buffer.BufferedBytes))return 1;
                    Status+=" drainMs="+empty+" padMs="+lead;
                    Console.WriteLine(Status+(start?" up=":" down=")+peak.ToString("F3"));
                    Console.Out.Flush();Status="";
                }
            }
            return 0;
        }catch{return 1;}
    }
    internal sealed class Session {
        System.Diagnostics.Process proc;
        public void Prepare(){
            if(Environment.GetEnvironmentVariable("MI_CUES")!="1"||Volume()==0)return;
            try{
                proc=System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(
                    Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"MiVoice.exe"),"--cue-pair"){
                    UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true});
            }catch{}
        }
        public void Signal(bool start){
            if(proc==null){Isolated(start);return;}
            bool sent=false;
            try{
                if(!proc.HasExited){
                    proc.StandardInput.WriteLine(start?"up":"down");
                    proc.StandardInput.Flush();
                    var line=proc.StandardOutput.ReadLineAsync();
                    sent=true;
                    if(line.Wait(3150)&&line.Result!=null){
                        Status+=line.Result;
                        if(!start){proc.Dispose();proc=null;}
                        return;
                    }
                    sent=!proc.HasExited;
                }
            }catch{}
            Close();
            if(!sent)Isolated(start);
        }
        public void Close(){
            if(proc==null)return;
            try{proc.StandardInput.Close();if(!proc.WaitForExit(350))proc.Kill();}catch{}
            proc.Dispose();proc=null;
        }
    }
    public static bool Isolated(bool start){
        if(Environment.GetEnvironmentVariable("MI_CUES")!="1"){Status="off";return false;}
        try{
            var info=new System.Diagnostics.ProcessStartInfo(
                Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"MiVoice.exe"),start?"--cue-up":"--cue-down"){
                    UseShellExecute=false,CreateNoWindow=true,RedirectStandardOutput=true};
            using(var proc=System.Diagnostics.Process.Start(info)){
                if(!proc.WaitForExit(2200)){proc.Kill();Status+=" timeout";return false;}
                Status+=proc.StandardOutput.ReadToEnd().TrimEnd();
                return proc.ExitCode==0;
            }
        }catch(Exception ex){Status+=" "+ex.GetType().Name;return false;}
    }
    public static string Status="";
    public static byte[] Wave(bool start,int volume=70) {
        const int rate=48000, len=5040, lead=1920, tail=2400;
        using(var data=new MemoryStream())
        using(var w=new BinaryWriter(data)){
            for(int i=-lead;i<2*len+tail;i++){
                double f=((i<len)==start)?660:988;
                double t=(i%len)/(double)rate;
                double edge=Math.Min(1,Math.Min(i%len,len-1-i%len)/420.0);
                double env=(.5-.5*Math.Cos(Math.PI*edge))*Math.Exp(-t*8);
                short value=i<0||i>=2*len?(short)0:(short)(((start?160:190)*volume)*env*Math.Sin(2*Math.PI*f*t));
                w.Write(value);w.Write(value);
            }
            return data.ToArray();
        }
    }
    // Only the short-lived cue process opts out of Windows communications ducking.
    static void ProtectCue(MMDevice d){
        try{
            var sessions=d.AudioSessionManager.Sessions;
            int pid=System.Diagnostics.Process.GetCurrentProcess().Id;
            for(int i=0;i<sessions.Count;i++){
                using(var session=sessions[i]){
                    if(session.GetProcessID!=pid)continue;
                    var field=typeof(AudioSessionControl).GetField("audioSessionControlInterface2",
                        System.Reflection.BindingFlags.NonPublic|System.Reflection.BindingFlags.Instance);
                    var ctl=field.GetValue(session) as NAudio.CoreAudioApi.Interfaces.IAudioSessionControl2;
                    if(ctl!=null)Status+=" duckOptOut="+ctl.SetDuckingPreference(true);
                    return;
                }
            }
            Status+=" noSession";
        }catch(Exception ex){Status+=" duck="+ex.GetType().Name;}
    }
    public static bool Play(bool start,int volume=-1,bool? codex=null){
        if(volume<0)volume=Volume();
        if(volume==0){Status="zero";return false;}
        if(Environment.GetEnvironmentVariable("MI_CUES")!="1"){Status="off";return false;}
        try{
            using(var e=new MMDeviceEnumerator())
            using(var d=e.GetDefaultAudioEndpoint(DataFlow.Render,Role.Multimedia)){
                if(d.FriendlyName.IndexOf("VB-Audio",StringComparison.OrdinalIgnoreCase)>=0||d.AudioEndpointVolume.Mute){Status+=" muted";return false;}
                using(var bytes=new MemoryStream(Samples(start,volume,codex??UseCodex())))
                using(var src=new RawSourceWaveStream(bytes,new WaveFormat(48000,16,2)))
                using(var player=new WasapiOut(d,AudioClientShareMode.Shared,false,40)){
                    player.Init(src);
                    ProtectCue(d);
                    player.Play();
                    float peak=0;
                    for(int i=0;i<165 && player.PlaybackState==PlaybackState.Playing;i++){
                        Thread.Sleep(10);
                        try{peak=Math.Max(peak,d.AudioMeterInformation.MasterPeakValue);}catch{}
                    }
                    Status+=(start?" up=":" down=")+peak.ToString("F3");
                }
            }
            return true;
        }catch(Exception ex){Status+=" "+ex.GetType().Name+"-"+ex.HResult.ToString("X");return false;}
    }
}