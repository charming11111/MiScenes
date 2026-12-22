using System;
using System.IO;
using System.Collections.Generic;
using System.Drawing;
using System.Diagnostics;
using System.Windows.Forms;
using System.Windows.Automation;
using System.Runtime.InteropServices;
using System.Linq;
using System.Text.RegularExpressions;
using A=System.Windows.Automation.AutomationElement;

internal partial class FlowWindow {
    static bool ElementStep(string k){return k=="click"||k=="focus"||k=="ready"||k=="if"||k=="unless";}
    static bool Targeted(string k){return PointStep(k)||TitleStep(k)||k=="keys"||k=="text"||k=="mouse"||ElementStep(k);}
    static bool Matches(A e,string token){
        if(token.Length==0)return false;
        return token[0]=='#'?e.Current.AutomationId==token.Substring(1):e.Current.Name==token.TrimStart('=');
    }
    static A Locate(IntPtr h,string token){
        var root=A.FromHandle(h);
        var query=new PropertyCondition(token[0]=='#'?A.AutomationIdProperty:A.NameProperty,token[0]=='#'?token.Substring(1):token.TrimStart('='));
        A found=null;
        foreach(A el in root.FindAll(TreeScope.Descendants,query)){
            if(el.Current.IsOffscreen||!el.Current.IsEnabled||el.Current.IsPassword||el.Current.BoundingRectangle.IsEmpty)continue;
            Check(found==null,"出现多个同名控件，请使用唯一 ID");
            found=el;
        }
        return found;
    }
    internal static bool SelectElement(A e,bool focus){
        object pattern;
        if(e==null||e.Current.IsOffscreen||!e.Current.IsEnabled||e.Current.IsPassword)return false;
        if(focus||e.Current.ControlType==ControlType.Edit){if(!e.Current.IsKeyboardFocusable)return false;e.SetFocus();return true;}
        if(e.TryGetCurrentPattern(InvokePattern.Pattern,out pattern)){((InvokePattern)pattern).Invoke();return true;}
        if(e.TryGetCurrentPattern(TogglePattern.Pattern,out pattern)){((TogglePattern)pattern).Toggle();return true;}
        if(e.TryGetCurrentPattern(SelectionItemPattern.Pattern,out pattern)){((SelectionItemPattern)pattern).Select();return true;}
        if(e.TryGetCurrentPattern(ExpandCollapsePattern.Pattern,out pattern)){
            var p=(ExpandCollapsePattern)pattern;
            if(p.Current.ExpandCollapseState==ExpandCollapseState.Collapsed)p.Expand();else p.Collapse();return true;
        }
        return false;
    }
    static bool ElementAction(FlowStep step,IntPtr h){
        var timer=Stopwatch.StartNew();bool test=step.kind=="if"||step.kind=="unless";
        do{
            Check(h!=IntPtr.Zero&&GetForegroundWindow()==h,"目标窗口已变化");
            var el=Locate(h,step.value);
            if(test)return (el!=null)==(step.kind=="if");
            if(el!=null){
                Check(GetForegroundWindow()==h&&Matches(el,step.value),"目标已变化");
                Check(step.kind=="ready"||SelectElement(el,step.kind=="focus"),"控件不支持此操作");
                return true;
            }
            Pause(120);
        }while(timer.ElapsedMilliseconds<6000);
        throw new Exception("等待控件超时");
    }
    void PickElement(){
        Report("3 秒内将鼠标放在目标控件上，无需点击。");
        var timer=new Timer{Interval=3000};
        timer.Tick+=(s,e)=>{
            timer.Dispose();
            if(IsDisposed||Current==null||!ElementStep(Current.kind))return;
            try{
                var p=Cursor.Position;var item=A.FromPoint(new System.Windows.Point(p.X,p.Y));
                for(int i=0;i<6&&item!=null;i++,item=TreeWalker.ControlViewWalker.GetParent(item)){
                    Check(!item.Current.IsPassword&&item.Current.ProcessId!=Process.GetCurrentProcess().Id,"请指向其他应用中的非密码控件");
                    if(item.Current.ControlType==ControlType.Text)continue;
                    var id=item.Current.AutomationId;var name=item.Current.Name;
                    if(!String.IsNullOrWhiteSpace(id)){val.Text="#"+id;return;}
                    if(!String.IsNullOrWhiteSpace(name)){val.Text="="+name;return;}
                }
                Report("无法识别，请手动输入名称。",true);
            }catch(Exception ex){Report(ex.Message,true);}
        };timer.Start();
    }
    static void InsertText(IntPtr h,string template){
        Check(h!=IntPtr.Zero&&GetForegroundWindow()==h,"请先选择目标窗口");
        var edit=A.FocusedElement;object pattern;
        Check(edit!=null&&edit.Current.HasKeyboardFocus&&!edit.Current.IsPassword&&edit.Current.IsEnabled&&
            (edit.Current.ControlType==ControlType.Edit||edit.Current.ControlType==ControlType.Document),"请先聚焦可编辑文本框");
        if(edit.TryGetCurrentPattern(ValuePattern.Pattern,out pattern))Check(!((ValuePattern)pattern).Current.IsReadOnly,"只读输入框");
        else Check(edit.Current.ControlType==ControlType.Edit,"无法确认可编辑状态");
        string data=Regex.Replace(template,@"\{(date|time|clipboard|selection)\}",m=>{
            switch(m.Groups[1].Value){
                case "date":return DateTime.Now.ToString("yyyy-MM-dd");
                case "time":return DateTime.Now.ToString("HH:mm");
                case "clipboard":
                    string clip=null;var t=new System.Threading.Thread(()=>{try{clip=Clipboard.GetText();}catch{}});
                    t.SetApartmentState(System.Threading.ApartmentState.STA);t.Start();Check(t.Join(1200)&&clip!=null,"剪贴板不可用");return clip;
                default:object p;Check(edit.TryGetCurrentPattern(TextPattern.Pattern,out p),"目标不支持读取选择内容");
                    return String.Concat(((TextPattern)p).GetSelection().Select(x=>x.GetText(2049)));
            }
        });
        data=data.Replace("\r\n","\n");
        Check(data.Length<=4096&&!data.Any(c=>Char.IsControl(c)&&c!='\n'),"文字过长或包含不可用控制字符");
        foreach(int k in new[]{16,17,18,91,92})Check(GetAsyncKeyState(k)>=0,"请松开键盘修饰键");
        for(int j=0;j<data.Length;j+=32){
            Check(GetForegroundWindow()==h&&edit.Current.HasKeyboardFocus&&!edit.Current.IsPassword,"焦点已改变");
            var input=new List<Input>();
            foreach(char ch in data.Skip(j).Take(32)){
                input.Add(new Input{type=1,scan=ch,flags=4});input.Add(new Input{type=1,scan=ch,flags=6});
            }
            Check(SendInput((uint)input.Count,input.ToArray(),40)==input.Count,"输入失败");
        }
    }
    static void Mouse(string name,IntPtr h){
        Check(GetForegroundWindow()==h&&h!=IntPtr.Zero,"目标窗口已变化");
        uint flag=name=="上滚"||name=="下滚"?2048u:0;
        uint side=name=="X1"?1u:name=="X2"?2u:0;
        if(flag!=0){MouseEvent(flag,0,0,name=="上滚"?120u:unchecked((uint)-120),UIntPtr.Zero);return;}
        Check(side>0,"仅支持 X1、X2、上滚、下滚");
        MouseEvent(128,0,0,side,UIntPtr.Zero);MouseEvent(256,0,0,side,UIntPtr.Zero);
    }
    [DllImport("user32.dll",EntryPoint="mouse_event")]static extern void MouseEvent(uint flags,int x,int y,uint data,UIntPtr info);
    void ExtendedEditor(){
        if(ElementStep(Current.kind)){PickElement();return;}
        using(var f=new Form{Text="预设文字 · 仅输入，不按回车",Font=Font,StartPosition=FormStartPosition.CenterParent,ClientSize=new Size(505,252)}){
            var box=new TextBox{Text=val.Text.Replace("\\n",Environment.NewLine),Multiline=true,ScrollBars=ScrollBars.Vertical,Bounds=new Rectangle(12,12,480,155)};
            f.Controls.Add(box);
            f.Controls.Add(new Label{Text="{date}   {time}   {clipboard}   {selection}",Bounds=new Rectangle(12,177,480,28)});
            Btn(f,"确定",374,206,112,()=>{val.Text=box.Text.Replace("\r\n","\\n");f.Close();},true);
            f.BackColor=StudioStyle.Paper;f.ForeColor=StudioStyle.Ink;StudioStyle.Apply(f);f.ShowDialog(this);
        }
    }
    void RecordSeries(){
        using(var f=new Form{Text="录制连续快捷键 · 仅本窗口生效",Font=Font,StartPosition=FormStartPosition.CenterParent,ClientSize=new Size(468,304),KeyPreview=true}){
            var desc=new Label{Text="在此窗口依次按组合键或功能键，滚动滚轮或按鼠标侧键。\n自动保留间隔，不采集普通文字。Esc 取消。",Bounds=new Rectangle(15,12,448,56)};
            var rows=new ListBox{Bounds=new Rectangle(15,72,438,164)};f.Controls.AddRange(new Control[]{desc,rows});
            var timer=new Stopwatch();
            Action<string,string> append=(kind,value)=>{
                if(rows.Items.Count+list.Items.Count+(timer.IsRunning?2:1)>32)return;
                if(timer.IsRunning)rows.Items.Add(new FlowStep{kind="delay",value=Math.Min(5000,timer.ElapsedMilliseconds).ToString()});
                rows.Items.Add(new FlowStep{kind=kind,value=value});timer.Restart();rows.TopIndex=rows.Items.Count-1;
            };
            var held=new HashSet<Keys>();
            f.KeyUp+=(s,e)=>held.Remove(e.KeyCode);
            f.KeyDown+=(s,e)=>{
                if(e.KeyCode==Keys.Escape){f.Close();return;}
                e.SuppressKeyPress=true;
                if(!held.Add(e.KeyCode)||new[]{Keys.Menu,Keys.ShiftKey,Keys.ControlKey,Keys.LWin,Keys.RWin}.Contains(e.KeyCode))return;
                if(!e.Alt&&!e.Control&&!(e.KeyCode>=Keys.F1&&e.KeyCode<=Keys.F24)&&!(e.KeyValue>=33&&e.KeyValue<=40))return;
                append("keys",new KeysConverter().ConvertToInvariantString(e.KeyData));
            };
            rows.MouseWheel+=(s,e)=>append("mouse",e.Delta>0?"上滚":"下滚");
            rows.MouseDown+=(s,e)=>{if(e.Button==MouseButtons.XButton1||e.Button==MouseButtons.XButton2)append("mouse",e.Button==MouseButtons.XButton1?"X1":"X2");};
            Btn(f,"加入步骤",335,248,118,()=>{foreach(FlowStep x in rows.Items)list.Items.Add(x);f.Close();},true);
            f.BackColor=StudioStyle.Paper;f.ForeColor=StudioStyle.Ink;StudioStyle.Apply(f);f.ShowDialog(this);
        }
    }
}
