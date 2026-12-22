using System;
using System.Drawing;
using System.Diagnostics;
using System.Windows.Forms;
using System.Runtime.InteropServices;
using System.Text;

internal partial class FlowWindow {
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr w,out Rectangle rect);
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr w,ref Point p);
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point p);
    [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr w,uint flag);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr w,StringBuilder text,int len);
    static bool PointStep(string k){return k=="point"||k=="rightPoint";}
    static bool TitleStep(string k){return k=="ifTitle"||k=="unlessTitle"||k=="waitTitle";}
    static string ProgramName(IntPtr w){
        int pid;GetWindowThreadProcessId(w,out pid);
        Check(pid!=Process.GetCurrentProcess().Id,"请指向其他应用");
        using(var p=Process.GetProcessById(pid))return p.ProcessName+".exe";
    }
    static Rectangle Client(IntPtr w){
        Rectangle r;var pt=Point.Empty;
        Check(GetClientRect(w,out r)&&r.Width>1&&r.Height>1&&ClientToScreen(w,ref pt),"窗口区域不可用");
        r.Location=pt;return r;
    }
    static int Scale(int n,int size){return (int)Math.Round(n*10000.0/(size-1));}
    static Point ParsePoint(string token,out string exe){
        string[] parts=token.Split('|');int x=0,y=0;
        Check(parts.Length==3&&parts[0].Length>4&&parts[0].EndsWith(".exe",StringComparison.OrdinalIgnoreCase)
          &&int.TryParse(parts[1],out x)&&int.TryParse(parts[2],out y)&&x>=0&&y>=0&&x<=10000&&y<=10000,"请重新拾取窗口位置");
        exe=parts[0];return new Point(x,y);
    }
    static Point Project(Point p,Rectangle r){
        return new Point(r.X+(int)Math.Round(p.X*(r.Width-1.0)/10000),r.Y+(int)Math.Round(p.Y*(r.Height-1.0)/10000));
    }
    void PickPoint(){
        var step=Current;
        Report("3 秒内把指针移至目标位置，无需点击。Esc 取消。");
        var timer=new Timer{Interval=100};int ticks=0;
        timer.Tick+=(s,e)=>{
            if(IsDisposed||running||Current!=step||!PointStep(step.kind)||GetAsyncKeyState(27)<0){
                timer.Dispose();if(!IsDisposed)Report("已取消拾取");return;
            }
            if(++ticks<30)return;
            timer.Dispose();
            try{
                var p=Cursor.Position;var w=GetAncestor(WindowFromPoint(p),2);
                var r=Client(w);Check(r.Contains(p),"请选择窗口内容区域");
                val.Text=ProgramName(w)+"|"+Scale(p.X-r.X,r.Width)+"|"+Scale(p.Y-r.Y,r.Height);
                Report("位置已保存。请先用单步测试核对目标。");
            }catch(Exception ex){Report(ex.Message,true);}
        };timer.Start();
    }
    void RecordPoints(){
        Check(list.Items.Count<32,"最多 32 步");
        if(MessageBox.Show(this,"确认后，3 秒内将鼠标移到目标窗口。蓝色遮罩出现后，依次点左键或右键标记位置。录制不会操作原窗口。按 Enter 加入步骤，Esc 放弃。","录制窗口内点击",MessageBoxButtons.OKCancel)!=DialogResult.OK)return;
        var timer=new Timer{Interval=3000};
        Enabled=false;
        timer.Tick+=(s,e)=>{
            timer.Dispose();
            if(IsDisposed)return;
            try{
                var pos=Cursor.Position;var w=GetAncestor(WindowFromPoint(pos),2);
                var area=Client(w);var exe=ProgramName(w);
                Check(area.Contains(pos)&&area.Width>120&&area.Height>80,"请指向目标窗口内容区域");
                var recorded=new System.Collections.Generic.List<FlowStep>();
                using(var overlay=new Form{StartPosition=FormStartPosition.Manual,FormBorderStyle=FormBorderStyle.None,
                    Bounds=area,BackColor=Color.RoyalBlue,Opacity=.31,TopMost=true,Cursor=Cursors.Cross,KeyPreview=true}){
                    var label=new Label{AutoSize=true,BackColor=Color.Navy,ForeColor=Color.White,Enabled=false,
                        Text="记录点击  ·  Enter 保存  /  Esc 放弃",Font=Font};
                    overlay.Controls.Add(label);
                    overlay.KeyDown+=(sender,args)=>{
                        if(args.KeyCode==Keys.Escape)overlay.DialogResult=DialogResult.Cancel;
                        if(args.KeyCode==Keys.Enter)overlay.DialogResult=DialogResult.OK;
                    };
                    overlay.Deactivate+=(sender,args)=>{if(overlay.DialogResult==DialogResult.None)overlay.DialogResult=DialogResult.Cancel;};
                    overlay.MouseDown+=(sender,args)=>{
                        if(args.Button!=MouseButtons.Left&&args.Button!=MouseButtons.Right)return;
                        if(list.Items.Count+recorded.Count>=32){label.Text="已到 32 步上限，Enter 保存";return;}
                        recorded.Add(new FlowStep{kind=args.Button==MouseButtons.Left?"point":"rightPoint",
                            value=exe+"|"+Scale(args.X,area.Width)+"|"+Scale(args.Y,area.Height)});
                        label.Text="已记录 "+recorded.Count+" 次  ·  Enter 保存  /  Esc 放弃";
                    };
                    if(overlay.ShowDialog()!=DialogResult.OK||recorded.Count==0)return;
                    Check(Client(w)==area&&ProgramName(w)==exe,"目标窗口已变化，请重新录制");
                    foreach(var step in recorded)list.Items.Add(step);
                    list.SelectedIndex=list.Items.Count-1;
                    Report("已加入 "+recorded.Count+" 个位置。必要时请在步骤间添加等待。");
                }
            }catch(Exception ex){Report(ex.Message,true);}
            finally{Enabled=true;Activate();}
        };timer.Start();
    }
    static void ClickPoint(IntPtr w,FlowStep s){
        string exe;var relative=ParsePoint(s.value,out exe);
        Check(w!=IntPtr.Zero&&GetForegroundWindow()==w&&String.Equals(ProgramName(w),exe,StringComparison.OrdinalIgnoreCase),"目标程序或前台窗口已变化");
        var area=Client(w);var p=Project(relative,area);var old=Cursor.Position;
        Check(GetAncestor(WindowFromPoint(p),2)==w,"位置被其他窗口遮挡");
        foreach(int key in new[]{1,2,16,17,18,91,92})Check(GetAsyncKeyState(key)>=0,"请松开鼠标和修饰键");
        try{
            Cursor.Position=p;Pause(55);
            Check(Cursor.Position==p&&GetForegroundWindow()==w&&Client(w)==area&&GetAncestor(WindowFromPoint(p),2)==w,"鼠标或窗口已移动");
            uint flag=s.kind=="point"?2u:8u;
            var events=new[]{new Input{mouseFlags=flag},new Input{mouseFlags=flag*2}};
            uint sent=SendInput(2,events,40);
            if(sent==1)MouseEvent(flag*2,0,0,0,UIntPtr.Zero);
            Check(sent==2,"未能点击目标");
        }finally{if(Cursor.Position==p)Cursor.Position=old;}
    }
    static bool TitleAction(IntPtr w,FlowStep step){
        var watch=Stopwatch.StartNew();
        do{
            Check(w!=IntPtr.Zero&&GetForegroundWindow()==w,"目标窗口已变化");
            var t=new StringBuilder(2048);
            Check(GetWindowText(w,t,t.Capacity)>0,"无法读取窗口标题");
            bool match=t.ToString().IndexOf(step.value.Trim(),StringComparison.OrdinalIgnoreCase)>=0;
            if(step.kind!="waitTitle")return step.kind=="ifTitle"?match:!match;
            if(match)return true;
            Pause(100);
        }while(watch.ElapsedMilliseconds<10000);
        throw new Exception("等待窗口标题超时");
    }
}
