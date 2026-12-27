using System;
using System.IO;
using System.Linq;
using System.Drawing;
using System.Diagnostics;
using System.Windows.Forms;
using System.Collections.Generic;

internal static partial class MicApps {
    static readonly string file=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"mic-apps.txt");
    static Dictionary<string,VoiceRoute> Load(){
        var items=new Dictionary<string,VoiceRoute>(StringComparer.OrdinalIgnoreCase);
        foreach(var s in File.Exists(file)?File.ReadAllLines(file):new[]{"codex.exe","chatgpt.exe"}){
            var r=VoiceRoute.Parse(s);
            if(r!=null&&r.Exe.EndsWith(".exe"))items[r.Exe]=r;
        }
        return items;
    }
    public static VoiceRoute Get(string exe){
        VoiceRoute r;return Load().TryGetValue(exe,out r)?r:null;
    }
    public static bool Allows(string exe){return Get(exe)!=null;}
    static Label LabelAt(Control p,string text,int x,int y,int w,int h){
        var l=new Label{Text=text,Bounds=new Rectangle(x,y,w,h),ForeColor=Color.FromArgb(47,59,86),TextAlign=ContentAlignment.MiddleLeft};
        p.Controls.Add(l);return l;
    }
    static Button ButtonAt(Control p,string text,int x,int y,int w,bool main=false){
        var b=new Button{Text=text,Bounds=new Rectangle(x,y,w,38),BackColor=main?Color.RoyalBlue:Color.FromArgb(235,240,255),ForeColor=main?Color.White:Color.RoyalBlue,FlatStyle=FlatStyle.Flat};
        b.FlatAppearance.BorderSize=0;p.Controls.Add(b);return b;
    }
    static ComboBox Combo(Control p,int x,int y,int w,string[] items){
        var b=new ComboBox{Bounds=new Rectangle(x,y,w,35),DropDownStyle=ComboBoxStyle.DropDownList};
        b.Items.AddRange(items);p.Controls.Add(b);return b;
    }
    public static int Edit(){
        Application.EnableVisualStyles();
        Dictionary<string,VoiceRoute> routes;
        try{routes=Load();}catch{MessageBox.Show("无法读取语音应用配置，请检查文件权限。");return 1;}
        using(var f=new Form{Text="MiScenes · 语音中心",StartPosition=FormStartPosition.CenterScreen,
            Font=new Font("Microsoft YaHei UI",10),ClientSize=new Size(798,568),BackColor=Color.FromArgb(243,246,252),
            FormBorderStyle=FormBorderStyle.FixedDialog,MaximizeBox=false,MinimizeBox=false}){
            f.AutoScaleMode=AutoScaleMode.Dpi;f.AutoScaleDimensions=new SizeF(96,96);
            var title=LabelAt(f,"语音中心",22,9,160,46);
            title.Font=new Font(f.Font.FontFamily,16,FontStyle.Bold);
            LabelAt(f,Environment.GetEnvironmentVariable("MI_MIC_OFF")=="1"?"遥控器麦克风总开关已关闭，请先在主设置中开启。":"仅当前台应用获得授权时接通 · 默认保留听写草稿",186,10,590,43);
            var tabs=new TabControl{Bounds=new Rectangle(18,65,762,484)};
            var app=new TabPage("  应用与听写  "){BackColor=Color.White};
            var diag=new TabPage("  设备诊断与收音  "){BackColor=Color.White};
            tabs.TabPages.Add(app);tabs.TabPages.Add(diag);VoicePrivacy.AddPage(tabs);f.Controls.Add(tabs);
            LabelAt(app,"选择应用",18,8,210,30);
            var list=new ListBox{Bounds=new Rectangle(18,45,218,315),IntegralHeight=false,BorderStyle=BorderStyle.FixedSingle};
            app.Controls.Add(list);
            Action<string> add=n=>{
                n=n.ToLowerInvariant();
                if(n!="mivoice.exe"&&n!="miscenes.exe"&&n.EndsWith(".exe")&&!list.Items.Contains(n))list.Items.Add(n);
            };
            foreach(string n in new[]{"codex.exe","chatgpt.exe","doubao.exe","workbuddy.exe","weixin.exe","wechat.exe","notepad.exe"}.Concat(routes.Keys))add(n);
            foreach(var p in Process.GetProcesses())using(p){try{if(p.MainWindowHandle!=IntPtr.Zero)add(p.ProcessName+".exe");}catch{}}
            var browse=ButtonAt(app,"＋ 从文件添加应用",18,379,218);
            browse.Click+=(s,e)=>{using(var dlg=new OpenFileDialog{Filter="应用程序|*.exe"})if(dlg.ShowDialog(f)==DialogResult.OK){
                string n=Path.GetFileName(dlg.FileName).ToLowerInvariant();add(n);if(list.Items.Contains(n))list.SelectedItem=n;
            }};
            LabelAt(app,"按住话筒时",260,8,450,30);
            var mode=Combo(app,260,43,466,new[]{"电脑默认输入 · 不接管","仅接通遥控器 · 手动开始录音","应用原生听写","外部输入法 · 按住型快捷键"});
            var route=Combo(app,260,88,466,new[]{"自动 · 临时切换系统输入并恢复","固定 · 已在目标程序指定 CABLE Output"});
            var provider=Combo(app,260,136,206,VoiceRoute.Providers);
            var record=ButtonAt(app,"录入",474,131,252);
            var sync=ButtonAt(app,"读取快捷键",260,177,157);
            var launch=ButtonAt(app,"选择自动启动程序",425,177,196);
            var clear=ButtonAt(app,"取消启动",630,177,96);
            var hint=LabelAt(app,"",260,215,466,47);
            var state=LabelAt(app,"",260,258,466,44);
            LabelAt(app,"仅按进程名匹配。自动切换可能影响其他录音软件。\\n外部输入法可能联网，请先确认其隐私与发送设置。".Replace("\\n","\n"),260,303,475,63);
            var save=ButtonAt(app,"保存设置",596,379,130,true);
            var cancel=ButtonAt(app,"取消",476,379,110);
            cancel.Click+=(s,e)=>f.Close();
            string exe="",keys="",path="",version="";bool loading=false,capturing=false;
            string[] modes={"off","bridge","native","keys"};
            Action update=()=>{
                if(loading||exe=="")return;
                int i=mode.SelectedIndex;
                provider.Enabled=record.Enabled=i==3;sync.Enabled=launch.Enabled=clear.Enabled=i==3;route.Enabled=i!=0;
                record.Text=VoiceRoute.Caption(keys);
                hint.Text=i==0?"沿用原有按键。Codex 使用电脑默认麦克风。":
                    i==1?"按住时只接通音频。请在应用内手动开始和停止录音。":
                    i==2?(VoiceRoute.Codex(exe)?"按住听写，松开保留草稿。核对后短按话筒发送。":
                        VoiceRoute.Native(exe)?"实验适配。仅在可编辑输入框和明确的听写按钮下启动。请先验证该版本的停止行为。":"此应用暂未适配原生听写。微信请选输入法，避免直接发送语音。"):
                    "先在输入法设置按住说话，关闭自动发送。录入相同组合键、功能键或右 Alt。先在记事本空白处测试。";
                state.Text=i==3?VoiceRoute.Status(provider.SelectedIndex):"";
                if(state.Text.StartsWith("未检测到"))state.Text="未检测到 · 若已安装，选择自定义快捷键";
                if(i==0){routes.Remove(exe);return;}
                var r=new VoiceRoute(exe){Mode=modes[i],Fixed=route.SelectedIndex==1,Provider=i==3?provider.Text:"",KeysText=i==3?keys:"",Launch=i==3?path:"",Version=i==3?version:""};
                routes[exe]=r;
                if(i==3&&path!="")state.Text=Path.GetFileName(path)+" · "+version+(Providers.Version(path)==version?" · 按住时自动启动":" · 版本有变化，请重新选择");
                if(i==3&&keys!=""&&routes.Values.Any(x=>x.Mode=="keys"&&x.Exe!=exe&&x.KeysText==keys&&x.Provider!=r.Provider))
                    state.Text="快捷键冲突 · 不同语音程序使用了同一组合键";
            };
            list.SelectedIndexChanged+=(s,e)=>{
                if(list.SelectedItem==null)return;
                loading=true;exe=list.SelectedItem.ToString();VoiceRoute r;
                if(!routes.TryGetValue(exe,out r))r=new VoiceRoute(exe){Mode="off"};
                mode.SelectedIndex=Math.Max(0,Array.IndexOf(modes,r.Mode));route.SelectedIndex=r.Fixed?1:0;
                provider.SelectedIndex=Math.Max(0,Array.IndexOf(VoiceRoute.Providers,r.Provider));
                path=r.Launch;version=r.Version;keys=r.KeysText;record.Text=VoiceRoute.Caption(keys);loading=false;update();
            };
            mode.SelectedIndexChanged+=(s,e)=>{if(!loading&&mode.SelectedIndex==3&&keys=="")keys=Providers.Read(provider.SelectedIndex,Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData));update();};route.SelectedIndexChanged+=(s,e)=>update();
            sync.Click+=(s,e)=>{
                string read=Providers.Read(provider.SelectedIndex,Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData));
                if(read==""){state.Text=provider.SelectedIndex==1?"请打开微信输入法的语音设置页，或手动录入":"未识别到支持的配置，保留原快捷键";return;}
                keys=read;update();
            };
            launch.Click+=(s,e)=>{
                using(var picker=new AppPicker(path,false)){
                    if(picker.ShowDialog(f)!=DialogResult.OK)return;
                    if(!Providers.Local(picker.SelectedPath)){state.Text="请选择本机语音输入程序 EXE";return;}
                    path=picker.SelectedPath;version=Providers.Version(path);update();
                }
            };
            clear.Click+=(s,e)=>{path=version="";update();};
            provider.SelectedIndexChanged+=(s,e)=>{
                if(!loading){
                    path=version="";
                    var saved=routes.Values.FirstOrDefault(x=>x.Mode=="keys"&&x.Provider==provider.Text&&!String.IsNullOrEmpty(x.KeysText));
                    keys=saved==null?Providers.Read(provider.SelectedIndex,Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData)):saved.KeysText;
                }
                update();
            };
            record.Click+=(s,e)=>{capturing=true;record.Text="请按快捷键 · Esc 取消";};
            record.Leave+=(s,e)=>{capturing=false;record.Text=VoiceRoute.Caption(keys);};
            f.KeyPreview=true;
            f.KeyDown+=(s,e)=>{
                if(!capturing)return;
                e.SuppressKeyPress=true;e.Handled=true;
                if(e.KeyCode==Keys.Escape){capturing=false;update();return;}
                if(e.KeyCode==Keys.Menu||e.KeyCode==Keys.ShiftKey||e.KeyCode==Keys.ControlKey)return;
                string value=(e.Control?"17+":"")+(e.Shift?"16+":"")+(e.Alt?"18+":"")+e.KeyValue;
                if(VoiceRoute.Chord(value)==null){record.Text="不支持该组合，请重试";return;}
                keys=value;capturing=false;update();
            };
            f.KeyUp+=(s,e)=>{
                if(capturing&&e.KeyCode==Keys.Menu){keys="165";capturing=false;update();state.Text="已设为右 Alt · 请核对输入法快捷键";}
            };
            list.SelectedIndex=0;
            save.Click+=(s,e)=>{
                try{
                    foreach(var r in routes.Values){
                        if((r.Mode=="native"&&!VoiceRoute.Native(r.Exe))||
                            (r.Mode=="keys"&&(VoiceRoute.Chord(r.KeysText)==null||routes.Values.Any(x=>x.Mode=="keys"&&x.Provider!=r.Provider&&x.KeysText==r.KeysText)))){
                            MessageBox.Show(f,"请检查听写方式或快捷键冲突 · "+r.Exe);return;
                        }
                    }
                    string tmp=file+"."+Guid.NewGuid()+".tmp";
                    File.WriteAllLines(tmp,routes.Values.Select(x=>x.Line()),new System.Text.UTF8Encoding(false));
                    if(File.Exists(file))File.Replace(tmp,file,null);else File.Move(tmp,file);
                    f.Close();
                }catch(Exception ex){MessageBox.Show(f,ex.Message);}
            };
            var cables=new TabPage("  虚拟声卡  "){BackColor=Color.White};
            tabs.TabPages.Add(cables);PlusTab(tabs);
            LabelAt(cables,"选择虚拟音频通道",24,16,690,35);
            var choices=AudioBridge.Pairs.Where(x=>x=="CABLE"||AudioBridge.Available(x)).ToArray();
            var device=Combo(cables,24,60,690,choices.Select(x=>x+" Input    →    "+x+" Output"+(x=="CABLE"?"   ·   推荐":"")).ToArray());
            string current="";try{current=AudioBridge.Pair();}catch{}
            device.SelectedIndex=Array.IndexOf(choices,current);
            LabelAt(cables,"程序向播放端 Input 写入声音。录音应用从对应的 Output 接收声音。\n只列出支持的 VB-Audio 虚拟通道。无需启用 16ch。",24,104,690,70);
            var result=LabelAt(cables,"当前通道    "+current+"    ·    更改前请结束所有录音。",24,182,690,60);
            LabelAt(cables,"通道检测会发送半秒合成音，不使用麦克风。正在读取虚拟声卡的其他应用也可能收到测试音。",24,240,686,55);
            ButtonAt(cables,"检测所选通道",24,318,166).Click+=(s,e)=>{
                if(device.SelectedIndex<0)return;
                try{result.Text=AudioBridge.SignalTest(choices[device.SelectedIndex])?"检测成功 · 录制端收到测试信号":"未收到足够的测试信号";}catch{result.Text="无法检测，请检查设备是否启用或正在使用";}
            };
            ButtonAt(cables,"应用通道",547,318,166,true).Click+=(s,e)=>{
                if(device.SelectedIndex<0)return;
                try{AudioBridge.SavePair(choices[device.SelectedIndex]);result.Text="已保存通道    "+AudioBridge.Pair()+"    ·    下次录音生效";}catch{result.Text="保存失败，请检查虚拟声卡。";}
            };
            var report=new TextBox{Bounds=new Rectangle(16,14,720,310),Multiline=true,ReadOnly=true,BackColor=Color.White,BorderStyle=BorderStyle.None,ScrollBars=ScrollBars.Vertical};
            diag.Controls.Add(report);
            var info=LabelAt(diag,"点击准备测试，再按住话筒 5 秒。样本只留在内存，不会传给其他应用。",16,326,718,46);
            var refresh=ButtonAt(diag,"刷新指标",16,389,110);
            var export=ButtonAt(diag,"导出诊断",137,389,110);
            var listen=ButtonAt(diag,"试听提示音",258,389,125);
            var test=ButtonAt(diag,"准备收音测试",552,389,180,true);
            var timeout=new System.Windows.Forms.Timer{Interval=30000};
            Action reset=()=>{timeout.Stop();f.Text="MiScenes · 语音中心";test.Text="准备收音测试";info.Text="点击准备测试，再按住话筒 5 秒。样本只留在内存，不会传给其他应用。";};
            timeout.Tick+=(s,e)=>reset();f.Deactivate+=(s,e)=>reset();
            tabs.SelectedIndexChanged+=(s,e)=>{reset();if(tabs.SelectedIndex==1)report.Text=VoiceHealth.Report();};
            refresh.Click+=(s,e)=>report.Text=VoiceHealth.Report();
            export.Click+=(s,e)=>{
                using(var dlg=new SaveFileDialog{FileName="MiScenes-Diagnostics.txt",Filter="文本|*.txt"}){
                    if(dlg.ShowDialog(f)==DialogResult.OK)try{File.WriteAllText(dlg.FileName,VoiceHealth.Report());}catch(Exception ex){MessageBox.Show(f,ex.Message);}
                }
            };
            listen.Click+=(s,e)=>{Environment.SetEnvironmentVariable("MI_CUES","1");MicTone.Play(true);System.Threading.Thread.Sleep(350);MicTone.Play(false);};
            test.Enabled=Environment.GetEnvironmentVariable("MI_MIC_OFF")!="1";
            test.Click+=(s,e)=>{
                if(timeout.Enabled){reset();return;}
                f.Text=VoiceHealth.TestTitle;info.Text="请现在按住遥控器话筒说话，松开后查看波形并选择是否回放。";test.Text="取消测试";timeout.Start();
            };
            f.FormClosed+=(s,e)=>timeout.Dispose();
            Application.Run(f);
        }
        return 0;
    }
}
