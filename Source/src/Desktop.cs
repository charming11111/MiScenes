using System;
using System.Linq;
using System.IO;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;
using System.Windows.Automation;
using System.Diagnostics;
using System.Collections.Generic;
using System.Collections.Concurrent;
using A=System.Windows.Automation.AutomationElement;
internal partial class FlowWindow {
    sealed class Overlay:Form{
        protected override bool ShowWithoutActivation{get{return true;}}
        protected override CreateParams CreateParams{get{var p=base.CreateParams;p.ExStyle|=0x08000000|0x80|0x20;return p;}}
        public Overlay(){
            FormBorderStyle=FormBorderStyle.None;TopMost=true;ShowInTaskbar=false;
            StartPosition=FormStartPosition.Manual;DoubleBuffered=true;
            Font=new Font("Microsoft YaHei UI",11,FontStyle.Bold);
            BackColor=Color.FromArgb(26,31,46);
        }
    }
    sealed class Item{
        internal string id;
        internal Rectangle rect;
        internal A node;
        internal Point Center{get{return new Point(rect.Left+rect.Width/2,rect.Top+rect.Height/2);}}
    }
    static Rectangle Box(System.Windows.Rect r){return r.IsEmpty?Rectangle.Empty:Rectangle.Round(new RectangleF((float)r.X,(float)r.Y,(float)r.Width,(float)r.Height));}
    static readonly ControlType[] navigable={ControlType.Button,ControlType.Edit,ControlType.CheckBox,ControlType.ComboBox,ControlType.Hyperlink,ControlType.ListItem,ControlType.TabItem,ControlType.RadioButton,ControlType.TreeItem,ControlType.MenuItem};
    static List<Item> Targets(IntPtr h){
        var root=A.FromHandle(h);
        var bounds=Box(root.Current.BoundingRectangle);
        var q=new AndCondition(new PropertyCondition(A.IsOffscreenProperty,false),new PropertyCondition(A.IsEnabledProperty,true),
            new OrCondition(navigable.Select(t=>(Condition)new PropertyCondition(A.ControlTypeProperty,t)).ToArray()));
        var cache=new CacheRequest();
        cache.Add(A.BoundingRectangleProperty);cache.Add(A.IsPasswordProperty);cache.Add(A.RuntimeIdProperty);
        var items=new List<Item>();
        using(cache.Activate())foreach(A n in root.FindAll(TreeScope.Descendants,q)){
            if(n.Cached.IsPassword)continue;
            var r=Rectangle.Intersect(bounds,Box(n.Cached.BoundingRectangle));
            if(r.Width<6||r.Height<6||r.Height>bounds.Height*.85)continue;
            items.Add(new Item{rect=r,node=n,id=String.Join(".",(int[])n.GetCachedPropertyValue(A.RuntimeIdProperty))});
            if(items.Count>=800)break;
        }
        return items;
    }
    static double Score(Point a,Point b,int dir){
        double x=b.X-a.X,y=b.Y-a.Y;
        double advance=dir==0?-y:dir==1?y:dir==2?-x:x;
        if(dir>=0&&advance<4)return Double.PositiveInfinity;
        double cross=dir<2?Math.Abs(x):Math.Abs(y);
        return dir<0?x*x+y*y:advance+cross*2.5+cross*cross/advance;
    }
    static Item Near(List<Item> items,Point origin,int dir){
        return items.Where(i=>!Double.IsInfinity(Score(origin,i.Center,dir))).OrderBy(i=>Score(origin,i.Center,dir)).FirstOrDefault();
    }
    static int Snap(IntPtr h,Point p){
        if(GetForegroundWindow()!=h)return 1;
        var n=Near(Targets(h),p,-1);
        if(n!=null&&Score(p,n.Center,-1)<32*32&&GetForegroundWindow()==h&&Cursor.Position==p)Cursor.Position=n.Center;
        return 0;
    }
    // Pages: left, center, right, top, bottom. Each axis wraps independently.
    static int NextPage(int page,int direction){
        if(direction<2){
            if(page==3)return direction==0?4:1;
            if(page==4)return direction==1?3:1;
            return direction==0?3:4;
        }
        return ((page>2?1:page)+(direction==2?2:1))%3;
    }
    static bool Edge(int pos,int k){
        return k==0?pos<3:k==1?pos>=6:k==2?pos%3==0:pos%3==2;
    }
    static SceneCenter.Tile[] LaunchItems(){
        var raw=Environment.GetEnvironmentVariable("MI_DESK_APPS");
        return LaunchGrid.Normalize(String.IsNullOrEmpty(raw)?null:Json.Deserialize<SceneCenter.Tile[]>(raw));
    }
    static int OpenTile(int slot,IntPtr h){
        var src=LaunchItems()[slot].path;
        var path=LaunchGrid.Resolve(src,src.StartsWith("@")?AppCatalog.Load():null);
        if(GetForegroundWindow()!=h)return 2;
        if(LaunchGrid.Web(path)||(LaunchGrid.Local(path)&&Directory.Exists(path)))Launch(path,"");
        else if(AppCatalog.Package(path)||(LaunchGrid.Local(path)&&path.EndsWith(".exe",StringComparison.OrdinalIgnoreCase)&&File.Exists(path)))Activate(path,false);
        else return 89;
        return 0;
    }
    static GraphicsPath DeskRound(float x,float y,float w,float h,float r){
        var path=new GraphicsPath();float d=r*2;
        path.AddArc(x,y,d,d,180,90);path.AddArc(x+w-d,y,d,d,270,90);
        path.AddArc(x+w-d,y+h-d,d,d,0,90);path.AddArc(x,y+h-d,d,d,90,90);
        path.CloseFigure();return path;
    }
    static void PaintDesk(Graphics g,float zoom,string title,string mode,string[] labels,int[] codes,Icon[] icons,int sel,bool grid){
        g.ScaleTransform(zoom,zoom);g.SmoothingMode=SmoothingMode.AntiAlias;
        g.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAliasGridFit;
        var cyan=Color.FromArgb(139,222,255);var snow=Color.FromArgb(242,248,255);
        using(var bg=new LinearGradientBrush(new Rectangle(0,0,564,360),Color.FromArgb(25,47,65),Color.FromArgb(35,29,57),15f))
        using(var edge=new LinearGradientBrush(new Rectangle(0,0,564,360),cyan,Color.FromArgb(179,148,247),0f))
        using(var outline=new Pen(edge,1))
        using(var shell=DeskRound(1,1,562,358,23))
        using(var head=new Font("Microsoft YaHei UI",18,FontStyle.Bold,GraphicsUnit.Pixel))
        using(var body=new Font("Microsoft YaHei UI",15,FontStyle.Regular,GraphicsUnit.Pixel))
        using(var small=new Font("Microsoft YaHei UI",13,FontStyle.Regular,GraphicsUnit.Pixel))
        using(var fmt=new StringFormat{Alignment=StringAlignment.Center,LineAlignment=StringAlignment.Center,FormatFlags=StringFormatFlags.NoWrap,Trimming=StringTrimming.EllipsisCharacter}){
            bg.InterpolationColors=new ColorBlend{Colors=new[]{Color.FromArgb(28,53,73),Color.FromArgb(14,20,34),Color.FromArgb(40,33,65)},Positions=new[]{0f,.53f,1f}};
            g.FillRectangle(bg,0,0,564,360);g.DrawPath(outline,shell);
            Action<string,Font,Color,RectangleF> text=(str,font,color,box)=>{using(var b=new SolidBrush(color))g.DrawString(str,font,b,box,fmt);};
            using(var bar=new Pen(cyan,3){StartCap=LineCap.Round,EndCap=LineCap.Round})
                for(int j=0;j<5;j++){int h=new[]{3,7,10,5,2}[j];g.DrawLine(bar,27+5*j,31-h,27+5*j,31+h);}
            fmt.Alignment=StringAlignment.Near;text(title,head,snow,new RectangleF(60,10,300,42));
            fmt.Alignment=StringAlignment.Far;text(mode,small,cyan,new RectangleF(365,10,172,42));
            fmt.Alignment=StringAlignment.Center;
            for(int i=0;i<labels.Length;i++){
                int x=20+i%3*178,y=61+i/3*86;bool active=i==sel;
                using(var tile=DeskRound(x,y,168,76,14))
                using(var fill=new LinearGradientBrush(new Rectangle(x,y,168,76),active?Color.FromArgb(42,103,135):Color.FromArgb(18,Color.White),active?Color.FromArgb(55,65,122):Color.FromArgb(8,Color.White),25f))
                using(var stroke=new Pen(active?cyan:Color.FromArgb(25,Color.White),active?1.6f:1f)){
                    g.FillPath(fill,tile);g.DrawPath(stroke,tile);
                }
                int code=codes[i];
                if(grid&&code>=80&&code<=88&&icons!=null&&icons[code-80]!=null)
                    g.DrawIcon(icons[code-80],new Rectangle(x+72,y+10,24,24));
                else text((i+1).ToString("00"),small,active?cyan:Color.FromArgb(161,182,212),new RectangleF(x,y+9,168,24));
                text(labels[i],body,active?Color.White:Color.FromArgb(220,229,243),new RectangleF(x+7,y+32,154,33));
            }
            text(grid?"短按方向键选择    长按翻页    OK 确认    返回退出":"方向键选择    OK 确认    返回退出",small,Color.FromArgb(179,197,222),new RectangleF(0,313,564,40));
        }
    }
    static int Desktop(IntPtr h,string[] labels,int mask=1,bool grid=false){
        int result=0,sel=grid?4:0,page=1,pending=-1;var held=new Stopwatch();bool nav=false,commands=false;
        var apps=LaunchItems();
        var raw=Environment.GetEnvironmentVariable("MI_DESK_GRID");
        var gridTiles=String.IsNullOrEmpty(raw)?null:Json.Deserialize<SceneCenter.Tile[]>(raw);
        if(gridTiles!=null&&gridTiles.Length!=45)return 20;
        int[] codes=new int[9];
        Icon[] icons=null;bool requested=false;
        var original=labels;bool browser=Environment.GetEnvironmentVariable("MI_DESK_BROWSER")=="1";var phrases=LocalVoice.Read("commands.txt").Take(9).ToArray();
        string target="";bool codex=grid&&MiVoice.IsChatWindow(h);
        Item selected=null;var origin=Cursor.Position;
        var area=Screen.FromHandle(h).WorkingArea;
        if(!area.Contains(origin))origin=new Point(area.Left+area.Width/2,area.Top+area.Height/2);
        var queue=new ConcurrentQueue<int>();
        var input=Console.OpenStandardInput();
        new System.Threading.Thread(()=>{try{int key;while((key=input.ReadByte())>=0){if(queue.Count<12)queue.Enqueue(key);}}catch{}finally{queue.Enqueue(255);}}){IsBackground=true}.Start();
        using(var win=new Overlay())
        using(var timer=new Timer{Interval=35}){
            var blue=Color.FromArgb(64,110,255);var light=Color.FromArgb(49,56,76);
            win.AutoScaleMode=AutoScaleMode.None;
            float zoom;using(var g=win.CreateGraphics())zoom=Math.Min(g.DpiX/96f,Math.Min(area.Width/564f,area.Height/360f));
            int width=(int)(564*zoom),height=(int)(360*zoom);
            win.Bounds=new Rectangle(area.Left+(area.Width-width)/2,area.Top+(area.Height-height)/2,width,height);
            using(var shape=DeskRound(0,0,width,height,24*zoom))win.Region=new Region(shape);
            win.Opacity=.97;
            win.Paint+=(s,e)=>{
                if(nav){using(var pen=new Pen(blue,4))e.Graphics.DrawRectangle(pen,2,2,win.Width-5,win.Height-5);return;}
                string title=commands?"常用指令 · 插入草稿":page==0?"自定义":page==1?"常用与模式":page==2?"应用启动":page==4?"影音控制":browser?"浏览器":"系统工具";
                string mode=new[]{"← 左页","中心页","右页 →","↑ 上页","↓ 下页"}[page]+"    "+Environment.GetEnvironmentVariable("MI_DESK_MODE");
                PaintDesk(e.Graphics,zoom,grid?title:"快捷操作",grid?mode:"",labels,codes,icons,sel,grid);
            };
            Action<int> turn=nextPage=>{
                page=nextPage;pending=-1;sel=4;
                string[] context=codex?Enumerable.Range(0,9).Select(i=>i<phrases.Length?phrases[i]:"未设置").ToArray():browser?
                    new[]{"上一标签","新建标签","下一标签","页内查找","恢复关闭页","地址栏","缩小","重置缩放","放大"}:
                    new[]{"快速设置","音频输出","通知中心","截图","剪贴板","投屏","任务管理器","系统设置","显示模式"};
                labels=new string[9];commands=false;
                for(int i=0;i<9;i++){
                    int slot=page*9+i;
                    var tile=gridTiles==null?null:gridTiles[slot];
                    int code=tile==null?(page==0?((mask&(1<<i))!=0?-1:30+i):new[]{0,60,80,100,90}[page]+i):
                        tile.id==0x3002?-1:tile.id>=0x3200&&tile.id<0x3200+109?tile.id-0x3200:120+slot;
                    if(code>=100&&code<=108){
                        labels[i]=context[code-100];
                        if(codex)commands=true;else code=(browser?70:50)+code-100;
                    }else if(code>=80&&code<=88)labels[i]=apps[code-80].name;
                    else labels[i]=tile!=null?tile.name:original[i];
                    codes[i]=code;
                }
                if(codes.Any(n=>n>=80&&n<=88)&&!requested){
                    requested=true;
                    var thread=new System.Threading.Thread(()=>{
                        var found=new Icon[9];
                        try{
                            var entries=AppCatalog.Load();
                            for(int i=0;i<9;i++){
                                var path=LaunchGrid.Resolve(apps[i].path,entries);
                                if(LaunchGrid.Web(path))path=LaunchGrid.Resolve("@browser",entries);
                                if(LaunchGrid.Local(path)&&Directory.Exists(path))path=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows),"explorer.exe");
                                if(AppCatalog.Package(path)||LaunchGrid.Local(path))found[i]=AppCatalog.IconFor(path);
                            }
                            win.BeginInvoke(new Action(()=>{icons=found;win.Invalidate();}));
                        }catch{foreach(var ico in found)if(ico!=null)ico.Dispose();}
                    }){IsBackground=true};
                    thread.SetApartmentState(System.Threading.ApartmentState.STA);thread.Start();
                }
                if(commands)target=MiVoice.SafeContext(h);
                if(codes[sel]>=100&&codes[sel]<=108&&codes[sel]-100>=phrases.Length){
                    sel=Enumerable.Range(0,9).Where(i=>codes[i]<100||codes[i]>108||codes[i]-100<phrases.Length).OrderBy(i=>Math.Abs(i-4)).DefaultIfEmpty(4).First();
                }
                win.Invalidate();
            };
            if(grid)turn(1);
            var last=Stopwatch.StartNew();var refresh=Stopwatch.StartNew();
            timer.Tick+=(s,e)=>{
                if(GetForegroundWindow()!=h||last.ElapsedMilliseconds>45000){win.Close();return;}
                int k;if(!queue.TryDequeue(out k))k=-1;
                if(k>=0)last.Restart();
                if(grid&&!nav){
                    if(k==8||k==9||k==10){turn(k==8?(page==1?3:page==3?2:page==2?4:page==4?0:1):NextPage(page,k==9?2:3));return;}
                    if(k>=0&&k<4){pending=k;held.Restart();return;}
                    if(k>=128&&k<=131){
                        if(k-128!=pending)return;
                        k=pending;pending=-1;
                        if(held.ElapsedMilliseconds>=360||Edge(sel,k)){turn(NextPage(page,k));return;}
                    }else if(k>=0)pending=-1;
                    if(pending>=0&&held.ElapsedMilliseconds>=360){turn(NextPage(page,pending));return;}
                    if(k==4&&codes[sel]!=-1){
                        int code=codes[sel];
                        if(code>=100&&code<=108){
                            if(code-100>=phrases.Length)return;
                            result=MiVoice.Command(h,target,phrases[code-100]);
                        }else result=code;
                        win.Close();return;
                    }
                }
                if(k==255||k==7||k==8||k==6){win.Close();return;}
                if(!nav){
                    if(k>=0&&k<4){int next=sel+(k==0?-3:k==1?3:k==2?-1:1);if(next>=0&&next<labels.Length&&(k<2||next/3==sel/3))sel=next;win.Invalidate();}
                    if(k!=4)return;
                    if(!grid&&(mask&(1<<sel))==0){result=sel;win.Close();return;}
                    nav=true;win.Region=null;win.Opacity=1;win.BackColor=Color.Magenta;win.TransparencyKey=Color.Magenta;k=-1;win.Bounds=new Rectangle(-30000,-30000,12,12);
                }
                if(k<0&&selected!=null&&refresh.ElapsedMilliseconds<360)return;
                try{
                    var all=Targets(h);refresh.Restart();
                    var item=selected==null?null:all.FirstOrDefault(x=>x.id==selected.id);
                    bool lost=item==null;
                    if(lost)item=Near(all,origin,-1);
                    if(item==null){result=20;win.Close();return;}
                    if(k>=0&&k<4)item=Near(all,item.Center,k)??item;
                    if(k==4&&!lost&&selected.rect==item.rect&&GetForegroundWindow()==h){
                        if(!SelectElement(item.node,false))result=21;
                        win.Close();return;
                    }
                    selected=item;origin=item.Center;var r=item.rect;r.Inflate(4,4);
                    if(win.Bounds!=r){win.Bounds=r;win.Invalidate();}
                }catch{result=20;win.Close();}
            };
            timer.Start();Application.Run(win);if(icons!=null)foreach(var ico in icons)if(ico!=null)ico.Dispose();
        }
        return result;
    }
    public static int DeskMain(string[] args){
        try{
            Application.EnableVisualStyles();
            if(args[0]=="--desk-pages"){
                for(int k=0;k<4;k++){
                    int page=NextPage(1,k);
                    if(page!=new[]{3,4,0,2}[k]||NextPage(page,k^1)!=1||NextPage(NextPage(page,k),k)!=1||Edge(4,k))return 1;
                }
                if(args[1]=="catalog"){
                    var entries=AppCatalog.Load();
                    foreach(var slot in LaunchItems())Console.WriteLine(slot.name+" "+(LaunchGrid.Resolve(slot.path,entries).Length>0));
                }
                return 0;
            }
            if(args[0]=="--desk-test"){
                var list=Targets(new IntPtr(long.Parse(args[1])));
                Console.WriteLine("count="+list.Count);
                return list.Count>0&&Score(Point.Empty,new Point(10,0),3)==10?0:1;
            }
            var h=new IntPtr(long.Parse(args[1]));
            if(args[0]=="--desk-open")return OpenTile(int.Parse(args[2]),h);
            if(args[0]=="--desk-snap")return Snap(h,new Point(int.Parse(args[2]),int.Parse(args[3])));
            if(args[0]=="--desk-grid" && args.Length==12)return Desktop(h,args.Skip(3).ToArray(),int.Parse(args[2]),true);
            return Desktop(h,args.Skip(2).ToArray());
        }catch{return 20;}
    }
}
