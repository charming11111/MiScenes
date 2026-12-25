using System;
using System.Linq;
using System.IO;
using System.Net;
using System.Diagnostics;
using System.Security.Cryptography;
using System.Threading;
using System.Web.Script.Serialization;
using System.Runtime.InteropServices;
using System.Windows.Forms;
using Microsoft.Win32;
using System.Collections.Generic;

class Updater {
    const string Repo="charming11111/MiScenes";
    const string Prefix="MiScenes-Delta1-";
    static string app=AppDomain.CurrentDomain.BaseDirectory;
    static string At(string name){return Path.Combine(app,name);}
    static readonly string[] modules={"MiScenes.exe","MiVoice.exe","MiAuthor.exe","MiSbc.dll","NAudio.dll","MiScenes-Fluent.ico","libsbc-LICENSE.txt","libsbc-NOTICE.txt","LICENSE.txt","NAudio-LICENSE.txt"};
    public class Asset { public string name,digest,browser_download_url; public long size; }
    public class Release { public string tag_name; public bool draft=true; public Asset[] assets; }
    [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h,int m,IntPtr w,IntPtr l);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint id);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr FindWindow(string cls,string title);
    static string Hash(string path){
        using(var f=File.OpenRead(path))
        using(var h=SHA256.Create())return "sha256:"+BitConverter.ToString(h.ComputeHash(f)).Replace("-","").ToLowerInvariant();
    }
    static void Require(bool ok,string message){if(!ok)throw new IOException(message);}
    static Dictionary<string,Asset> Plan(Release release,string tag){
        Require(release.tag_name==tag&&!release.draft,"发布版本不匹配");
        var plan=new Dictionary<string,Asset>();
        foreach(string n in modules){
            string name=Prefix+n+".bin";
            var a=release.assets.SingleOrDefault(x=>x.name==name);
            Require(a!=null&&a.size>0&&a.size<33554432&&a.browser_download_url=="https://github.com/"+Repo+"/releases/download/"+tag+"/"+name
                &&System.Text.RegularExpressions.Regex.IsMatch(a.digest??"",@"\Asha256:[a-f0-9]{64}\z"),"增量清单不完整，请使用完整安装包");
            if(!File.Exists(At(n))||Hash(At(n))!=a.digest)plan.Add(n,a);
        }
        return plan;
    }
    static void Verify(string file,Asset a){
        Require(new FileInfo(file).Length==a.size&&Hash(file)==a.digest,"更新文件校验失败");
    }
    static void Install(Dictionary<string,Asset> plan,string dir,Action launch){
        var done=new Stack<string>();
        string backup=Path.Combine(dir,"backup");
        Directory.CreateDirectory(backup);
        var configs=new[]{"*.json","*.txt"}.SelectMany(x=>Directory.GetFiles(app,x)).ToArray();
        foreach(var f in configs)File.Copy(f,Path.Combine(backup,Path.GetFileName(f)));
        try {
            foreach(var pair in plan){
                string n=pair.Key,source=Path.Combine(dir,n),dest=At(n),old=Path.Combine(backup,n);
                Verify(source,pair.Value);
                if(File.Exists(dest)){
                    if(!File.Exists(old))File.Copy(dest,old);
                    File.Replace(source,dest,null);
                }else File.Move(source,dest);
                done.Push(n);
                Verify(dest,pair.Value);
            }
            launch();
        }catch{
            foreach(string n in done){
                string old=Path.Combine(backup,n);
                if(File.Exists(old))File.Copy(old,At(n),true);
                else File.Delete(At(n));
            }
            foreach(var f in configs){
                string copy=Path.Combine(backup,Path.GetFileName(f));
                if(!File.Exists(f)||Hash(copy)!=Hash(f))File.Copy(copy,f,true);
            }
            throw;
        }
    }
    static Process StartApp(){
        return Process.Start(new ProcessStartInfo(At("MiScenes.exe")){WorkingDirectory=app,UseShellExecute=false});
    }
    static void Health(){
        using(var p=StartApp()){
            for(int i=0;i<100&&!p.WaitForExit(200);i++){
                uint owner;
                IntPtr h=FindWindow("MiScenesRust_2717",null);
                GetWindowThreadProcessId(h,out owner);
                if(h!=IntPtr.Zero&&owner==p.Id&&p.Responding&&!p.WaitForExit(1500))return;
            }
            if(!p.HasExited){p.Kill();p.WaitForExit(5000);}
            throw new IOException("新版启动检查失败");
        }
    }
    class Client:WebClient {
        protected override WebRequest GetWebRequest(Uri u){
            var r=base.GetWebRequest(u);r.Timeout=45000;return r;
        }
    }
    static void Run(string tag,int pid,IntPtr hwnd,Action<string,int> report){
        Require(System.Text.RegularExpressions.Regex.IsMatch(tag,@"\Av[0-9]+\.[0-9]+(\.[0-9]+)?(-(beta|rc|alpha)\.[0-9]+)?\z"),"版本号无效");
        var parent=Process.GetProcessById(pid);
        Require(String.Equals(parent.MainModule.FileName,At("MiScenes.exe"),StringComparison.OrdinalIgnoreCase),"请从 MiScenes 启动更新");
        string dir=Path.Combine(app,"..","Backups",DateTime.Now.ToString("yyyyMMdd-HHmmss")+"-"+Guid.NewGuid().ToString("N"));
        using(var c=new Client()){
            c.Headers["User-Agent"]="MiScenes-Updater";
            var json=c.DownloadString("https://api.github.com/repos/"+Repo+"/releases/tags/"+tag);
            var plan=Plan(new JavaScriptSerializer().Deserialize<Release>(json),tag);
            Require(plan.ContainsKey("MiScenes.exe"),"主程序版本未变化");
            Directory.CreateDirectory(dir);
            long total=plan.Values.Sum(x=>x.size),received=0;
            foreach(var pair in plan){
                string file=Path.Combine(dir,pair.Key);
                var a=pair.Value;
                using(var input=c.OpenRead(a.browser_download_url))
                using(var output=new FileStream(file,FileMode.CreateNew,FileAccess.Write)){
                    byte[] buf=new byte[65536];int count;
                    while((count=input.Read(buf,0,buf.Length))>0){
                        Require(output.Length+count<=a.size,"文件大小异常");
                        output.Write(buf,0,count);received+=count;
                        report("正在下载 "+pair.Key,(int)(received*95/total));
                    }
                }
                Verify(file,a);
            }
            var v=FileVersionInfo.GetVersionInfo(Path.Combine(dir,"MiScenes.exe"));
            var old=FileVersionInfo.GetVersionInfo(At("MiScenes.exe"));
            Require(String.Equals("v"+v.ProductVersion.Replace(" ","-").Replace("-Beta-","-beta.").Replace("-RC-","-rc."),tag,StringComparison.Ordinal),"主程序与发布版本不一致");
            Require(new Version(v.FileVersion)>new Version(old.FileVersion),"已阻止重复安装或降级");
            File.WriteAllText(Path.Combine(dir,"update.log"),tag+" "+received+" bytes "+String.Join(", ",plan.Keys));
            uint owner; GetWindowThreadProcessId(hwnd,out owner);
            Require(!parent.HasExited&&owner==pid,"原窗口已关闭");
            Require(!Process.GetProcessesByName("MiVoice").Any()&&!Process.GetProcessesByName("MiAuthor").Any(),"请先结束录音并关闭编辑工具");
            report("正在备份配置并重启 MiScenes",97);
            Require(PostMessage(hwnd,273,new IntPtr(22),IntPtr.Zero)&&parent.WaitForExit(10000),"原程序未能正常退出");
            try{Install(plan,dir,Health);}
            catch{StartApp();throw;}
            report("升级完成",100);
            try{using(var k=Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Uninstall\MiScenes.Xiaomi.2717.32B8_is1",true)){
                if(k!=null)k.SetValue("DisplayVersion",v.ProductVersion);
            }}catch(UnauthorizedAccessException){}
        }
    }
