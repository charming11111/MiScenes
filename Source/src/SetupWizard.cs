using System;
using System.IO;
using System.Drawing;
using System.Diagnostics;
using System.Threading.Tasks;
using System.Windows.Forms;
using System.Runtime.InteropServices;
using Microsoft.Win32;
using Map=System.Collections.Generic.Dictionary<string,object>;

partial class BindRemote {
    static string AppFile(string name){return Path.Combine(root,"App",name);}
    static string Startup {get{return "\""+AppFile("MiScenes.exe")+"\" --login";}}
    const string RunKey=@"Software\Microsoft\Windows\CurrentVersion\Run";
    static string Login(){return Registry.GetValue(@"HKEY_CURRENT_USER\"+RunKey,"MiScenes","") as string??"";}
    static Map LoadMap(string file){return File.Exists(file)?json.Deserialize<Map>(File.ReadAllText(file)):new Map();}
    static bool Flag(Map m,string k){return m.ContainsKey(k)&&true.Equals(m[k]);}
    static void Save(string file,string value){
        if(File.Exists(file)&&File.ReadAllText(file)==value)return;
        string t=file+Guid.NewGuid()+".tmp";
        try{
            File.WriteAllText(t,value,new System.Text.UTF8Encoding(false));
            if(File.Exists(file))File.Replace(t,file,file+"."+DateTime.UtcNow.Ticks+".bak");
            else File.Move(t,file);
        }finally{if(File.Exists(t))File.Delete(t);}
    }
    static int Mode(Map m){return Flag(m,"disable_voice")?2:Flag(m,"computer_mic")?1:0;}
    static void Change(Map m,int mode){
        if(Mode(m)==mode)return;
        m["disable_voice"]=mode==2;m["computer_mic"]=mode!=0;
        if(mode==2||Flag(m,"no_field_voice"))m["no_field_voice"]=mode==2;
    }
    [DllImport("bthprops.cpl")] static extern IntPtr BluetoothFindFirstRadio(ref int size,out IntPtr radio);
    [DllImport("bthprops.cpl")] static extern bool BluetoothFindRadioClose(IntPtr handle);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
    [DllImport("cfgmgr32.dll",CharSet=CharSet.Unicode)] static extern int CM_Get_Device_ID_ListW(string filter,IntPtr data,int length,int flags);
    static bool Radio(){
        int size=4;IntPtr radio;
        var h=BluetoothFindFirstRadio(ref size,out radio);
        if(h==IntPtr.Zero)return false;
        CloseHandle(radio);BluetoothFindRadioClose(h);return true;
    }
    static int Count(){
        var buf=Marshal.AllocHGlobal(262144);
        try{
            if(CM_Get_Device_ID_ListW("BTHLEDEVICE",buf,131072,257)!=0)return -1;
            int n=0;
            for(int i=0;i<131072;){
                var s=Marshal.PtrToStringUni(IntPtr.Add(buf,2*i));
                if(s.Length==0)break;
                if(Match(new Node{present=true,instanceId=s}))n++;
                i+=s.Length+1;
            }
            return n;
        }finally{Marshal.FreeHGlobal(buf);}
    }
    static int Tool(string arg){
        bool bind=arg==""||arg=="--check";
        try{
            using(var p=Process.Start(new ProcessStartInfo(bind?Application.ExecutablePath:AppFile("MiVoice.exe"),arg){
                UseShellExecute=false,CreateNoWindow=true,WorkingDirectory=bind?root:AppFile("")
            })){
                if(arg=="")p.WaitForExit();
                else if(!p.WaitForExit(15000))return -1;
                return p.ExitCode;
            }
        }catch{return -1;}
    }
    class Status {
        public int count,driver,cable,codec;
        public bool radio;
        public void Read(){
            radio=Radio();count=Count();
            driver=count==0?2:Tool("--check");
            int code=Tool("--environment");codec=code>=0&&code<4?0:1;cable=code>=0&&code<8?code%4:3;
        }
        public override string ToString(){
            var net=Convert.ToInt32(Registry.GetValue(@"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\NET Framework Setup\NDP\v4\Full","Release",0));
            var build=Registry.GetValue(@"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion","CurrentBuildNumber","?");
            return "Windows "+build+"  ·  "+(Environment.Is64BitOperatingSystem?"64 位":"请使用 64 位")+"  ·  .NET 4.8 "+(net>=528040?"就绪":"请升级")+
              "\n蓝牙  "+(radio?"检测到适配器":"未发现适配器")+"     匹配设备  "+(count<0?"未知":count.ToString())+"     驱动  "+(driver==0?"绑定正常":driver==2?"待配对或绑定":"检测失败")+
              "\n内置解码  "+(codec==0?"就绪":"请重新安装软件")+"     VB-CABLE  "+(cable==0?"通道就绪":cable==1?"未检测到":cable==2?"请检查设备启用状态":"待检查");
        }
    }
    sealed class Wizard:Form {
        Label title,info,details;
        Button prev,next,refresh,action,link;
        ComboBox mode;
        CheckBox tray,update,mute,start,smart,automatic;
        NumericUpDown volume;
        int page,initial,oldVolume;
        bool busy;
        Status state;
        Timer poll=new Timer{Interval=3500};
        public bool done;
        T Add<T>(T c,int x,int y,int w,int h,string text) where T:Control{
            c.SetBounds(x,y,w,h);c.Text=text;Controls.Add(c);return c;
        }
        Button Btn(int x,int y,int w,string s){
            return Add(new Button{FlatStyle=FlatStyle.Flat,BackColor=Color.FromArgb(41,57,83),Cursor=Cursors.Hand},x,y,w,40,s);
        }
        CheckBox Option(int x,int y,string s,bool on){
            return Add(new CheckBox{Checked=on},x,y,265,34,s);
        }
        public Wizard(){
            Text="MiScenes · 安装与修复";StartPosition=FormStartPosition.CenterScreen;
            BackColor=Color.FromArgb(19,27,43);ForeColor=Color.White;
            Font=new Font("Microsoft YaHei UI",10);FormBorderStyle=FormBorderStyle.FixedDialog;MaximizeBox=false;
            ClientSize=new Size(680,535);
            title=Add(new Label{Font=new Font(Font,FontStyle.Bold),ForeColor=Color.LightSkyBlue},30,23,624,32,"");
            info=Add(new Label{BackColor=Color.FromArgb(31,44,66),Padding=new Padding(14,10,8,0)},30,62,620,100,"");
            details=Add(new Label(),30,181,620,124,"");
            link=Btn(30,330,185,"");action=Btn(229,330,215,"");
            var notices=Btn(173,467,179,"隐私与第三方声明");
            notices.Click+=(s,e)=>{
                try{Process.Start(Path.Combine(Environment.SystemDirectory,"notepad.exe"),"\""+AppFile("libsbc-NOTICE.txt")+"\"");}
                catch{MessageBox.Show("请查看安装目录 App 下的 libsbc-NOTICE.txt。");}
            };
            refresh=Btn(30,467,132,"重新检测");prev=Btn(363,467,125,"上一步");next=Btn(500,467,150,"下一步");
            next.BackColor=Color.RoyalBlue;
            var m=LoadMap(AppFile("settings.json"));
            initial=Mode(m);
            mode=Add(new ComboBox{DropDownStyle=ComboBoxStyle.DropDownList},30,283,414,36,"");
            mode.Items.AddRange(new object[]{"遥控器麦克风 · 需要 VB-CABLE","电脑麦克风 · 使用默认输入","暂不开启语音 · 仅使用按键"});
            mode.SelectedIndex=initial;
            tray=Option(30,253,"启动时收至托盘",Flag(m,"tray"));
            update=Option(330,253,"自动检查更新",!Flag(m,"disable_updates"));
            mute=Option(30,299,"录音时静音背景声",!File.Exists(AppFile("keep-sound.flag")));
            start=Option(330,299,"登录时自动启动",Login()==Startup);
            start.Enabled=Login()==""||start.Checked;
            var cfg=LoadMap(AppFile("scenes.json"));
            smart=Option(30,346,"智能匹配场景",!Flag(cfg,"uniform")&&(!cfg.ContainsKey("auto")||Flag(cfg,"auto")));
            automatic=Option(30,397,"自动切换已绑定的遥控器",!File.Exists(AppFile("fixed-remote.flag")));
            volume=Add(new NumericUpDown{Maximum=100},330,350,97,34,"");
            int v;var f=AppFile("cue-volume.txt");
            oldVolume=File.Exists(f)&&int.TryParse(File.ReadAllText(f),out v)?Math.Max(0,Math.Min(100,v)):70;
            volume.Value=oldVolume;
            var caption=Add(new Label(),437,353,206,36,"提示音音量 %");
            Action render=()=>{
                title.Text=new[]{"01   /   蓝牙与遥控器","02   /   语音输入","03   /   使用偏好与验证"}[page];
                details.Text=new[]{
                    "小米 2717:32B8 · 0004 / 00A4，多台时按版本和地址选择\n打开蓝牙设置，按住主页＋菜单约 5 秒，添加遥控器。\n已配对请按方向键唤醒。修复前会显示目标设备，请核对后授权。\n驱动由 Quarbor 提供，免费原版分发。请先阅读下方声明。",
                    "遥控器收音需要普通播放端 CABLE Input 和录制端 CABLE Output。\n缺失时请从官网安装驱动，按安装器要求重启。无需启用 16ch。\n若 Windows 听写无声，在 Win + H 设置中选择 CABLE Output。\n听写可能联网。仅需按键请选择下方「暂不开启语音」。",
                    "完成后在「入门」检查按键和电量，进入「语音中心」测试收音。\n实际按键、音质和 Windows 听写尚需实测。"
                }[page];
                mode.Visible=page==1;link.Visible=action.Visible=page!=2;
                foreach(Control c in new Control[]{tray,update,start,smart,automatic,mute,volume,caption})c.Visible=page==2;
                prev.Enabled=page!=0;next.Text=page==2?"保存并打开":"下一步";
                link.Text=page==0?"打开蓝牙设置":"VB-CABLE 官网";
                action.Text=page==0?"安装驱动 / 修复绑定":"自动修复音频通道";
                action.Enabled=page==0||mode.SelectedIndex==0;
            };
            link.Click+=(s,e)=>{
                try{Process.Start(page==0?"ms-settings:bluetooth":"https://vb-audio.com/Cable/");}
                catch(Exception ex){MessageBox.Show(ex.Message);}
            };
            mode.SelectedIndexChanged+=(s,e)=>render();
            prev.Click+=(s,e)=>{page--;render();};
            refresh.Click+=async(s,e)=>await Scan(false);
            action.Click+=async(s,e)=>await Scan(true);
            next.Click+=(s,e)=>{
                if(page<2){page++;render();return;}
                if(!File.Exists(AppFile("remote.json"))&&File.Exists(AppFile("require-binding"))){
                    MessageBox.Show("请先完成第一步配对和绑定，再打开 MiScenes。");page=0;render();return;
                }
                if((state==null||state.driver!=0||(mode.SelectedIndex==0&&(state.cable!=0||state.codec!=0)))&&
                  MessageBox.Show("部分设备未就绪，仍保存设置并打开？可在设置 → 入门中继续修复。",Text,MessageBoxButtons.YesNo)!=DialogResult.Yes)return;
                try{Apply();done=true;Close();}catch(Exception ex){MessageBox.Show(ex.Message);}
            };
            poll.Tick+=async(s,e)=>{
                if(busy||state==null)return;
                if(page==0&&state.driver!=0&&Count()!=state.count)await Scan(false);
            };
            Shown+=async(s,e)=>{await Scan(false);poll.Start();};
            FormClosing+=(s,e)=>{if(busy&&e.CloseReason==CloseReason.UserClosing)e.Cancel=true;else poll.Dispose();};
            render();
        }
        async Task Scan(bool fix){
            if(busy)return;
            busy=true;Enabled=false;info.Text="正在检查设备…";
            int stage=page;
            try{
                var result=new Status();
                await Task.Run(()=>{if(fix)Tool(stage==0?"":"--repair-cable");result.Read();});
                state=result;info.Text=result.ToString();
                if(fix&&stage==1&&result.cable!=0)MessageBox.Show("未找到唯一可用通道。请检查安装、启用状态或在语音中心手动选通道。");
            }catch(Exception ex){state=null;info.Text=ex.Message;}
            finally{busy=false;Enabled=true;}
        }
        bool testing;
        public void Verify(){
            testing=true;CreateControl();
            mode.SelectedIndex=2;Apply();
            if(Mode(LoadMap(AppFile("settings.json")))!=2)throw new Exception("mode");
        }
        void Apply(){
            string f=AppFile("settings.json");
            var m=LoadMap(f);
            if(initial!=mode.SelectedIndex)Change(m,mode.SelectedIndex);
            m["tray"]=tray.Checked;m["disable_updates"]=!update.Checked;
            Save(f,json.Serialize(m));
            f=AppFile("scenes.json");
            var cfg=LoadMap(f);
            if(smart.Checked!=(!Flag(cfg,"uniform")&&(!cfg.ContainsKey("auto")||Flag(cfg,"auto")))){
                cfg["auto"]=smart.Checked;cfg["uniform"]=false;Save(f,json.Serialize(cfg));
            }
            f=AppFile("fixed-remote.flag");
            if(automatic.Checked)File.Delete(f);else Save(f,"1");
            if(oldVolume!=volume.Value)Save(AppFile("cue-volume.txt"),volume.Value.ToString());
            f=AppFile("keep-sound.flag");
            if(mute.Checked)File.Delete(f);else Save(f,"1");
            if(!testing&&start.Enabled&&(Login()==Startup||Login()=="")&&start.Checked!=(Login()==Startup))
                using(var key=Registry.CurrentUser.CreateSubKey(RunKey)){
                    if(start.Checked)key.SetValue("MiScenes",Startup);else key.DeleteValue("MiScenes",false);
                }
        }
    }
    static int WizardMain(string[] args){
        try{
            if(args[0]=="--inspect"){
                var status=new Status();status.Read();
                var dir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"MiScenes");
                Directory.CreateDirectory(dir);File.WriteAllText(Path.Combine(dir,"setup-check.txt"),status.ToString());return status.driver;
            }
            if(args[0]=="--selftest"){
                var dir=Path.Combine(Path.GetTempPath(),Guid.NewGuid().ToString());Directory.CreateDirectory(dir);
                try{
                    string f=Path.Combine(dir,"prefs");
                    Save(f,"{\"custom\":123}");var m=LoadMap(f);
                    foreach(int i in new[]{2,1,0}){Change(m,i);Save(f,json.Serialize(m));m=LoadMap(f);if(Mode(m)!=i||(int)m["custom"]!=123)return 5;}
                    root=dir;
                    Directory.CreateDirectory(AppFile(""));
                    Save(AppFile("settings.json"),"{\"custom\":123}");
                    Save(AppFile("scenes.json"),"{\"auto\":false,\"uniform\":true,\"scenes\":[1]}");
                    using(var wizard=new Wizard())wizard.Verify();
                    if((int)LoadMap(AppFile("settings.json"))["custom"]!=123||!Flag(LoadMap(AppFile("scenes.json")),"uniform"))return 6;
                    return 0;
                }finally{Directory.Delete(dir,true);}
            }
            bool owner;
            using(var mutex=new System.Threading.Mutex(true,@"Local\MiScenesSetup_v1",out owner)){
                if(!owner)return 2;
                bool manage=args[0]=="--manage";
                if(manage&&args.Length==2)try{using(var p=Process.GetProcessById(int.Parse(args[1])))p.WaitForExit(5000);}catch(ArgumentException){}
                if(Process.GetProcessesByName("MiScenes").Length!=0){Say("请先从托盘退出 MiScenes。");return 2;}
                Application.EnableVisualStyles();
                using(var w=new Wizard()){
                    Application.Run(w);
                    if(w.done||manage)Process.Start(AppFile("MiScenes.exe"),w.done?"--welcome":"");
                }
            }
            return 0;
        }catch(Exception ex){if(args[0]=="--setup"||args[0]=="--manage")Say(ex.Message);return 1;}
    }
}
