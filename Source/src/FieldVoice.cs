using System;
using System.Diagnostics;
using System.Threading;
using System.Windows.Automation;
using System.Windows.Forms;
using A=System.Windows.Automation.AutomationElement;
using NAudio.CoreAudioApi;

partial class MiVoice {
    // This separate worker owns the short pre-cue mute. If the recorder exits
    // early its process handle is signalled and the sessions are restored.
    static int EarlyQuiet(int pid,bool windowsVoice){
        try{
            using(var owner=Process.GetProcessById(pid))
            using(var en=new MMDeviceEnumerator())
            using(var device=en.GetDefaultAudioEndpoint(DataFlow.Render,Role.Multimedia)){
                if(owner.HasExited||device.AudioEndpointVolume.Mute||
                    device.FriendlyName.IndexOf("VB-Audio",StringComparison.OrdinalIgnoreCase)>=0)return 0;
                var changed=new System.Collections.Generic.List<AudioSessionControl>();
                var clock=Stopwatch.StartNew();
                long launch;
                long.TryParse(Environment.GetEnvironmentVariable("MI_LAUNCH_MS"),out launch);
                long muted=-1;
                try{
                    do {
                        if(windowsVoice)device.AudioSessionManager.RefreshSessions();
                        var sessions=device.AudioSessionManager.Sessions;
                        for(int i=0;i<sessions.Count;i++){
                            AudioSessionControl session=null;
                            try{
                                session=sessions[i];
                                int app=(int)session.GetProcessID;
                                if(app<=0||app==pid||(int)session.State!=1||session.SimpleAudioVolume.Mute)continue;
                                using(var process=Process.GetProcessById(app)){
                                    if(process.ProcessName.Equals("MiVoice",StringComparison.OrdinalIgnoreCase))continue;
                                    if(windowsVoice&&process.ProcessName.Equals("TextInputHost",StringComparison.OrdinalIgnoreCase))continue;
                                }
                                changed.Add(session);
                                session=null;
                                changed[changed.Count-1].SimpleAudioVolume.Mute=true;
                            }catch{}finally{if(session!=null)session.Dispose();}
                        }
                        if(changed.Count>0&&muted<0)muted=DateTime.UtcNow.Ticks/10000-62135596800000L-launch;
                    }while(windowsVoice&&clock.ElapsedMilliseconds<75000&&!owner.WaitForExit(300));
                    if(windowsVoice||changed.Count==0)return 0;
                    // Once the master mute takes over, restore per-app levels underneath it.
                    while(clock.ElapsedMilliseconds<7000&&!owner.WaitForExit(20)){
                        if(device.AudioEndpointVolume.Mute)break;
                    }
                }finally{
                    int restored=0;
                    foreach(var session in changed){
                        try{
                            for(int i=0;i<3;i++){
                                try{
                                    if(session.SimpleAudioVolume.Mute)session.SimpleAudioVolume.Mute=false;
                                    if(!session.SimpleAudioVolume.Mute){restored++;break;}
                                }catch{}
                                Thread.Sleep(20);
                            }
                        }finally{try{session.Dispose();}catch{}}
                    }
                    if(launch>0)SearchReport("early muteMs="+muted+" sessions="+changed.Count+" restored="+restored+" durationMs="+clock.ElapsedMilliseconds);
                }
            }
            return 0;
        }catch{return 1;}
    }
    const string DraftTitle="MiScenes · 终端语音草稿";
    static int TerminalDraft(){
        var t=new Thread(()=>{
            using(var f=new Form()){
                f.Text=DraftTitle;f.Width=640;f.Height=330;
                f.StartPosition=FormStartPosition.CenterScreen;
                f.Font=new System.Drawing.Font("Microsoft YaHei UI",11);
                var note=new Label{Text="长按话筒听写，松开自动结束。核对后可手动复制，不执行命令。",Dock=DockStyle.Top,Height=52};
                var box=new TextBox{Dock=DockStyle.Fill,Multiline=true,ScrollBars=ScrollBars.Vertical,AcceptsReturn=true};
                var copy=new Button{Text="复制草稿（不发送）",Dock=DockStyle.Bottom,Height=44,TabStop=false};
                copy.Click+=(s,e)=>{
                    try{if(box.TextLength>0){Clipboard.SetText(box.Text);copy.Text="已复制 · 请核对后自行粘贴";}}
                    catch{copy.Text="剪贴板忙，请重试";} box.Focus();
                };
                box.TextChanged+=(s,e)=>copy.Text="复制草稿（不发送）";
                f.Controls.Add(box);f.Controls.Add(note);f.Controls.Add(copy);
                f.Shown+=(s,e)=>{f.Activate();box.Focus();};
                Application.Run(f);
            }
        });
        t.SetApartmentState(ApartmentState.STA);t.Start();t.Join();return 0;
    }
    struct WorkGuiInfo {
        public int size,flags;
        public IntPtr active,focus,capture,menu,move,caret;
        public int left,top,right,bottom;
    }
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    static extern bool GetGUIThreadInfo(int tid,ref WorkGuiInfo info);
    static bool WorkCaret(IntPtr h,A edit){
        if(edit.Current.ClassName!="WeWorkWindow"||edit.Current.ControlType!=ControlType.Window)return true;
        int pid;
        int tid=GetWindowThreadProcessId(h,out pid);
        var info=new WorkGuiInfo();
        info.size=System.Runtime.InteropServices.Marshal.SizeOf(info);
        return tid!=0&&edit.Current.ProcessId==pid&&GetGUIThreadInfo(tid,ref info)
            &&info.active==h&&info.focus==h&&info.caret==h&&(info.flags&1)!=0
            &&info.bottom>info.top&&info.left>=0&&info.top>=0;
    }
    static bool SameField(IntPtr h,string id){
        if(GetForegroundWindow()!=h)return false;
        try{
            var e=A.FocusedElement;
            return e!=null && !e.Current.IsPassword && e.Current.IsEnabled && e.Current.HasKeyboardFocus && RowId(e)==id && WorkCaret(h,e);
        }catch{return false;}
    }
    static bool CableListening(MMDeviceEnumerator en){
        foreach(var endpoint in en.EnumerateAudioEndPoints(DataFlow.Capture,DeviceState.Active))using(endpoint){
            if(!endpoint.FriendlyName.StartsWith(AudioBridge.Pair()+" Output (VB-Audio",StringComparison.OrdinalIgnoreCase))continue;
            var sessions=endpoint.AudioSessionManager.Sessions;
            for(int i=0;i<sessions.Count;i++)using(var session=sessions[i]){
                if((int)session.State!=1)continue;
                try{using(var owner=Process.GetProcessById((int)session.GetProcessID)){
                    string n=owner.ProcessName.ToLowerInvariant();
                    SearchReport("field capture "+n);
                    if(n=="textinputhost"||n=="speechruntime"||n=="speechrecognition")return true;
                }}catch{}
            }
        }
        return false;
    }
    // UI Automation can transiently lose focus as the voice typing panel opens.
    static bool WaitField(IntPtr h,string id,int ms){
        var timer=Stopwatch.StartNew();
        do{
            if(GetForegroundWindow()!=h)return false;
            if(SameField(h,id))return true;
            Thread.Sleep(30);
        }while(timer.ElapsedMilliseconds<ms);
        return false;
    }
    static bool FieldEscape(IntPtr h,string id){
        return WaitField(h,id,180)&&GetForegroundWindow()==h&&
            SendInput(2,new[]{new KeyInput{type=1,key=27},new KeyInput{type=1,key=27,flags=2}},40)==2;
    }
    static bool StopTyping(IntPtr h,string id,MMDeviceEnumerator en,bool pc,bool opened){
        try{
            // Only retry while Windows is still recording from this session's cable.
            bool sent=(pc||opened)&&FieldEscape(h,id);
            Thread.Sleep(240);
            if(pc)return sent;
            if(!CableListening(en))return true;
            Thread.Sleep(300);
            if(!CableListening(en))return true;
            bool retry=FieldEscape(h,id);
            if(retry)Thread.Sleep(350);
            bool stopped=!CableListening(en);
            SearchReport("field close retry="+retry+" stopped="+stopped);
            return stopped;
        }catch(Exception ex){SearchReport("field close error="+ex.GetType().Name);return false;}
    }
    static int CheckFieldAudio(){
        using(var en=new MMDeviceEnumerator()){
            var saved=MicRoute.Current(1,1);
            using(var d=en.GetDefaultAudioEndpoint(DataFlow.Capture,Role.Multimedia)){
                if(saved!=d.ID)return 1;
                var count=d.AudioSessionManager.Sessions.Count;
                return count>=0?0:2;
            }
        }
    }
    [System.Runtime.InteropServices.DllImport("user32")] static extern bool PrintWindow(IntPtr h,IntPtr dc,uint flags);
    [System.Runtime.InteropServices.DllImport("user32")] static extern IntPtr GetWindow(IntPtr h,uint cmd);
    [System.Runtime.InteropServices.DllImport("user32")] static extern IntPtr WindowFromPoint(System.Drawing.Point p);
    [System.Runtime.InteropServices.DllImport("user32")] static extern IntPtr GetAncestor(IntPtr h,uint flag);
    [System.Runtime.InteropServices.DllImport("user32")] static extern void mouse_event(uint f,uint x,uint y,uint data,UIntPtr extra);
    [System.Runtime.InteropServices.DllImport("user32")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr value);
    static bool QQBar(IntPtr h){
        var prev=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try{
            for(int attempt=0;attempt<3&&GetForegroundWindow()==h;attempt++){
                if(attempt>0)Thread.Sleep(70);
                try{if(QQPhysical(h))return true;}
                catch(ElementNotAvailableException){SearchReport("qq transient control");}
            }
            return false;
        }finally{if(prev!=IntPtr.Zero)SetThreadDpiAwarenessContext(prev);}
    }
    static bool QQFocused(IntPtr h,int pid,System.Windows.Rect window){
        if(GetForegroundWindow()!=h)return false;
        try{
            var edit=A.FocusedElement;
            if(edit==null)return false;
            var e=edit.Current;
            var box=e.BoundingRectangle;
            return e.ProcessId==pid&&e.ControlType==ControlType.Edit&&e.HasKeyboardFocus
                &&e.IsEnabled&&!e.IsPassword&&!e.IsOffscreen&&!box.IsEmpty
                &&window.Contains(box)&&box.Width>window.Width*0.08
                &&box.Top>=window.Top&&box.Bottom-window.Top<Math.Min(190,window.Height/4)
                &&box.Left>window.Left+window.Width*0.07;
        }catch(ElementNotAvailableException){return false;}
    }
    static bool QQPhysical(IntPtr h){
        int pid;GetWindowThreadProcessId(h,out pid);
        using(var p=Process.GetProcessById(pid))if(p.ProcessName.ToLowerInvariant()!="qqlive")return false;
        var w=A.FromHandle(h);
        var r=w.Current.BoundingRectangle;
        if(w.Current.ClassName!="EVO_WidgetWin_0"||GetWindow(h,4)==IntPtr.Zero||r.Width<650||r.Width>10000)return false;
        if(QQFocused(h,pid,r))return true;
        int cx=0,cy=0,rad=0;
        using(var b=new System.Drawing.Bitmap((int)r.Width,144)){
            using(var g=System.Drawing.Graphics.FromImage(b)){
                var dc=g.GetHdc();try{if(!PrintWindow(h,dc,2))return false;}finally{g.ReleaseHdc(dc);}
            }
            // Match a circular lens, diagonal handle and adjacent vertical divider.
            var bits=b.LockBits(new System.Drawing.Rectangle(0,0,b.Width,b.Height),System.Drawing.Imaging.ImageLockMode.ReadOnly,b.PixelFormat);
            var bytes=new byte[bits.Stride*b.Height];
            try{System.Runtime.InteropServices.Marshal.Copy(bits.Scan0,bytes,0,bytes.Length);}finally{b.UnlockBits(bits);}
            Func<int,int,int> light=(x,y)=>bytes[y*bits.Stride+4*x+1];
            for(int x=b.Width/4;x<b.Width-140&&rad==0;x++)
            for(int y=17;y<96&&rad==0;y++){
                if(light(x,y)<110)continue;
                for(int a=5;a<=21;a++){
                    int v=y+a; if(v<3.6*a||v>4.65*a)continue;
                    int baseLevel=light(x,v);
                    int threshold=Math.Max(96,baseLevel+22);
                    if(light(x,y)<threshold||light(x,v+a)<threshold||light(x-a,v)<threshold||light(x+a,v)<threshold)continue;
                    int hits=0;
                    for(int j=0;j<16;j++){
                        double angle=j*Math.PI/8;
                        int xx=x+(int)Math.Round(a*Math.Cos(angle)),yy=v+(int)Math.Round(a*Math.Sin(angle));
                        if(light(xx,yy)>threshold||light(xx+1,yy)>threshold||light(xx,yy+1)>threshold)hits++;
                    }
                    if(hits<15||light(x+a,v+a)<threshold||light(x-a,v+a)>threshold)continue;
                    for(int dx=3*a;dx<=5*a;dx++){
                        int n=0;
                        for(int k=-a/2;k<=a/2;k++)if(light(x+dx,v+k)>light(x+dx-3,v+k)+10)n++;
                        if(n>=a-1 && x>10*a){cx=x;cy=v;rad=a;break;}
                    }
                    if(rad!=0)break;
                }
            }
        }
        if(rad==0){SearchReport("qq search lens missing");return false;}
        var at=new System.Drawing.Point((int)r.Left+cx-rad*10,(int)r.Top+cy);
        if(GetForegroundWindow()!=h||GetAncestor(WindowFromPoint(at),2)!=h||Control.MouseButtons!=MouseButtons.None)return false;
        var old=Cursor.Position;
        try{
            Cursor.Position=at;Thread.Sleep(45);
            if(Cursor.Position!=at||GetForegroundWindow()!=h||GetAncestor(WindowFromPoint(at),2)!=h||w.Current.BoundingRectangle!=r)return false;
            mouse_event(6,0,0,0,UIntPtr.Zero);
        }finally{if(Cursor.Position==at)Cursor.Position=old;}
        for(int i=0;i<12&&GetForegroundWindow()==h;i++){
            Thread.Sleep(32);
            if(QQFocused(h,pid,r)){
                Thread.Sleep(32);
                if(QQFocused(h,pid,r))return true;
            }
        }
        SearchReport("qq search focus timeout");return false;
    }
    static bool DraftReady(string initial,string last,long elapsed,long changed){
        return !String.IsNullOrWhiteSpace(last) && last!=initial && elapsed>=1050 && elapsed-changed>=550;
    }
    static int FieldVoice(IntPtr h,bool pc,Func<string> readDraft=null,string original=null){
        bool qq=Environment.GetEnvironmentVariable("MI_QQ_SEARCH")=="1";
        if(Environment.GetEnvironmentVariable("MI_OPEN_PROMPT")=="1"&&!OpenNav.FocusPrompt(h))return 16;
        if(qq&&!QQBar(h)){SearchReport("qq search unavailable");return 16;}
        if(qq)SearchReport("qq search focused");
        var edit=A.FocusedElement;
        if(edit==null||edit.Current.IsPassword||!edit.Current.HasKeyboardFocus||GetForegroundWindow()!=h||!WorkCaret(h,edit))return 16;
        var id=RowId(edit);
        object obj;
        var value=edit.TryGetCurrentPattern(ValuePattern.Pattern,out obj)?(ValuePattern)obj:null;
        if(value!=null&&value.Current.IsReadOnly)return 16;
        bool submit=Environment.GetEnvironmentVariable("MI_FIELD_SUBMIT")=="1";
        string initial=submit&&value!=null?value.Current.Value:null;
        using(var en=new MMDeviceEnumerator())
        using(var pcLease=pc?new CaptureLease():null)
        using(var stream=pc?null:new AudioBridge(released)){
            if(pc){
                pcLease.Watch();
                var watcher=new Thread(()=>{try{Console.OpenStandardInput().ReadByte();}finally{released.Set();}});
                watcher.IsBackground=true;watcher.Start();
            }else{
                int rc=stream.Open(true,true);if(rc!=0)return rc;
            }
            using(var language=new SearchLanguage(h)){
                if(!WaitField(h,id,180)||released.WaitOne(0)){if(qq)SearchReport("qq focus changed or released");return 16;}
                // Do not toggle off a pre-existing Win+H recording.
                if(!pc&&CableListening(en)){SearchReport("field busy before Win+H");return 17;}
                // Windows plays its own cues. Only background sessions are muted.
                if(!WaitField(h,id,180)||!Chord(72,false)){if(qq)SearchReport("qq dictation shortcut failed");return 16;}
                int result=59;
                bool opened=false,stopped=false;
                try {
                    var clock=Stopwatch.StartNew();
                    if(!pc){

                        while(clock.ElapsedMilliseconds<3000&&WaitField(h,id,180)){
                            if(CableListening(en)){opened=true;break;}
                            Thread.Sleep(90);
                        }
                        if(!opened){SearchReport("field capture unavailable");return GetForegroundWindow()==h?54:2;}
                        Thread.Sleep(250);
                        if(!WaitField(h,id,180)){SearchReport("field focus lost");return 2;}
                        stream.Invoked();
                    }
                    if(!pc)stream.Play();
                    while(!released.WaitOne(60)){
                        if(clock.ElapsedMilliseconds>60000||!WaitField(h,id,180)){
                            SearchReport("field capture target lost or timed out");return 2;
                        }
                    }
                    if(!pc){
                        if(!stream.Drain())return 12;
                        stream.Stopped();
                    }
                    // Wait for the recognizer to commit the tail before dismissing the flyout.
                    var tail=Stopwatch.StartNew();
                    string last=readDraft==null?initial:original;
                    long lastChange=0;
                    while(tail.ElapsedMilliseconds<(readDraft==null?2250:5000)){
                        if(!WaitField(h,id,180)){SearchReport("field focus lost");return 2;}
                        if(readDraft!=null){
                            string now;
                            try{now=readDraft();}
                            catch(ElementNotAvailableException){SearchReport("codex editor replaced");return 2;}
                            if(now==null){SearchReport("codex draft unreadable");return 16;}
                            if(now!=last){last=now;lastChange=tail.ElapsedMilliseconds;}
                            if(DraftReady(original,last,tail.ElapsedMilliseconds,lastChange))break;
                        }else if(submit&&value!=null){
                            string now=value.Current.Value;
                            if(now!=last){last=now;lastChange=tail.ElapsedMilliseconds;}
                            if(!String.IsNullOrWhiteSpace(now)&&now!=initial &&
                               tail.ElapsedMilliseconds>=750&&tail.ElapsedMilliseconds-lastChange>=400)break;
                        }else if(tail.ElapsedMilliseconds>=1050)break;
                        Thread.Sleep(70);
                    }
                    if(readDraft!=null){
                        bool stable=DraftReady(original,last,tail.ElapsedMilliseconds,lastChange);
                        SearchReport("codex windows stable="+stable+" tailMs="+tail.ElapsedMilliseconds);
                        if(!stable)result=55;
                    }else if(submit&&value!=null)result=String.IsNullOrWhiteSpace(last)||last==initial?55:14;
                } finally {
                    stopped=StopTyping(h,id,en,pc,opened);
                    if(!stopped)SearchReport("field close unconfirmed");
                }
                if(!stopped)return 17;
                return result;
            }
        }
    }
}
