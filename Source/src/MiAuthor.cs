using System;
using System.Windows;
using System.Windows.Automation;
using System.Runtime.InteropServices;
using System.Threading;
using A=System.Windows.Automation.AutomationElement;

class MiAuthor {
    [StructLayout(LayoutKind.Sequential)] struct Pos {public int x,y;}
    [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Pos p);
    [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h,int kind);
    [DllImport("user32.dll")] static extern bool SetCursorPos(int x,int y);
    [DllImport("user32.dll")] static extern bool GetCursorPos(out Pos p);
    [DllImport("user32.dll")] static extern short GetAsyncKeyState(int k);
    [DllImport("user32.dll")] static extern void mouse_event(uint f,uint x,uint y,uint data,UIntPtr extra);
    static bool Ready(IntPtr h,Pos p){
        foreach(int key in new[]{1,2,4,16,17,18,91,92}) if(GetAsyncKeyState(key)<0)return false;
        return GetForegroundWindow()==h && GetAncestor(WindowFromPoint(p),2)==h;
    }
    static int Main(string[] args){
        SetProcessDPIAware();
        int result=10;
        for(int attempt=0;attempt<5;attempt++){
            if(attempt>0)Thread.Sleep(110+attempt*25);
            result=LocateAndOpen(args);
            // Retry transient accessibility failures only before any mouse click.
            if(result!=4 && result!=5 && result!=6 && result!=7 && result!=10 && result!=15)break;
        }
        return result;
    }
    static int LocateAndOpen(string[] args){
        bool dispatched=false;
        try{
            var h=new IntPtr(long.Parse(args[0]));
            bool probe=Array.IndexOf(args,"--probe")>=0;
            if(!probe && Array.IndexOf(args,"--open")<0)return 2;
            if(!probe && GetForegroundWindow()!=h)return 2;
            var root=A.FromHandle(h);
            if(!root.Current.Name.Contains("抖音"))return 3;
            var cond=new PropertyCondition(A.ControlTypeProperty,ControlType.Document);
            var doc=root.FindFirst(TreeScope.Descendants,cond);
            
            if(doc==null)return 4;
            var url=doc.GetCurrentPropertyValue(ValuePattern.ValueProperty) as string;
            Uri u;
            bool site=Uri.TryCreate(url,UriKind.Absolute,out u) && u.Scheme=="https" && (u.Host=="douyin.com"||u.Host.EndsWith(".douyin.com"));
            if(probe)Console.WriteLine("site={0} docTitle={1}",site,doc.Current.Name.Contains("抖音"));
            if(!site)return 5;
            Rect b=doc.Current.BoundingRectangle;
            var cache=new CacheRequest();
            cache.Add(A.NameProperty); cache.Add(A.BoundingRectangleProperty);cache.Add(A.IsOffscreenProperty);
            Rect hit=Rect.Empty;string name=null;
            using(cache.Activate()){
                var nodes=doc.FindAll(TreeScope.Descendants,new OrCondition(new PropertyCondition(A.ControlTypeProperty,ControlType.Text),new PropertyCondition(A.ControlTypeProperty,ControlType.Hyperlink)));
                foreach(A e in nodes){
                    var v=e.Cached;
                    Rect r=v.BoundingRectangle;
                    if(v.IsOffscreen||r.IsEmpty||r.Width<10||r.Height<9||r.Height>90||r.Width>b.Width*.45||!b.Contains(r))continue;
                    string n=(v.Name??"").Trim();
                    if(!n.StartsWith("@")||n.Length<2||n.Length>50||r.Left>b.Left+b.Width*.4||r.Top<b.Top+b.Height*.45)continue;
                    if(probe)Console.WriteLine("candidate {0}",r);
                    if(name!=null && (name!=n||!hit.IntersectsWith(r)))return 6;
                    hit=r;name=n;
                }
            }
            if(name==null)return 7;
            Pos p=new Pos{x=(int)(hit.Left+Math.Min(32,hit.Width/2)),y=(int)(hit.Top+hit.Height/2)},old,cur;
            if(probe)return 0;
            if(!Ready(h,p)||!GetCursorPos(out old)||!SetCursorPos(p.x,p.y))return 8;
            try{
                Thread.Sleep(60);
                var el=A.FromPoint(new Point(p.x,p.y));
                if(!Ready(h,p)||!GetCursorPos(out cur)||!cur.Equals(p))return 9;
                if(el==null||el.Current.Name.Trim()!=name)return 15;
                if(!Ready(h,p)||!GetCursorPos(out cur)||!cur.Equals(p))return 9;
                dispatched=true;
                mouse_event(2,0,0,0,UIntPtr.Zero);
                Thread.Sleep(45);
                mouse_event(4,0,0,0,UIntPtr.Zero);
                Thread.Sleep(80);
            }finally{if(GetCursorPos(out cur)&&cur.Equals(p))SetCursorPos(old.x,old.y);}
            return 0;
        }catch{return dispatched?9:10;}
    }
}
