using System;
using System.Diagnostics;
using System.Threading;
using System.Windows.Automation;
using System.Windows.Forms;
using A=System.Windows.Automation.AutomationElement;
using NAudio.CoreAudioApi;

partial class MiVoice {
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
    static bool SameField(IntPtr h,string id){
        if(GetForegroundWindow()!=h)return false;
        try{
            var e=A.FocusedElement;
            return e!=null && !e.Current.IsPassword && e.Current.IsEnabled && e.Current.HasKeyboardFocus && RowId(e)==id;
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
    static void FieldEscape(IntPtr h,string id){
        if(SameField(h,id))SendInput(2,new[]{new KeyInput{type=1,key=27},new KeyInput{type=1,key=27,flags=2}},40);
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
    static int FieldVoice(IntPtr h,bool pc){
        var edit=A.FocusedElement;
        if(edit==null||edit.Current.IsPassword||!edit.Current.HasKeyboardFocus||GetForegroundWindow()!=h)return 16;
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
                if(!SameField(h,id)||released.WaitOne(0)||!Chord(72,false))return 16;
                int result=59;
                try {
                    var clock=Stopwatch.StartNew();
                    if(!pc){
                        bool active=false;
                        while(clock.ElapsedMilliseconds<3000&&SameField(h,id)){
                            if(CableListening(en)){active=true;break;}
                            Thread.Sleep(90);
                        }
                        if(!active)return 54;
                        Thread.Sleep(250);
                        if(!SameField(h,id))return 2;
                        stream.Invoked();stream.StartCue();
                    }
                    // Keep both cues audible and leave the virtual cable untouched.
                    using(var quiet=new QuietPlayback()){
                        if(!released.WaitOne(0)){
                            try{
                                using(var speaker=en.GetDefaultAudioEndpoint(DataFlow.Render,Role.Multimedia)){
                                    if(speaker.FriendlyName.IndexOf("VB-Audio",StringComparison.OrdinalIgnoreCase)<0)
                                        quiet.Start(true);
                                }
                            }catch(System.Runtime.InteropServices.COMException){}
                        }
                        while(!released.WaitOne(60)){
                            if(clock.ElapsedMilliseconds>60000||!SameField(h,id))return 2;
                        }
                    }
                    if(!pc){
                        if(!stream.Drain())return 12;
                        stream.Stopped();
                    }
                    // Wait for the recognizer to commit the tail before dismissing the flyout.
                    var tail=Stopwatch.StartNew();
                    string last=initial;
                    long lastChange=0;
                    while(tail.ElapsedMilliseconds<2250){
                        if(!SameField(h,id))return 2;
                        if(submit&&value!=null){
                            string now=value.Current.Value;
                            if(now!=last){last=now;lastChange=tail.ElapsedMilliseconds;}
                            if(!String.IsNullOrWhiteSpace(now)&&now!=initial &&
                               tail.ElapsedMilliseconds>=750&&tail.ElapsedMilliseconds-lastChange>=400)break;
                        }else if(tail.ElapsedMilliseconds>=1050)break;
                        Thread.Sleep(70);
                    }
                    if(submit&&value!=null)result=String.IsNullOrWhiteSpace(last)||last==initial?55:14;
                } finally {
                    // Close before restoring the input language. Never press Win+H a second time.
                    FieldEscape(h,id);
                    Thread.Sleep(240);
                }
                if(!pc&&CableListening(en)){
                    Thread.Sleep(350);
                    if(CableListening(en))return 17;
                }
                return result;
            }
        }
    }
}
