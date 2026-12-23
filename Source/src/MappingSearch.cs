using System;
using System.Drawing;
using System.Linq;
using System.Windows.Forms;

internal static class StudioStyle {
    internal static readonly bool Dark=Environment.GetEnvironmentVariable("MISCENES_DARK")=="1";
    internal static readonly Color Paper=Dark?Color.FromArgb(21,28,43):Color.FromArgb(244,246,252),
        Card=Dark?Color.FromArgb(32,42,61):Color.White,
        Ink=Dark?Color.FromArgb(236,241,255):Color.FromArgb(29,39,69),
        Muted=Dark?Color.FromArgb(179,193,217):Color.FromArgb(84,99,131),
        Tint=Dark?Color.FromArgb(48,63,97):Color.FromArgb(230,236,255),
        Accent=Dark?Color.FromArgb(153,183,255):Color.FromArgb(51,79,213);
    sealed class DarkMenu : ProfessionalColorTable {
        public override Color ToolStripDropDownBackground {get{return Card;}}
        public override Color MenuItemSelected {get{return Tint;}}
        public override Color MenuItemBorder {get{return Tint;}}
        public override Color MenuBorder {get{return Tint;}}
        public override Color ImageMarginGradientBegin {get{return Card;}}
        public override Color ImageMarginGradientMiddle {get{return Card;}}
        public override Color ImageMarginGradientEnd {get{return Card;}}
    }
    internal static void StyleMenu(ToolStrip menu){
        if(!Dark)return;
        menu.Renderer=new ToolStripProfessionalRenderer(new DarkMenu());
        menu.ForeColor=Ink;menu.BackColor=Card;
        foreach(ToolStripItem item in menu.Items){
            item.ForeColor=Ink;
            var group=item as ToolStripMenuItem;
            if(group!=null&&group.HasDropDownItems)StyleMenu(group.DropDown);
        }
    }
    internal static void Apply(Control parent){
        if(!Dark)return;
        foreach(Control c in parent.Controls){
            if(c is TextBoxBase||c is ListControl||c is ListView){c.BackColor=Card;c.ForeColor=Ink;}
            var combo=c as ComboBox;
            if(combo!=null){
                combo.FlatStyle=FlatStyle.Flat;
                combo.DrawMode=DrawMode.OwnerDrawFixed;
                combo.ItemHeight=Math.Max(24,combo.Font.Height+6);
                combo.DrawItem+=(s,e)=>{
                    if(e.Index<0)return;
                    using(var b=new SolidBrush((e.State&DrawItemState.Selected)!=0?Tint:Card))e.Graphics.FillRectangle(b,e.Bounds);
                    TextRenderer.DrawText(e.Graphics,combo.GetItemText(combo.Items[e.Index]),combo.Font,e.Bounds,Ink,TextFormatFlags.VerticalCenter|TextFormatFlags.NoPrefix|TextFormatFlags.EndEllipsis);
                };
            }
            if(c is Button&&c.BackColor==SystemColors.Control){c.BackColor=Tint;c.ForeColor=Ink;}
            if(c.HasChildren)Apply(c);
        }
    }
    [System.Runtime.InteropServices.DllImport("uxtheme.dll",CharSet=System.Runtime.InteropServices.CharSet.Unicode)]
    static extern int SetWindowTheme(IntPtr h,string app,string sub);
    static void FitColumns(ListView list){
        int width=list.ClientSize.Width;
        if(width<250)return;
        int used=0;
        int[] weights={19,13,10,30,28};
        for(int i=0;i<5;i++){
            int size=i==4?width-used:width*weights[i]/100;
            if(list.Columns[i].Width!=size)list.Columns[i].Width=size;
            used+=size;
        }
    }
    internal static void Search(string[][] rows){
        using(var f=new Form{Text="MiScenes · 映射搜索",AutoScroll=true,ClientSize=new Size(820,521),BackColor=Paper,ForeColor=Ink,
            StartPosition=FormStartPosition.CenterScreen,Font=new Font("Microsoft YaHei UI",10),MinimizeBox=false,MaximizeBox=false,FormBorderStyle=FormBorderStyle.FixedDialog}){
            var box=new TextBox{Bounds=new Rectangle(22,52,602,32)};
            var conflicts=new CheckBox{Bounds=new Rectangle(646,50,163,32),Text="只看重复或冲突"};
            var list=new ListView{Bounds=new Rectangle(22,98,776,357),View=View.Details,FullRowSelect=true,MultiSelect=false,BorderStyle=BorderStyle.None,UseCompatibleStateImageBehavior=false};
            var status=new Label{Bounds=new Rectangle(22,471,775,35),ForeColor=Muted};
            list.Columns.Add("场景",137);list.Columns.Add("按键",88);list.Columns.Add("手势",72);list.Columns.Add("映射动作",230);list.Columns.Add("重复与全局覆盖",218);
            f.Controls.AddRange(new Control[]{new Label{Bounds=new Rectangle(22,15,758,29),Text="搜索场景、实体键或动作名称    ·    选择一项查看完整映射"},box,conflicts,list,status});
            list.HeaderStyle=ColumnHeaderStyle.Nonclickable;
            list.HideSelection=false;list.OwnerDraw=true;
            list.HandleCreated+=(s,e)=>{if(Dark)SetWindowTheme(list.Handle,"DarkMode_Explorer",null);};
            list.DrawColumnHeader+=(s,e)=>{
                using(var b=new SolidBrush(Tint))e.Graphics.FillRectangle(b,e.Bounds);
                var r=e.Bounds;r.Inflate(-6,0);
                TextRenderer.DrawText(e.Graphics,e.Header.Text,list.Font,r,Accent,TextFormatFlags.VerticalCenter|TextFormatFlags.NoPrefix|TextFormatFlags.SingleLine);
            };
            list.DrawItem+=(s,e)=>{};
            list.DrawSubItem+=(s,e)=>{
                bool selected=e.Item.Selected;
                using(var b=new SolidBrush(selected?Tint:(e.ItemIndex%2==0?Card:(Dark?Color.FromArgb(28,37,55):Color.FromArgb(248,250,255)))))
                    e.Graphics.FillRectangle(b,e.Bounds);
                var r=e.Bounds;r.Inflate(-6,0);
                TextRenderer.DrawText(e.Graphics,e.SubItem.Text,list.Font,r,e.Item.ForeColor,TextFormatFlags.VerticalCenter|TextFormatFlags.EndEllipsis|TextFormatFlags.SingleLine|TextFormatFlags.NoPrefix);
            };
            f.Shown+=(s,e)=>FitColumns(list);
            Action refresh=()=>{
                list.BeginUpdate();list.Items.Clear();
                foreach(var row in rows){
                    bool warning=row[4].StartsWith("冲突")||row[4].StartsWith("重复");
                    if(conflicts.Checked&&!warning)continue;
                    if(String.Join(" ",row).IndexOf(box.Text.Trim(),StringComparison.OrdinalIgnoreCase)<0)continue;
                    list.Items.Add(new ListViewItem(row){ForeColor=warning?(Dark?Color.SandyBrown:Color.Sienna):Ink});
                }
                list.EndUpdate();if(f.Visible)FitColumns(list);status.Text=list.Items.Count+" 项    ·    全局映射优先于同一手势的场景映射。修改请返回主界面选择实体键。";
            };
            list.SelectedIndexChanged+=(s,e)=>{if(list.SelectedItems.Count==1)status.Text=String.Join("  ·  ",list.SelectedItems[0].SubItems.Cast<ListViewItem.ListViewSubItem>().Select(x=>x.Text));};
            box.TextChanged+=(s,e)=>refresh();conflicts.CheckedChanged+=(s,e)=>refresh();
            f.KeyPreview=true;f.KeyDown+=(s,e)=>{if(e.KeyCode==Keys.Escape)f.Close();};
            f.AutoScaleDimensions=new SizeF(96,96);f.AutoScaleMode=AutoScaleMode.Dpi;
            Apply(f);refresh();f.ShowDialog();
        }
    }
}
