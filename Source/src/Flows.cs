using System;
using System.IO;
using System.Linq;
using System.Collections.Generic;
using System.Windows.Forms;
using System.Drawing;
using System.Diagnostics;
using System.Threading;
using System.Runtime.InteropServices;
using System.Web.Script.Serialization;

public class FlowStep {
    public string kind="", value="", app="";
    public bool disabled;
    public override string ToString(){
        return FlowWindow.Label(kind)+"    "+(kind=="delay"?value+" ms":kind=="volume"?value+" %":value)+(app==""?"":"    ·    "+Path.GetFileName(app));
    }
}
public class FlowData {
    public string name="";
    public List<FlowStep> steps=new List<FlowStep>();
}
internal partial class FlowWindow:Form {
    static readonly string[] Types={"app","file","folder","url","keys","delay","wait","volume","play","text","click","focus","ready","if","unless","mouse","quicker","point","rightPoint","ifTitle","unlessTitle","waitTitle"};
    static readonly string[] Labels={"启动 / 切换应用","打开文件","打开文件夹","打开网址","录制快捷键","等待时间","等待应用窗口","设置音量","播放 / 暂停","输入预设文字","点击控件","聚焦输入框","等待控件","存在则执行下一步","不存在则执行下一步","鼠标侧键 / 滚轮","Quicker 动作","窗口相对左击","窗口相对右击","标题包含则执行下一步","标题不含则执行下一步","等待窗口标题"};
    public static string Label(string k){int i=Array.IndexOf(Types,k);return i<0?"未知":Labels[i];}
    static readonly JavaScriptSerializer Json=new JavaScriptSerializer();
    [DllImport("user32.dll")]static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")]static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")]static extern void SwitchToThisWindow(IntPtr h,bool altTab);
    [DllImport("user32.dll")]static extern bool ShowWindowAsync(IntPtr h,int how);
    [DllImport("user32.dll")]static extern bool IsIconic(IntPtr h);
    [DllImport("user32.dll")]static extern int GetWindowThreadProcessId(IntPtr h,out int pid);
    [DllImport("user32.dll")]static extern short GetAsyncKeyState(int k);
    [DllImport("user32.dll")]static extern uint SendInput(uint count,Input[] input,int size);
    [StructLayout(LayoutKind.Explicit,Size=40)]
    struct Input {
        [FieldOffset(0)] public uint type;
        [FieldOffset(8)] public ushort key;
        [FieldOffset(10)] public ushort scan;
        [FieldOffset(20)] public uint mouseFlags;
        [FieldOffset(12)] public uint flags;
    }
    [DllImport("user32.dll")]static extern bool AttachThreadInput(int from,int to,bool join);
    [DllImport("kernel32.dll")]static extern int GetCurrentThreadId();
    [DllImport("user32.dll")]static extern bool BringWindowToTop(IntPtr h);
    [DllImport("user32.dll")]static extern bool IsHungAppWindow(IntPtr h);
    public static bool FocusWindow(IntPtr h){
        if(IsHungAppWindow(h)||IsHungAppWindow(GetForegroundWindow()))return false;
        if(GetForegroundWindow()==h)return true;
        int pid,me=GetCurrentThreadId();
        int source=GetWindowThreadProcessId(GetForegroundWindow(),out pid);
        if(source==0||source==me||!AttachThreadInput(me,source,true))return false;
        try{BringWindowToTop(h);SetForegroundWindow(h);}
        finally{AttachThreadInput(me,source,false);}
        return GetForegroundWindow()==h;
    }
    static string ImagePath(int pid){
        try{using(var p=Process.GetProcessById(pid))return p.MainModule.FileName;}catch{return "";}
    }
    static bool Same(IntPtr h,string path){
        int pid;GetWindowThreadProcessId(h,out pid);
        if(AppCatalog.Package(path)){
            try{using(var p=Process.GetProcessById(pid))return AppCatalog.Id(p)==path;}catch{return false;}
        }
        return String.Equals(ImagePath(pid),path,StringComparison.OrdinalIgnoreCase);
    }
    static IntPtr Existing(string path){
        IntPtr active=GetForegroundWindow();
        if(Same(active,path))return active;
        foreach(var p in AppCatalog.Package(path)?Process.GetProcesses():Process.GetProcessesByName(Path.GetFileNameWithoutExtension(path))){
            using(p)try{var h=p.MainWindowHandle;if(h!=IntPtr.Zero&&Same(h,path))return h;}catch{}
        }
        return IntPtr.Zero;
    }
    static void Check(bool ok,string msg){if(!ok)throw new InvalidOperationException(msg);}
    [ThreadStatic]static Func<bool> cancelled;
    static void Pause(int ms){
        while(ms>0){if((cancelled!=null&&cancelled())||GetAsyncKeyState(27)<0)throw new OperationCanceledException("已取消");Thread.Sleep(Math.Min(40,ms));ms-=40;}
    }
    static IntPtr Activate(string path,bool waitOnly){
        var h=Existing(path);
        if(h==IntPtr.Zero&&!waitOnly){
            if(AppCatalog.Package(path))Launch(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows),"explorer.exe"),path);
            else Launch(path,"");
        }
        for(int i=0;i<100;i++){
            if(h==IntPtr.Zero)h=Existing(path);
            if(h!=IntPtr.Zero){
                if(IsIconic(h))ShowWindowAsync(h,9);
                if(GetForegroundWindow()!=h&&!SetForegroundWindow(h)&&i<2)FocusWindow(h);
                if(GetForegroundWindow()==h&&!IsIconic(h))return h;
            }
            Pause(100);
        }
        throw new Exception("未能激活 "+Path.GetFileName(path)+"，请检查窗口或权限。");
    }
    static void Launch(string path,string arg){
        var info=new ProcessStartInfo(path){UseShellExecute=true};
        if(path.EndsWith(".exe",StringComparison.OrdinalIgnoreCase)&&File.Exists(path))
            info.WorkingDirectory=Path.GetDirectoryName(path);
        if(arg!="")info.Arguments="\""+arg.Replace("\"","%22")+"\"";
        using(var p=Process.Start(info)){}
    }
    static Keys Parse(string text){
        var k=(Keys)new KeysConverter().ConvertFromInvariantString(text);
        var vk=k&Keys.KeyCode;
        Check((int)vk>0&&(int)vk<255&&vk!=Keys.LWin&&vk!=Keys.RWin&&vk!=Keys.ControlKey&&vk!=Keys.Menu&&vk!=Keys.ShiftKey,"请录入完整快捷键");
        return k;
    }
    static void Press(Keys k,IntPtr target){
        Check(target!=IntPtr.Zero&&GetForegroundWindow()==target,"目标窗口已改变，已停止发送按键");
        var keys=new List<ushort>();
        foreach(int m in new[]{16,17,18,91,92})Check(GetAsyncKeyState(m)>=0,"请先松开键盘修饰键");
        if((k&Keys.Control)!=0)keys.Add(17);
        if((k&Keys.Alt)!=0)keys.Add(18);
        if((k&Keys.Shift)!=0)keys.Add(16);
        keys.Add((ushort)(k&Keys.KeyCode));
        var input=keys.Select(v=>new Input{type=1,key=v,flags=(v>=33&&v<=46||v==179)?1u:0u}).ToList();
        input.AddRange(input.AsEnumerable().Reverse().Select(v=>{v.flags|=2;return v;}).ToArray());
        Check(GetForegroundWindow()==target&&SendInput((uint)input.Count,input.ToArray(),40)==input.Count,"系统未接受快捷键");
    }
    static void PathCheck(string s,bool app){
        Check(s.Length>=3&&s[1]==':'&&s[2]=='\\'&&s.IndexOf('"')<0,"请选择本机绝对路径");
        Check(!app||String.Equals(Path.GetExtension(s),".exe",StringComparison.OrdinalIgnoreCase),"请选择 EXE 应用");
    }
    static void ValidateStep(FlowStep s){
        Check(s!=null&&Types.Contains(s.kind)&&s.value!=null&&s.app!=null&&s.value.Length<=2048&&s.app.Length<=1024&&!s.value.Any(Char.IsControl)&&!s.app.Any(Char.IsControl),"无效步骤");
        if(s.app!=""&&s.app!=PreviousApp){Check(s.kind=="file"||s.kind=="url","不支持指定应用");PathCheck(s.app,true);}
        int n; Uri u;
        switch(s.kind){
            case "app":case "wait":if(!AppCatalog.Package(s.value))PathCheck(s.value,true);break;
            case "folder":PathCheck(s.value,false);break;
            case "file":
                PathCheck(s.value,false);
                Check(!new[]{".bat",".cmd",".exe",".com",".lnk",".url",".vbs",".js",".ps1",".msi",".hta",".scr",".reg",".cpl"}.Contains(Path.GetExtension(s.value).ToLowerInvariant()),"请选择文档或媒体文件");break;
            case "url":Check(Uri.TryCreate(s.value,UriKind.Absolute,out u)&&(u.Scheme=="https"||u.Scheme=="http")&&!s.value.Contains("\""),"请填写 http 或 https 网址");break;
            case "delay":case "volume":Check(Int32.TryParse(s.value,out n)&&n>=0&&n<=(s.kind=="delay"?30000:100),"等待 0–30000 毫秒，音量 0–100");break;
            case "keys":Parse(s.value);break;
            case "point":case "rightPoint":string exe;ParsePoint(s.value,out exe);break;
            case "ifTitle":case "unlessTitle":case "waitTitle":Check(!String.IsNullOrWhiteSpace(s.value),"请填写窗口标题关键字");break;
            case "text":Check(s.value.Length>0,"请填写文字");break;
            case "if":case "unless":case "ready":case "focus":case "click":Check(s.value.Length>0&&s.value!="#"&&s.value!="=","请拾取目标");break;
            case "mouse":Check(new[]{"X1","X2","上滚","下滚"}.Contains(s.value),"请输入 X1、X2、上滚 或 下滚");break;
            case "quicker":Check(System.Text.RegularExpressions.Regex.IsMatch(s.value,@"^quicker:runaction:[\w%._~?=&+-]+$"),"仅支持 quicker:runaction: 动作链接");break;
        }
    }
    const string PreviousApp="@previous";
    static FlowStep CopyStep(FlowStep s){
        return new FlowStep{kind=s.kind,value=s.value,app=s.app,disabled=s.disabled};
    }
    static List<FlowStep> Plan(FlowData f){
        Check(f.steps.Count>0&&f.steps.Count<=32,"请设置 1–32 个步骤");
        Check(f.steps.Any(s=>!s.disabled),"至少需要启用一个步骤");
        var steps=new List<FlowStep>();string previous="";bool bound=true;
        for(int i=0;i<f.steps.Count;i++){
            var s=CopyStep(f.steps[i]);steps.Add(s);
            if(s.disabled)continue;
            try{
                Check(s.app!="@missing","请选择打开程序或切换到系统默认");
                if(s.app==PreviousApp){
                    Check(Content(s.kind)&&previous!=""&&!AppCatalog.Package(previous),"没有可沿用的桌面程序，请指定应用");
                    s.app=previous;
                }
                ValidateStep(s);
                if(s.kind=="if"||s.kind=="unless"||s.kind=="ifTitle"||s.kind=="unlessTitle")Check(i+1<f.steps.Count&&!f.steps[i+1].disabled&&new[]{"text","click","focus","ready","keys","mouse","play","volume","delay","point","rightPoint","waitTitle"}.Contains(f.steps[i+1].kind),"条件后须紧跟一个启用的窗口或媒体操作");
                if(s.kind=="quicker")bound=false;
                if(s.kind=="app"||s.kind=="wait"){
                    Check(AppCatalog.Package(s.value)||File.Exists(s.value),"找不到应用，请检查路径");
                    previous=s.value;bound=true;
                }else if(Content(s.kind)||s.kind=="folder"){
                    if(s.kind=="file")Check(File.Exists(s.value),"文件不存在");
                    if(s.kind=="folder")Check(Directory.Exists(s.value),"文件夹不存在");
                    if(s.app!="")Check(File.Exists(s.app),"指定的应用不存在");
                    previous=s.app;bound=s.app!="";
                }else if(Targeted(s.kind))Check(bound,"请先指定打开程序或添加等待应用窗口，避免按键发错窗口");
            }catch(Exception ex){throw new Exception("第 "+(i+1)+" 步 · "+ex.Message);}
        }
        return steps;
    }
    static void ValidateFlow(FlowData f){Plan(f);}
    static void Run(FlowData f,IntPtr target,Action<int> progress=null,Func<bool> stop=null){
        cancelled=stop;
        var plan=Plan(f);
        int index=0;bool skip=false;
        foreach(var s in plan){
            index++;
            if(skip){skip=false;continue;}
            if(s.disabled)continue;
            if(progress!=null)progress(index-1);
            try{
                Pause(45);
                if(s.app!="")Check(File.Exists(s.app),"找不到指定应用");
                switch(s.kind){
                    case "app":case "wait":
                        Check(AppCatalog.Package(s.value)||File.Exists(s.value),"应用不存在");
                        target=Activate(s.value,s.kind=="wait");break;
                    case "file":case "folder":case "url":
                        if(s.kind!="url")Check(s.kind=="file"?File.Exists(s.value):Directory.Exists(s.value),"目标不存在");
                        if(s.app!=""){
                            Launch(s.app,s.value);Pause(350);target=Activate(s.app,true);
                        }else{
                            Launch(s.value,"");target=IntPtr.Zero;
                        }
                        break;
                    case "text":InsertText(target,s.value.Replace("\\n","\n"));break;
                    case "point":case "rightPoint":ClickPoint(target,s);break;
                    case "ifTitle":case "unlessTitle":case "waitTitle":skip=!TitleAction(target,s);break;
                    case "mouse":Mouse(s.value,target);break;
                    case "quicker":
                        using(var key=Microsoft.Win32.Registry.ClassesRoot.OpenSubKey(@"quicker\shell\open\command"))Check(key!=null,"未安装 Quicker");
                        Process.Start(new ProcessStartInfo(s.value){UseShellExecute=true});target=IntPtr.Zero;break;
                    case "ready":case "click":case "focus":case "if":case "unless":skip=!ElementAction(s,target);break;
                    case "keys":Press(Parse(s.value),target);break;
                    case "play":Press(Keys.MediaPlayPause,GetForegroundWindow());break;
                    case "delay":Pause(Int32.Parse(s.value));break;
                    case "volume":
                        using(var mm=new NAudio.CoreAudioApi.MMDeviceEnumerator())
                        using(var d=mm.GetDefaultAudioEndpoint(NAudio.CoreAudioApi.DataFlow.Render,NAudio.CoreAudioApi.Role.Multimedia))
                            d.AudioEndpointVolume.MasterVolumeLevelScalar=Int32.Parse(s.value)/100f;
                        break;
                }
            }catch(Exception ex){throw new Exception("第 "+index+" 步 · "+ex.Message);}
        }
    }
    public static int MainFlow(string[] args){
        Console.OutputEncoding=new System.Text.UTF8Encoding(false);
        try{
            using(var mutex=new Mutex(false,@"Local\MiScenes.FlowEditor.02")){
                if(!mutex.WaitOne(0))return 4;
                var input=new StreamReader(Console.OpenStandardInput(),System.Text.Encoding.UTF8);
                bool interruptible=args[0]=="--flow-run"&&args.Length==3&&args[2]=="--interruptible";
                string data=interruptible?input.ReadLine():input.ReadToEnd();
                if(args[0]=="--flow-rules"){
                    Application.EnableVisualStyles();
                    var rules=Json.Deserialize<UniversalRules>(data);
                    if(rules.Edit())Console.Write(Json.Serialize(rules));
                    return 0;
                }
                if(args[0]=="--flow-find"){Application.EnableVisualStyles();StudioStyle.Search(Json.Deserialize<string[][]>(data));return 0;}
                if(args[0]=="--flow-paths"){
                    var entries=AppCatalog.Load();
                    var map=new Dictionary<string,string>();
                    foreach(string old in Json.Deserialize<string[]>(data)){
                        var paths=entries.Where(x=>!AppCatalog.Package(x.Path)&&File.Exists(x.Path)&&String.Equals(Path.GetFileName(x.Path),Path.GetFileName(old),StringComparison.OrdinalIgnoreCase)).Select(x=>x.Path).Distinct(StringComparer.OrdinalIgnoreCase).ToArray();
                        if(paths.Length==1)map[old]=paths[0];
                    }
                    Console.Write(Json.Serialize(map));return 0;
                }
                var f=data==""?new FlowData():Json.Deserialize<FlowData>(data);
                if(args[0]=="--flow-run"){var stop=new ManualResetEvent(false);
                    if(interruptible)new Thread(()=>{try{input.Read();}catch{}finally{stop.Set();}}){IsBackground=true}.Start();
                    Run(f,new IntPtr(long.Parse(args[1])),null,()=>stop.WaitOne(0));return 0;}
                if(args[0]=="--flow-geometry"){
                    foreach(var r in new[]{new Rectangle(-1920,10,1920,1080),new Rectangle(418,87,2032,1018)}){
                        foreach(var p in new[]{r.Location,new Point(r.Right-1,r.Bottom-1),new Point(r.X+35,r.Y+71)}){
                            var pos=Project(new Point(Scale(p.X-r.X,r.Width),Scale(p.Y-r.Y,r.Height)),r);
                            Check(pos==p,"窗口位置回放偏移");
                        }
                    }
                    return 0;
                }
                if(args[0]=="--flow-check"){ValidateFlow(f);return 0;}
                if(args[0]=="--flow-ui-test"){
                    Application.EnableVisualStyles();
                    using(var form=new FlowWindow(f,false,"测试")){
                        form.CreateControl();
                        form.list.SelectedIndex=0;form.Change(1);
                        Check(form.Data().steps[1].kind==f.steps[0].kind,"移动步骤失败");
                        Console.Write(Json.Serialize(form.Data()));return 0;
                    }
                }
                Application.EnableVisualStyles();
                if(args[1]=="app"&&(f.steps.Count==0||(f.steps.Count==1&&f.steps[0].kind=="app"))){
                    using(var picker=new AppPicker(f.steps.Count==0?"":f.steps[0].value,false)){
                        if(picker.ShowDialog()==DialogResult.OK){
                            var name=picker.SelectedName;
                            if(f.steps.Count==0||f.name==AutoName(f)||f.steps[0].value!=picker.SelectedPath)f.name=name.Substring(0,Math.Min(20,name.Length));
                            f.steps=new List<FlowStep>{new FlowStep{kind="app",value=picker.SelectedPath}};
                            ValidateFlow(f);Console.Write(Json.Serialize(f));
                        }
                    }
                    return 0;
                }
                using(var w=new FlowWindow(f,args[1]=="app",args[2])){
                    Application.Run(w);Console.Write(w.result);
                }
                return 0;
            }
        }catch(Exception ex){Console.Write(ex.Message);return 2;}
    }
}
