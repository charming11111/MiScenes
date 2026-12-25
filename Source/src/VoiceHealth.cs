using System;
using System.IO;
using System.Linq;
using System.Drawing;
using System.Windows.Forms;
using System.Diagnostics;
using System.Threading;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;
using NAudio.Wave;
using NAudio.CoreAudioApi;

internal static class VoiceHealth {
    internal const string TestTitle="MiScenes · 5 秒收音测试";
    static string dir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"MiScenes");
    static string Read(string name){
        try{return File.ReadAllText(Path.Combine(dir,name+".txt"));}catch{return "";}
    }
    static string Value(string report,string key){
        var m=Regex.Match(report,@"(?:^|\s)"+key+@"=([\d.-]+|True|False)(?:\s|$)");
        return m.Success?m.Groups[1].Value:"—";
    }
    internal static bool Virtual(string name){
        return name.StartsWith("CABLE ",StringComparison.OrdinalIgnoreCase)||name.IndexOf("VB-Audio",StringComparison.OrdinalIgnoreCase)>=0;
    }
    public static string Report(){
        string s=Read("bridge-status"),t=Read("transport-status");
        Func<string,string> a=k=>Value(s,k),b=k=>Value(t,k);
        var lines=new System.Collections.Generic.List<string>();
        string state=Environment.GetEnvironmentVariable("MI_DIRECT");
        string model=null;
        try{var id=File.ReadAllText(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"remote.json")).ToUpperInvariant();foreach(var rev in new[]{"0004","00A4"})if(id.Contains("VID&012717_PID&32B8_REV&"+rev+"_"))model=rev;}catch{}
        lines.Add("设备与音频路径");
        lines.Add("型号标识    "+(model!=null?"匹配 2717 / 32B8 / "+model:"未匹配，请检查设备绑定")+"     蓝牙与 Quarbor    "+(state=="1"?"打开时直连":"未确认直连"));
        lines.Add("遥控器按键    "+(Environment.GetEnvironmentVariable("MI_KEYS")=="1"?"本次运行已收到按键":"待检测，请在主界面使用按键检测"));
        try{using(var d=new MiSbc())lines.Add("mSBC 解码器    正常");}catch{lines.Add("解码器异常，请修复安装");}
        string pair="不可用";try{pair=AudioBridge.Pair();}catch{}
        lines.Add("播放 "+pair+" Input    "+(AudioBridge.HasCable(false)?"正常":"不可用")+"     录制 "+pair+" Output    "+(AudioBridge.HasCable(true)?"正常":"不可用")+"     16ch 可禁用");
        try{
            using(var mm=new MMDeviceEnumerator())
            using(var speaker=mm.GetDefaultAudioEndpoint(DataFlow.Render,Role.Multimedia))
                lines.Add("默认播放    "+(Virtual(speaker.FriendlyName)?"虚拟设备，请改用扬声器":speaker.AudioEndpointVolume.Mute?"已静音":"可用"));
        }catch{lines.Add("默认播放    不可用");}
        lines.Add("输入恢复    "+(File.Exists(Path.Combine(dir,"capture.pending"))?"使用中或待恢复":a("restoreError")=="True"?"上次恢复异常":"无待恢复输入"));
        lines.Add("");lines.Add("最近一次传输     指标独立更新，序号中断次数不等于丢帧数");
        lines.Add("按下至启动 "+b("commandMs")+" ms    至首帧 "+b("firstFrameMs")+" ms    收到 "+b("frames")+" 帧    序号中断 "+b("sequenceBreaks")+" 次");
        lines.Add("");lines.Add("最近一次音频桥接     "+(s.Length>=19?s.Substring(0,19).Replace('T',' '):"暂无数据"));
        lines.Add("启动至首段音频 "+a("launchToPcmMs")+" ms    调用听写 "+a("invokeMs")+" ms    开始音请求 "+a("cueRequestMs")+" ms");
        lines.Add("松开至排空 "+a("drainMs")+" ms    停止听写 "+a("stopMs")+" ms    结束音请求 "+a("endSignalMs")+" ms");
        lines.Add("峰值 "+a("peak")+" / 32768    削波采样 "+a("clipped")+"    音量范围 P10–P90   "+a("p10dB")+" 到 "+a("p90dB")+" dBFS");
        lines.Add("听写诊断    "+LocalVoice.Last());
        return String.Join(Environment.NewLine,lines);
    }
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    public static int Sample(IntPtr h){
        var watch=Stopwatch.StartNew();
        var data=new byte[160080];int bytes=0,peak=0,clips=0;long first=0;
        using(var decoder=new MiSbc())
        using(var input=Console.OpenStandardInput()){
            while(bytes<160000&&watch.ElapsedMilliseconds<6000){
                int b=input.ReadByte();if(b==1)break;
                if(b<0||GetForegroundWindow()!=h)return 12;
                decoder.ReadFrame(input,b);
                if(bytes==0)first=watch.ElapsedMilliseconds;
                var pcm=decoder.Pcm;
                for(int i=0;i<pcm.Length;i+=2){
                    int x=Math.Abs((int)BitConverter.ToInt16(pcm,i));
                    peak=Math.Max(peak,x);if(x>=32760)clips++;
                }
                Buffer.BlockCopy(pcm,0,data,bytes,pcm.Length);bytes+=pcm.Length;
            }
        }
        if(bytes==0||GetForegroundWindow()!=h)return 12;
        bytes=Math.Min(bytes,160000);
        var ui=new Thread(()=>{
            Application.EnableVisualStyles();
            using(var f=new Form{Text="MiScenes · 收音结果",ClientSize=new Size(604,285),StartPosition=FormStartPosition.CenterScreen,Font=new Font("Microsoft YaHei UI",10),BackColor=Color.White,MaximizeBox=false,FormBorderStyle=FormBorderStyle.FixedDialog})
            using(var mem=new MemoryStream(data,0,bytes,false))
            using(var wav=new RawSourceWaveStream(mem,new WaveFormat(16000,16,1))){
                var graph=new Panel{Bounds=new Rectangle(22,64,560,108),BackColor=Color.FromArgb(242,245,254)};
                graph.Paint+=(s,e)=>{
                    using(var pen=new Pen(Color.RoyalBlue)){
                        for(int x=0;x<graph.Width;x++){
                            int v=0;
                            for(int i=x*(bytes/2)/graph.Width;i<(x+1)*(bytes/2)/graph.Width;i++)
                                v=Math.Max(v,Math.Abs((int)BitConverter.ToInt16(data,2*i)));
                            int y=Math.Max(1,v*52/32768);
                            e.Graphics.DrawLine(pen,x,54-y,x,54+y);
                        }
                    }
                };
                var play=new Button{Text="本机回放",Bounds=new Rectangle(350,222,110,40)};
                var close=new Button{Text="关闭",Bounds=new Rectangle(472,222,110,40),DialogResult=DialogResult.OK};
                WasapiOut output=null;
                play.Click+=(s,e)=>{
                    try{
                        if(output!=null){output.Dispose();output=null;}
                        using(var mm=new MMDeviceEnumerator()){
                            var d=mm.GetDefaultAudioEndpoint(DataFlow.Render,Role.Multimedia);
                            if(Virtual(d.FriendlyName))throw new Exception("请先选择物理扬声器。");
                            output=new WasapiOut(d,AudioClientShareMode.Shared,true,100);
                            wav.Position=0;output.Init(wav);output.Play();
                        }
                    }catch(Exception ex){MessageBox.Show(f,ex.Message);}
                };
                f.Controls.AddRange(new Control[]{graph,play,close,
                    new Label{Bounds=new Rectangle(22,20,570,38),Text=String.Format("{0:F2} 秒    峰值 {1:P0}    削波 {2} 个采样    解码首帧 {3} ms",bytes/32000.0,peak/32768.0,clips,first)},
                    new Label{Bounds=new Rectangle(22,181,570,32),Text=(clips>0?"有削波，试着离话筒远一点。":peak<1000?"声音偏小，请靠近话筒。":"可回放核对首尾和清晰度。")+"关闭后清除样本。"}});
                f.CancelButton=close;
                try{f.ShowDialog();}finally{if(output!=null)output.Dispose();Array.Clear(data,0,data.Length);}
            }
        });
        ui.SetApartmentState(ApartmentState.STA);ui.Start();ui.Join();return 14;
    }
}
