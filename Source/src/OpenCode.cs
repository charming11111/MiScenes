using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Windows.Automation;
using System.Windows.Forms;
using A=System.Windows.Automation.AutomationElement;

partial class MiVoice {
    sealed class OpenNav:Form {
        readonly IntPtr target;
        readonly List<A> left=new List<A>(),right=new List<A>();
        int li,ri,held=-1;
        bool sessions,selected;
        readonly Timer repeat=new Timer(),watch=new Timer();
        readonly Stopwatch idle=Stopwatch.StartNew();
        protected override bool ShowWithoutActivation{get{return true;}}
        protected override CreateParams CreateParams{get{var p=base.CreateParams;p.ExStyle|=0x080000A8;return p;}}
        static bool Valid(IntPtr h){
            if(h==IntPtr.Zero||GetForegroundWindow()!=h)return false;
            int pid;GetWindowThreadProcessId(h,out pid);
            using(var p=Process.GetProcessById(pid))return p.ProcessName.Equals("opencode-desktop",StringComparison.OrdinalIgnoreCase);
        }
        static A Find(A root,string id){
            return root.FindFirst(TreeScope.Descendants,new PropertyCondition(A.AutomationIdProperty,id));
        }
        static Rectangle Box(A e){
            var b=e.Current.BoundingRectangle;
            return b.IsEmpty?Rectangle.Empty:Rectangle.Round(new RectangleF((float)b.X,(float)b.Y,(float)b.Width,(float)b.Height));
        }
        static bool Hit(IntPtr h,Point pt,bool click,int delta){
            if(GetForegroundWindow()!=h||Control.MouseButtons!=MouseButtons.None||Control.ModifierKeys!=Keys.None||GetAncestor(WindowFromPoint(pt),2)!=h)return false;
            var old=Cursor.Position;
            try{
                Cursor.Position=pt;System.Threading.Thread.Sleep(16);
                if(Cursor.Position!=pt||GetForegroundWindow()!=h||GetAncestor(WindowFromPoint(pt),2)!=h)return false;
                mouse_event(click?6u:2048u,0,0,unchecked((uint)delta),UIntPtr.Zero);
                return true;
            }finally{if(Cursor.Position==pt)Cursor.Position=old;}
        }
        public static bool FocusPrompt(IntPtr h){
            if(!Valid(h))return false;
            var prev=SetThreadDpiAwarenessContext(new IntPtr(-4));
            try{
                var root=A.FromHandle(h);
                var e=Find(root,"prompt");
                if(e==null||e.Current.ControlType!=ControlType.Edit||e.Current.IsPassword||!e.Current.IsEnabled||e.Current.IsOffscreen)return false;
                var r=Box(e);
                if(r.Width<30||r.Height<6||!Box(root).Contains(r)||GetForegroundWindow()!=h)return false;
                if(!e.Current.HasKeyboardFocus)try{e.SetFocus();}catch(InvalidOperationException){}
                for(int i=0;i<10&&GetForegroundWindow()==h;i++){
                    var f=A.FocusedElement;
                    if(f!=null&&f.Current.HasKeyboardFocus&&A.Equals(e,f))return true;
                    if(i==2&&Box(e)==r)Hit(h,new Point(r.Left+r.Width/2,r.Top+r.Height/2),true,0);
                    System.Threading.Thread.Sleep(24);
                }
                return false;
            }finally{SetThreadDpiAwarenessContext(prev);}
        }
        OpenNav(IntPtr h){
            target=h;FormBorderStyle=FormBorderStyle.None;ShowInTaskbar=false;TopMost=true;
            StartPosition=FormStartPosition.Manual;AutoScaleMode=AutoScaleMode.None;
            BackColor=Color.FromArgb(40,159,255);
        }
        A Item(){return sessions?right[ri]:left[li];}
        bool Read(A grid){
            left.Clear();right.Clear();
            foreach(A b in grid.FindAll(TreeScope.Descendants,new PropertyCondition(A.ControlTypeProperty,ControlType.Button))){
                string id=b.Current.AutomationId;
                if(id=="nav")left.Add(b);
                else if(id.StartsWith("r-ses_")||id=="new-session")right.Add(b);
            }
            li=Math.Min(li,Math.Max(0,left.Count-1));ri=Math.Min(ri,Math.Max(0,right.Count-1));
            if(right.Count==0)sessions=false;
            if(left.Count==0)sessions=true;
            return left.Count+right.Count>0;
        }
        void Mark(bool scroll){
            var b=Item();var r=Box(b);
            if(scroll){
                object p;
                if(b.TryGetCurrentPattern(ScrollItemPattern.Pattern,out p)){
                    ((ScrollItemPattern)p).ScrollIntoView();r=Box(b);
                }else if(b.Current.IsKeyboardFocusable){b.SetFocus();r=Box(b);}
            }
            if(GetForegroundWindow()!=target||r.Width<12||r.Height<8||!Box(A.FromHandle(target)).Contains(r)||b.Current.IsOffscreen){Hide();return;}
            r.Inflate(2,2);
            if(Visible&&Bounds==r)return;
            Bounds=r;
            var region=new Region(ClientRectangle);
            region.Exclude(new Rectangle(3,3,Width-6,Height-6));
            var old=Region;Region=region;if(old!=null)old.Dispose();
            if(!Visible)Show();
        }
        A lastGrid;
        readonly System.Diagnostics.Stopwatch fresh=new System.Diagnostics.Stopwatch();
        void Key(int k){
            if(GetForegroundWindow()!=target){Close();return;}
            var root=A.FromHandle(target);
            bool reuse=k<2 && repeat.Enabled && lastGrid!=null && fresh.ElapsedMilliseconds<260;
            var grid=reuse?lastGrid:Find(root,"home-grid");
            if(!reuse)lastGrid=null;
            if(grid==null){
                Hide();selected=false;
                if(k<2&&Find(root,"composer")!=null){
                    var r=Box(root);
                    Hit(target,new Point(r.Left+r.Width/2,r.Top+r.Height/2),false,k==0?120:-120);
                }
                return;
            }
            if(!reuse){
                if(!Read(grid))return;
                if(k<2){lastGrid=grid;fresh.Restart();}
            }
            if(k==4){
                repeat.Stop();
                if(!selected||!Visible){selected=true;Mark(true);return;}
                var b=Item();var r=Box(b);
                if(!Bounds.Contains(new Point(r.Left+r.Width/2,r.Top+r.Height/2))) {Mark(false);return;}
                bool toggle=false;
                if(!sessions){
                    var parent=TreeWalker.ControlViewWalker.GetParent(b);
                    var fold=parent==null?null:Find(parent,"collapse");
                    if(fold!=null&&parent.Current.AutomationId.StartsWith("hs-")){b=fold;toggle=true;}
                }
                if(!b.Current.IsEnabled||GetForegroundWindow()!=target)return;
                Hide();
                object p;
                if(b.TryGetCurrentPattern(InvokePattern.Pattern,out p))((InvokePattern)p).Invoke();
                else{
                    r=Box(b);if(r.Width>5&&r.Height>5)Hit(target,new Point(r.Left+r.Width/2,r.Top+r.Height/2),true,0);
                }
                if(sessions){selected=false;return;}
                if(!toggle)ri=0;
                System.Threading.Thread.Sleep(120);
                grid=Find(root,"home-grid");
                if(grid!=null&&Read(grid))Mark(false);
                return;
            }
            if(k==2&&left.Count>0)sessions=false;
            if(k==3&&right.Count>0)sessions=true;
            if(selected&&k<2){
                int d=k==0?-1:1;
                if(sessions)ri=Math.Max(0,Math.Min(right.Count-1,ri+d));
                else li=Math.Max(0,Math.Min(left.Count-1,li+d));
            }
            selected=true;Mark(true);
        }
        void Dispatch(int k){
            try{Key(k);}catch{lastGrid=null;repeat.Stop();Hide();selected=false;}
        }
        void Listen(){
            var hwnd=Handle;
            repeat.Tick+=(s,e)=>{if(idle.ElapsedMilliseconds>10000){repeat.Stop();return;}repeat.Interval=90;Dispatch(held);};
            watch.Interval=300;
            watch.Tick+=(s,e)=>{
                if(GetForegroundWindow()!=target||idle.ElapsedMilliseconds>20000){Close();return;}
                if(idle.ElapsedMilliseconds>5500){Hide();selected=false;}
                else if(Visible)try{Mark(false);}catch{Hide();selected=false;}
            };
            FormClosed+=(s,e)=>Application.ExitThread();
            var reader=new System.Threading.Thread(()=>{
                try{
                    string line;
                    while((line=Console.ReadLine())!=null){
                        int k;if(!int.TryParse(line,out k))continue;
                        BeginInvoke(new Action(()=>{
                            if(k>=10){if(k-10==held)repeat.Stop();return;}
                            idle.Restart();repeat.Stop();held=k;
                            if(k<2){repeat.Interval=320;repeat.Start();}
                            Dispatch(k);
                        }));
                    }
                    BeginInvoke(new Action(Close));
                }catch{}
            });
            reader.IsBackground=true;reader.Start();watch.Start();Application.Run();
        }
        public static int Run(IntPtr h){
            if(!Valid(h))return 16;
            using(var f=new OpenNav(h))f.Listen();return 0;
        }
    }
}
