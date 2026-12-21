using System;
using System.IO;
using System.Diagnostics;
using System.Linq;
using System.Drawing;
using System.Windows.Forms;
using System.Collections.Generic;

internal static class MicApps {
    static string file=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"mic-apps.txt");
    static string[] Defaults={"codex.exe","chatgpt.exe"};
    static string[] Load(){
        return File.Exists(file)?File.ReadAllLines(file):Defaults;
    }
    public static bool Allows(string exe){
        return Load().Contains(exe,StringComparer.OrdinalIgnoreCase);
    }
    public static int Edit(){
        Application.EnableVisualStyles();
        var f=new Form{Text="遥控器麦克风  ·  适用应用",StartPosition=FormStartPosition.CenterScreen,
            BackColor=Color.FromArgb(245,247,252),ForeColor=Color.FromArgb(31,42,65),
            Font=new Font("Microsoft YaHei UI",10),FormBorderStyle=FormBorderStyle.FixedDialog,
            MaximizeBox=false,MinimizeBox=false,ClientSize=new Size(550,450)};
        f.Controls.Add(new Label{Text="允许使用遥控器麦克风的应用",Font=new Font(f.Font.FontFamily,14,FontStyle.Bold),Bounds=new Rectangle(22,18,500,36)});
        f.Controls.Add(new Label{Text="选中应用在前台时，长按话筒临时切换系统输入，松开恢复。\n仅 Codex 场景联动听写。其他应用请自行开启录音，不会自动发送。",Bounds=new Rectangle(23,62,510,54)});
        var list=new CheckedListBox{Bounds=new Rectangle(24,120,500,196),BorderStyle=BorderStyle.FixedSingle,CheckOnClick=true,IntegralHeight=false};
        f.Controls.Add(list);
        Action<string,bool> add=(name,on)=>{
            name=name.ToLowerInvariant();
            if(name=="mivoice.exe"||name=="miscenes.exe"||!name.EndsWith(".exe"))return;
            int i=list.Items.IndexOf(name);
            if(i<0)list.Items.Add(name,on);
            else if(on)list.SetItemChecked(i,true);
        };
        foreach(var name in Load())add(name,true);
        foreach(var name in Defaults.Concat(new[]{"weixin.exe","wechat.exe","doubao.exe"}))add(name,false);
        foreach(var p in Process.GetProcesses())using(p){try{if(p.MainWindowHandle!=IntPtr.Zero)add(p.ProcessName+".exe",false);}catch{}}
        f.Controls.Add(new Label{Text="按进程名匹配，浏览器所有标签共用进程。切换期间其他跟随系统默认的录音应用也可能收到声音。",Bounds=new Rectangle(24,329,500,49),ForeColor=Color.FromArgb(80,94,119)});
        var browse=new Button{Text="添加程序…",Bounds=new Rectangle(24,391,125,38)};
        browse.Click+=(s,e)=>{using(var dlg=new OpenFileDialog{Filter="应用程序|*.exe"})if(dlg.ShowDialog(f)==DialogResult.OK)add(Path.GetFileName(dlg.FileName),true);};
        var cancel=new Button{Text="取消",DialogResult=DialogResult.Cancel,Bounds=new Rectangle(296,391,100,38)};
        var save=new Button{Text="保存名单",Bounds=new Rectangle(406,391,118,38),BackColor=Color.RoyalBlue,ForeColor=Color.White,FlatStyle=FlatStyle.Flat};
        save.Click+=(s,e)=>{try{
            string temp=file+"."+Guid.NewGuid()+".tmp";
            File.WriteAllLines(temp,list.CheckedItems.Cast<string>(),new System.Text.UTF8Encoding(false));
            if(File.Exists(file))File.Replace(temp,file,null);else File.Move(temp,file);
            f.Close();
        }catch(Exception ex){MessageBox.Show(ex.Message);}};
        f.Controls.AddRange(new Control[]{browse,cancel,save});f.CancelButton=cancel;
        Application.Run(f);
        return 0;
    }
}
