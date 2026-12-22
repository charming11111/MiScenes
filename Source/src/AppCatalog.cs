using System;
using System.IO;
using System.Linq;
using System.Collections.Generic;
using System.Windows.Forms;
using System.Drawing;
using System.Diagnostics;
using System.Threading;
using System.Runtime.InteropServices;
using Microsoft.Win32;

internal sealed class AppEntry {
    public string Name,Path;
    public bool Running,Installed;
    public override string ToString(){return Name;}
}
internal static class AppCatalog {
    public const string Prefix="shell:AppsFolder\\";
    public static bool Package(string s){
        return s!=null&&s.StartsWith(Prefix,StringComparison.OrdinalIgnoreCase)&&
            System.Text.RegularExpressions.Regex.IsMatch(s.Substring(Prefix.Length),@"^[a-zA-Z0-9._-]+_[a-zA-Z0-9]+![a-zA-Z0-9._-]+$");
    }
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode)]
    static extern int GetApplicationUserModelId(IntPtr process,ref uint length,System.Text.StringBuilder name);
    internal static string Id(Process p){
        var buf=new System.Text.StringBuilder(512);uint len=512;
        return GetApplicationUserModelId(p.Handle,ref len,buf)==0?Prefix+buf.ToString():"";
    }
    public static string Short(string path){
        if(Package(path))return path.Substring(Prefix.Length).Split('_')[0];
        try{return System.IO.Path.GetFileNameWithoutExtension(path);}catch{return path;}
    }
    static void Add(Dictionary<string,AppEntry> map,string name,string path,bool running){
        if(String.IsNullOrWhiteSpace(path))return;
        path=Environment.ExpandEnvironmentVariables(path.Trim().Trim('"'));
        if(!Package(path)&&(!path.EndsWith(".exe",StringComparison.OrdinalIgnoreCase)||path.Length<4||path[1]!=':'||!File.Exists(path)))return;
        if(String.IsNullOrWhiteSpace(name))name=Short(path);
        AppEntry a;
        if(!map.TryGetValue(path,out a))map[path]=a=new AppEntry{Name=name,Path=path};
        if(running)a.Running=true;else a.Installed=true;
    }
    public static List<AppEntry> Load(){
        var map=new Dictionary<string,AppEntry>(StringComparer.OrdinalIgnoreCase);
        try{
            dynamic shell=Activator.CreateInstance(Type.GetTypeFromProgID("Shell.Application"));
            dynamic folder=shell.NameSpace("shell:AppsFolder");
            foreach(dynamic entry in folder.Items()){
                try{
                    string key=Prefix+(string)entry.Path;
                    string target=Package(key)?key:entry.ExtendedProperty("System.Link.TargetParsingPath") as string;
                    Add(map,(string)entry.Name,target,false);
                }catch{}
            }
        }catch{}
        foreach(var hive in new[]{Registry.CurrentUser,Registry.LocalMachine})
        foreach(string root in new[]{@"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths",@"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\App Paths"}){
            try{using(var k=hive.OpenSubKey(root)){
                if(k!=null)foreach(var id in k.GetSubKeyNames()){
                    using(var v=k.OpenSubKey(id))if(v!=null)Add(map,null,v.GetValue("") as string,false);
                }
            }}catch{}
        }
        int self;using(var me=Process.GetCurrentProcess())self=me.Id;
        foreach(var p in Process.GetProcesses()){
            using(p)try{
                if(p.MainWindowHandle==IntPtr.Zero||p.Id==self)continue;
                string id=Id(p);
                if(Package(id)&&map.ContainsKey(id))Add(map,null,id,true);
                else Add(map,p.ProcessName,p.MainModule.FileName,true);
            }catch{}
        }
        return map.Values.OrderBy(a=>a.Name,StringComparer.CurrentCultureIgnoreCase).ToList();
    }
    public static bool Match(AppEntry a,string term,int filter){
        return (filter==0||(filter==1?a.Installed:a.Running))&&
            (a.Name.IndexOf(term,StringComparison.CurrentCultureIgnoreCase)>=0||
             a.Path.IndexOf(term,StringComparison.OrdinalIgnoreCase)>=0);
    }
    public static Icon IconFor(string path){
        try{
            if(!Package(path))return Icon.ExtractAssociatedIcon(path);
            using(var p=Process.GetProcesses().FirstOrDefault(x=>{try{return x.MainWindowHandle!=IntPtr.Zero&&Id(x)==path;}catch{return false;}}))
                if(p!=null)return Icon.ExtractAssociatedIcon(p.MainModule.FileName);
        }catch{}
        return null;
    }
}
internal sealed class AppPicker:Form{
    readonly TextBox query=new TextBox(),path=new TextBox();
    readonly ComboBox filter=new ComboBox();
    readonly ListBox list=new ListBox();
    readonly Label status=new Label();
    readonly Dictionary<string,Icon> icons=new Dictionary<string,Icon>();
    List<AppEntry> apps=new List<AppEntry>();
    readonly bool desktop;
    public string SelectedPath{get{return path.Text.Trim().Trim('"');}}
    public string SelectedName{get{var item=list.SelectedItem as AppEntry;return item!=null&&item.Path==SelectedPath?item.Name:AppCatalog.Short(SelectedPath);}}
    void RefreshRows(){
        string saved=list.SelectedItem!=null&&path.Text==((AppEntry)list.SelectedItem).Path?"":path.Text;
        list.BeginUpdate();list.Items.Clear();
        foreach(var entry in apps)if((!desktop||!AppCatalog.Package(entry.Path))&&AppCatalog.Match(entry,query.Text.Trim(),filter.SelectedIndex))list.Items.Add(entry);
        list.SelectedIndex=-1;list.EndUpdate();path.Text=saved;
        status.Text=list.Items.Count+" 个应用   ·   双击选择，或在下方填写 EXE 路径";
    }
    void Confirm(){
        if(!(File.Exists(SelectedPath)&&SelectedPath.EndsWith(".exe",StringComparison.OrdinalIgnoreCase)&&SelectedPath.Length>3&&SelectedPath[1]==':')&&
            !(!desktop&&AppCatalog.Package(SelectedPath)&&apps.Any(a=>a.Path==SelectedPath))){
            status.Text="请先选择应用，或检查本机 EXE 完整路径";return;
        }
        DialogResult=DialogResult.OK;
    }
    public AppPicker(string initial,bool desktopOnly){
        desktop=desktopOnly;Text=desktop?"选择文件或网址的打开程序":"选择应用";
        Font=new Font("Microsoft YaHei UI",10);ClientSize=new Size(650,530);
        StartPosition=FormStartPosition.CenterParent;MaximizeBox=false;FormBorderStyle=FormBorderStyle.FixedDialog;
        BackColor=StudioStyle.Paper;ForeColor=StudioStyle.Ink;Shown+=(s,e)=>StudioStyle.Apply(this);
        Controls.AddRange(new Control[]{query,filter,list,path,status});
        Controls.Add(new Label{Text="搜索应用",Bounds=new Rectangle(20,23,85,29)});
        query.SetBounds(104,20,350,30);filter.SetBounds(465,20,165,32);
        filter.DropDownStyle=ComboBoxStyle.DropDownList;filter.Items.AddRange(new[]{"全部应用","已安装","正在运行"});filter.SelectedIndex=0;
        list.SetBounds(20,65,610,302);list.BorderStyle=BorderStyle.None;list.IntegralHeight=false;list.DrawMode=DrawMode.OwnerDrawFixed;list.ItemHeight=53;
        list.DrawItem+=(o,e)=>{
            if(e.Index<0||e.Index>=list.Items.Count)return;
            var item=(AppEntry)list.Items[e.Index];var r=e.Bounds;int unit=r.Height;
            using(var brush=new SolidBrush((e.State&DrawItemState.Selected)!=0?StudioStyle.Tint:StudioStyle.Card))e.Graphics.FillRectangle(brush,r);
            Icon ico;
            if(!icons.TryGetValue(item.Path,out ico))icons[item.Path]=ico=AppCatalog.IconFor(item.Path);
            e.Graphics.DrawIcon(ico??SystemIcons.Application,new Rectangle(unit/5,r.Top+unit/5,unit*3/5,unit*3/5));
            var flags=TextFormatFlags.VerticalCenter|TextFormatFlags.NoPrefix|TextFormatFlags.SingleLine;
            TextRenderer.DrawText(e.Graphics,item.Name+(item.Running?"   ·   运行中":""),Font,new Rectangle(unit,r.Top,r.Width-unit-8,unit/2),ForeColor,flags|TextFormatFlags.EndEllipsis);
            TextRenderer.DrawText(e.Graphics,item.Path,Font,new Rectangle(unit,r.Top+unit/2,r.Width-unit-8,unit/2),StudioStyle.Muted,flags|TextFormatFlags.PathEllipsis);
        };
        status.SetBounds(20,375,610,26);status.Text="正在读取本机应用…";
        path.SetBounds(20,407,508,32);path.Text=initial;
        var browse=new Button{Text="浏览文件",Bounds=new Rectangle(537,403,93,34)};
        var ok=new Button{Text="使用此应用",Bounds=new Rectangle(486,465,144,42),BackColor=Color.RoyalBlue,ForeColor=Color.White,FlatStyle=FlatStyle.Flat};
        var cancel=new Button{Text="取消",Bounds=new Rectangle(372,465,104,42),DialogResult=DialogResult.Cancel};
        Controls.AddRange(new Control[]{browse,ok,cancel});CancelButton=cancel;
        browse.Click+=(o,e)=>{using(var fd=new OpenFileDialog{Filter="程序 (*.exe)|*.exe",RestoreDirectory=true})if(fd.ShowDialog(this)==DialogResult.OK)path.Text=fd.FileName;};
        ok.Click+=(o,e)=>Confirm();list.DoubleClick+=(o,e)=>{if(list.SelectedItem!=null)Confirm();};
        query.TextChanged+=(o,e)=>RefreshRows();filter.SelectedIndexChanged+=(o,e)=>RefreshRows();
        list.SelectedIndexChanged+=(o,e)=>{if(list.SelectedItem!=null)path.Text=((AppEntry)list.SelectedItem).Path;};
        query.KeyDown+=(o,e)=>{if((e.KeyCode==Keys.Down||e.KeyCode==Keys.Enter)&&list.Items.Count>0){list.SelectedIndex=0;list.Focus();e.SuppressKeyPress=true;}};
        list.KeyDown+=(o,e)=>{if(e.KeyCode==Keys.Enter){e.SuppressKeyPress=true;Confirm();}};
        Shown+=(o,e)=>{
            query.Focus();
            var worker=new Thread(()=>{
                var entries=AppCatalog.Load();
                try{BeginInvoke((Action)(()=>{apps=entries;RefreshRows();}));}catch(InvalidOperationException){}
            }){IsBackground=true};worker.SetApartmentState(ApartmentState.STA);worker.Start();
        };
        FormClosed+=(o,e)=>{foreach(var icon in icons.Values)if(icon!=null)icon.Dispose();};
        AutoScaleDimensions=new SizeF(96,96);AutoScaleMode=AutoScaleMode.Dpi;
    }
}