#if !TEST
    [STAThread] static void Main(string[] args){
        if(args.Length!=3)return;
        ServicePointManager.SecurityProtocol=SecurityProtocolType.Tls12;
        bool owner;
        using(var gate=new Mutex(true,@"Local\MiScenesDelta1",out owner)){
            if(!owner)return;
            var f=new Form{Text="MiScenes · 在线升级",Width=410,Height=145,ControlBox=false,StartPosition=FormStartPosition.CenterScreen,FormBorderStyle=FormBorderStyle.FixedDialog};
            var label=new Label{Left=20,Top=18,Width=365,Text="正在比对版本文件…"};
            var bar=new ProgressBar{Left=20,Top=53,Width=355};
            f.Controls.Add(label);f.Controls.Add(bar);
            f.Shown+=async delegate{
                try{
                    await System.Threading.Tasks.Task.Run(()=>Run(args[0],int.Parse(args[1]),new IntPtr(long.Parse(args[2])),(s,n)=>f.Invoke((Action)delegate{label.Text=s+"  "+n+"%";bar.Value=n;})));
                }catch(Exception e){
                    MessageBox.Show(f,"无法完成升级。"+e.Message+"\n可在 GitHub 发布页下载完整安装包。","MiScenes");
                }finally{f.Close();}
            };
            Application.Run(f);
        }
    }
#endif
#if TEST
    static void Main(){
        app=Path.Combine(Path.GetTempPath(),"MiScenesTest-"+Guid.NewGuid());
        Directory.CreateDirectory(app);
        try{
            var dir=At("stage");Directory.CreateDirectory(dir);
            File.WriteAllText(At("settings.json"),"keep");
            foreach(string n in modules)File.WriteAllText(At(n),"old");
            string tag="v0.14-beta.1";
            var r=new Release{draft=false,tag_name=tag,assets=modules.Select(n=>new Asset{name=Prefix+n+".bin",size=3,digest=Hash(At(n)),browser_download_url="https://github.com/"+Repo+"/releases/download/"+tag+"/"+Prefix+n+".bin"}).ToArray()};
            Require(Plan(r,tag).Count==0,"skip");
            var src=Path.Combine(dir,modules[0]);
            File.WriteAllText(src,"new");r.assets[0].digest=Hash(src);
            var plan=Plan(r,tag);Require(plan.Count==1,"delta");
            bool failed=false;
            try{Install(plan,dir,()=>{File.WriteAllText(At("settings.json"),"bad");throw new IOException();});}catch(IOException){failed=true;}
            Require(failed&&File.ReadAllText(At(modules[0]))=="old"&&File.ReadAllText(At("settings.json"))=="keep","rollback");
            File.WriteAllText(src,"bad");failed=false;
            try{Verify(src,r.assets[0]);}catch(IOException){failed=true;}
            Require(failed,"digest");
            File.WriteAllText(src,"new");dir=At("stage2");Directory.CreateDirectory(dir);File.Move(src,Path.Combine(dir,modules[0]));
            Install(plan,dir,()=>{});Require(Plan(r,tag).Count==0,"success");
            Console.WriteLine("PASS: skip, one delta, rollback, digest, install");
        }finally{Directory.Delete(app,true);}
    }
#endif
}
