using System;
using System.Diagnostics;
using System.IO;

using System.Linq;
using System.Drawing;
using System.Threading;
using System.Windows.Automation;
using System.Windows.Forms;

using A=System.Windows.Automation.AutomationElement;

internal static class LocalVoice {
    static readonly string home=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"MiScenes");
    public static string[] Read(string key){
        string path=Path.Combine(home,key);
        if(File.Exists(path))return File.ReadAllLines(path).Where(x=>x.Trim()!="").ToArray();
        return new[]{"继续开发。","全面测试并修复发现的问题。","保留现有配置，在本机重新安装并测试。","总结当前进度和未完成事项。","整理下一阶段优化计划。","对比几种方案，给出推荐理由。","只分析原因，暂时不要改动。","检查本次修改有没有影响现有功能。","用简单的步骤说明怎么使用。"};
    }
    public static void Health(string info){
        try{Directory.CreateDirectory(home);File.WriteAllText(Path.Combine(home,"voice-result.txt"),DateTime.Now.ToString("MM-dd HH:mm")+" "+info);}catch{}
    }
    public static string Last(){
        try{
            string line=File.ReadAllText(Path.Combine(home,"voice-result.txt"));
            return System.Text.RegularExpressions.Regex.IsMatch(line,@"\A[0-9: -]+(未定位听写按钮，请检查应用界面版本|等待可发送的转写结果超时|未返回转写文本|没有有效音频帧)\z")?line:"暂无异常记录";
        }catch{return "暂无异常记录";}
    }
    public static void Save(string[] commands){
        Directory.CreateDirectory(home);
        var file=Path.Combine(home,"commands.txt");
        var temp=file+"."+Guid.NewGuid()+".tmp";
        File.WriteAllLines(temp,commands);
        if(File.Exists(file))File.Replace(temp,file,null);else File.Move(temp,file);
    }
}
internal static partial class MicApps {
    static void PlusTab(TabControl tabs){
        var tab=new TabPage("  常用指令  "){BackColor=Color.White};tabs.TabPages.Add(tab);
        LabelAt(tab,"Codex 常用指令",22,12,600,36);
        LabelAt(tab,"长按菜单打开快捷面板，再长按方向上进入指令。方向键选择，OK 插入草稿，返回退出。",22,54,700,54);
        var cmds=new TextBox{Multiline=true,AcceptsReturn=true,WordWrap=false,ScrollBars=ScrollBars.Both,Bounds=new Rectangle(22,116,694,192),Lines=LocalVoice.Read("commands.txt")};
        tab.Controls.Add(cmds);
        var status=LabelAt(tab,"每行一条，最多九条。可直接编辑、删行或剪切调整顺序。指令不会自动发送。",22,312,704,56);
        ButtonAt(tab,"保存指令",556,377,160,true).Click+=(s,e)=>{
            try{
                var lines=cmds.Lines.Where(x=>x.Trim()!="").ToArray();
                if(lines.Length>9||lines.Any(x=>x.Length>500||x.Any(Char.IsControl))){status.Text="最多 9 条，每条不超过 500 个字符，不含控制字符";return;}
                LocalVoice.Save(lines);status.Text="已保存 "+lines.Length+" 条指令";
            }catch{status.Text="保存失败，请检查目录权限";}
        };
    }
}
partial class MiVoice {
    internal static bool IsChatWindow(IntPtr h){
        try{int pid;GetWindowThreadProcessId(h,out pid);
            using(var p=Process.GetProcessById(pid))return VoiceRoute.Codex(p.ProcessName.ToLowerInvariant()+".exe");
        }catch{return false;}
    }
    static string ContextKey(IntPtr h){
        if(GetForegroundWindow()!=h)return "";
        int pid;GetWindowThreadProcessId(h,out pid);
        var exe=Process.GetProcessById(pid).ProcessName.ToLowerInvariant()+".exe";
        return VoiceRoute.Codex(exe)?Conversation(A.FromHandle(h)):"";
    }
    internal static string SafeContext(IntPtr h){try{return ContextKey(h);}catch{return "";}}
    static A Target(IntPtr h,string context){
        if(GetForegroundWindow()!=h)return null;
        if(context==null)return null;
        if(context==""||ContextKey(h)!=context)return null;
        var root=A.FromHandle(h);A send;
        return Editor(root,Find(root,false,out send));
    }
    static bool Insert(IntPtr h,string context,string id,string text){
        if(String.IsNullOrWhiteSpace(text)||text.Any(Char.IsControl))return false;
        var edit=Target(h,context);
        if(edit==null||edit.Current.IsPassword||RowId(edit)!=id)return false;
        if(!edit.Current.HasKeyboardFocus){edit.SetFocus();Thread.Sleep(55);}
        if(!edit.Current.HasKeyboardFocus||RowId(A.FocusedElement)!=id)return false;
        object obj;
        if(!edit.TryGetCurrentPattern(TextPattern.Pattern,out obj))return false;
        var selections=((TextPattern)obj).GetSelection();
        if(selections.Length!=1||selections[0].CompareEndpoints(System.Windows.Automation.Text.TextPatternRangeEndpoint.Start,selections[0],System.Windows.Automation.Text.TextPatternRangeEndpoint.End)!=0)return false;
        foreach(int k in new[]{16,17,18,91,92})if(GetAsyncKeyState(k)<0)return false;
        var events=new KeyInput[text.Length*2];
        for(int i=0;i<text.Length;i++){
            events[2*i]=new KeyInput{type=1,scan=text[i],flags=4};
            events[2*i+1]=new KeyInput{type=1,scan=text[i],flags=6};
        }
        if(context!=null&&ContextKey(h)!=context)return false;
        if(!edit.Current.HasKeyboardFocus||GetForegroundWindow()!=h)return false;
        if(SendInput((uint)events.Length,events,40)!=events.Length)return false;

        return true;
    }
    internal static int Command(IntPtr h,string context,string command){
        try{
            if(context=="")return 42;
            var edit=Target(h,context);
            return edit!=null&&Insert(h,context,RowId(edit),command)?41:42;
        }catch{return 42;}
    }
}
