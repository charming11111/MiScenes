using System;
using System.IO;
using System.Linq;
using System.Windows.Forms;
using System.IO.Compression;
using System.Diagnostics;
using System.Reflection;
using System.Threading;
[assembly: AssemblyVersion("0.14.0.6")]
[assembly: AssemblyInformationalVersion("0.14 Beta 6")]
class Single {
    const string title="MiScenes";
    static string root=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs","MiScenes");
    static string FileAt(string name){return Path.Combine(root,name);}
    static bool Ask(string text){return MessageBox.Show(text,title,MessageBoxButtons.YesNo,MessageBoxIcon.Question)==DialogResult.Yes;}
    static bool NewerInstalled(){
        string exe=FileAt("App/MiScenes.exe");
        Version installed;
        return File.Exists(exe)&&Version.TryParse(FileVersionInfo.GetVersionInfo(exe).FileVersion,out installed)
            &&installed>Assembly.GetExecutingAssembly().GetName().Version;
    }
    static bool SameBuild(){
#if INSTALLED
        return File.Exists(FileAt("App/MiScenes.exe"));
#else
        using(var stream=Assembly.GetExecutingAssembly().GetManifestResourceStream("files"))
        using(var zip=new ZipArchive(stream,ZipArchiveMode.Read)){
            foreach(var name in new[]{"App/MiScenes.exe","App/MiScenesUpdater.exe","App/MiVoice.exe","App/MiSbc.dll","App/MiAuthor.exe","App/NAudio.dll","App/libsbc-NOTICE.txt","App/LICENSE.txt","App/NAudio-LICENSE.txt","App/libsbc-LICENSE.txt","Drivers/Quarbor/License"}){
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
                    if(!force&&local&&(NewerInstalled()||SameBuild()))return Run("App/MiScenes.exe","",false);
                    MessageBox.Show("请先退出正在运行的 MiScenes，再更新或重新绑定遥控器。",title);return 0;
                }
#if !INSTALLED
                if(!NewerInstalled())Expand();
#endif
                string binder="BindRemote.exe";
                if(force||!File.Exists(FileAt("App/settings.json"))||!File.Exists(FileAt("App/remote.json"))||Run(binder,"--check",true)!=0)
                    return Run(binder,"--setup",true);
                return Run("App/MiScenes.exe","",false);
            }
        }catch(Exception e){if(!test)MessageBox.Show("启动失败，请确认已退出旧版并检查目录权限。\n"+e.Message,title);return 5;}
    }
}
