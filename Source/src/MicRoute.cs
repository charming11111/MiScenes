using System;
using System.IO;
using System.Diagnostics;
using System.Threading;
using System.Runtime.InteropServices;
using Microsoft.Win32;

internal static class MicRoute {
 [ComImport,Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
 interface Devices{void Enum(int flow,uint state,out Collection col);void Default(int flow,int role,out Device d);void Get([MarshalAs(UnmanagedType.LPWStr)]string id,out Device d);}
 [ComImport,Guid("0BD7A1BE-7A1A-44DB-8397-CC5392387B5E"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
 interface Collection{void Count(out uint count);void Item(uint n,out Device d);}
 [ComImport,Guid("D666063F-1587-4E43-81F1-B948E807363F"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
 interface Device{void Activate(ref Guid g,int c,IntPtr p,[MarshalAs(UnmanagedType.IUnknown)]out object o);void Props();void Id([MarshalAs(UnmanagedType.LPWStr)]out string id);void State(out uint state);}
 [ComImport,Guid("f8679f50-850a-41cf-9c72-430f290290c8"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
 interface Policy{void Mix();void Format();void Reset();void SetFormat();void Period();void SetPeriod();void Share();void SetShare();void Prop();void Put();void SetDefault([MarshalAs(UnmanagedType.LPWStr)]string id,int role);}
 static Devices DevicesNow(){return (Devices)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")));}
 static string Id(Device d){string s;d.Id(out s);return s;}
 public static string Current(int flow,int role){Device d;DevicesNow().Default(flow,role,out d);return Id(d);}
 public static void Set(string id,int role){var p=(Policy)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("870af99c-171d-4f9e-af0d-e63df40c2bc9")));p.SetDefault(id,role);}
 public static string[] Snapshot(){var ids=new string[6];for(int i=0;i<6;i++)ids[i]=Current(i/3,i%3);return ids;}
 public static void RestoreInstall(string file){
 var old=File.ReadAllLines(file);if(old.Length!=6)throw new InvalidDataException();
 for(int i=0;i<6;i++)if(Current(i/3,i%3)!=old[i])Set(old[i],i%3);
 }
}

internal sealed class CaptureLease : IDisposable {
    static readonly string Folder=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"MiScenes");
    static readonly string Marker=Path.Combine(Folder,"capture.pending");
    readonly Mutex gate=new Mutex(false,@"Local\MiScenesCaptureLease");
    bool owns;
    public static bool Failed;
    public CaptureLease(){
        try { owns=gate.WaitOne(0); } catch(AbandonedMutexException){owns=true;}
        if(!owns){gate.Dispose();throw new IOException("Microphone busy");}
    }
    static bool Restore(){
        if(!File.Exists(Marker))return true;
        var ids=File.ReadAllLines(Marker);
        if(ids.Length!=4||Array.Exists(ids,x=>!x.StartsWith("{0.0.1.")))return false;
        for(int i=0;i<3;i++){
            if(MicRoute.Current(1,i)==ids[3]&&ids[i]!=ids[3])MicRoute.Set(ids[i],i);
        }
        for(int i=0;i<3;i++)if(MicRoute.Current(1,i)==ids[3]&&ids[i]!=ids[3])return false;
        File.Delete(Marker);
        return true;
    }
    public void Switch(string cable){
        Directory.CreateDirectory(Folder);
        if(!Restore())throw new IOException();
        var ids=new[]{MicRoute.Current(1,0),MicRoute.Current(1,1),MicRoute.Current(1,2),cable};
        File.WriteAllLines(Marker+".new",ids);
        File.Move(Marker+".new",Marker);
        Watch();
        for(int i=0;i<3;i++)if(MicRoute.Current(1,i)!=cable)MicRoute.Set(cable,i);
        for(int i=0;i<3;i++)if(MicRoute.Current(1,i)!=cable)throw new IOException();
    }
    public void Watch(){
        using(var p=Process.GetCurrentProcess()){
            Process.Start(new ProcessStartInfo(p.MainModule.FileName,"--guard "+p.Id){CreateNoWindow=true,UseShellExecute=false}).Dispose();
        }
    }
    static readonly string MutePath=Path.Combine(Folder,"speaker.pending");
    public static void TrackMute(string id){
        File.WriteAllLines(MutePath,new[]{Process.GetCurrentProcess().Id.ToString(),id});
    }
    public static void ClearMute(){try{File.Delete(MutePath);}catch{}}
    static void RecoverMute(int pid){
        if(!File.Exists(MutePath))return;
        var info=File.ReadAllLines(MutePath);
        if(info.Length!=2||info[0]!=pid.ToString()||!info[1].StartsWith("{0.0.0."))return;
        using(var e=new NAudio.CoreAudioApi.MMDeviceEnumerator())
        using(var d=e.GetDevice(info[1])){
            if(d.AudioEndpointVolume.Mute)d.AudioEndpointVolume.Mute=false;
        }
        ClearMute();
    }
    public static int Guard(int pid){
        if(pid!=0)try{using(var p=Process.GetProcessById(pid))p.WaitForExit();}catch(ArgumentException){}
        try{
            if(File.Exists(Marker)||File.Exists(MutePath))using(var lease=new CaptureLease()){
                if(pid!=0)try{RecoverMute(pid);}catch{}
                else ClearMute();
            }
        }catch(IOException){return 0;}
        return Failed?13:0;
    }
    public void Dispose(){
        if(!owns)return;
        try{
            Failed=true;
            for(int i=0;i<4;i++){
                try{if(Restore()){Failed=false;break;}}catch{}
                Thread.Sleep(80);
            }
        }finally{owns=false;gate.ReleaseMutex();gate.Dispose();}
    }
}
