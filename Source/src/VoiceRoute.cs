using System;
using System.IO;
using System.Linq;
using System.Threading;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Windows.Automation;
using System.Windows.Forms;
using System.Collections.Generic;
using A=System.Windows.Automation.AutomationElement;

internal sealed class VoiceRoute {
    public string Exe,Mode,Provider="",KeysText="";
    public bool Fixed;
    public string Launch="",Version="";
    public static readonly string[] Providers={"豆包输入法","微信输入法","自定义快捷键","搜狗语音输入","Chatterfly"};
    static readonly string[][] processes={
        new[]{"ImeWatchdog","ImeService","DoubaoIME","DoubaoInput","DoubaoIMEHost","DoubaoInputService"},
        new[]{"wetype_server","wetype_service","WeType","WeTypeServer","WeTypeUpdate","WeTypeHelper","WeTypeEngine"},
        new string[0],new[]{"sogou_voice_assistant","SogouInput","SogouPinyin","SogouCloud","SogouVoice"},new[]{"Chatterfly"}
    };
    public static bool Codex(string x){return x=="codex.exe"||x=="chatgpt.exe";}
    public static bool Native(string x){return Codex(x)||x=="doubao.exe"||x=="workbuddy.exe";}
    public VoiceRoute(string name){Exe=name.ToLowerInvariant();Mode=Codex(Exe)?"native":"bridge";}
    public string Line(){return String.Join("\t",Exe,Mode,Provider,KeysText,Fixed?"fixed":"auto",Launch,Version);}
    public static VoiceRoute Parse(string line){
        var p=line.Split('\t');
        var r=new VoiceRoute(p[0]);
        if(p.Length==7){r.Launch=p[5];r.Version=p[6];}
        if(p.Length==5||p.Length==7){r.Mode=p[1];r.Provider=p[2];r.KeysText=p[3];r.Fixed=p[4]=="fixed";}
        else if(p.Length!=1)return null;
        return r;
    }
    public static string Status(int index){
        if(index==2)return "自定义 · 请自行打开语音程序";
        foreach(var proc in processes[index]){
            var procs=Process.GetProcessesByName(proc);
            foreach(var p in procs)p.Dispose();
            if(procs.Length>0)return "检测到相关进程";
        }
        try{
            foreach(var hive in new[]{Microsoft.Win32.Registry.CurrentUser,Microsoft.Win32.Registry.LocalMachine})
            foreach(var prefix in new[]{@"SOFTWARE\",@"SOFTWARE\WOW6432Node\"})
            using(var k=hive.OpenSubKey(prefix+@"Microsoft\Windows\CurrentVersion\Uninstall")){
                if(k==null)continue;
                foreach(var sub in k.GetSubKeyNames())using(var s=k.OpenSubKey(sub)){
                    if(s!=null&&Convert.ToString(s.GetValue("DisplayName","")).IndexOf(Providers[index],StringComparison.OrdinalIgnoreCase)>=0)return "已安装 · 未确认运行";
                }
            }
        }catch{}
        return "未检测到 · 可手动配置";
    }
    public static bool Valid(int key){
        var k=(Keys)key;
        return k==Keys.RMenu||k==Keys.RControlKey||k==Keys.RShiftKey||
           (key>=112&&key<=123)||(key>=65&&key<=90)||(key>=48&&key<=57)||key==32;
    }
    public static int[] Chord(string value){
        if(String.IsNullOrEmpty(value))return null;
        var a=value.Split('+');var r=new List<int>();
        foreach(string x in a){
            int n;
            if(!int.TryParse(x,out n)||r.Contains(n))return null;
            r.Add(n);
        }
        if(value=="17+91")return r.ToArray();
        var last=r.Last();
        if(!Valid(last)||r.Take(r.Count-1).Any(k=>k!=16&&k!=17&&k!=18))return null;
        if(last>=161)return r.Count==1?r.ToArray():null;
        if(last>=112&&last<=123)return r.Contains(18)&&last==115?null:r.ToArray();
        if(!r.Contains(17)&&!r.Contains(18))return null;
        if(r.Contains(17)&&r.Contains(18))return null;
        if(r.Contains(17)&&new[]{65,67,86,88,89,90,83,87,78,79,80,84,82,70}.Contains(last)&&r.Count==2)return null;
        if(last==32&&r.Contains(18))return null;
        return r.ToArray();
    }
    public static string Caption(string keys){
        var k=Chord(keys);
        return k==null?"点此录入按住型快捷键":String.Join(" + ",k.Select(n=>((Keys)n).ToString()));
    }
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern short GetAsyncKeyState(int k);
    [DllImport("user32.dll")] static extern void keybd_event(byte k,byte scan,int flags,UIntPtr extra);
    static void Key(int k,bool up){keybd_event((byte)k,0,(up?2:0)|((k==163||k==165||k==91)?1:0),UIntPtr.Zero);}
    static bool FocusOK(IntPtr h){
        try{
            var focus=A.FocusedElement;
            if(focus==null||!focus.Current.HasKeyboardFocus||focus.Current.IsPassword||!focus.Current.IsEnabled)return false;
            if(focus.Current.ControlType!=ControlType.Edit&&focus.Current.ControlType!=ControlType.Document)return false;
            object value;
            if(focus.TryGetCurrentPattern(ValuePattern.Pattern,out value)){
                if(((ValuePattern)value).Current.IsReadOnly)return false;
            }else if(focus.Current.ControlType!=ControlType.Edit)return false;
            var walk=TreeWalker.RawViewWalker;
            for(int i=0;focus!=null&&i<64;i++,focus=walk.GetParent(focus))
                if(focus.Current.NativeWindowHandle==h.ToInt32())return GetForegroundWindow()==h;
        }catch{}
        return false;
    }
    static bool NativeAction(IntPtr h,bool stop){
        var names=stop?new[]{"停止听写","结束听写","停止语音输入","Stop dictation"}:new[]{"听写","开始听写","语音输入","开始语音输入","Dictate","Start dictation"};
        var filter=new AndCondition(new PropertyCondition(A.ControlTypeProperty,ControlType.Button),
            new OrCondition(names.Select(n=>(Condition)new PropertyCondition(A.NameProperty,n)).ToArray()));
        var buttons=A.FromHandle(h).FindAll(TreeScope.Descendants,filter).Cast<A>().Where(x=>!x.Current.IsOffscreen&&x.Current.IsEnabled).ToList();
        object invoke;
        if(buttons.Count!=1||!buttons[0].TryGetCurrentPattern(InvokePattern.Pattern,out invoke)||(!stop&&GetForegroundWindow()!=h))return false;
        ((InvokePattern)invoke).Invoke();return true;
    }
    public int Stream(IntPtr h,ManualResetEvent released){
        bool external=Mode=="keys",native=Mode=="native";
        if(!external&&!native&&Mode!="bridge")return 15;
        if(native&&!Native(Exe))return 15;
        var chord=Chord(KeysText);
        if(external&&(chord==null||!Providers.Contains(Provider)))return 15;
        if((external||native)&&!FocusOK(h))return 16;
        if(external&&Launch!=""&&!global::Providers.Ensure(Launch,Version))return 18;
        if(external&&Launch==""&&Provider!=Providers[2]&&Status(Array.IndexOf(Providers,Provider)).StartsWith("未检测到"))return 15;
        using(var stream=new AudioBridge(released)){
            int rc=stream.Open(true,Fixed);
            if(rc!=0)return rc;
            if(GetForegroundWindow()!=h||released.WaitOne(0))return 2;
            bool started=false;int held=0;
            try{
                if(external){
                    if(!FocusOK(h)||new[]{16,17,18,91,92}.Concat(chord).Any(k=>GetAsyncKeyState(k)<0))return 16;
                    if(released.WaitOne(0)||GetForegroundWindow()!=h)return 2;
                    foreach(int k in chord){Key(k,false);held++;}
                }else if(native){
                    if(!NativeAction(h,false))return 15;
                    started=true;
                }
                if(GetForegroundWindow()!=h)rc=2;
                else {
                stream.StartCue();
                var t=Stopwatch.StartNew();
                while(!released.WaitOne(35)){
                    if(GetForegroundWindow()!=h||t.ElapsedMilliseconds>=60000){rc=9;break;}
                    if(external&&!FocusOK(h)){rc=16;break;}
                }
                if(rc==0)rc=stream.Drain()?14:12;
                }
            }finally{
                while(held>0)Key(chord[--held],true);
                if(started){
                    bool stopped=false;
                    for(int i=0;i<6&&!stopped;i++){try{stopped=NativeAction(h,true);}catch{}if(!stopped)Thread.Sleep(80);}
                    if(!stopped)rc=17;
                }
                stream.Stopped();
            }
            return rc;
        }
    }
}
