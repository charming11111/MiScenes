using System;
using System.IO;
using System.Linq;
using System.Windows.Forms;
using System.IO.Compression;
using System.Diagnostics;
using System.Reflection;
using System.Threading;
[assembly: AssemblyVersion("0.11.0.2")]
[assembly: AssemblyInformationalVersion("0.11 Beta 2")]
class Single {
    const string title="MiScenes";
    static string root=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs","MiScenes");
    static string FileAt(string name){return Path.Combine(root,name);}
    static bool Ask(string text){return MessageBox.Show(text,title,MessageBoxButtons.YesNo,MessageBoxIcon.Question)==DialogResult.Yes;}
    static bool SameBuild(){
#if INSTALLED
        return File.Exists(FileAt("App/MiScenes.exe"));
#else
        using(var stream=Assembly.GetExecutingAssembly().GetManifestResourceStream("files"))
        using(var zip=new ZipArchive(stream,ZipArchiveMode.Read)){
            foreach(var name in new[]{"App/MiScenes.exe","App/MiVoice.exe","App/MiSbc.dll","App/MiAuthor.exe","App/NAudio.dll"}){
                var entry=zip.GetEntry(name);
                if(entry==null||!File.Exists(FileAt(name)))return false;
                using(var input=entry.Open())
                using(var bytes=new MemoryStream()){
                    input.CopyTo(bytes);
                    if(!File.ReadAllBytes(FileAt(name)).SequenceEqual(bytes.ToArray()))return false;
                }
            }
            return true;
        }
#endif
    }
    static void Expand(){
        using(var stream=Assembly.GetExecutingAssembly().GetManifestResourceStream("files"))
        using(var zip=new ZipArchive(stream,ZipArchiveMode.Read)){
            foreach(var item in zip.Entries){
                string dest=Path.GetFullPath(FileAt(item.FullName));
                if(!dest.StartsWith(root+"\\",StringComparison.OrdinalIgnoreCase))throw new IOException();
                if(item.FullName=="App/scenes.json"&&File.Exists(dest))continue;
                using(var data=item.Open())
                using(var buffer=new MemoryStream()){
                    data.CopyTo(buffer);
                    byte[] bytes=buffer.ToArray();
                    if(File.Exists(dest)&&File.ReadAllBytes(dest).SequenceEqual(bytes))continue;
                    Directory.CreateDirectory(Path.GetDirectoryName(dest));
                    string tmp=dest+"."+Guid.NewGuid()+".tmp";
                    try{
                        File.WriteAllBytes(tmp,bytes);
                        if(File.Exists(dest))File.Replace(tmp,dest,null);else File.Move(tmp,dest);
                    }finally{if(File.Exists(tmp))File.Delete(tmp);}
                }
            }
        }
    }
    static int Run(string name,string args,bool wait){
        string exe=FileAt(name);
        using(var p=Process.Start(new ProcessStartInfo(exe,args){WorkingDirectory=Path.GetDirectoryName(exe),UseShellExecute=true})){
            if(!wait)return 0;
            p.WaitForExit();return p.ExitCode;
        }
    }
    [STAThread] static int Main(string[] args){
        bool test=args.Contains("--verify");
        try{
            if(test){
                root=Path.Combine(Path.GetTempPath(),"MiScenes-"+Guid.NewGuid());
                try{
                    Expand();
                    File.WriteAllText(FileAt("App/scenes.json"),"keep");
                    File.WriteAllText(FileAt("App/remote.json"),"keep");
                    File.Delete(FileAt("App/MiSbc.dll"));
                    Expand();
                    return File.ReadAllText(FileAt("App/scenes.json"))=="keep"&&File.ReadAllText(FileAt("App/remote.json"))=="keep"&&File.Exists(FileAt("App/MiSbc.dll"))?0:4;
                }finally{if(Directory.Exists(root))Directory.Delete(root,true);}
            }
            bool owner;
            using(var gate=new Mutex(true,@"Local\MiScenes_Single_061",out owner)){
                if(!owner)return 0;
                bool force=args.Contains("--bind")||(Control.ModifierKeys&Keys.Shift)!=0;
#if INSTALLED
                root=AppDomain.CurrentDomain.BaseDirectory.TrimEnd(Path.DirectorySeparatorChar);
#endif
                bool running=false,local=false;
                foreach(var proc in Process.GetProcessesByName("MiScenes")){
                    using(proc){
                        if(proc.SessionId!=Process.GetCurrentProcess().SessionId)continue;
                        running=true;
                        try{local|=String.Equals(proc.MainModule.FileName,Path.GetFullPath(FileAt("App/MiScenes.exe")),StringComparison.OrdinalIgnoreCase);}catch{}
                    }
                }
                if(running){
                    if(!force&&local&&SameBuild())return Run("App/MiScenes.exe","",false);
                    MessageBox.Show("请先退出正在运行的 MiScenes，再更新或重新绑定遥控器。",title);return 0;
                }
#if !INSTALLED
                Expand();
#endif
                string binder="BindRemote.exe";
                if(force||!File.Exists(FileAt("App/remote.json"))||Run(binder,"--check",true)==2){
                    if(!Ask("请先在 Windows 蓝牙设置中配对小米遥控器，按方向键唤醒。\n\n现在检测并绑定吗？仅对匹配的遥控器提示安装 Quarbor 驱动。已有驱动将直接复用。绑定后自动启动。"))return 0;
                    if(Run(binder,"",true)!=0)return 1;
                }
                return Run("App/MiScenes.exe","",false);
            }
        }catch(Exception e){if(!test)MessageBox.Show("启动失败，请确认已退出旧版并检查目录权限。\n"+e.Message,title);return 5;}
    }
}
