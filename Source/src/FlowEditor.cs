using System;
using System.IO;
using System.Linq;
using System.Windows.Forms;
using System.Drawing;
using System.Collections.Generic;
using System.Threading.Tasks;

internal partial class FlowWindow {
    readonly TextBox title=new TextBox(), val=new TextBox(), app=new TextBox();
    readonly ListBox list=new ListBox();
    readonly ComboBox type=new ComboBox(),source=new ComboBox();
    readonly Label tip=new Label(),field=new Label(),status=new Label(),heading=new Label();
    readonly Panel details=new Panel(),left=new Panel();
    readonly List<Button> tools=new List<Button>();
    readonly CheckBox enabledStep=new CheckBox();
    readonly Dictionary<string,Icon> icons=new Dictionary<string,Icon>();
    Button browse,choose,save,run,one,add;
    readonly Color Blue=StudioStyle.Accent,Ink=StudioStyle.Ink,Soft=StudioStyle.Muted;
    bool loading,running;
    volatile bool cancelRun;
    int active=-1,dragIndex=-1;
    Point dragPoint;
    string result="";
    FlowStep Current{get{return list.SelectedItem as FlowStep;}}
    T Place<T>(Control parent,T c,int x,int y,int w,int h)where T:Control{
        c.SetBounds(x,y,w,h);parent.Controls.Add(c);return c;
    }
    Label Caption(Control p,string label,int x,int y,int w,int h){
        return Place(p,new Label{Text=label,ForeColor=Soft,TextAlign=ContentAlignment.MiddleLeft,AutoEllipsis=true},x,y,w,h);
    }
    Button Btn(Control p,string name,int x,int y,int width,Action action,bool primary=false){
        var b=Place(p,new Button{Text=name,FlatStyle=FlatStyle.Flat,ForeColor=primary?Color.White:Blue,
            BackColor=primary?Color.FromArgb(55,82,225):StudioStyle.Tint,Cursor=Cursors.Hand},x,y,width,36);
        b.FlatAppearance.BorderSize=0;
        b.Click+=(o,e)=>{try{action();}catch(Exception ex){Report(ex.Message,true);}};
        return b;
    }
    void Report(string text,bool error=false){
        status.ForeColor=error?(StudioStyle.Dark?Color.Salmon:Color.Firebrick):Blue;status.Text=text;
    }
    string Previous(int pos){
        string target="";
        foreach(FlowStep s in list.Items.Cast<FlowStep>().Take(pos)){
            if(s.disabled)continue;
            if(s.kind=="app"||s.kind=="wait")target=s.value;
            if(s.kind=="folder"||s.kind=="quicker")target="";
            if((s.kind=="url"||s.kind=="file")&&s.app!=PreviousApp)target=s.app;
        }
        return target;
    }
    static bool Content(string kind){return kind=="url"||kind=="file";}
    void ResetStep(FlowStep s,string k,int pos){
        s.kind=k;s.value=k=="delay"?"800":k=="volume"?"30":"";
        string prev=Previous(pos);
        s.app=Content(k)&&prev!=""&&!AppCatalog.Package(prev)?PreviousApp:"";
    }
    void Insert(string k){
        Check(list.Items.Count<32,"最多 32 步");
        var s=new FlowStep();ResetStep(s,k,list.Items.Count);
        list.SelectedIndex=list.Items.Add(s);LoadRow();
        if(k=="keys")val.Focus();
    }
    void LoadRow(){
        if(loading)return;
        loading=true;
        try{
            var s=Current;bool has=s!=null;int i=list.SelectedIndex;
            foreach(var b in tools)b.Enabled=has;
            details.Enabled=has;one.Enabled=has&&!s.disabled;
            save.Enabled=run.Enabled=list.Items.Count>0;
            heading.Text=has?"步骤 "+(i+1).ToString("00")+"    ·    "+Label(s.kind):"请先添加操作";
            type.SelectedIndex=has?Array.IndexOf(Types,s.kind):-1;
            val.Text=has?s.value:"";app.Text=has&&s.app!=PreviousApp&&s.app!="@missing"?s.app:"";
            enabledStep.Checked=has&&!s.disabled;
            string k=has?s.kind:"",prev=Previous(i);
            source.SelectedIndex=!has?0:s.app==PreviousApp?1:s.app==""?0:2;
            bool link=Content(k);
            source.Visible=link;app.Visible=choose.Visible=link&&source.SelectedIndex==2;
            val.ReadOnly=k=="keys";val.Enabled=has&&k!="play";
            browse.Enabled=PointStep(k)||ElementStep(k)||k=="text"||k=="app"||k=="wait"||k=="file"||k=="folder";
            browse.Visible=browse.Enabled;
        val.Width=browse.Enabled?browse.Left-val.Left-6:source.Width;
        browse.Text=PointStep(k)?"拾取位置":ElementStep(k)?"拾取":k=="text"?"编辑":k=="app"||k=="wait"?"选择应用":"浏览";
            field.Text=PointStep(k)?"程序 | 横向比例 | 纵向比例（万分比）":TitleStep(k)?"窗口标题关键字":ElementStep(k)?"控件名称或 #自动化ID":k=="quicker"?"quicker:runaction: 动作链接":k=="mouse"?"X1、X2、上滚 或 下滚":k=="text"?"预设文字 · 支持变量":k=="keys"?"点击下面的输入框，再按一组快捷键":k=="delay"?"等待时间（毫秒）":k=="volume"?"音量（0–100）":k=="url"?"网址（HTTP / HTTPS）":k=="play"?"切换系统媒体播放状态":"目标路径（可手动填写）";
            tip.Text=!has?"点击「添加操作」创建第一步。":link?
                (source.SelectedIndex==1?"沿用上一步应用  ·  "+(prev==""?"未找到，请重新选择":AppCatalog.Short(prev)):source.SelectedIndex==0?"用系统默认程序打开。后续需要快捷键时请指定应用或加等待窗口。":"可从应用列表选择，也可直接填写 EXE 路径。"):
                PointStep(k)?"按窗口内容区域比例定位。布局变化可能点错，请优先使用点击控件。":
                TitleStep(k)?(k=="waitTitle"?"最多等待 10 秒，期间可按返回中止。":"只判断紧随其后的一个步骤，不区分大小写。"):
                k=="keys"?"目标窗口失去焦点时停止发送。单步测试需要前面有目标应用。":
                k=="wait"?"等待已运行应用的窗口，最多 10 秒。":
                k=="app"?"优先切换到已有窗口，尚未运行时自动启动。":
                k=="delay"?"可填写 0 到 30000 毫秒。":k=="volume"?"执行时将改变系统主音量。":"直接修改即可，保存映射后生效。";
            list.Invalidate();
        }finally{loading=false;}
    }
    void EditValue(){
        if(loading||Current==null)return;
        Current.value=Current.kind=="text"?val.Text:val.Text.Trim().Trim('"');
        Current.app=Content(Current.kind)?(source.SelectedIndex==1?PreviousApp:source.SelectedIndex==2?(String.IsNullOrWhiteSpace(app.Text)?"@missing":app.Text.Trim().Trim('"')):""):"";
        Current.disabled=!enabledStep.Checked;
        one.Enabled=!Current.disabled;list.Invalidate();Report("修改已记入步骤，保存后生效");
    }
    void MoveTo(int j){
        int i=list.SelectedIndex;if(i<0||j<0||j>=list.Items.Count||j==i)return;
        var s=Current;loading=true;list.Items.RemoveAt(i);list.Items.Insert(j,s);list.SelectedIndex=j;loading=false;LoadRow();
    }
    void Change(int delta){MoveTo(list.SelectedIndex+delta);}
    void Duplicate(){
        Check(list.Items.Count<32,"最多 32 步");
        var s=Current;int j=list.SelectedIndex+1;
        list.Items.Insert(j,new FlowStep{kind=s.kind,value=s.value,app=s.app,disabled=s.disabled});list.SelectedIndex=j;LoadRow();
    }
    void Remove(bool all){
        int i=list.SelectedIndex;loading=true;
        if(all)list.Items.Clear();else if(i>=0)list.Items.RemoveAt(i);
        list.SelectedIndex=Math.Min(i,list.Items.Count-1);loading=false;LoadRow();
        Report(list.Items.Count==0?"列表为空，请添加步骤或取消编辑。":"已删除步骤");
    }
    void Pick(bool program){
        if(!program&&PointStep(Current.kind)){PickPoint();return;}
        if(!program&&(ElementStep(Current.kind)||Current.kind=="text")){ExtendedEditor();return;}
        if(program||Current.kind=="app"||Current.kind=="wait"){
            using(var picker=new AppPicker(program?app.Text:val.Text,program)){
                if(picker.ShowDialog(this)!=DialogResult.OK)return;
                if(program)app.Text=picker.SelectedPath;else val.Text=picker.SelectedPath;

            }
        }else if(Current.kind=="folder"){
            using(var d=new FolderBrowserDialog())if(d.ShowDialog(this)==DialogResult.OK)val.Text=d.SelectedPath;
        }else using(var d=new OpenFileDialog{RestoreDirectory=true})if(d.ShowDialog(this)==DialogResult.OK)val.Text=d.FileName;
    }
    FlowData Data(){
        Check(!list.Items.Cast<FlowStep>().Any(s=>Content(s.kind)&&s==Current&&source.SelectedIndex==2&&app.Text.Trim()==""),"请指定打开程序或切换到系统默认");
        var f=new FlowData{steps=list.Items.Cast<FlowStep>().ToList(),name=title.Text.Trim()};
        ValidateFlow(f);
        if(f.name=="")f.name=AutoName(f);
        return f;
    }
    static string AutoName(FlowData f){
        var first=f.steps.FirstOrDefault(x=>!x.disabled);
        if(first==null)return "";
        string name=first.kind=="app"?AppCatalog.Short(first.value):Label(first.kind);
        int count=f.steps.Count(x=>!x.disabled);
        if(count>1)name+=" · "+count+" 步";
        return name.Substring(0,Math.Min(20,name.Length));
    }
    void DrawRow(object sender,DrawItemEventArgs e){
        if(e.Index<0||e.Index>=list.Items.Count)return;
        var s=(FlowStep)list.Items[e.Index];var r=e.Bounds;int unit=r.Height;
        bool selected=e.Index==list.SelectedIndex,busy=e.Index==active;
        using(var brush=new SolidBrush(busy?(StudioStyle.Dark?Color.DarkSlateGray:Color.Honeydew):selected?StudioStyle.Tint:StudioStyle.Card))e.Graphics.FillRectangle(brush,r);
        var flags=TextFormatFlags.VerticalCenter|TextFormatFlags.NoPrefix|TextFormatFlags.SingleLine|TextFormatFlags.EndEllipsis;
        string path=(s.kind=="app"||s.kind=="wait")?s.value:Content(s.kind)?(s.app==PreviousApp?Previous(e.Index):s.app):"";
        Icon ico=null;
        if(path!=""&&path.Length>3&&path[1]==':'&&path.EndsWith(".exe",StringComparison.OrdinalIgnoreCase)&&!icons.TryGetValue(path,out ico)&&File.Exists(path))
            icons[path]=ico=AppCatalog.IconFor(path);
        if(ico!=null)e.Graphics.DrawIcon(ico,new Rectangle(unit/5,r.Top+unit/4,unit/2,unit/2));
        else TextRenderer.DrawText(e.Graphics,(e.Index+1).ToString("00"),Font,new Rectangle(0,r.Top,unit,unit),Blue,flags|TextFormatFlags.HorizontalCenter);
        string name=Label(s.kind)+(s.disabled?"  ·  已停用":busy?"  ·  正在执行":"");
        string info=s.kind=="delay"?s.value+" ms":s.kind=="volume"?s.value+" %":s.kind=="play"?"系统媒体":s.value==""?"请填写":s.kind=="app"||s.kind=="wait"?AppCatalog.Short(path):s.value;
        if(PointStep(s.kind)&&s.value!=""){
            try{string exe;var pt=ParsePoint(s.value,out exe);info=String.Format("{0}  ·  横 {1:0.##}%  纵 {2:0.##}%",exe,pt.X/100.0,pt.Y/100.0);}
            catch{info="请重新拾取窗口位置";}
        }
        TextRenderer.DrawText(e.Graphics,name,Font,new Rectangle(unit,r.Top,r.Width-unit,unit/2),s.disabled?Soft:selected?Blue:Ink,flags);
        TextRenderer.DrawText(e.Graphics,info,Font,new Rectangle(unit,r.Top+unit/2,r.Width-unit,unit/2),Soft,flags);
    }
    void Test(bool single){
        if(running){cancelRun=true;return;}
        var data=single?new FlowData():Data();int index=list.SelectedIndex;
        if(single){
            var s=CopyStep(Current);
            string prev=Previous(index);
            if(s.app==PreviousApp){Check(prev!=""&&!AppCatalog.Package(prev),"请先指定上一步的应用");s.app=prev;}
            data.steps=new List<FlowStep>{s};
            if(Targeted(s.kind)){
                Check(prev!=""&&Existing(prev)!=IntPtr.Zero,"请先添加并运行目标应用，再单步测试");
                data.steps.Insert(0,new FlowStep{kind="wait",value=prev});
            }
        }
        ValidateFlow(data);
        Check(!Targeted(data.steps.First(x=>!x.disabled).kind),"测试时请先添加目标应用");
        if(MessageBox.Show(this,"将实际执行"+(single?"选中步骤":"全部已启用步骤")+"，继续吗？","MiScenes",MessageBoxButtons.OKCancel)!=DialogResult.OK)return;
        running=true;cancelRun=false;run.Text="停止测试";left.Enabled=details.Enabled=title.Enabled=save.Enabled=one.Enabled=false;
        Task.Run(()=>{
            string msg="执行完成";bool failed=false;
            try{Run(data,IntPtr.Zero,n=>{
                if(cancelRun)throw new OperationCanceledException("已停止");
                Invoke((Action)(()=>{active=single?index:n;list.TopIndex=active;list.Invalidate();Report("正在执行第 "+(active+1)+" 步");}));
            },()=>cancelRun);}
            catch(Exception ex){msg=ex.Message;failed=true;}
            BeginInvoke((Action)(()=>{
                running=false;run.Text="测试全部";left.Enabled=title.Enabled=true;
                int last=active;active=-1;if(failed&&last>=0)list.SelectedIndex=last;
                LoadRow();Report(single&&failed?"选中步骤失败 · "+msg:msg,failed);
            }));
        });
    }
    FlowWindow(FlowData f,bool single,string context){
        AutoScroll=true;Text="MiScenes · "+context;Font=new Font("Microsoft YaHei UI",10);
        BackColor=StudioStyle.Paper;ForeColor=Ink;ClientSize=new Size(858,556);
        StartPosition=FormStartPosition.CenterScreen;FormBorderStyle=FormBorderStyle.FixedDialog;MaximizeBox=false;
        Place(this,new Label{Text="组合操作",Font=new Font(Font.FontFamily,15,FontStyle.Bold)},20,17,135,38);
        Caption(this,"名称（留空自动生成）",253,20,182,29);Place(this,title,437,20,400,30);title.MaxLength=20;title.Text=f.name==AutoName(f)?"":f.name;
        Place(this,left,18,68,357,410);Place(this,details,387,68,451,410);left.BackColor=details.BackColor=StudioStyle.Card;
        Caption(left,"按顺序执行   ·   可拖动排序",13,12,211,32);
        var menu=new ContextMenuStrip{Font=Font,ShowImageMargin=false};
        foreach(var group in new[]{"启动与打开|app|file|folder|url|quicker","键盘与文字|keys|text","鼠标与位置|point|rightPoint|mouse","窗口与控件|click|focus|ready|wait|waitTitle","条件与延时|if|unless|ifTitle|unlessTitle|delay","音量与媒体|volume|play"}){
            var parts=group.Split('|');var parent=new ToolStripMenuItem(parts[0]);
            foreach(var k in parts.Skip(1)){string captured=k;parent.DropDownItems.Add(Label(k),null,(o,e)=>{try{Insert(captured);}catch(Exception ex){Report(ex.Message,true);}});}
            menu.Items.Add(parent);
        }
        menu.Items.Add(new ToolStripSeparator());
        menu.Items.Add("录制连续快捷键…",null,(o,e)=>RecordSeries());
        menu.Items.Add("录制窗口内点击…",null,(o,e)=>{try{RecordPoints();}catch(Exception ex){Report(ex.Message,true);}});
        StudioStyle.StyleMenu(menu);
        add=Btn(left,"＋ 添加操作",221,10,125,()=>menu.Show(add,0,add.Height),true);
        Place(left,list,10,56,337,293);list.DrawMode=DrawMode.OwnerDrawFixed;list.ItemHeight=56;list.IntegralHeight=false;list.BorderStyle=BorderStyle.None;
        list.DrawItem+=DrawRow;list.SelectedIndexChanged+=(o,e)=>LoadRow();
        list.MouseDown+=(o,e)=>{dragIndex=list.IndexFromPoint(e.Location);dragPoint=e.Location;};
        list.MouseMove+=(o,e)=>{
            if(e.Button!=MouseButtons.Left||dragIndex<0||Math.Abs(e.Y-dragPoint.Y)<6)return;
            int j=list.IndexFromPoint(e.Location);if(j<0||j==dragIndex)return;
            list.SelectedIndex=dragIndex;MoveTo(j);dragIndex=j;dragPoint=e.Location;
        };
        list.MouseUp+=(o,e)=>dragIndex=-1;
        tools.Add(Btn(left,"上移",10,361,61,()=>Change(-1)));
        tools.Add(Btn(left,"下移",78,361,61,()=>Change(1)));
        tools.Add(Btn(left,"复制",146,361,61,Duplicate));
        tools.Add(Btn(left,"删除",214,361,61,()=>Remove(false)));
        tools.Add(Btn(left,"清空",282,361,64,()=>{if(MessageBox.Show(this,"清空全部步骤？","MiScenes",MessageBoxButtons.OKCancel)==DialogResult.OK)Remove(true);}));
        Place(details,heading,17,9,317,35);heading.Font=new Font(Font,FontStyle.Bold);heading.TextAlign=ContentAlignment.MiddleLeft;
        Place(details,enabledStep,348,12,98,29);enabledStep.Text="启用";
        Place(details,type,18,60,414,32);type.DropDownStyle=ComboBoxStyle.DropDownList;type.Items.AddRange(Labels);
        Place(details,field,18,102,416,29);
        Place(details,val,18,139,301,30);browse=Btn(details,"选择应用",326,135,106,()=>Pick(false));
        Place(details,source,18,193,414,32);source.DropDownStyle=ComboBoxStyle.DropDownList;
        source.Items.AddRange(new[]{"系统默认应用","沿用上一步应用","指定其他应用"});
        Place(details,app,18,244,301,30);choose=Btn(details,"选择应用",326,240,106,()=>Pick(true));
        Place(details,tip,18,294,414,92);tip.ForeColor=Soft;
        type.SelectedIndexChanged+=(o,e)=>{if(loading||Current==null||type.SelectedIndex<0)return;ResetStep(Current,Types[type.SelectedIndex],list.SelectedIndex);LoadRow();};
        source.SelectedIndexChanged+=(o,e)=>{if(loading||Current==null)return;app.Text="";EditValue();LoadRow();};
        val.TextChanged+=(o,e)=>EditValue();app.TextChanged+=(o,e)=>EditValue();enabledStep.CheckedChanged+=(o,e)=>EditValue();
        val.KeyDown+=(o,e)=>{if(Current==null||Current.kind!="keys")return;e.SuppressKeyPress=true;if(!new[]{Keys.ControlKey,Keys.Menu,Keys.ShiftKey}.Contains(e.KeyCode))val.Text=new KeysConverter().ConvertToInvariantString(e.KeyData);};
        Place(this,status,20,487,397,61);status.ForeColor=Soft;status.Text="选择步骤直接编辑，运行时按遥控器返回或按住 Esc 中止。";status.AutoEllipsis=true;
        one=Btn(this,"单步测试",417,498,106,()=>Test(true));
        run=Btn(this,"测试全部",531,498,106,()=>Test(false));
        Btn(this,"取消",646,498,81,()=>{if(running)cancelRun=true;else Close();});
        save=Btn(this,"保存映射",735,498,103,()=>{result=Json.Serialize(Data());Close();},true);
        foreach(var s in f.steps)list.Items.Add(s);
        if(list.Items.Count>0)list.SelectedIndex=0;else if(single)Insert("app");else LoadRow();
        StudioStyle.Apply(this);
        FormClosing+=(o,e)=>{if(running){e.Cancel=true;cancelRun=true;}};
        FormClosed+=(o,e)=>{menu.Dispose();foreach(var ico in icons.Values)if(ico!=null)ico.Dispose();};
        AutoScaleDimensions=new SizeF(96,96);AutoScaleMode=AutoScaleMode.Dpi;
    }
}
