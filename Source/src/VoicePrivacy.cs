using System;
using System.IO;
using System.Windows.Forms;
using System.Threading;
using System.Drawing;
using System.Diagnostics;

internal static class VoicePrivacy {
    static readonly string home=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"MiScenes");
    const string record="voice-consent-v1.txt";
    const string summary="MiScenes 会用所选麦克风收音，读取当前输入框以核对文字。Windows、Codex 或输入法可能将音频和文字发送到其服务器。其他录音程序也可能收到声音。请避免录入敏感信息，并征得旁人同意。";
    static readonly string[] logs={"voice-events.log","search-voice.log","transport-status.txt","bridge-status.txt","cue-history.txt","voice-result.txt","test-status.txt"};
    public static bool Capture(string mode){
        switch(mode){
            case "--hold":case "--remote":case "--stream":case "--search-voice":case "--field":case "--field-pc":return true;
            default:return false;
        }
    }
    static string Read(string dir){
        try{return File.ReadAllText(Path.Combine(dir,record));}catch{return "";}
    }
    public static bool Allowed(){return Read(home)=="allow";}
    static void Save(string dir,bool allow){
        Directory.CreateDirectory(dir);
        File.WriteAllText(Path.Combine(dir,record),allow?"allow":"deny");
    }
    static void Notice(){
        try{Process.Start(Path.Combine(Environment.SystemDirectory,"notepad.exe"),"\""+Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"libsbc-NOTICE.txt")+"\"");}
        catch{MessageBox.Show("请打开安装目录下的 App\\libsbc-NOTICE.txt。");}
    }
    static bool ShouldAsk(string dir){
        var decision=Read(dir);
        return decision!="allow" && decision!="deny";
    }
    static void ApplyPrompt(string dir,DialogResult choice){
        // Only the privacy page's explicit withdrawal persists a refusal.
        if(choice==DialogResult.Yes)Save(dir,true);
    }
    static void Choose(IWin32Window parent){
        var choice=MessageBox.Show(parent,summary+"\n\n是否允许以后的语音输入？本次不录音。同意后请回到目标输入框，重新按住话筒。选择“否”只拒绝本次，下次使用语音时会再次询问。可在「语音中心 → 隐私」更改或阅读完整说明。",
            "MiScenes · 语音授权",MessageBoxButtons.YesNo,MessageBoxIcon.Question,MessageBoxDefaultButton.Button2);
        ApplyPrompt(home,choice);
    }
    public static int Prompt(){
        bool owner;
        using(var gate=new Mutex(true,@"Local\MiScenesVoicePrivacyV1",out owner)){
            if(!owner||!ShouldAsk(home))return 0;
            try{Choose(null);return 0;}catch{MessageBox.Show("无法保存授权，语音未开启。");return 1;}
        }
    }
    static int Clear(string dir){
        int count=0;
        foreach(var name in logs){
            string file=Path.Combine(dir,name);
            if(!File.Exists(file))continue;
            File.Delete(file);count++;
        }
        return count;
    }
    public static void AddPage(TabControl tabs){
        var page=new TabPage("  隐私  "){BackColor=Color.White};
        tabs.TabPages.Add(page);
        var status=new Label{Bounds=new Rectangle(24,14,694,36),ForeColor=Color.RoyalBlue};
        Action refresh=()=>status.Text=Allowed()?"已授权语音输入 · 仍须启用语音并允许相应应用":
            ShouldAsk(home)?"未授权 · 下次使用语音时会询问，普通按键不受影响":"已撤回授权 · 点击更改语音授权可重新开启";
        refresh();page.Enter+=(s,e)=>refresh();
        var desc=new Label{Bounds=new Rectangle(24,62,694,95),Text=summary};
        var toggle=new Button{Text="更改语音授权",Bounds=new Rectangle(24,166,178,40)};
        var read=new Button{Text="隐私与第三方声明",Bounds=new Rectangle(220,166,205,40)};
        var details=new Label{Bounds=new Rectangle(24,230,694,108),Text="撤回后会阻止新的收音，请先结束正在进行的听写。清理仅删除本机语音事件、桥接、提示音和诊断记录，不删除场景、绑定、短语、升级备份及第三方数据。后续使用会产生新日志。"};
        var clear=new Button{Text="清理语音诊断记录",Bounds=new Rectangle(24,352,205,40)};
        toggle.Click+=(s,e)=>{
            try{
                if(Allowed()){
                    if(MessageBox.Show(page,"确认撤回并停止后续语音输入？以后不会自动询问，可在此重新授权。正在进行的听写请手动结束。","撤回授权",MessageBoxButtons.YesNo,MessageBoxIcon.Question,MessageBoxDefaultButton.Button2)==DialogResult.Yes)Save(home,false);
                }else Choose(page);
            }catch{MessageBox.Show(page,"无法更改授权，请检查本地文件权限。");}
            refresh();
        };
        read.Click+=(s,e)=>Notice();
        clear.Click+=(s,e)=>{
            if(MessageBox.Show(page,"删除以下本地诊断文件？\n"+String.Join("\n",logs),"清理记录",MessageBoxButtons.YesNo,MessageBoxIcon.Question,MessageBoxDefaultButton.Button2)!=DialogResult.Yes)return;
            try{MessageBox.Show(page,"已删除 "+Clear(home)+" 个文件。");}
            catch{MessageBox.Show(page,"部分记录未清理，请结束听写并检查文件权限。");}
        };
        page.Controls.AddRange(new Control[]{status,desc,toggle,read,details,clear});
    }
    public static int SelfTest(){
        var dir=Path.Combine(Path.GetTempPath(),"MiScenes-Privacy-"+Guid.NewGuid());
        Directory.CreateDirectory(dir);
        try{
            if(Read(dir)=="allow"||Capture("--confirm")||!Capture("--remote")||!Capture("--field-pc")||!Capture("--stream"))return 1;
            for(int i=0;i<2;i++){
                ApplyPrompt(dir,DialogResult.No);
                if(!ShouldAsk(dir)||File.Exists(Path.Combine(dir,record)))return 5;
            }
            ApplyPrompt(dir,DialogResult.Cancel);
            if(!ShouldAsk(dir))return 6;
            ApplyPrompt(dir,DialogResult.Yes);
            if(Read(dir)!="allow"||ShouldAsk(dir))return 2;
            Save(dir,false);
            if(ShouldAsk(dir))return 7;
            foreach(string n in logs)File.WriteAllText(Path.Combine(dir,n),"test");
            var keep=Path.Combine(dir,"scenes.json");File.WriteAllText(keep,"keep");
            if(Clear(dir)!=logs.Length||Clear(dir)!=0||Read(dir)!="deny"||File.ReadAllText(keep)!="keep")return 3;
            using(var tabs=new TabControl()){AddPage(tabs);if(tabs.TabPages.Count!=1||tabs.TabPages[0].Controls.Count!=6)return 4;}
            return 0;
        }finally{Directory.Delete(dir,true);}
    }
}
