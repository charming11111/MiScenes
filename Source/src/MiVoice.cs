using System;
using System.Diagnostics;
using System.Threading;
using System.Runtime.InteropServices;
using System.Windows.Automation;
using A=System.Windows.Automation.AutomationElement;
partial class MiVoice {
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
    static bool IsOwner(IntPtr h,params string[] names){
        if(GetForegroundWindow()!=h)return false;
        int id;GetWindowThreadProcessId(h,out id);
        using(var p=Process.GetProcessById(id))return Array.Exists(names,s=>s.Equals(p.ProcessName,StringComparison.OrdinalIgnoreCase));
    }
    static A ById(A root,string key){
        return root.FindFirst(TreeScope.Descendants,new PropertyCondition(A.AutomationIdProperty,key));
    }
    static int FocusGroup(IntPtr h,bool all){
        if(!IsOwner(h,"StartMenuExperienceHost"))return 2;
        var root=A.FromHandle(h);
        var tree=TreeWalker.ControlViewWalker;
        A group=ById(root,all?"AllListHeading":"PinnedList");
        if(group==null)return 4;
        if(all)group=tree.GetNextSibling(group);
        for(int i=0;i<24&&group!=null&&GetForegroundWindow()==h;i++){
            A item=group.FindFirst(TreeScope.Descendants,new AndCondition(
                new PropertyCondition(A.ControlTypeProperty,ControlType.ListItem),
                new PropertyCondition(A.IsKeyboardFocusableProperty,true)));
            if(item!=null&&item.Current.IsEnabled){
                object scroll;
                if(item.TryGetCurrentPattern(ScrollItemPattern.Pattern,out scroll))((ScrollItemPattern)scroll).ScrollIntoView();
                if(GetForegroundWindow()!=h)return 2;
                item.SetFocus();return 0;
            }
            if(!all)break;
            group=tree.GetNextSibling(group);
        }
        return 4;
    }
    static void SearchReport(string stage){
        try{
            string dir=System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"MiScenes");
            System.IO.File.AppendAllText(System.IO.Path.Combine(dir,"search-voice.log"),DateTime.Now.ToString("HH:mm:ss ")+stage+Environment.NewLine);
        }catch{}
    }
    static bool Chord(int key,bool alt){
        foreach(var k in new[]{16,17,18,91,92,key})if(GetAsyncKeyState(k)<0)return false;
        ushort[] keys=alt?new ushort[]{91,18,(ushort)key}:new ushort[]{91,(ushort)key};
        var ev=new KeyInput[keys.Length*2];
        for(int i=0;i<keys.Length;i++){
            ev[i]=new KeyInput{type=1,key=keys[i],flags=i==0?1u:0u};
            ev[ev.Length-1-i]=new KeyInput{type=1,key=keys[i],flags=i==0?3u:2u};
        }
        return SendInput((uint)ev.Length,ev,40)==ev.Length;
    }
    [DllImport("user32.dll")] static extern IntPtr GetKeyboardLayout(int thread);
    [DllImport("user32.dll")] static extern int GetKeyboardLayoutList(int count,[Out] IntPtr[] layouts);
    [DllImport("user32.dll",EntryPoint="SendMessageTimeoutW")]
    static extern IntPtr LayoutMessage(IntPtr window,uint message,IntPtr flags,IntPtr layout,uint options,uint timeout,out IntPtr result);
    sealed class SearchLanguage:IDisposable{
        readonly IntPtr window,original;
        readonly int thread,pid;
        IntPtr applied;
        void Switch(IntPtr layout){
            IntPtr result;
            LayoutMessage(window,0x50,IntPtr.Zero,layout,2,300,out result);
            for(int i=0;i<15&&GetKeyboardLayout(thread)!=layout;i++)Thread.Sleep(20);
        }
        public SearchLanguage(IntPtr h){
            window=h;
            thread=GetWindowThreadProcessId(h,out pid);
            original=GetKeyboardLayout(thread);
            if(original==IntPtr.Zero||(original.ToInt64()&65535)==0x804)return;
            var layouts=new IntPtr[64];
            int count=GetKeyboardLayoutList(layouts.Length,layouts);
            for(int i=0;i<count;i++){
                if((layouts[i].ToInt64()&65535)!=0x804)continue;
                if(GetForegroundWindow()!=h)return;
                applied=layouts[i];Switch(applied);
                SearchReport("Chinese layout="+(GetKeyboardLayout(thread)==applied));
                break;
            }
        }
        public void Dispose(){
            int id;
            if(applied!=IntPtr.Zero&&GetWindowThreadProcessId(window,out id)==thread&&id==pid&&GetKeyboardLayout(thread)==applied){
                Switch(original);SearchReport("layout restored="+(GetKeyboardLayout(thread)==original));
            }
        }
    }
    static int SearchVoice(IntPtr h,ManualResetEvent released){
        if(!IsOwner(h,"SearchHost","SearchApp"))return 2;
        SearchReport("requested");
        var edit=ById(A.FromHandle(h),"SearchTextBox");
        if(edit==null||edit.Current.IsPassword||!edit.Current.IsEnabled||GetForegroundWindow()!=h)return 53;
        if(!edit.Current.HasKeyboardFocus){edit.SetFocus();Thread.Sleep(65);}
        if(!edit.Current.HasKeyboardFocus||GetForegroundWindow()!=h)return 53;
        return FieldVoice(h,false);
    }
    static bool Match(string n,bool stop){
        string label=(n??"").Trim().ToLowerInvariant();
        return stop ? label=="停止听写"||label=="stop dictation"||label=="stop dictating" :
          label=="听写"||label=="dictate"||label=="start dictation";
    }
    static bool Submit(string n,bool panel){
        return (panel&&(n=="下一步"||n=="下一题"||n=="Next"))||n=="发送"||n=="Send"||n=="Send message"||n=="发送消息"||(!panel&&(n=="引导"||n=="Steer"));
    }
    static bool ThreadRow(string c){
        return c.Contains("sidebar-item")&&c.Contains("app-action-sidebar-thread-selected")&&!c.Contains("folder-row");
    }
    static bool Entry(A e){
        if(!e.Cached.ClassName.Contains("sidebar-item")||ThreadRow(e.Cached.ClassName)||Folder(e.Cached.ClassName))return false;
        switch(e.Cached.Name){
            case "新聊天":case "新对话":case "dot":case "资料空间":case "插件":case "代码审查":case "更多":
            case "New chat":case "Library":case "Plugins":case "Code review":case "More":return true;
            default:return false;
        }
    }
    static bool Folder(string c){return c.Contains("sidebar-item")&&c.Contains("group/folder-row");}
    static bool Current(string c){return c.Contains("[--color-text:var(--color-text-emphasis)]");}
    static bool More(string name){
        return System.Text.RegularExpressions.Regex.IsMatch(name.Trim(),@"^(显示更多|展开显示|展开更多|加载更多|查看更多|显示全部|展开全部|查看全部|收起|折叠|显示较少|Show more|Show less|Show all|Load more)(对话|聊天|会话|线程)?(\s*[（(]?\d+[)）]?)?[.…]*$",System.Text.RegularExpressions.RegexOptions.IgnoreCase);
    }
    static bool Extra(A e){
        return !ThreadRow(e.Cached.ClassName)&&!Folder(e.Cached.ClassName)&&More(e.Cached.Name);
    }
    static string Marker(IntPtr h){return System.IO.Path.Combine(System.IO.Path.GetTempPath(),"MiScenes-row-"+h+".txt");}
    static string RowId(A e){return String.Join(".",e.GetRuntimeId());}
    static string ReadMark(IntPtr h){
        try{
            var path=Marker(h);
            if((DateTime.UtcNow-System.IO.File.GetLastWriteTimeUtc(path)).TotalSeconds<20)return System.IO.File.ReadAllText(path);
        }catch{}
        return "";
    }
    static System.Collections.Generic.List<A> Sidebar(A root){
        var cache=new CacheRequest();cache.Add(A.IsKeyboardFocusableProperty);cache.Add(A.NameProperty);cache.Add(A.ClassNameProperty);cache.Add(A.BoundingRectangleProperty);cache.Add(A.IsOffscreenProperty);
        var rows=new System.Collections.Generic.List<A>();var b=root.Current.BoundingRectangle;
        using(cache.Activate()){
            foreach(A e in root.FindAll(TreeScope.Descendants,new PropertyCondition(A.ControlTypeProperty,ControlType.Button))){
                var r=e.Cached.BoundingRectangle;
                if(r.IsEmpty||r.Width<30||r.Height<=0||r.Left<b.Left||r.Left>b.Left+b.Width*.45)continue;
                if(!Extra(e)&&(r.Width<100||(!ThreadRow(e.Cached.ClassName)&&!Folder(e.Cached.ClassName)&&!Entry(e))))continue;
                if(!e.Cached.IsKeyboardFocusable)continue;
                rows.Add(e);
            }
        }
        var anchor=rows.Find(e=>Folder(e.Cached.ClassName)||ThreadRow(e.Cached.ClassName)||Entry(e));
        if(anchor==null)return rows;
        var bounds=anchor.Cached.BoundingRectangle;
        rows.RemoveAll(e=>Extra(e)&&(e.Cached.BoundingRectangle.Left<bounds.Left-8||e.Cached.BoundingRectangle.Right>bounds.Right+12));
        rows.Sort((a,z)=>Entry(a)!=Entry(z)?(Entry(a)?-1:1):a.Cached.BoundingRectangle.Top.CompareTo(z.Cached.BoundingRectangle.Top));
        return rows;
    }
    [DllImport("user32.dll")] static extern int GetMessageTime();
    sealed class Ring:System.Windows.Forms.Form{
        protected override bool ShowWithoutActivation{get{return true;}}
        protected override System.Windows.Forms.CreateParams CreateParams{
            get{var cp=base.CreateParams;cp.ExStyle|=0x080800A0;return cp;}
        }
        void Frame(System.Drawing.Rectangle target){
            Bounds=target;
            var region=new System.Drawing.Region(ClientRectangle);
            region.Exclude(new System.Drawing.Rectangle(4,3,Width-7,Height-6));Region=region;
        }
        IntPtr ownerWindow;
        string token;
        A tracked;
        System.Collections.Generic.List<A> items;
        int position=-1;
        bool moving;
        void LoadItems(){
            var root=A.FromHandle(ownerWindow);
            bool q=token.StartsWith("q:");
            items=q?QuestionRows(root):Sidebar(root);
            string key=token.Split('_')[0];
            position=items==null?-1:items.FindIndex(e=>(q?QuestionId(e):RowId(e))==key);
            tracked=position<0?null:items[position];
        }
        readonly Stopwatch itemAge=Stopwatch.StartNew();
        protected override void WndProc(ref System.Windows.Forms.Message m){
            if(m.Msg==0x8051){
                if(m.LParam!=ownerWindow||moving||unchecked((uint)(Environment.TickCount-GetMessageTime()))>65)return;
                moving=true;
                try{
                    if(GetForegroundWindow()!=ownerWindow||ReadMark(ownerWindow)!=token)return;
                    if(items==null||token.StartsWith("q:")||itemAge.ElapsedMilliseconds>380){LoadItems();itemAge.Restart();}
                    int next=position+(m.WParam.ToInt32()==30?-1:1);
                    if(position<0||next<0||next>=items.Count)return;
                    var row=items[next];
                    if(!row.Current.IsEnabled)return;
                    object scroll;
                    if(row.Current.IsOffscreen&&row.TryGetCurrentPattern(ScrollItemPattern.Pattern,out scroll))
                        ((ScrollItemPattern)scroll).ScrollIntoView();
                    var r=row.Current.BoundingRectangle;
                    if(r.IsEmpty||r.Height<8||r.Width<10||row.Current.IsOffscreen||GetForegroundWindow()!=ownerWindow||ReadMark(ownerWindow)!=token)return;
                    string replacement=(token.StartsWith("q:")?QuestionId(row):RowId(row))+"_"+Guid.NewGuid().ToString("N");
                    System.IO.File.WriteAllText(Marker(ownerWindow),replacement);
                    token=replacement;tracked=row;position=next;
                    Frame(new System.Drawing.Rectangle((int)r.Left,(int)r.Top,(int)r.Width,(int)r.Height));
                }catch(Exception){items=null;}
                finally{moving=false;}
                return;
            }
            base.WndProc(ref m);
        }
        public Ring(IntPtr h,string id,System.Drawing.Rectangle rect){
            ownerWindow=h;token=id;
            FormBorderStyle=System.Windows.Forms.FormBorderStyle.None;
            ShowInTaskbar=false;TopMost=true;StartPosition=System.Windows.Forms.FormStartPosition.Manual;
            AutoScaleMode=System.Windows.Forms.AutoScaleMode.None;
            Text="MiScenes Selection "+h;Opacity=0.98;Bounds=rect;BackColor=System.Drawing.Color.FromArgb(40,159,255);
            Frame(rect);
            var timer=new System.Windows.Forms.Timer{Interval=80};
            timer.Tick+=delegate{
                if(moving)return;
                if(GetForegroundWindow()==h&&ReadMark(h)==token){
                    try{
                        if(tracked==null)LoadItems();
                        if(tracked!=null&&!tracked.Current.IsOffscreen&&(!token.StartsWith("q:")||QuestionId(tracked)==token.Split('_')[0])){
                            var r=tracked.Current.BoundingRectangle;
                            if(!r.IsEmpty&&r.Width>=10&&r.Height>=8&&ReadMark(h)==token){
                                var target=new System.Drawing.Rectangle((int)r.Left,(int)r.Top,(int)r.Width,(int)r.Height);
                                if(Bounds!=target)Frame(target);
                                return;
                            }
                        }
                    }catch(ElementNotAvailableException){}catch(InvalidOperationException){}catch(COMException){}
                }
                timer.Dispose();Close();
                try{if(ReadMark(h)==token)System.IO.File.Delete(Marker(h));}catch(System.IO.IOException){}
            };timer.Start();
        }
    }
    static System.Collections.Generic.List<A> QuestionRows(A root){
        var skip=root.FindFirst(TreeScope.Descendants,new AndCondition(
            new PropertyCondition(A.ControlTypeProperty,ControlType.Button),
            new OrCondition(new PropertyCondition(A.NameProperty,"跳过"),new PropertyCondition(A.NameProperty,"Skip"))));
        if(skip==null||skip.Current.IsOffscreen)return null;
        var panel=TreeWalker.ControlViewWalker.GetParent(skip);
        if(panel==null||panel.Current.ControlType!=ControlType.Group)return null;
        var buttons=panel.FindAll(TreeScope.Children,new PropertyCondition(A.ControlTypeProperty,ControlType.Button));
        A send=null;
        foreach(A b in buttons)if(Submit(b.Current.Name,true)&&!b.Current.IsOffscreen)send=b;
        if(send==null||!Beside(skip,send,2))return null;
        var rows=new System.Collections.Generic.List<A>();
        foreach(A el in panel.FindAll(TreeScope.Descendants,new PropertyCondition(A.ControlTypeProperty,ControlType.RadioButton))){
            var rect=el.Current.BoundingRectangle;
            if(!rect.IsEmpty&&rect.Width>50&&rect.Height>5&&rect.Top<skip.Current.BoundingRectangle.Top&&el.Current.IsEnabled)rows.Add(el);
        }
        rows.Sort((a,b)=>a.Current.BoundingRectangle.Top.CompareTo(b.Current.BoundingRectangle.Top));
        if(rows.Count>0 && send.Current.IsEnabled)rows.Add(send);
        return rows;
    }
    static string QuestionId(A e){
        // Store only an ephemeral identity, never the question or the draft text.
        uint hash=2166136261;
        foreach(char c in e.Current.Name)hash=unchecked((hash^c)*16777619);
        return "q:"+RowId(e)+":"+hash.ToString("X8");
    }
    static int QuestionMove(IntPtr h,System.Collections.Generic.List<A> rows,string mode){
        if(rows.Count==0||GetForegroundWindow()!=h)return 25;
        var mark=ReadMark(h);
        string key=mark.Split('_')[0];
        int i=rows.FindIndex(e=>QuestionId(e)==key);
        if(mode=="--toggle"){
            if(i<0||ReadMark(h)!=mark)return 25;
            var row=rows[i];
            object invoke;
            if(row.Current.IsOffscreen||!row.Current.IsEnabled||!row.TryGetCurrentPattern(InvokePattern.Pattern,out invoke))return 25;
            if(GetForegroundWindow()!=h||QuestionId(row)!=key||ReadMark(h)!=mark)return 25;
            if(row.Current.ControlType==ControlType.Button){
                if(!Submit(row.Current.Name,true))return 25;
                System.IO.File.Delete(Marker(h));
            }
            ((InvokePattern)invoke).Invoke();
            return 24;
        }
        int last=rows.FindLastIndex(e=>e.Current.ControlType==ControlType.RadioButton);
        if(last<0)return 25;
        int next=i<0?(mode=="--prev"?last:0):Math.Max(0,Math.Min(rows.Count-1,i+(mode=="--prev"?-1:1)));
        var target=rows[next];object scroll;
        if(target.Current.IsOffscreen&&target.TryGetCurrentPattern(ScrollItemPattern.Pattern,out scroll)){
            ((ScrollItemPattern)scroll).ScrollIntoView();Thread.Sleep(50);
        }
        return Mark(h,target,true)==17?23:25;
    }
    static int Mark(IntPtr h,A e,bool question=false){
        var r=e.Current.BoundingRectangle;
        if(r.IsEmpty||r.Height<8||r.Width<10||e.Current.IsOffscreen||GetForegroundWindow()!=h)return 14;
        string id=(question?QuestionId(e):RowId(e))+"_"+Guid.NewGuid().ToString("N");
        System.IO.File.WriteAllText(Marker(h),id);
        var start=new ProcessStartInfo(Process.GetCurrentProcess().MainModule.FileName,
            h+" --ring "+id+" "+(int)r.Left+" "+(int)r.Top+" "+(int)r.Width+" "+(int)r.Height);
        start.UseShellExecute=false;start.CreateNoWindow=true;
        Process.Start(start).Dispose();return 17;
    }
    // The expander occupies the slot of the first new conversation.
    static int Neighbor(int before,int after){return Math.Min(before,after-1);}
    static int Navigate(A root,IntPtr h,string mode,string folderName=null,string previous=null,int before=-1){
        if(mode=="--prev"||mode=="--next"||mode=="--toggle"){
            var options=QuestionRows(root);
            if(options!=null)return QuestionMove(h,options,mode);
            if(ReadMark(h).StartsWith("q:")){
                System.IO.File.Delete(Marker(h));
                if(mode=="--toggle")return 25;
            }
        }
        if((mode=="--prev"||mode=="--next")&&Collapsed(root))
            return GetForegroundWindow()!=h?12:mode=="--prev"?21:22;
        var rows=Sidebar(root);
        if(rows.Count==0)return 12;
        int active=rows.FindIndex(e=>ThreadRow(e.Cached.ClassName)&&Current(e.Cached.ClassName));
        string mark=ReadMark(h);
        string selected=mark.Split('_')[0];
        int focused=mark==""?-1:rows.FindIndex(e=>RowId(e)==selected);
        if(mode=="--restore-more"){
            if(mark!=""||GetForegroundWindow()!=h)return 14;
            int parent=rows.FindIndex(e=>Folder(e.Cached.ClassName)&&RowId(e)==previous);
            if(parent<0){
                var matches=rows.FindAll(e=>Folder(e.Cached.ClassName)&&e.Cached.Name==folderName);
                if(matches.Count!=1)return 14;
                parent=rows.IndexOf(matches[0]);
            }
            var chats=new System.Collections.Generic.List<A>();
            for(int k=parent+1;k<rows.Count&&ThreadRow(rows[k].Cached.ClassName);k++)chats.Add(rows[k]);
            if(chats.Count==before)return 19;
            int index=Neighbor(before,chats.Count);
            A target=index<0?rows[parent]:chats[index];
            object moreScroll;
            if(target.Current.IsOffscreen&&target.TryGetCurrentPattern(ScrollItemPattern.Pattern,out moreScroll)){
                ((ScrollItemPattern)moreScroll).ScrollIntoView();
                Thread.Sleep(90);
            }
            if(target.Current.IsOffscreen){
                target=rows[parent];
                for(int k=0;k<chats.Count;k++){
                    int n=index-k;
                    if(n>=0&&!chats[n].Current.IsOffscreen){target=chats[n];break;}
                    n=index+k;
                    if(n<chats.Count&&!chats[n].Current.IsOffscreen){target=chats[n];break;}
                }
            }
            return Mark(h,target)==17?17:14;
        }
        if(mode=="--restore-folder"){
            if(mark!=previous||GetForegroundWindow()!=h)return 14;
            if(focused<0||!Folder(rows[focused].Cached.ClassName)){
                var matches=rows.FindAll(e=>Folder(e.Cached.ClassName)&&e.Cached.Name==folderName);
                if(matches.Count!=1)return 14;
                focused=rows.IndexOf(matches[0]);
            }
            return Mark(h,rows[focused])==17?16:14;
        }
        int i=focused>=0?focused:active;
        if(mode=="--rows"){Console.WriteLine("entries={0} more={1}",rows.FindAll(Entry).Count,rows.FindAll(Extra).Count);Console.WriteLine("folders={0} chats={1} activeRow={2} markedRow={3}",rows.FindAll(e=>Folder(e.Cached.ClassName)).Count,rows.FindAll(e=>ThreadRow(e.Cached.ClassName)).Count,active+1,focused+1);return 0;}
        if(GetForegroundWindow()!=h||rows.Count==0)return 12;
        if(mode=="--toggle"){
            if(focused<0)return 15;
            var f=rows[focused];object obj;
            if(f.Current.IsOffscreen||!f.Current.IsEnabled||ReadMark(h)!=mark)return 14;
            bool entry=Entry(f)||ThreadRow(f.Cached.ClassName)||Extra(f);
            if(entry&&f.TryGetCurrentPattern(InvokePattern.Pattern,out obj)){
                if(!f.Current.IsEnabled||GetForegroundWindow()!=h||f.Current.Name!=f.Cached.Name||f.Current.ClassName!=f.Cached.ClassName)return 14;
                if(Extra(f)){
                    int parent=focused-1;
                    while(parent>=0&&ThreadRow(rows[parent].Cached.ClassName))parent--;
                    if(parent>=0&&Folder(rows[parent].Cached.ClassName)){
                        var folder=rows[parent];
                        string key=RowId(folder),label=folder.Cached.Name;
                        System.IO.File.Delete(Marker(h));
                        ((InvokePattern)obj).Invoke();
                        for(int attempt=0;attempt<4;attempt++){
                            Thread.Sleep(110);
                            int result=Navigate(root,h,"--restore-more",label,key,focused-parent-1);
                            if(result!=19)return result;
                        }
                        return 14;
                    }
                }
                System.IO.File.Delete(Marker(h));
                ((InvokePattern)obj).Invoke();return 18;
            }
            if(!f.TryGetCurrentPattern(ExpandCollapsePattern.Pattern,out obj)||(!Entry(f)&&!Folder(f.Current.ClassName))||GetForegroundWindow()!=h)return 14;
            bool project=Folder(f.Cached.ClassName);
            string name=f.Cached.Name;
            var toggle=(ExpandCollapsePattern)obj;
            if(toggle.Current.ExpandCollapseState==ExpandCollapseState.Collapsed)toggle.Expand();
            else if(toggle.Current.ExpandCollapseState==ExpandCollapseState.Expanded)toggle.Collapse();else return 14;
            if(project){
                Thread.Sleep(120);
                return Navigate(root,h,"--restore-folder",name,mark);
            }
            System.IO.File.Delete(Marker(h));
            return 16;
        }
        int j=i<0?0:i+(mode=="--prev"?-1:1);
        if(j<0||j>=rows.Count)return 13;
        A next=rows[j];object scroll;
        if(!next.Current.IsEnabled||GetForegroundWindow()!=h)return 14;
        if(next.Current.IsOffscreen&&next.TryGetCurrentPattern(ScrollItemPattern.Pattern,out scroll))
            ((ScrollItemPattern)scroll).ScrollIntoView();
        if(GetForegroundWindow()!=h)return 14;
        if(next.Current.IsOffscreen)Thread.Sleep(90);
        return Mark(h,next);
    }
    static bool popup;
    static bool Beside(A a,A b,double max){
        if(a==null||b==null)return false;
        var x=a.Current.BoundingRectangle;var y=b.Current.BoundingRectangle;
        return !x.IsEmpty&&!y.IsEmpty&&Math.Abs(x.Top-y.Top)<x.Height*.45&&y.Left>=x.Right-2&&y.Left-x.Right<x.Width*max;
    }
    static A Find(A root,bool confirm,out A send){
        send=null;A chosen=null,skip=null;
        var b=root.Current.BoundingRectangle;
        if(!confirm){
            var fast=root.FindAll(TreeScope.Descendants,new AndCondition(new PropertyCondition(A.ControlTypeProperty,ControlType.Button),new PropertyCondition(A.NameProperty,"听写")));
            if(fast.Count==1){
                var el=fast[0];var rect=el.Current.BoundingRectangle;
                if(!rect.IsEmpty&&!el.Current.IsOffscreen&&b.Contains(rect)&&rect.Top>b.Top+b.Height*.83&&rect.Left>b.Left+b.Width*.38&&rect.Width<=110&&rect.Height<=110){
                    var quickSkip=root.FindFirst(TreeScope.Descendants,new AndCondition(new PropertyCondition(A.ControlTypeProperty,ControlType.Button),new PropertyCondition(A.NameProperty,"跳过")));
                    popup=quickSkip!=null&&Beside(el,quickSkip,1.5);
                    return el;
                }
            }
        }
        var names=new[]{"听写","Dictate","Start dictation","跳过","Skip","下一步","下一题","Next","发送","Send","Send message","发送消息","引导","Steer"};
        var props=Array.ConvertAll(names,n=>(Condition)new PropertyCondition(A.NameProperty,n));
        var q=new AndCondition(new PropertyCondition(A.ControlTypeProperty,ControlType.Button),new OrCondition(props));
        var list=new System.Collections.Generic.List<A>();
        foreach(A e in root.FindAll(TreeScope.Descendants,q)){
            var r=e.Current.BoundingRectangle;
            if(e.Current.IsOffscreen||r.IsEmpty||!b.Contains(r)||r.Top<b.Top+b.Height*.35||r.Left<b.Left+b.Width*.32||r.Width>160||r.Height>110)continue;
            list.Add(e);
        }
        foreach(var e in list){
            if(!Match(e.Current.Name,false))continue;
            foreach(var next in list){
                if((next.Current.Name=="跳过"||next.Current.Name=="Skip")&&Beside(e,next,1.5)){
                    if(chosen!=null)return null;
                    chosen=e;skip=next;
                }
            }
        }
        bool panel=chosen!=null;
        if(confirm && panel!=popup)return null;
        popup=panel;
        if(!panel){
            foreach(var e in list)if(Match(e.Current.Name,false)){if(chosen!=null)return null;chosen=e;}
        }
        if(chosen==null)return null;
        foreach(var e in list)if(Submit(e.Current.Name,panel)&&Beside(skip??chosen,e,1.5)){
            if(send!=null)return null;send=e;
        }
        return chosen;
    }
    static string inputId="";
    static A Editor(A root,A mic){
        if(mic==null)return null;
        var m=mic.Current.BoundingRectangle;A found=null;
        foreach(A edit in root.FindAll(TreeScope.Descendants,new PropertyCondition(A.ControlTypeProperty,ControlType.Edit))){
            var r=edit.Current.BoundingRectangle;
            if(r.IsEmpty||edit.Current.IsOffscreen||edit.Current.IsPassword||!edit.Current.IsEnabled||
                r.Width<160||r.Left>=m.Left||r.Right<m.Left-100||r.Top>m.Bottom||Math.Abs(r.Bottom-m.Top)>m.Height*3)continue;
            if(found!=null)return null;
            found=edit;
        }
        return found;
    }
    [DllImport("user32.dll")] static extern short GetAsyncKeyState(int key);
    [DllImport("user32.dll")] static extern uint SendInput(uint count,KeyInput[] events,int size);
    [StructLayout(LayoutKind.Explicit,Size=40)]
    struct KeyInput{
        [FieldOffset(0)]public uint type;
        [FieldOffset(8)]public ushort key;
        [FieldOffset(10)]public ushort scan;
        [FieldOffset(12)]public uint flags;
    }
    static bool Backspace(A edit,IntPtr h,bool repeat){
        object pattern;
        if(!edit.Current.HasKeyboardFocus||!edit.TryGetCurrentPattern(TextPattern.Pattern,out pattern))return false;
        var ranges=((TextPattern)pattern).GetSelection();
        if(ranges.Length!=1)return false;
        var start=System.Windows.Automation.Text.TextPatternRangeEndpoint.Start;
        var end=System.Windows.Automation.Text.TextPatternRangeEndpoint.End;
        if(ranges[0].CompareEndpoints(start,ranges[0],end)!=0){
            if(repeat)return false;
            ranges[0].MoveEndpointByRange(start,ranges[0],end);
            ranges[0].Select();
            ranges=((TextPattern)pattern).GetSelection();
            if(ranges.Length!=1||ranges[0].CompareEndpoints(start,ranges[0],end)!=0)return false;
        }
        foreach(int key in new[]{16,17,18,91,92})if(GetAsyncKeyState(key)<0)return false;
        if(!edit.Current.HasKeyboardFocus||GetForegroundWindow()!=h||(repeat&&released.WaitOne(0)))return false;
        return SendInput(2,new[]{new KeyInput{type=1,key=8},new KeyInput{type=1,key=8,flags=2}},40)==2;
    }
    static int EraseDraft(A root,IntPtr h,bool panel,bool focusedOnly){
        var clock=Stopwatch.StartNew();
        var reader=new Thread(()=>{try{Console.OpenStandardInput().ReadByte();}catch{}finally{released.Set();}});
        reader.IsBackground=true;reader.Start();
        A send;var mic=Find(root,false,out send);
        var edit=Editor(root,mic);object obj;
        if(edit==null||edit.Current.IsPassword||GetForegroundWindow()!=h)return 8;
        string id=RowId(edit);
        bool focused=edit.Current.HasKeyboardFocus && RowId(A.FocusedElement)==id;
        // Only a verified dictation target can regain focus. A manual draft must already be focused.
        if(!focused){
            if(focusedOnly||popup!=panel||!System.IO.File.Exists(VoicePath(h)))return 4;
            var expected=System.IO.File.ReadAllLines(VoicePath(h));
            if(expected.Length!=2||expected[0]==""||expected[1]!=id||Conversation(root)!=expected[0]||GetForegroundWindow()!=h)return 4;
            edit.SetFocus();Thread.Sleep(35);
        }
        if(!edit.Current.HasKeyboardFocus||RowId(A.FocusedElement)!=id||GetForegroundWindow()!=h)return 4;
        var value=edit.TryGetCurrentPattern(ValuePattern.Pattern,out obj)?(ValuePattern)obj:null;
        if(value!=null&&value.Current.IsReadOnly)return 4;
        if(!Backspace(edit,h,false))return 8;
        if(released.WaitOne((int)Math.Max(0,340-clock.ElapsedMilliseconds)))return 0;
        while(clock.ElapsedMilliseconds<10000&&GetForegroundWindow()==h&&!released.WaitOne(0)){
            long started=clock.ElapsedMilliseconds;
            if(!edit.Current.HasKeyboardFocus||RowId(A.FocusedElement)!=id||(value!=null&&value.Current.Value.Length==0)||!Backspace(edit,h,true))break;
            int period=started<1000?55:35;
            // Never queue missed repeats. Wake immediately on key release.
            if(released.WaitOne((int)Math.Max(1,started+period-clock.ElapsedMilliseconds)))break;
        }
        return 0;
    }
    static bool Invoke(A root,IntPtr h,bool stop){
        A target=null,unused;
        if(!stop)target=Find(root,false,out unused);
        else{
            var cond=new AndCondition(new PropertyCondition(A.ControlTypeProperty,ControlType.Button),new OrCondition(
                new PropertyCondition(A.NameProperty,"停止听写"),new PropertyCondition(A.NameProperty,"Stop dictation"),new PropertyCondition(A.NameProperty,"Stop dictating")));
            foreach(A e in root.FindAll(TreeScope.Descendants,cond)){
                if(e.Current.IsOffscreen)continue;
                if(target!=null)return false;target=e;
            }
        }
        object action;
        if(target==null||!target.Current.IsEnabled||!target.TryGetCurrentPattern(InvokePattern.Pattern,out action)||!Match(target.Current.Name,stop))return false;
        if(!stop){
            try{var edit=Editor(root,target);inputId=edit==null?"":RowId(edit);}catch{inputId="";}
        }
        if(!stop&&(GetForegroundWindow()!=h||(!playBuffered&&released.WaitOne(0))))return false;
        ((InvokePattern)action).Invoke();return true;
    }
    static string DraftText(A edit){
        object obj;
        if(edit.TryGetCurrentPattern(TextPattern.Pattern,out obj))return ((TextPattern)obj).DocumentRange.GetText(-1);
        if(edit.TryGetCurrentPattern(ValuePattern.Pattern,out obj))return ((ValuePattern)obj).Current.Value;
        return null;
    }
    static bool RepeatedDraft(string before,string after){
        before=before??"";
        if(!after.StartsWith(before,StringComparison.Ordinal))return false;
        var part=after.Substring(Math.Max(before.Length,after.Length-2000));
        var clean=new string(System.Linq.Enumerable.ToArray(System.Linq.Enumerable.Where(part,Char.IsLetterOrDigit)));
        for(int i=0;i+36<=clean.Length;i++){
            var phrase=clean.Substring(i,12);
            int j=clean.IndexOf(phrase,i+12,StringComparison.Ordinal);
            if(j>=0&&clean.IndexOf(phrase,j+12,StringComparison.Ordinal)>=0)return true;
        }
        return false;
    }
    static int WindowsCodex(IntPtr h,bool remote){
        if(GetForegroundWindow()!=h)return 2;
        var root=A.FromHandle(h);
        A send;
        var edit=Editor(root,Find(root,false,out send));
        if(edit==null||edit.Current.IsPassword||!edit.Current.IsEnabled||GetForegroundWindow()!=h)return 16;
        bool panel=popup;
        var conversation=Conversation(root);
        var id=RowId(edit);
        if(!edit.Current.HasKeyboardFocus)edit.SetFocus();
        if(!WaitField(h,id,450)){SearchReport("codex editor focus timeout");return 16;}
        var before=DraftText(edit);
        if(before==null){SearchReport("codex windows unreadable editor");return 16;}
        int result=FieldVoice(h,!remote,()=>{
            var current=A.FocusedElement;
            return current!=null && RowId(current)==id && !current.Current.IsPassword ? DraftText(current) : null;
        },before);
        if(result!=59&&result!=14)return result;
        if(!SameField(h,id)||Conversation(root)!=conversation){SearchReport("codex windows target changed");return 2;}
        var finalEditor=A.FocusedElement;
        if(finalEditor==null||RowId(finalEditor)!=id||finalEditor.Current.IsPassword)return 2;
        var after=DraftText(finalEditor);
        if(String.IsNullOrWhiteSpace(after)||after==before){SearchReport("codex windows draft lost");return 55;}
        if(RepeatedDraft(before,after)){SearchReport("codex windows repeated draft; review required");return 57;}
        System.IO.File.WriteAllLines(VoicePath(h),new[]{conversation,id});
        return panel?10:0;
    }
    static string VoicePath(IntPtr h){return System.IO.Path.Combine(System.IO.Path.GetTempPath(),"MiScenes-voice-"+h+".txt");}
    static bool Collapsed(A root){
        var cond=new AndCondition(new PropertyCondition(A.ControlTypeProperty,ControlType.Button),
            new OrCondition(new PropertyCondition(A.NameProperty,"显示侧边栏"),
                            new PropertyCondition(A.NameProperty,"Show sidebar")));
        var e=root.FindFirst(TreeScope.Descendants,cond);
        if(e==null||e.Current.IsOffscreen)return false;
        var r=e.Current.BoundingRectangle;var b=root.Current.BoundingRectangle;
        return !r.IsEmpty&&r.Top<b.Top+110&&r.Left<b.Left+180;
    }
    static string ChatKey(A row){
        if(row==null)return "";
        var c=row.Current.ClassName;
        if(ThreadRow(c))return Current(c)?RowId(row):"";
        if(row.Current.IsOffscreen||String.IsNullOrEmpty(row.Current.Name))return "";
        using(var hash=System.Security.Cryptography.SHA256.Create()){
            return RowId(row)+"."+Convert.ToBase64String(hash.ComputeHash(System.Text.Encoding.UTF8.GetBytes(row.Current.Name)));
        }
    }
    static string Conversation(A root){
        var row=ActiveConversation(root);
        return ChatKey(row);
    }
    static bool TitleControl(string classes){
        var tokens=" "+(classes??"")+" ";
        return tokens.Contains(" conversation-header-control ") &&
            (tokens.Contains(" text-conversation-title ") || tokens.Contains(" px-conversation-title-inline "));
    }
    static A ActiveConversation(A root){
        if(Collapsed(root)){
            // A message action can overlap the title region. Never infer chat identity from it.
            var b=root.Current.BoundingRectangle;A header=null;
            foreach(A btn in root.FindAll(TreeScope.Descendants,new PropertyCondition(A.ControlTypeProperty,ControlType.Button))){
                if(!TitleControl(btn.Current.ClassName)||btn.Current.IsOffscreen)continue;
                var r=btn.Current.BoundingRectangle;
                if(r.IsEmpty||!b.IntersectsWith(r)||r.Top<b.Top||r.Top>b.Top+180||String.IsNullOrWhiteSpace(btn.Current.Name))continue;
                if(header!=null)return null;
                header=btn;
            }
            return header;
        }
        var cache=new CacheRequest();cache.Add(A.ClassNameProperty);
        using(cache.Activate()){
            foreach(A e in root.FindAll(TreeScope.Descendants,new PropertyCondition(A.ControlTypeProperty,ControlType.Button))){
                var c=e.Cached.ClassName;
                if(ThreadRow(c)&&Current(c))return e;
            }
        }
        return null;
    }
    // Scope Retry to the recording recovery row, never a generic chat retry.
    static bool RetryRow(string marker,string action,System.Windows.Rect a,System.Windows.Rect b){
        if(action!="重试"&&action!="Retry")return false;
        bool view=marker=="查看录音"||marker=="View recording";
        bool empty=marker=="未返回转写文本"||marker=="No transcript was returned";
        if(!(view||empty)||a.IsEmpty||b.IsEmpty||b.Width<=0||b.Height<=0||a.Height<=0)return false;
        return b.Left>=a.Right-2 && b.Height<=110 && b.Width<=180 &&
            Math.Abs(a.Top+a.Height/2-b.Top-b.Height/2)<=Math.Max(a.Height,b.Height)*0.45 &&
            (!view||b.Left-a.Right<=3*Math.Max(a.Height,b.Height));
    }
    static bool RetryChecks(){
        var left=new System.Windows.Rect(741,50,66,24);
        var button=new System.Windows.Rect(834,50,32,24);
        return RetryRow("查看录音","重试",left,button)
            &&RetryRow("未返回转写文本","重试",new System.Windows.Rect(52,50,122,24),button)
            &&RetryRow("View recording","Retry",left,button)
            &&!RetryRow("查看录音","发送",left,button)
            &&!RetryRow("重新生成","重试",left,button)
            &&!RetryRow("查看录音","重试",left,new System.Windows.Rect(834,90,32,24))
            &&!RetryRow("查看录音","重试",button,left);
    }
    static A Recovery(A root,out bool blocked){
        blocked=false;
        var names=new[]{"重试","Retry","查看录音","View recording","未返回转写文本","No transcript was returned"};
        var filter=new OrCondition(Array.ConvertAll(names,n=>(Condition)new PropertyCondition(A.NameProperty,n)));
        var area=root.Current.BoundingRectangle;
        var markers=new System.Collections.Generic.List<A>();
        var buttons=new System.Collections.Generic.List<A>();
        foreach(A e in root.FindAll(TreeScope.Descendants,filter)){
            var r=e.Current.BoundingRectangle;
            if(e.Current.IsOffscreen||r.IsEmpty||!area.Contains(r)||r.Top<area.Top+area.Height*.35)continue;
            var name=e.Current.Name;
            if(name=="重试"||name=="Retry"){
                if(e.Current.ControlType==ControlType.Button)buttons.Add(e);
            }else if(e.Current.ControlType==ControlType.Button||e.Current.ControlType==ControlType.Text){
                markers.Add(e);
                if(name=="未返回转写文本"||name=="No transcript was returned")blocked=true;
            }
        }
        A found=null;
        foreach(var button in buttons)foreach(var marker in markers){
            if(!RetryRow(marker.Current.Name,button.Current.Name,marker.Current.BoundingRectangle,button.Current.BoundingRectangle))continue;
            blocked=true;
            if(found!=null&&!Object.ReferenceEquals(found,button))return null;
            found=button;
        }
        return found;
    }
    static bool CloseNeighbor(string name,System.Windows.Rect r,System.Windows.Rect c){
        if(name!="关闭"&&name!="忽略"&&name!="关闭提示"&&name!="Dismiss"&&name!="Close"&&name!="取消"&&name!="×")return false;
        if(r.IsEmpty||c.IsEmpty||c.Height<=0||c.Width<=0)return false;
        double size=Math.Max(r.Height,c.Height);
        return c.Height<=r.Height*2 && c.Width<=size*2 && c.Left>=r.Right-2 && c.Left-r.Right<=size*1.5+8 &&
            Math.Abs(c.Top+c.Height/2-r.Top-r.Height/2)<=size*.42;
    }
    static bool CloseChecks(){
        var r=new System.Windows.Rect(834,50,32,24);
        var c=new System.Windows.Rect(885,50,24,24);
        return CloseNeighbor("关闭",r,c)&&CloseNeighbor("Dismiss",r,c)
            &&!CloseNeighbor("发送",r,c)&&!CloseNeighbor("重试",r,c)
            &&!CloseNeighbor("关闭",r,new System.Windows.Rect(885,5,24,24))
            &&!CloseNeighbor("关闭",r,new System.Windows.Rect(985,50,24,24));
    }
    static int DismissFailedRecording(A root,IntPtr h){
        bool blocked;var retry=Recovery(root,out blocked);
        if(!blocked)return 0;
        LocalVoice.Health("未返回转写文本");
        if(retry==null)return 12;
        A close=null;
        var row=retry.Current.BoundingRectangle;
        foreach(A e in root.FindAll(TreeScope.Descendants,new PropertyCondition(A.ControlTypeProperty,ControlType.Button))){
            if(e.Current.IsOffscreen||!CloseNeighbor(e.Current.Name,row,e.Current.BoundingRectangle))continue;
            if(close!=null)return 12;
            close=e;
        }
        object invoke;
        if(close==null||!close.TryGetCurrentPattern(InvokePattern.Pattern,out invoke)||
            !close.Current.IsEnabled||close.Current.IsOffscreen||retry.Current.IsOffscreen||
            !CloseNeighbor(close.Current.Name,retry.Current.BoundingRectangle,close.Current.BoundingRectangle)||
            GetForegroundWindow()!=h)return 12;
        ((InvokePattern)invoke).Invoke();
        return 11;
    }
    static int Confirm(A root,IntPtr h,string expected,Stopwatch timer){
        A send;var mic=Find(root,true,out send);object action;
        if(mic==null||send==null||!Match(mic.Current.Name,false)||!send.Current.IsEnabled||!send.TryGetCurrentPattern(InvokePattern.Pattern,out action)||
            !Submit(send.Current.Name,popup)||GetForegroundWindow()!=h)return 8;
        var current=Conversation(root);
        if(GetForegroundWindow()!=h)return 2;
        if(String.IsNullOrEmpty(current))return 11;
        if(current!=expected)return 4;
        var prior=System.IO.File.ReadAllLines(VoicePath(h));
        if(prior.Length!=2||prior[0]!=expected)return 4;
        if(prior[1]=="")return 13;
        var editor=A.FocusedElement;
        if(editor==null||editor.Current.ControlType!=ControlType.Edit||RowId(editor)!=prior[1]
            ||editor.Current.IsOffscreen||editor.Current.IsPassword||!editor.Current.IsEnabled)
            editor=Editor(root,mic);
        if(editor==null)return 12;
        if(RowId(editor)!=prior[1])return 14;
        if(timer.ElapsedMilliseconds>=5000||!send.Current.IsEnabled||!Submit(send.Current.Name,popup)||GetForegroundWindow()!=h)return 8;
        // Question cards have their own Next/Send actions. Never dispatch both.
        if(popup){((InvokePattern)action).Invoke();return 0;}
        if(editor.Current.IsPassword||!editor.Current.IsEnabled||editor.Current.IsOffscreen)return 12;
        if(!editor.Current.HasKeyboardFocus){
            editor.SetFocus();
            Thread.Sleep(40);
        }
        foreach(int key in new[]{13,16,17,18,91,92})if(GetAsyncKeyState(key)<0)return 4;
        if(Conversation(root)!=expected||!send.Current.IsEnabled||!Submit(send.Current.Name,false)
            ||!editor.Current.HasKeyboardFocus||RowId(A.FocusedElement)!=prior[1]||GetForegroundWindow()!=h)return 4;
        return SendInput(2,new[]{new KeyInput{type=1,key=13},new KeyInput{type=1,key=13,flags=2}},40)==2?0:6;
    }
    [ComImport,Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface Devices{void EnumAudioEndpoints();void GetDefaultAudioEndpoint(int flow,int role,out Device d);}
    [ComImport,Guid("D666063F-1587-4E43-81F1-B948E807363F"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface Device{void Activate(ref Guid iid,int ctx,IntPtr args,[MarshalAs(UnmanagedType.IUnknown)]out object endpoint);}
    [ComImport,Guid("5CDF2C82-841E-4546-9722-0CF74078229A"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface Volume{
        void Register();void Unregister();void Channels();void SetDb();void SetScalar();void GetDb();
        void GetScalar(out float value);
        void SetChannel();void SetChannelScalar();void GetChannel();void GetChannelScalar();
        void SetMute(int mute,IntPtr context);void GetMute(out int mute);
    }
    static bool KeepSound(){
        return System.IO.File.Exists(System.IO.Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"keep-sound.flag"));
    }
    sealed class QuietPlayback:IDisposable{
        Volume endpoint;
        bool restore,tracked;
        public QuietPlayback(){
            try{
                var devices=(Devices)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")));
                Device d;devices.GetDefaultAudioEndpoint(0,1,out d);
                object obj;Guid iid=typeof(Volume).GUID;
                d.Activate(ref iid,23,IntPtr.Zero,out obj);
                endpoint=(Volume)obj;
            }catch(COMException){}
        }
        public int Muted(){int n;endpoint.GetMute(out n);return n;}
        public float Level(){float n;endpoint.GetScalar(out n);return n;}
        // The bridge owns the cues. This scope ends after the target stops
        // listening, but before bridge disposal plays the end cue.
        public void BeginVoice(AudioBridge bridge,bool guard,bool mute=true){
            if(bridge!=null)bridge.StartCue();
            if(mute&&!KeepSound())Start(guard);
        }
        public void Start(bool guard=false){
            try{
                if(endpoint!=null&&Muted()==0){
                    if(guard)try{CaptureLease.TrackMute(MicRoute.Current(0,1));tracked=true;}catch{}
                    endpoint.SetMute(1,IntPtr.Zero);restore=true;
                }
            }catch(COMException){}
        }
        public void Dispose(){
            if(!restore)return;
            for(int i=0;i<3;i++){
                try{if(Muted()!=0)endpoint.SetMute(0,IntPtr.Zero);restore=false;if(tracked)CaptureLease.ClearMute();return;}
                catch(COMException){Thread.Sleep(40);}
            }
        }
    }
    static bool playBuffered;
    static ManualResetEvent released=new ManualResetEvent(false);
    [DllImport("user32.dll")] static extern int GetWindowThreadProcessId(IntPtr h,out int pid);
    static int Main(string[] args){
        if(args.Length==1&&args[0]=="--consent")return VoicePrivacy.Prompt();
        if(args.Length==1&&args[0]=="--privacy-test")return VoicePrivacy.SelfTest();
        if(args.Length==2&&VoicePrivacy.Capture(args[1])&&!VoicePrivacy.Allowed())return 2;
        bool windowsCodex=args.Length==2&&(args[1]=="--remote"||args[1]=="--hold")&&Environment.GetEnvironmentVariable("MI_CODEX_WINDOWS")=="1";
        if(args.Length==1&&args[0]=="--environment"){
            int code=0;
            try{using(var d=new MiSbc()){} }catch{code=4;}
            try{return code+AudioBridge.CableStatus();}catch{return code+3;}
        }
        if(args.Length==1&&args[0]=="--codec-check"){
            try{using(var d=new MiSbc())return 0;}catch{return 1;}
        }
        if(args.Length==1&&args[0]=="--repair-cable"){
            try{
                if(AudioBridge.CableStatus()==0)return 0;
                var pairs=Array.FindAll(AudioBridge.Pairs,AudioBridge.Available);
                if(pairs.Length!=1)return 2;
                AudioBridge.SavePair(pairs[0]);return AudioBridge.CableStatus();
            }catch{return 3;}
        }
        if(args.Length==2&&args[0]=="--open-nav"){
            SetThreadDpiAwarenessContext(new IntPtr(-4));
            try{return OpenNav.Run(new IntPtr(long.Parse(args[1])));}catch{return 16;}
        }
        if(args.Length==2&&(args[0]=="--qq-nav"||args[0]=="--qq-layout")){
            SetThreadDpiAwarenessContext(new IntPtr(-4));
            try{return TencentNav.Run(new IntPtr(long.Parse(args[1])),args[0]=="--qq-layout");}catch{return 16;}
        }
        if(args.Length==2&&(args[0]=="--early-quiet"||args[0]=="--field-quiet"))return EarlyQuiet(int.Parse(args[1]),args[0]=="--field-quiet");
        if(args.Length==2&&(args[1]=="--remote"||args[1]=="--hold"||args[1]=="--field"||
            args[1]=="--field-pc"||args[1]=="--search-voice")){
            long target;
            if(long.TryParse(args[0],out target)&&GetForegroundWindow()==new IntPtr(target)&&!KeepSound()){
                try{
                    using(var self=Process.GetCurrentProcess())
                    using(var worker=Process.Start(new ProcessStartInfo(self.MainModule.FileName,(windowsCodex||args[1].StartsWith("--field")||args[1]=="--search-voice"?"--field-quiet ":"--early-quiet ")+self.Id){
                        UseShellExecute=false,CreateNoWindow=true
                    })){}
                }catch{} // Standard endpoint mute remains available.
            }
        }
        if(args.Length>=2&&args[0]=="--center"){
            SetProcessDPIAware();int rc=2;
            var thread=new Thread(()=>{rc=SceneCenter.Run(args);});
            thread.SetApartmentState(ApartmentState.STA);thread.Start();thread.Join();return rc;
        }
        if(args.Length>1&&args[0].StartsWith("--desk")){
            SetProcessDPIAware();int code=0;
            var desk=new Thread(()=>{code=FlowWindow.DeskMain(args);});
            desk.SetApartmentState(ApartmentState.STA);desk.Start();desk.Join();return code;
        }
        if(args.Length>0&&args[0].StartsWith("--flow-")){
            SetProcessDPIAware();int flowRc=2;
            var editor=new Thread(()=>{flowRc=FlowWindow.MainFlow(args);});
            editor.SetApartmentState(ApartmentState.STA);editor.Start();editor.Join();return flowRc;
        }
        if(args.Length==1&&args[0]=="--field-check")return CheckFieldAudio();
        if(args.Length==1&&args[0]=="--terminal-draft"){SetProcessDPIAware();return TerminalDraft();}
        if(args.Length==1&&args[0]=="--test-channel")return AudioBridge.SignalTest(AudioBridge.Pair())?0:1;
        if(args.Length==1&&args[0]=="--health"){Console.WriteLine(VoiceHealth.Report());return 0;}
        if(args.Length==1&&args[0]=="--test-routes"){
            var r=VoiceRoute.Parse("codex.exe");
            var k=VoiceRoute.Parse("notepad.exe\tkeys\t自定义快捷键\t17+16+75\tfixed");
            return r.Mode=="native"&&VoiceRoute.Parse("weixin.exe").Mode=="bridge"&&
                k.Fixed&&VoiceRoute.Parse(k.Line()).KeysText==k.KeysText&&VoiceRoute.Chord(k.KeysText).Length==3&&
                VoiceRoute.Chord("18+115")==null&&VoiceRoute.Chord("13")==null&&VoiceRoute.Chord("165")!=null&&
                VoiceRoute.Chord("17+17+72")==null&&!VoiceRoute.Native("weixin.exe")?0:1;
        }
        if(args.Length==1&&(args[0]=="--apps"||args[0]=="--volume")){
            SetProcessDPIAware();
            var ui=new Thread(()=>{if(args[0]=="--apps")MicApps.Edit();else MicTone.Edit();});
            ui.SetApartmentState(ApartmentState.STA);ui.Start();ui.Join();return 0;
        }
        if(args.Length==1&&args[0]=="--defaults"){foreach(var id in MicRoute.Snapshot())Console.WriteLine(id);return 0;}
        if(args.Length==1&&args[0]=="--cue-pair")return MicTone.Pair();
        if(args.Length==1&&(args[0]=="--cue-up"||args[0]=="--cue-down")){
            bool ok=MicTone.Play(args[0]=="--cue-up");
            Console.WriteLine(MicTone.Status);return ok?0:1;
        }
        if(args.Length==1&&args[0]=="--preview-cues"){
            Environment.SetEnvironmentVariable("MI_CUES","1");
            MicTone.Play(true);Thread.Sleep(500);MicTone.Play(false);
            Console.WriteLine(MicTone.Status);return 0;
        }
        if(args.Length==1&&args[0]=="--check-local-cues"){
            foreach(bool start in new[]{true,false}){
                var pcm=MicTone.Wave(start,100);
                var quiet=MicTone.Wave(start,0);
                foreach(byte b in quiet)if(b!=0)return 1;
                Console.WriteLine("{0} samples={1} {2}",start?"start":"end",pcm.Length/4,MicTone.Status);
            }
            return 0;
        }
        if(args.Length==1&&args[0]=="--test-cues"){
            if(MicTone.CueDrained(2200,2100,0)||MicTone.CueDrained(2200,-1,0)||
               MicTone.CueDrained(2200,2000,1)||!MicTone.CueDrained(2200,2065,0))return 1;
            var a=MicTone.Wave(true);var b=MicTone.Wave(false);
            double up=0,down=0;var silent=MicTone.Wave(true,0);
            for(int i=0;i<a.Length;i+=2){
                up+=Math.Pow(BitConverter.ToInt16(a,i),2);
                down+=Math.Pow(BitConverter.ToInt16(b,i),2);
                if(BitConverter.ToInt16(silent,i)!=0)return 1;
            }
            double delta=10*Math.Log10(down/up);
            Console.WriteLine("end gain={0:F2} dB",delta);
            return a.Length==57600&&b.Length==57600&&delta>1.4&&delta<1.6?0:1;
        }
        if(args.Length==1&&args[0]=="--decode-test")return MiSbc.Compare();
        int result=Run(args);
        return CaptureLease.Failed?13:result;
    }
    static int Run(string[] args){
        if(args.Length==2&&args[0]=="--guard")return CaptureLease.Guard(int.Parse(args[1]));
        if(args.Length==1&&args[0]=="--cable-status")return AudioBridge.CableStatus();
        if(args.Length==1&&args[0]=="--recover"){int rc=CaptureLease.Guard(0);AudioBridge.CheckCable();return rc;}
        if(args.Length==1&&(args[0]=="--bridge-test"||args[0]=="--guard-test"))
            using(var test=new AudioBridge(released))return test.Test(args[0]=="--guard-test");
        if(args.Length==1&&args[0]=="--test")return !DraftReady("a","a",2000,0)&&!DraftReady(""," ",2000,0)
            &&!DraftReady("","b",1400,1300)&&DraftReady("","b",2000,1300)
            &&!DraftReady("","b",900,0)&&RetryChecks()&&CloseChecks()&&TitleControl("conversation-header-control text-conversation-title")&&!TitleControl("conversation-header-control")&&!TitleControl("absolute inset-0 cursor-interaction")&&Neighbor(5,15)==5&&Neighbor(15,5)==4&&Neighbor(0,7)==0&&Neighbor(7,0)==-1&&More("显示更多")&&More("收起")&&More("展开显示")&&!More("删除对话")&&Match("听写",false)&&Match("停止听写",true)&&!Match("发送",false)&&!Match("停止",true)&&!Match("发送",true)&&Submit("引导",false)&&!Submit("引导",true)&&!Submit("停止",false)&&!Submit("跳过",true)&&Submit("发送",true)&&Submit("下一步",true)&&Submit("Next",true)&&!Submit("下一步",false)&&!Submit("Next",false)?0:1;
        try{
            if(args.Length==1&&args[0]=="--test-playback"){
                var q=new QuietPlayback();int old=q.Muted();float level=q.Level();
                using(q){
                    q.Start();
                    using(var nested=new QuietPlayback()){nested.Start();}
                    if(q.Muted()==0)return 5;
                }
                Console.WriteLine("initial={0} during=muted final={1} volumeUnchanged={2}",old,q.Muted(),level==q.Level());
                return q.Muted()==old&&q.Level()==level?0:5;
            }
            SetProcessDPIAware();
            var h=new IntPtr(long.Parse(args[0]));
            if(args.Length==7&&args[1]=="--ring"){
                if(ReadMark(h)!=args[2]||GetForegroundWindow()!=h)return 14;
                System.Windows.Forms.Application.Run(new Ring(h,args[2],new System.Drawing.Rectangle(int.Parse(args[3]),int.Parse(args[4]),int.Parse(args[5]),int.Parse(args[6]))));return 0;
            }
            if(args.Length==2&&(args[1]=="--start-all"||args[1]=="--start-pinned"))
                return FocusGroup(h,args[1]=="--start-all");
            if(args.Length==2&&(args[1]=="--field"||args[1]=="--field-pc")){
                try{int rc=FieldVoice(h,args[1]=="--field-pc");SearchReport("field exit="+rc);return rc;}
                catch(Exception ex){SearchReport("field error="+ex.GetType().Name);return 6;}
            }
            if(args.Length==2&&args[1]=="--search-voice"){
                try{int code=SearchVoice(h,released);SearchReport("exit="+code);return code;}
                catch(Exception ex){SearchReport("exception="+ex.GetType().Name);return 6;}
            }
            if(args.Length==2&&args[1]=="--stream"){
                int pid;GetWindowThreadProcessId(h,out pid);
                string name=Process.GetProcessById(pid).ProcessName+".exe";
                if(GetForegroundWindow()!=h)return 2;
                if(name.Equals("MiVoice.exe",StringComparison.OrdinalIgnoreCase)){
                    using(var center=Process.GetProcessById(pid)){
                        if(center.MainWindowTitle!=VoiceHealth.TestTitle||center.MainWindowHandle!=h||
                            !String.Equals(center.MainModule.FileName,Process.GetCurrentProcess().MainModule.FileName,StringComparison.OrdinalIgnoreCase))return 2;
                    }
                    return VoiceHealth.Sample(h);
                }
                var profile=MicApps.Get(name);
                if(profile==null||VoiceRoute.Codex(profile.Exe)&&profile.Mode=="native")return 2;
                return profile.Stream(h,released);
            }
            int owner;GetWindowThreadProcessId(h,out owner);
            var exe=Process.GetProcessById(owner).ProcessName.ToLowerInvariant();
            A root=null;
            if(exe!="codex"&&exe!="chatgpt")return 2;
            if(args.Length==3&&args[1]=="--activate-window"){
                if(GetForegroundWindow()!=new IntPtr(long.Parse(args[2])))return 2;
                return FlowWindow.FocusWindow(h)?0:2;
            }
            if(args.Length!=2)return 2;
            if(args[1]!="--remote")root=A.FromHandle(h);
            if(args[1]=="--rows"||args[1]=="--prev"||args[1]=="--next"||args[1]=="--toggle")return Navigate(root,h,args[1]);
            if(args[1]=="--focused-erase"||args[1]=="--dismiss-only"||args[1]=="--erase"||args[1]=="--erase-panel"){
                if(GetForegroundWindow()!=h)return 2;
                int dismissed=DismissFailedRecording(root,h);
                if(dismissed!=0)return dismissed;
                if(args[1]=="--dismiss-only")return 4;
                return EraseDraft(root,h,args[1]=="--erase-panel",args[1]=="--focused-erase");
            }
            if(args[1]=="--focus-editor"){
                for(int n=0;n<6&&GetForegroundWindow()==h;n++){
                    A send;var ed=Editor(root,Find(root,false,out send));
                    if(ed!=null&&GetForegroundWindow()==h){ed.SetFocus();Thread.Sleep(40);if(ed.Current.HasKeyboardFocus)return 0;}
                    Thread.Sleep(100);
                }
                return 2;
            }
            if(args[1]=="--probe-context"){var a=Conversation(root);Thread.Sleep(100);var b=Conversation(root);Console.WriteLine("known={0} stable={1}",a.Length>0,a==b);return a.Length>0&&a==b?0:4;}
            if(args[1]=="--probe"){Console.WriteLine("context={0} collapsed={1}",Conversation(root).Length>0,Collapsed(root));A send;var mic=Find(root,false,out send);Console.WriteLine("found={0} popup={1} editor={2}",mic!=null,popup,Editor(root,mic)!=null);return 0;}
            if(args[1]=="--confirm"||args[1]=="--panel"){
            bool blocked;Recovery(root,out blocked);if(blocked){LocalVoice.Health("未返回转写文本");return 9;}
            popup=args[1]=="--panel";
            var timer=Stopwatch.StartNew();
            var expected=System.IO.File.ReadAllLines(VoicePath(h))[0];
            if(expected.Length==0)return 13;
            while(timer.ElapsedMilliseconds<5000){
                if(GetForegroundWindow()!=h)return 2;
                int result=Confirm(root,h,expected,timer);
                if(result!=8&&result!=11&&result!=12)return result;
                if(result!=8&&timer.ElapsedMilliseconds>=950)return result;
                Thread.Sleep(115);
            }
            LocalVoice.Health("等待可发送的转写结果超时");return 8;}
            bool remote=args[1]=="--remote";
            if(!remote&&args[1]!="--hold")return 2;
            if(remote&&!MicApps.Allows(exe+".exe"))return 2;
            if(Environment.GetEnvironmentVariable("MI_CODEX_WINDOWS")=="1")return WindowsCodex(h,remote);
            using(var bridge=remote?new AudioBridge(released):null){
            bool keyup=false;
            if(remote){
                if(GetForegroundWindow()!=h)return 2;
                var uiRoot=System.Threading.Tasks.Task.Factory.StartNew(()=>A.FromHandle(h));
                int result=bridge.Open(true,MicApps.Get(exe+".exe").Fixed);
                if(result==12){LocalVoice.Health("本轮未开始听写，未收到有效音频帧");return 56;}
                playBuffered=true;
                if(result!=0)return result;
                root=uiRoot.Result;
                if(root.Current.ProcessId!=owner)return 2;
                bridge.BeforeDictation();
            }else{
            var t=new Thread(()=>{try{keyup=Console.OpenStandardInput().ReadByte()==1;}finally{released.Set();}});
            t.IsBackground=true;t.Start();
            }
            string conversation="";
            try{conversation=Conversation(root);}catch{}
            for(int attempt=0;;attempt++){
                if(GetForegroundWindow()!=h||(remote?bridge.Cancelled:released.WaitOne(0)))return 2;
                if(Invoke(root,h,false)){if(remote)bridge.Invoked();break;}
                if(attempt==0){bool blocked;Recovery(root,out blocked);if(blocked){LocalVoice.Health("未返回转写文本");return 19;}}
                if(attempt>=7){LocalVoice.Health("未定位听写按钮，请检查应用界面版本");return 3;}
                if(remote)Thread.Sleep(120);else if(released.WaitOne(150))return 3;
            }
            using(var quiet=new QuietPlayback()){
            quiet.BeginVoice(remote?bridge:null,remote);

            var clock=Stopwatch.StartNew();
            if(conversation.Length==0){try{conversation=Conversation(root);}catch{}}
            int lost=0;while(!released.WaitOne(40)&&clock.ElapsedMilliseconds<60000){lost=GetForegroundWindow()==h?0:lost+1;if(lost>=8)break;}
            if(remote)keyup=lost<8&&bridge.Drain();
            bool manual=keyup&&released.WaitOne(0)&&GetForegroundWindow()==h&&clock.ElapsedMilliseconds<60000;
            for(int i=0;i<18;i++){
                try{if(Invoke(root,h,true)){
                    if(remote)bridge.Stopped();
                    if(!manual)return remote&&bridge.Cancelled?12:9;
                    System.IO.File.WriteAllLines(VoicePath(h),new[]{conversation,inputId});
                    return popup?10:0;
                }}catch(ElementNotAvailableException){}
                Thread.Sleep(90);
            }
            return 7;
            }
            }
        }catch{return 6;}
    }
}
