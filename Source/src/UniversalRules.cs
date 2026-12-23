using System;
using System.Drawing;
using System.Linq;
using System.Windows.Forms;

internal sealed class UniversalRules {
    public bool enabled {get;set;}
    public bool desktop {get;set;}
    public bool files {get;set;}
    public string[] exclude {get;set;}
    public string[] volume_only {get;set;}
    public UniversalRules(){}
    static string[] Names(TextBox t){
        return t.Text.Split(new[]{'\r','\n',',',';','，','；'},StringSplitOptions.RemoveEmptyEntries)
          .Select(n=>n.Trim().ToLowerInvariant()).Where(n=>n.Length>0).Distinct().ToArray();
    }
    internal bool Edit(){
        using(var f=new Form()){
            f.Text="MiScenes · 通用控制与应用排除";
            f.Font=new Font("Microsoft YaHei UI",10);f.AutoScaleMode=AutoScaleMode.Dpi;
            f.AutoScaleDimensions=new SizeF(96,96);
            f.ClientSize=new Size(656,490);f.FormBorderStyle=FormBorderStyle.FixedDialog;
            f.StartPosition=FormStartPosition.CenterScreen;f.MaximizeBox=false;f.MinimizeBox=false;
            f.BackColor=StudioStyle.Paper;f.ForeColor=StudioStyle.Ink;
            var master=new CheckBox{Text="智能模式下，未匹配应用使用通用控制",Checked=enabled};
            var desk=new CheckBox{Text="自动识别 Windows 桌面",Checked=desktop};
            var folder=new CheckBox{Text="自动识别文件资源管理器",Checked=files};
            var info=new Label{Text="关闭总开关后恢复旧版未匹配行为。排除规则在智能和固定模式下均生效。",ForeColor=StudioStyle.Muted};
            f.Controls.AddRange(new Control[]{master,desk,folder,info});
            master.SetBounds(24,16,606,34);desk.SetBounds(44,54,278,34);folder.SetBounds(330,54,300,34);
            info.SetBounds(24,98,612,45);
            desk.Enabled=folder.Enabled=master.Checked;
            master.CheckedChanged+=delegate{desk.Enabled=folder.Enabled=master.Checked;};
            var fields=new TextBox[2];
            for(int i=0;i<2;i++){
                int x=24+i*310;
                var label=new Label{Text=i==0?"暂停所有 MiScenes 映射":"只允许音量加减"};
                label.SetBounds(x,148,295,28);f.Controls.Add(label);
                var t=new TextBox{Multiline=true,ScrollBars=ScrollBars.Vertical,Lines=i==0?exclude:volume_only};
                t.SetBounds(x,180,292,158);fields[i]=t;f.Controls.Add(t);
                var pick=new Button{Text="＋ 选择程序",FlatStyle=FlatStyle.Flat};
                pick.SetBounds(x,346,138,36);f.Controls.Add(pick);
                pick.Click+=delegate{
                    using(var dlg=new OpenFileDialog{Filter="应用程序 (*.exe)|*.exe"}){
                        if(dlg.ShowDialog(f)==DialogResult.OK)t.AppendText(Environment.NewLine+System.IO.Path.GetFileName(dlg.FileName));
                    }
                };
            }
            var hint=new Label{Text="每行一个进程名，如 game.exe。删除对应行即可取消排除。不会更改驱动绑定。",ForeColor=StudioStyle.Muted};
            hint.SetBounds(24,392,612,30);
            var save=new Button{Text="保存",FlatStyle=FlatStyle.Flat};
            var cancel=new Button{Text="取消",DialogResult=DialogResult.Cancel,FlatStyle=FlatStyle.Flat};
            save.SetBounds(516,432,112,38);cancel.SetBounds(392,432,112,38);
            f.Controls.AddRange(new Control[]{hint,save,cancel});f.CancelButton=cancel;
            save.Click+=delegate{
                var a=Names(fields[0]);var b=Names(fields[1]);
                if(a.Intersect(b).Any()||a.Concat(b).Any(n=>!n.EndsWith(".exe")||n.Length<=4||n.IndexOfAny(System.IO.Path.GetInvalidFileNameChars())>=0)){
                    MessageBox.Show(f,"请填写不含路径的 .exe 文件名，同一程序只能出现在一列。");return;
                }
                enabled=master.Checked;desktop=desk.Checked;files=folder.Checked;exclude=a;volume_only=b;
                f.DialogResult=DialogResult.OK;
            };
            StudioStyle.Apply(f);
            save.BackColor=Color.FromArgb(53,90,220);save.ForeColor=Color.White;
            return f.ShowDialog()==DialogResult.OK;
        }
    }
}
