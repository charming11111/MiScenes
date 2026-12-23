using System;
using System.Linq;
using System.IO;
using System.Drawing;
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
            win.Bounds=new Rectangle(area.Left+(area.Width-540)/2,area.Top+(area.Height-302)/2,540,302);
            win.Paint+=(s,e)=>{
                if(nav){using(var pen=new Pen(blue,4))e.Graphics.DrawRectangle(pen,2,2,win.Width-5,win.Height-5);return;}
                var flags=TextFormatFlags.HorizontalCenter|TextFormatFlags.VerticalCenter|TextFormatFlags.EndEllipsis|TextFormatFlags.NoPrefix;
                TextRenderer.DrawText(e.Graphics,grid?((commands?"常用指令 · 插入草稿":page==0?"自定义":page==1?"常用与模式":page==2?"应用启动":page==4?"影音控制":browser?"浏览器":"系统工具")+"    "+new[]{"← 左页","中心","右页 →","↑ 上页","↓ 下页"}[page]+"    ·    "+Environment.GetEnvironmentVariable("MI_DESK_MODE")):"快捷操作",win.Font,new Rectangle(0,5,540,40),Color.White,flags);
                for(int i=0;i<labels.Length;i++){
                    var r=new Rectangle(18+(i%3)*170,50+(i/3)*70,162,62);
                    using(var brush=new SolidBrush(i==sel?blue:light))e.Graphics.FillRectangle(brush,r);
                    if(grid&&codes[i]>=80&&codes[i]<=88&&icons!=null&&icons[codes[i]-80]!=null){
                        e.Graphics.DrawIcon(icons[codes[i]-80],new Rectangle(r.Left+10,r.Top+17,28,28));r.X+=40;r.Width-=45;
                    }
                    TextRenderer.DrawText(e.Graphics,labels[i],win.Font,r,Color.White,flags);
                }
                TextRenderer.DrawText(e.Graphics,grid?"长按方向翻页    短按选格    OK 确认    返回退出":"方向键选择     OK 确认     返回退出",win.Font,new Rectangle(0,257,540,37),Color.LightSteelBlue,flags);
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
                    nav=true;win.BackColor=Color.Magenta;win.TransparencyKey=Color.Magenta;k=-1;win.Bounds=new Rectangle(-30000,-30000,12,12);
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
