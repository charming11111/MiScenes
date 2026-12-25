using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Web.Script.Serialization;
using System.Windows.Forms;

partial class BindRemote {
    public class Node { public string instanceId {get;set;} public bool bound {get;set;} public bool present {get;set;} }
    public class Listing { public Node[] devices {get;set;} }
    static string root=AppDomain.CurrentDomain.BaseDirectory;
    static string installer=Path.Combine(root,"Drivers","Quarbor","QuarborUniversalKeyboardDriverInstaller.exe");
    static JavaScriptSerializer json=new JavaScriptSerializer();
    static bool check;
    static int Run(string args,string file) {
        using(var p=Process.Start(new ProcessStartInfo(installer,args+" --output \""+file+"\""){UseShellExecute=true,WorkingDirectory=Path.GetDirectoryName(installer)})){
            p.WaitForExit();return p.ExitCode;
        }
    }
    static bool Match(Node n) {
        return n.present && Regex.IsMatch(n.instanceId??"", @"^BTHLEDEVICE\\\{00001812-0000-1000-8000-00805F9B34FB\}_DEV_VID&012717_PID&32B8_REV&(?:0004|00A4)_[0-9A-F]{12}\\[A-F0-9&]+$",RegexOptions.IgnoreCase|RegexOptions.CultureInvariant);
    }
    static string selected;
    static bool SameRemote(string a,string b){
        return Match(new Node{present=true,instanceId=a})&&Match(new Node{present=true,instanceId=b})
            &&String.Equals(a.Substring(0,a.LastIndexOf('\\')),b.Substring(0,b.LastIndexOf('\\')),StringComparison.OrdinalIgnoreCase);
    }
    static Node Select(Node[] nodes){
        if(nodes.Length==0)throw new Exception("没有在线的匹配设备。请唤醒 2717:32B8 Rev 0004 或 00A4。");
        if(selected!=null)return nodes.Single(x=>String.Equals(x.instanceId,selected,StringComparison.OrdinalIgnoreCase));
        if(nodes.Length==1){selected=nodes[0].instanceId;return nodes[0];}
        if(check){
            var path=Path.Combine(root,"App","remote.json");
            string id=json.Deserialize<System.Collections.Generic.Dictionary<string,string>>(File.ReadAllText(path))["InstanceId"];
            return nodes.Single(x=>SameRemote(x.instanceId,id));
        }
        using(var box=new Form{Text="MiScenes · 选择已验证型号",Width=485,Height=255,StartPosition=FormStartPosition.CenterScreen}){
            var list=new ListBox{Left=16,Top=16,Width=435,Height=140};
            foreach(var n in nodes){
                var mac=Regex.Match(n.instanceId,@"_([A-Fa-f0-9]{12})\\").Groups[1].Value;
                var model=n.instanceId.ToUpperInvariant().Contains("REV&00A4_")?"小米 00A4":"小米 0004";
                list.Items.Add(model+"    "+mac+"    "+(n.bound?"已绑定":"未绑定"));
            }
            var ok=new Button{Text="选择设备",Left=330,Top=164,Width=120,Height=34,DialogResult=DialogResult.OK};
            box.Controls.AddRange(new Control[]{list,ok});
            if(box.ShowDialog()!=DialogResult.OK||list.SelectedIndex<0)throw new Exception("未选择设备，未做更改。");
            selected=nodes[list.SelectedIndex].instanceId;return nodes[list.SelectedIndex];
        }
    }
    static Node Find(){
        string file=Path.Combine(Path.GetTempPath(),Guid.NewGuid()+".json");
        try{
            if(Run("--list",file)!=0)throw new Exception("驱动枚举失败，请检查 Drivers 文件夹。");
            var list=json.Deserialize<Listing>(File.ReadAllText(file,Encoding.UTF8)).devices.Where(Match).ToArray();
            return Select(list);
        }finally{if(File.Exists(file))File.Delete(file);}
    }
    static void Say(string s){if(!check)MessageBox.Show(s,"MiScenes · 设备绑定");}
    [STAThread] static int Main(string[] args){
        if(args.Length>0 && (args[0]=="--setup"||args[0]=="--manage"||args[0]=="--selftest"||args[0]=="--inspect"))return WizardMain(args);
        check=args.Length==1 && args[0]=="--check";
        try{
            string path=Path.Combine(root,"App","remote.json");
            var d=Find();
            if(check){
                if(!d.bound||!File.Exists(path))return 2;
                var data=json.Deserialize<System.Collections.Generic.Dictionary<string,object>>(File.ReadAllText(path));
                string old=data["InstanceId"] as string;
                if(!SameRemote(old,d.instanceId))return 2;
                if(!String.Equals(old,d.instanceId,StringComparison.OrdinalIgnoreCase)){
                    data["InstanceId"]=d.instanceId;
                    Save(path,json.Serialize(data));
                }
                return 0;
            }
            if(Process.GetProcessesByName("MiScenes").Length>0)throw new Exception("请先右键托盘图标，退出 MiScenes。");
            if(!File.Exists(Path.Combine(root,"App","MiScenes.exe")))throw new Exception("请完整解压安装包。");
            if(MessageBox.Show("找到小米遥控器\n"+d.instanceId+"\n\n"+(d.bound?"驱动已就绪。仅更新本机绑定？":"仅为这只设备安装 Quarbor 并保存绑定？安装器可能同时创建配套输出设备。"),"确认设备",MessageBoxButtons.YesNo,MessageBoxIcon.Question)!=DialogResult.Yes)return 3;
            if(!d.bound){
                string dir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"MiScenes","Binding");
                Directory.CreateDirectory(dir);
                string log=Path.Combine(dir,Guid.NewGuid().ToString());
                File.WriteAllText(log+"-before.json",json.Serialize(d));
                int code=Run("--install \""+d.instanceId+"\"",log+".json");
                if(code==3010){Say("请保存工作，重启后重新运行本工具。");return code;}
                if(code!=0)throw new Exception("驱动安装返回 "+code+"，请查看 "+log+".json");
                var updated=Find();
                if(!updated.bound||!String.Equals(updated.instanceId,d.instanceId,StringComparison.OrdinalIgnoreCase))throw new Exception("未确认驱动绑定。请唤醒设备再运行一次。");
            }
            string tmp=path+"."+Guid.NewGuid()+".tmp";
            File.WriteAllText(tmp,json.Serialize(new {InstanceId=d.instanceId}),new UTF8Encoding(false));
            if(File.Exists(path))File.Replace(tmp,path,path+"."+DateTime.UtcNow.Ticks+".bak");else File.Move(tmp,path);
            Say("绑定成功。可继续完成 MiScenes 配置。");
            return 0;
        }catch(Exception e){Say(e.Message);return 1;}
    }
}
