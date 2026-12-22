using System;
using System.Drawing;
using System.IO;
using System.Text;
using System.Linq;
using System.Collections.Generic;
using System.Web.Script.Serialization;
using System.Windows.Forms;

internal sealed class SceneCenter : Form {
    public sealed class Row {
        public string name,key;
        public int scene,suggest;
        public override string ToString(){return name;}
    }
    public sealed class Tile {
        public int id;
        public string name,path;
        public override string ToString(){return (id>=16384?"组合 · ":"")+name;}
    }
    public sealed class Model {
        public List<Row> apps {get;set;}
        public List<Tile> layout {get;set;}
        public List<Tile> defaults {get;set;}
        public List<Tile> options {get;set;}
        public bool automatic {get;set;}
        public bool disabled {get;set;}
        public string[] scenes {get;set;}
        public string[][] keys {get;set;}
    }
    static readonly Color Blue=Color.FromArgb(61,88,238), Ink=StudioStyle.Ink,
        Muted=StudioStyle.Muted, Pale=StudioStyle.Tint, Paper=StudioStyle.Paper;
    readonly Model data;
    readonly bool grid;
    readonly Dictionary<string,int> initial=new Dictionary<string,int>();
    readonly ListBox list=new ListBox();
    readonly TextBox query=new TextBox();
    readonly ComboBox choice=new ComboBox();
    readonly Button[] cells=new Button[9];
    readonly CheckBox enable=new CheckBox();
    Label heading,detail,summary;
    TextBox preview;
    int selected;
    bool loading;
    readonly JavaScriptSerializer json=new JavaScriptSerializer();
    T Place<T>(T c,int x,int y,int w,int h) where T:Control{
        c.SetBounds(x,y,w,h);Controls.Add(c);return c;
    }
    Label TextAt(string text,int x,int y,int w,int h,float size,Color color,bool bold=false){
        return Place(new Label{Text=text,Font=new Font("Microsoft YaHei UI",size,bold?FontStyle.Bold:FontStyle.Regular),
            ForeColor=color,TextAlign=ContentAlignment.MiddleLeft,AutoEllipsis=true,UseMnemonic=false},x,y,w,h);
    }
    Button Btn(string text,int x,int y,int w,int h,bool primary,Action run){
        var b=Place(new Button{Text=text,FlatStyle=FlatStyle.Flat,BackColor=primary?Blue:Pale,
            ForeColor=primary?Color.White:StudioStyle.Accent,Cursor=Cursors.Hand,UseMnemonic=false,AutoEllipsis=true},x,y,w,h);
        b.FlatAppearance.BorderSize=0;b.Click+=(s,e)=>run();return b;
    }
    SceneCenter(Model m,bool panel){
        data=m;grid=panel;
        SuspendLayout();
        AutoScaleDimensions=new SizeF(96,96);AutoScaleMode=AutoScaleMode.Dpi;Shown+=(s,e)=>StudioStyle.Apply(this);
        StartPosition=FormStartPosition.CenterScreen;
        Font=new Font("Microsoft YaHei UI",10);BackColor=Paper;ForeColor=Ink;
        Text=panel?"MiScenes · 快捷面板":"MiScenes · 应用适配中心";
        FormBorderStyle=FormBorderStyle.FixedDialog;MaximizeBox=false;MinimizeBox=false;
        ClientSize=new Size(820,544);AutoScroll=true;
        TextAt(panel?"快捷面板":"应用适配中心",26,16,380,39,17,Ink,true);
        TextAt(panel?"长按菜单打开，方向键选择，OK 执行。自定义的菜单长按动作优先。":
            "关联应用或网站后，智能模式会自动选用场景。不会修改已有键位或麦克风设置。",28,57,770,26,9.5f,Muted);
        heading=TextAt("",350,100,442,32,13,Ink,true);
        detail=TextAt("",350,135,442,28,9,Muted);
        choice.DropDownStyle=ComboBoxStyle.DropDownList;choice.IntegralHeight=false;choice.DropDownHeight=280;
        Place(choice,350,177,438,34);
        summary=TextAt("",28,482,500,40,9,Muted);
        CancelButton=Btn("取消",554,482,98,39,false,()=>Close());
        Btn("保存设置",664,482,124,39,true,()=>{DialogResult=DialogResult.OK;Close();});
        if(grid)BuildGrid();else BuildApps();
        ResumeLayout(true);
        Shown+=(s,e)=>{
            var area=Screen.FromControl(this).WorkingArea;
            if(Width>area.Width||Height>area.Height){
                Size=new Size(Math.Min(Width,area.Width),Math.Min(Height,area.Height));
                CenterToScreen();
            }
            Activate();if(!grid)query.Focus();
        };
    }
    void BuildApps(){
        foreach(var r in data.apps)initial[r.key]=r.scene;
        Place(query,28,100,286,30);query.AccessibleName="搜索应用或网站";
        TextAt("搜索名称或进程名",30,129,280,22,8.5f,Muted);
        list.IntegralHeight=false;list.DrawMode=DrawMode.OwnerDrawFixed;list.ItemHeight=39;
        list.BorderStyle=BorderStyle.None;
        list.DrawItem+=(s,e)=>{
            if(e.Index<0||e.Index>=list.Items.Count)return;
            var row=(Row)list.Items[e.Index];bool sel=(e.State&DrawItemState.Selected)!=0;
            var rect=e.Bounds;
            using(var b=new SolidBrush(sel?Pale:StudioStyle.Card))e.Graphics.FillRectangle(b,rect);
            var flags=TextFormatFlags.NoPrefix|TextFormatFlags.VerticalCenter|TextFormatFlags.SingleLine|TextFormatFlags.EndEllipsis;
            int w=rect.Width/3;
            TextRenderer.DrawText(e.Graphics,row.name,Font,new Rectangle(8,rect.Top,rect.Width-w-8,rect.Height),sel?StudioStyle.Accent:Ink,flags);
            string tag=(row.key.EndsWith(".exe")?"应用":"网站")+(row.scene>=0?" ●":"");
            TextRenderer.DrawText(e.Graphics,tag,Font,new Rectangle(rect.Right-w,rect.Top,w-9,rect.Height),row.scene>=0?StudioStyle.Accent:Muted,flags|TextFormatFlags.Right);
        };
        Place(list,28,155,286,257);
        var add=Btn("＋ 从电脑添加应用",28,422,286,38,false,()=>{
            using(var p=new AppPicker("",true)){
                if(p.ShowDialog(this)!=DialogResult.OK)return;
                var key=Path.GetFileName(p.SelectedPath).ToLowerInvariant();
                if(!data.apps.Any(a=>a.key==key)){
                    data.apps.Add(new Row{name=key,key=key,suggest=-1,scene=-1});initial[key]=-1;
                }
                query.Text="";Filter(key);
            }
        });
        Shown+=(s,e)=>{list.Height=add.Top-list.Top-10;};
        choice.Items.Add("自动识别（移除此项指定关联）");
        choice.Items.AddRange(data.scenes);
        Btn("使用推荐",350,220,118,36,false,()=>{
            var r=list.SelectedItem as Row;if(r!=null&&r.suggest>=0)choice.SelectedIndex=r.suggest+1;
        });
        Btn("恢复自动",480,220,118,36,false,()=>{if(list.SelectedItem!=null)choice.SelectedIndex=0;});
        TextAt("键位预览 · 全局映射优先",350,266,438,30,9.5f,Muted,true);
        preview=Place(new TextBox{ReadOnly=true,Multiline=true,ScrollBars=ScrollBars.Vertical,BackColor=Color.White,
            BorderStyle=BorderStyle.None,ForeColor=Ink,Font=new Font("Microsoft YaHei UI",9.5f)},350,303,438,157);
        list.SelectedIndexChanged+=(s,e)=>LoadRow();
        choice.SelectedIndexChanged+=(s,e)=>{
            var r=list.SelectedItem as Row;
            if(loading||r==null||choice.SelectedIndex<0)return;
            r.scene=choice.SelectedIndex-1;list.Invalidate();Preview(r);
        };
        query.TextChanged+=(s,e)=>Filter(null);Filter(null);
    }
    void Filter(string key){
        list.BeginUpdate();list.Items.Clear();
        foreach(var r in data.apps)if((r.name+" "+r.key).IndexOf(query.Text.Trim(),StringComparison.OrdinalIgnoreCase)>=0)list.Items.Add(r);
        if(list.Items.Count>0)list.SelectedIndex=Math.Max(0,list.Items.Cast<Row>().ToList().FindIndex(r=>r.key==key));
        list.EndUpdate();LoadRow();
    }
    void LoadRow(){
        var row=list.SelectedItem as Row;loading=true;
        heading.Text=row==null?"未找到匹配应用":row.name;
        detail.Text=row==null?"可以从电脑添加桌面应用":row.key+"   ·   推荐 "+(row.suggest<0?"手动选择":data.scenes[row.suggest]);
        choice.Enabled=row!=null;choice.SelectedIndex=row==null?-1:row.scene+1;loading=false;
        Preview(row);
    }
    void Preview(Row row){
        int n=data.apps.Count(r=>initial[r.key]!=r.scene);
        summary.Text=(data.automatic?"智能模式已开启":"当前为固定模式，开启智能模式后生效")+"   ·   待保存 "+n+" 项";
        if(row==null){preview.Clear();return;}
        if(row.key.EndsWith(" · 播放中")&&row.scene<0){
            preview.Text="窗口播放时匹配系统媒体信息，必要时参考当前页面的音频标记。暂停后恢复普通网站规则，全屏规则独立。";return;
        }
        preview.Text=row.scene<0?"当前未指定场景，沿用原有智能识别规则。\r\n\r\n网站按浏览器标题识别，优先于浏览器分类和进程规则。未识别的网站仍使用原规则。":
            String.Join("\r\n",data.keys[row.scene]);
    }
    void BuildGrid(){
        enable.Text="启用长按菜单打开快捷面板";enable.Checked=!data.disabled;Place(enable,28,99,310,32);
        for(int i=0;i<9;i++){
            int slot=i;
            cells[i]=Btn("",28+(i%3)*99,149+(i/3)*88,92,80,false,()=>SelectCell(slot));
            cells[i].Font=new Font("Microsoft YaHei UI",9);
        }
        foreach(var t in data.options)choice.Items.Add(t);
        choice.SelectedIndexChanged+=(s,e)=>{
            if(loading||choice.SelectedIndex<0)return;
            data.layout[selected]=(Tile)choice.SelectedItem;SelectCell(selected);
        };
        Btn("选择应用…",350,224,136,38,false,()=>{
            using(var p=new AppPicker("",true)){
                if(p.ShowDialog(this)!=DialogResult.OK)return;
                var name=Path.GetFileNameWithoutExtension(p.SelectedPath);
                if(name.Length>30)name=name.Substring(0,char.IsHighSurrogate(name[29])?29:30);
                data.layout[selected]=new Tile{id=0x3003,name=name,path=p.SelectedPath};SelectCell(selected);
            }
        });
        Btn("恢复此格",498,224,124,38,false,()=>{data.layout[selected]=data.defaults[selected];SelectCell(selected);});
        Btn("前移",632,224,72,38,false,()=>MoveCell(-1));
        Btn("后移",715,224,73,38,false,()=>MoveCell(1));
        Btn("恢复默认布局",28,422,290,38,false,()=>{data.layout=data.defaults.ToList();SelectCell(0);});
        preview=Place(new TextBox{ReadOnly=true,Multiline=true,BackColor=Color.White,BorderStyle=BorderStyle.None,ForeColor=Ink},350,284,438,100);
        TextAt("组合操作需先在键位编辑器中创建，随后可在上方列表选用。",350,396,438,64,9.5f,Muted);
        SelectCell(0);
    }
    void MoveCell(int delta){
        int next=selected+delta;
        if(next<0||next>=9)return;
        var old=data.layout[selected];data.layout[selected]=data.layout[next];data.layout[next]=old;
        SelectCell(next);
    }
    void SelectCell(int index){
        selected=index;
        for(int i=0;i<9;i++){
            var b=cells[i];b.Text=data.layout[i].name;b.BackColor=i==index?Blue:StudioStyle.Card;b.ForeColor=i==index?Color.White:Ink;
        }
        var tile=data.layout[index];
        heading.Text="第 "+(index/3+1)+" 行  ·  第 "+(index%3+1)+" 列";
        detail.Text="选择系统动作、组合操作，或指定一个桌面应用";
        loading=true;choice.SelectedIndex=data.options.FindIndex(t=>t.id==tile.id);loading=false;
        preview.Text=tile.id==0x3003?"启动或切换应用\r\n"+tile.path:"当前操作\r\n"+tile.name;
        summary.Text="点击左侧任一格编辑，保存后生效";
    }
    string Result(){
        if(grid)return json.Serialize(new{layout=data.layout,disabled=!enable.Checked});
        return json.Serialize(data.apps.Where(r=>r.scene!=initial[r.key]).Select(r=>new{key=r.key,scene=r.scene}).ToArray());
    }
    public static int Run(string[] args){
        try{
            Application.EnableVisualStyles();
            Console.OutputEncoding=new UTF8Encoding(false);
            var raw=new StreamReader(Console.OpenStandardInput(),Encoding.UTF8).ReadToEnd();
            var model=new JavaScriptSerializer().Deserialize<Model>(raw);
            using(var f=new SceneCenter(model,args[1]=="panel")){
                if(args.Length==3&&args[2]=="test"){
                    if(f.grid){f.SelectCell(8);f.choice.SelectedIndex=0;}
                    else {f.query.Text=model.apps[0].key;f.choice.SelectedIndex=model.apps[0].suggest+1;f.query.Clear();}
                    Console.Write(f.Result());return 0;
                }
                if(f.ShowDialog()==DialogResult.OK)Console.Write(f.Result());
            }
            return 0;
        }catch(Exception ex){Console.Error.WriteLine(ex.Message);return 2;}
    }
}
