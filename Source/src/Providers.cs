using System;
using System.IO;
using System.Linq;
using System.Diagnostics;
using System.Windows.Forms;
using System.Windows.Automation;
using System.Collections.Generic;
using System.Web.Script.Serialization;
using A=System.Windows.Automation.AutomationElement;

internal static class Providers {
    public static string Parse(string value){
        var keys=new List<int>();
        foreach(var part in value.Replace("＋","+").Split('+')){
            string p=part.Trim().ToLowerInvariant().Replace(" ","").Replace("右","r").Replace("左","l");
            int n;
            switch(p){
                case "ctrl":case "control":case "lctrl":n=17;break;
                case "leftwin":case "lwin":case "win":n=91;break;
                case "alt":n=18;break;
                case "shift":n=16;break;
                case "ralt":case "rightalt":case "altgr":n=165;break;
                case "rctrl":case "rightctrl":case "rightcontrol":n=163;break;
                case "rshift":case "rightshift":n=161;break;
                case "空格":case "space":n=32;break;
                default:
                    Keys k;if(!Enum.TryParse<Keys>(p,true,out k))return "";n=(int)k;break;
            }
            keys.Add(n);
        }
        var result=String.Join("+",keys);
        return VoiceRoute.Chord(result)!=null?result:"";
    }
    public static string Read(int index,string root){
        try{
            if(index==1){
                foreach(var p in Process.GetProcesses().Where(q=>q.ProcessName.StartsWith("wetype",StringComparison.OrdinalIgnoreCase)&&q.MainWindowHandle!=IntPtr.Zero)){
                    A w=A.FromHandle(p.MainWindowHandle);
                    if(!w.Current.Name.Contains("设置"))continue;
                    var nodes=w.FindAll(TreeScope.Descendants,Condition.TrueCondition).Cast<A>().Where(x=>!x.Current.IsOffscreen).ToList();
                    foreach(var label in nodes.Where(x=>x.Current.Name.Contains("按住")&&x.Current.Name.Contains("语音"))){
                        var r=label.Current.BoundingRectangle;
                        var matches=nodes.Where(x=>x.Current.BoundingRectangle.Left>=r.Right&&Math.Abs(x.Current.BoundingRectangle.Top-r.Top)<25)
                            .Select(x=>Parse(x.Current.Name)).Where(x=>x!="").Distinct().ToArray();
                        if(matches.Length==1)return matches[0];
                    }
                }
                return "";
            }
            if(index!=0&&index!=3)return "";
            var file=Path.Combine(root,index==0?@"DoubaoIme\conf\config.json":@"sogou_voice_assistant_pc\config.json");
            if(!File.Exists(file)||new FileInfo(file).Length>2097152)return "";
            var obj=new JavaScriptSerializer().Deserialize<Dictionary<string,object>>(File.ReadAllText(file));
            var cfg=(Dictionary<string,object>)obj[index==0?"voice":"setting"];
            if(index==3){
                var hot=cfg["shortcutKeysPress"];
                return Parse(hot is string?(string)hot:String.Join("+",((System.Collections.IEnumerable)hot).Cast<object>()));
            }
            var v=(Dictionary<string,object>)cfg["voiceLongPressShortcut"];
            int code=Convert.ToInt32(v["keyCode"]),mask=Convert.ToInt32(v["modifierFlags"]);
            if((mask&~0x3f07)!=0)return "";
            if(code==0||code==16||code==17||code==18||code>=160){
                if(mask==2048||mask==2049)return "165";
                if(mask==512||mask==514)return "163";
                if(mask==8192||mask==8196)return "161";
                if(mask==0&&code>=160&&VoiceRoute.Valid(code))return code.ToString();
                return "";
            }
            if((mask&0x3f00)!=0)return "";
            var k=((mask&2)!=0?"17+":"")+((mask&4)!=0?"16+":"")+((mask&1)!=0?"18+":"")+code;
            return VoiceRoute.Chord(k)!=null?k:"";
        }catch{return "";}
    }
    public static bool Local(string path){
        try{return path.Length>3&&path[1]==':'&&path[2]=='\\'&&File.Exists(path)&&path.EndsWith(".exe",StringComparison.OrdinalIgnoreCase);}
        catch{return false;}
    }
    public static string Version(string path){
        try{return Local(path)?"版本 "+FileVersionInfo.GetVersionInfo(path).FileVersion:"未选择程序";}catch{return "版本未知";}
    }
    public static bool Ensure(string path,string version){
        if(path=="")return true;
        if(!Local(path)||Version(path)!=version)return false;
        foreach(var p in Process.GetProcessesByName(Path.GetFileNameWithoutExtension(path)))using(p)try{
            if(String.Equals(p.MainModule.FileName,path,StringComparison.OrdinalIgnoreCase))return true;
        }catch{}
        using(var child=Process.Start(new ProcessStartInfo(path){UseShellExecute=false,WorkingDirectory=Path.GetDirectoryName(path)})){
            if(child==null)return false;
            try{child.WaitForInputIdle(1400);}catch{}
            System.Threading.Thread.Sleep(150);
            return !child.HasExited;
        }
    }
}
