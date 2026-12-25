using System;
using System.Windows.Forms;
using System.Drawing;
using System.Diagnostics;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.InteropServices;
using A=System.Windows.Automation.AutomationElement;

partial class MiVoice {
    sealed class TencentNav:Form {
        [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr h);
        readonly IntPtr target;
        Rectangle bounds;
        readonly List<Rectangle> side=new List<Rectangle>();
        readonly List<List<Rectangle>> rows=new List<List<Rectangle>>();
        int index, row=-1, col;
        int width,height,scale;
        byte[] data,scratch;
        int at(int x,int y){return (y*width+x)*4;}
        int diff(int x,int y,int dx,int dy){
            int i=at(x,y),j=at(x+dx,y+dy);
            return Math.Max(Math.Abs(data[i]-data[j]),Math.Max(Math.Abs(data[i+1]-data[j+1]),Math.Abs(data[i+2]-data[j+2])));
        }
        int D(int dip){return (dip*scale+48)/96;}
        // The rail has a column of icons and a second column of text. Require
        // repeated rows and a quiet gap between rows before allowing activation.
        void Rail(){
            int step=D(44), top=D(84);
            int best=0,first=top;
            var ink=new int[height];
            for(int y=D(57);y<height-2;y++)
                for(int x=D(18);x<D(105);x++)
                    if(diff(x,y,2,0)>42)ink[y]++;
            for(int f=top-step/3;f<=top+step/3;f++){
                int score=0;
                for(int y=f;y<Math.Min(height-step/2,f+12*step);y+=step)
                    for(int dy=-step/6;dy<=step/6;dy++)score+=Math.Min(20,ink[y+dy])-Math.Min(20,ink[y+dy+step/2]);
                if(score>best){best=score;first=f;}
            }
            int active=-1;
            for(int y=first;y<height-step/2;y+=step){
                int icon=0,text=0,gap=0,blue=0;
                for(int j=y-step/4;j<=y+step/4;j++){
                    for(int x=D(16);x<D(96);x++){
                        if(diff(x,j,2,0)>40){if(x<D(45))icon++;else text++;}
                        int i=at(x,j);if(data[i+1]>146 && data[i]>145 && data[i+2]<75)blue++;
                    }
                    gap+=ink[j+step/2<height?j+step/2:j];
                }
                if(icon<12||text<18||gap>icon+text)break;
                if(blue>15)active=side.Count;
                side.Add(new Rectangle(D(7),y-step/2+3,D(144),step-6));
            }
            if(side.Count<4||best<100)side.Clear();
            if(!initialized && active>=0 && active<side.Count)index=active;
            initialized=true;
            index=Math.Max(0,Math.Min(index,side.Count-1));
        }
        // Detect repeated image rectangles, using pairs of vertical edges
        // separated by uniform gutters, never an absolute screen position.
        bool searchLayout;
        void Cards(){
            searchLayout=rows.Count>0;
            int gap=D(24),stride=Math.Max(4,D(5)), band=D(42);
            for(int y=D(88);y<height-band;y+=D(18)){
                var edges=new List<int>();
                for(int x=D(174);x<width-3;x++){
                    int count=0;
                    for(int j=y;j<y+band;j+=stride)if(diff(x,j,-1,0)>10)count++;
                    if(count*stride>=band*0.58)edges.Add(x);
                }
                var gutters=new List<int>();
                foreach(int x in edges){
                    if(gutters.Count>0&&x-gutters.Last()<D(45))continue;
                    foreach(int d in new[]{D(12),D(16),gap,D(20)}){
                        if(!edges.Any(z=>Math.Abs(z-x-d)<=2))continue;
                        int flat=0;
                        for(int j=y;j<y+band;j+=stride)if(diff(x+3,j,d-6,0)<12)flat++;
                        if(flat*stride>=band*0.7){gutters.Add(x);break;}
                    }
                }
                int a=-1,pitch=0,score=0;
                if(gutters.Count<2)continue;
                for(int i=0;i<gutters.Count-1;i++){
                    int l=gutters[i],p=gutters[i+1]-l;
                    if(p<D(85)||p>width/2)continue;
                    int n=0;
                    for(int k=-1;k<=6;k++){
                        int e=l+k*p;
                        if(edges.Any(z=>Math.Abs(z-e)<5||Math.Abs(z-e-D(12))<4||Math.Abs(z-e-gap)<4))n++;
                    }
                    if(n>=4 && n>score){a=l;pitch=p;score=n;}
                }
                if(a<0)continue;
                int half=pitch/2;
                if(half>=D(85) && Enumerable.Range(-1,5).Count(n=>gutters.Any(z=>Math.Abs(z-a-(2*n+1)*half)<6))>=2)pitch=half;
                int lo=y,hi=y+band;
                Func<int,bool> edgeAt=j=>gutters.Count(x=>diff(x,j,-1,0)>8)>=1;
                while(lo>4&&(edgeAt(lo)||edgeAt(lo-1)||edgeAt(lo-2)))lo--;
                while(hi<height-4&&(edgeAt(hi)||edgeAt(hi+1)||edgeAt(hi+2)))hi++;
                if(hi-lo<pitch*0.31||hi-lo>pitch*1.9)continue;
                int start=a-pitch;
                while(start-pitch>D(154)-gap-3 && edges.Any(z=>Math.Abs(z-start+pitch)<5||Math.Abs(z-start+pitch-gap)<5||Math.Abs(z-start+pitch-D(12))<5||Math.Abs(z-start+pitch-D(16))<5))start-=pitch;
                var list=new List<Rectangle>();
                for(int x=start;x+pitch<=width+4;x+=pitch){
                    if(x<D(148))continue;
                    if(!edges.Any(z=>Math.Abs(z-x-pitch)<6||Math.Abs(z-x-D(12))<5||Math.Abs(z-x-gap)<5))continue;
                    list.Add(new Rectangle(x+D(12),lo,pitch-D(14),hi-lo));
                }
                if(list.Count<3)continue;
                int margin=width-list.Last().Right;
                if(!searchLayout && !(list.Count>=5&&lo>=D(65)&&(hi-lo)>pitch*1.15) && margin>D(96) && (margin>width/4 || list.Count<4 || (list[0].Left<width/3 && Math.Abs(list[0].Left-margin)>D(75))))continue;
                if(rows.Count>0 && lo<rows.Last()[0].Bottom)continue;
                if(searchLayout&&(list.Count<4||lo<rows[0][0].Bottom+D(65)))continue;
                // Use the median gutter across thumbnails so a dark edge
                // inside one image cannot shrink just that card.
                var offsets=new List<int>();
                foreach(var r in list){
                    for(int mid=r.Top+r.Height/4;mid<r.Bottom-r.Height/4;mid+=stride){
                        int x=r.Left;
                        while(x<r.Left+D(12)&&diff(x,mid,r.Left-3-x,0)<6)x++;
                        offsets.Add(x-r.Left);
                    }
                }
                offsets.Sort();
                int offset=offsets[offsets.Count/2];
                if(offset<D(12))for(int c=0;c<list.Count;c++){
                    var r=list[c];
                    list[c]=Rectangle.FromLTRB(r.Left+offset,r.Top,r.Right+2,r.Bottom);
                }
                double ratio=(hi-lo)/(double)list[0].Width;
                if(list[0].Left>width/3 && (ratio<1.15||ratio>1.58))continue;
                if(list[0].Left<=width/3 && !(ratio>0.39&&ratio<0.70||ratio>1.15&&ratio<1.65))continue;
                int aligned=0;
                for(int i=0;i+1<list.Count;i++){
                    int r=list[i].Right+2;
                    int good=0,all=0;
                    for(int j=lo+6;j<hi-6;j+=stride){
                        if(diff(r+4,j,D(5),0)<9)good++;
                        all++;
                    }
                    if(good*4>=all*3)aligned++;
                }
                if(aligned<Math.Max(2,(list.Count-1)*2/3))continue;
                rows.Add(list);y=hi;
            }
        }
        // Feed cards have a continuous background below their thumbnails.
        // Match repeated spans across many scanlines, including three-column feeds.
        void FeedRows(){
            int left=D(190),right=width-D(55),step=Math.Max(2,D(3));
            if(right-left<3*D(90))return;
            int top=-1,quiet=0;
            for(int y=D(61);y<=height;y++){
                int hits=0;
                if(y<height)for(int x=left;x<width-D(130);x+=step)
                    if(diff(x,y,left-x,0)>5&&++hits>12)break;
                if(hits>12){if(top<0)top=y;quiet=0;continue;}
                if(++quiet<D(5)&&y<height)continue;
                if(top<0)continue;
                int start=top,end=y-quiet+1;
                top=-1;
                if(end-start<D(70))continue;
                // A poster may contain dark pixels. Measure each column over
                // the full band instead of inferring its edge from one line.
                var line=new List<Rectangle>();
                int a=-1,b=-1;
                for(int x=left;x<=right;x++){
                    int ink=0;
                    if(x<right)for(int j=start;j<end;j+=step)
                        if(diff(x,j,left-x,0)>5)ink++;
                    if(ink*step>(end-start)*0.27){
                        if(a<0)a=x;
                        b=x;
                    }else if(a>=0&&(x-b>=D(7)||x==right)){
                        if(b-a>D(85))line.Add(new Rectangle(a,start,b-a+1,end-start));
                        a=-1;
                    }
                }
                if(line.Count<3||line.Count>4||line[0].Left>width/3||width-line.Last().Right>D(80)&&Math.Abs(line[0].Left-(width-line.Last().Right))>D(240))continue;
                int w=line[0].Width,pitch=line[1].Left-line[0].Left;
                // A floating promo on the right can obscure the last edge.
                var tail=line.Last();
                if(tail.Right>=right-2&&tail.Left+w<=width&&Math.Abs(tail.Width-w)<D(44))
                    line[line.Count-1]=new Rectangle(tail.Left,start,w,end-start);
                if(end-start<w*0.30||end-start>w*1.05)continue;
                if(line.Where((r,i)=>Math.Abs(r.Width-w)>D(7)||Math.Abs(r.Left-line[0].Left-i*pitch)>D(7)).Any())continue;
                rows.RemoveAll(old=>old[0].Top<end&&old[0].Bottom>start);
                rows.Add(line);
            }
            rows.Sort((a,b)=>a[0].Top.CompareTo(b[0].Top));
        }
        Rectangle Window(){
            var r=A.FromHandle(target).Current.BoundingRectangle;
            return new Rectangle((int)r.Left,(int)r.Top,(int)r.Width,(int)r.Height);
        }
        // Only accept the compact white play pill with a right-facing triangle.
        // A wider reservation button or the dark download action is not playable.
        bool White(int x,int y){
            if(x<0||x>=width||y<0||y>=height)return false;
            int i=at(x,y);return data[i]>225&&data[i+1]>225&&data[i+2]>225;
        }
        bool grid,insideRow;
        int lastRow;
        // Rounded category buttons share solid top and bottom bands,
        // even when the label, colour and width vary between channels.
        readonly HashSet<Rectangle> categories=new HashSet<Rectangle>();
        // Short-video mode has a portrait playlist next to an embedded player.
        // Confirm the rail/background seam and a repeated thumbnail pitch.
        bool playlist;
        void Playlist(){
            int x=width-D(332),w=D(145),pitch=D(94),top=-1,empty=0;
            if(x<width/2)return;
            int seam=0;
            for(int y=D(95);y<height-D(90);y+=D(10)){
                if(diff(x-D(24),y,-3,0)>8&&G(x-D(20),y)<40)seam++;
            }
            if(seam<8)return;
            var list=new List<Rectangle>();
            for(int y=D(114);y<height;y++){
                int hits=0;
                for(int j=D(6);j<w-D(5);j+=5)
                    if(diff(x+j,y,-j-D(6),0)>8)hits++;
                if(hits>w/14){if(top<0)top=y;empty=0;continue;}
                if(++empty<3||top<0)continue;
                int size=y-empty+1-top;
                if(size>D(67)&&size<D(88))list.Add(new Rectangle(x,top,width-x-D(18),size));
                top=-1;
            }
            if(list.Count<2||!list.Skip(1).Where((r,i)=>Math.Abs(r.Top-list[i].Top-pitch)<=D(4)).Any())return;
            playlist=true;
            rows.Clear();
            if(Math.Abs(list[0].Top-D(191))<D(6)){
                int tabs=list[0].Top-D(44);
                rows.Add(new List<Rectangle>{new Rectangle(x,tabs,D(68),D(30)),new Rectangle(x+D(80),tabs,D(72),D(30))});
            }
            foreach(var item in list)rows.Add(new List<Rectangle>{item});
        }
        readonly HashSet<Rectangle> weekdays=new HashSet<Rectangle>();
        bool Week(){return row>=0&&row<rows.Count&&weekdays.Contains(rows[row][0]);}
        void WeekRows(){
            // Find a four-character heading followed by seven evenly spaced two-character labels.
            int left=D(156),right=Math.Min(width-1,D(820));
            for(int y=D(54);y+D(28)<height;y+=Math.Max(2,D(3))){
                int first=left;
                while(first<D(260)&&G(first,y)<115)first++;
                if(first>=D(260))continue;
                int j=first+D(110);
                while(j<right&&j<first+D(155)&&G(j,y)<110)j++;
                if(j>=right||j>=first+D(155))continue;
                int top=y,bottom=y;
                for(int dir=-1;dir<=1;dir+=2){
                    for(int v=y+dir;v>1&&v<height-1&&Math.Abs(v-y)<=D(26);v+=dir){
                        bool lit=false;
                        for(int x=first;x<Math.Min(first+D(470),right);x++)if(G(x,v)>105){lit=true;break;}
                        if(!lit)break;
                        if(dir<0)top=v;else bottom=v;
                    }
                }
                if(bottom-top<D(12)||bottom-top>D(25))continue;
                var runs=new List<Rectangle>();
                int a=-1,last=-1;
                for(int x=left;x<=right;x++){
                    bool lit=false;
                    if(x<right)for(int v=top;v<=bottom;v++)if(G(x,v)>105){lit=true;break;}
                    if(lit){if(a<0)a=x;last=x;}
                    else if(a>=0&&(x-last>D(7)||x==right)){
                        runs.Add(new Rectangle(a,top,last-a+1,bottom-top+1));a=-1;
                        if(runs.Count==8)break;
                    }
                }
                if(runs.Count!=8||runs[0].Width<D(64)||runs[0].Width>D(94))continue;
                int pitch=(runs[7].Left-runs[1].Left)/6;
                if(pitch<D(51)||pitch>D(69))continue;
                var line=new List<Rectangle>();
                for(int i=1;i<=7;i++){
                    var r=runs[i];
                    if(r.Width<D(27)||r.Width>D(44)||Math.Abs(r.Left-runs[1].Left-(i-1)*pitch)>D(5)
                        ||r.Left-runs[i-1].Right<D(12))break;
                    line.Add(new Rectangle(r.Left+(r.Width-pitch)/2+D(2),top-D(5),pitch-D(4),bottom-top+1+D(10)));
                }
                if(line.Count!=7||line.Last().Right>width)continue;
                rows.RemoveAll(t=>t[0].Top>=top-D(6)&&t[0].Top<=bottom);
                weekdays.Add(line[0]);rows.Add(line);y=bottom+D(6);
            }
            rows.Sort((a,b)=>a[0].Top.CompareTo(b[0].Top));
        }
        void Categories(){
            int h=D(40),pad=D(6);
            for(int y=D(65);y+1<height-h;y+=Math.Max(2,D(2))){
                var line=new List<Rectangle>();
                int start=-1;
                for(int x=D(165);x<width;x++){
                    int v=G(x,y+pad);
                    if(v>=24&&v<=72&&diff(x,y+pad,0,h-2*pad)<=3
                        &&diff(x,y+pad,0,-pad-2)>6&&diff(x,y+pad,0,h-pad+1)>6){
                        if(start<0)start=x;
                        continue;
                    }
                    if(start<0)continue;
                    if(x-start>D(54)&&x-start<D(270)){
                        int mid=y+h/2,l=start,r=x-1;
                        while(l>1&&start-l<pad*2&&diff(start,y+pad,l-start,mid-y-pad)<5)l--;
                        while(r<width-1&&r-x<pad*2&&diff(x-1,y+pad,r-x+1,mid-y-pad)<5)r++;
                        int text=0;
                        for(int i=start;i<x;i++)if(G(i,mid)>G(start,y+pad)+22)text++;
                        if(text>=3)line.Add(new Rectangle(l+1,y,r-l-1,h));
                    }
                    start=-1;
                }
                if(line.Count<3||line.Last().Right-line[0].Left<width/3)continue;
                if(line.Skip(1).Where((r,i)=>r.Left-line[i].Right<D(3)||r.Left-line[i].Right>D(65)).Count()>1)continue;
                if(rows.Any(a=>a[0].Width<=D(60)&&a[0].Top<y+h&&a[0].Bottom>y))continue;
                rows.RemoveAll(a=>a[0].Top<y+h&&a[0].Bottom>y);
                categories.Add(line[0]);rows.Add(line);y+=h;
            }
            rows.Sort((a,b)=>a[0].Top.CompareTo(b[0].Top));
        }
        bool Episodes(){return !Week()&&!player&&!grid&&row>=0&&row<rows.Count&&rows[row].Count>1&&rows[row][0].Width<=D(56);}
        Rectangle Frame(){
            if(!insideRow&&Episodes())return Rectangle.Union(rows[row][0],rows[row].Last());
            return Selected();
        }
        int oldRow,oldCol;
        Point hoverOrigin,hoverPoint;
        readonly HashSet<Rectangle> more=new HashSet<Rectangle>();
        int G(int x,int y){return data[at(x,y)+1];}
        List<Rectangle> Tiles(int left,int right,int y,int size,bool inline){
            var items=new List<Rectangle>();
            int tol=Math.Max(4,size/9);
            if(y<size||y+size>=height)return items;
            for(int x=Math.Max(4,left);x<Math.Min(right,width-size-tol-4);x++){
                int bg=G(x-3,y),fill=G(x,y);
                if(bg>100||fill-bg<14||fill>160||G(x+3,y)-bg<14)continue;
                int end=x+size-tol;
                while(end<=x+size+tol&&G(end,y)>bg+9)end++;
                if(end>x+size+tol||Math.Abs(G(end+2,y)-bg)>8||G(end-4,y)<bg+12)continue;
                int probe=x+size/6,top=y,bottom=y;
                while(top>y-size&&G(probe,top)>bg+9)top--;
                while(bottom<y+size&&G(probe,bottom)>bg+9)bottom++;
                if(Math.Abs(bottom-top-size)>tol||bottom>=height-1)continue;
                var rect=new Rectangle(x,top+1,end-x,bottom-top-1);
                int min=height,max=0,n=0;
                for(int j=top+size/3;j<bottom-size/5;j++)
                    for(int i=x+size/6;i<end-size/6;i++)
                        if(G(i,j)>165){min=Math.Min(min,j);max=Math.Max(max,j);n++;}
                if(n<4)continue;
                if(inline&&max-min<size/9)more.Add(rect);
                items.Add(rect);x=end;
            }
            return items;
        }
        void GridRows(){
            int size=D(54);
            for(int y=size;y<height-size;y+=size/3){
                var items=Tiles(0,width,y,size,false);
                if(items.Count<3)continue;
                var first=items[0];
                items=items.Where(r=>Math.Abs(r.Top-first.Top)<4).ToList();
                if(items.Count<3||items.Count>10||items.Last().Right-items[0].Left>D(570))continue;
                if(rows.Count>0 && Math.Abs(rows.Last()[0].Left-first.Left)>5)continue;
                rows.Add(items);y=first.Bottom+size/3;
            }
        }
        bool HoverMore(Rectangle rect){
            if(Window()!=bounds||GetForegroundWindow()!=target||Control.MouseButtons!=MouseButtons.None)return false;
            hoverPoint=new Point(bounds.Left+rect.Left+rect.Width/2,bounds.Top+rect.Top+rect.Height/2);
            if(GetAncestor(WindowFromPoint(hoverPoint),2)!=target)return false;
            hoverOrigin=Cursor.Position;oldRow=row;oldCol=col;
            Cursor.Position=hoverPoint;System.Threading.Thread.Sleep(430);
            grid=true;row=0;col=0;
            if(GetForegroundWindow()==target&&Cursor.Position==hoverPoint&&RefreshLayout())return true;
            ExitGrid();return false;
        }
        void ExitGrid(){
            if(!grid)return;
            grid=false;
            if(Cursor.Position==hoverPoint)Cursor.Position=hoverOrigin;
            row=oldRow;col=oldCol;
            System.Threading.Thread.Sleep(150);
            if(!RefreshLayout())Close();
        }
        // Announced titles have a reservation button instead of Play.
        // Only expose the poster and preview tiles. Never activate the white CTA.
        bool PreviewRow(int x,int cy){
            int y=cy-D(68),left=x-D(184),top=cy-D(220);
            if(left<D(145)||top<D(55)||x>=width-D(95))return false;
            int bg=G(x-5,y);
            if(bg>65||Math.Abs(G(left-5,top+D(25))-bg)>7)return false;
            var line=new List<Rectangle>{new Rectangle(left,top,D(172),D(240))};
            int a=x;
            while(a<width-D(80)){
                int start=a;
                while(a<start+D(14)&&G(a,y-D(16))<bg+10)a++;
                if(a>=start+D(14))break;
                int end=a+1;
                while(end<width-2&&G(end,y-D(16))>bg+9)end++;
                if(end-a<D(75)||end-a>D(440))break;
                int mid=(a+end)/2;
                if(Math.Abs(G(mid,y+D(26))-bg)>7||Math.Abs(G(mid,y-D(26))-bg)>7||
                    G(mid,y+D(16))<bg+10)break;
                line.Add(new Rectangle(a,y-D(23),end-a,D(46)));
                a=end+1;
            }
            if(line.Count<2)return false;
            rows.Add(line);return true;
        }
        void Results(){
            int last=-D(45);
            for(int y=D(120);y<height-D(23);y+=2){
                for(int x=D(165);x<width*2/3;x+=2){
                    if(!White(x,y))continue;
                    int left=x;
                    while(x<width-2 && White(x,y))x++;
                    int w=x-left;
                    if(w<D(86)||w>D(320))continue;
                    int mid=left+w/2;
                    if(y+D(42)>=height||!White(mid,y+D(34))||White(mid,y+D(42)))continue;
                    int cy=y+D(18);
                    int edge=left;
                    while(edge>2&&White(edge,cy))edge--;
                    if(edge<D(160))continue;
                    if(w>D(150)){
                        if(cy-last>=D(60)&&PreviewRow(edge,cy))last=cy;
                        continue;
                    }
                    int tx=edge+D(11);
                    while(tx<edge+D(32)&&White(tx,cy))tx++;
                    if(tx>=edge+D(32)||White(tx+D(5),cy)||White(tx+D(8),cy)
                        ||White(tx+D(2),cy-D(4))||White(tx+D(2),cy+D(4))
                        ||!White(tx+D(13),cy-D(6))||!White(tx+D(13),cy+D(6))
                        ||!White(tx+D(7),cy-D(12))||!White(tx+D(7),cy+D(12)))continue;
                    if(cy-last<D(60))continue;
                    var tiles=Tiles(edge-D(6),width,cy-D(53),D(46),true);
                    if(tiles.Count>=2&&Math.Abs(tiles[0].Left-edge)<D(6)){
                        var aligned=tiles.Where(r=>Math.Abs(r.Top-tiles[0].Top)<4).ToList();
                        rows.Add(aligned);
                    }else rows.Add(new List<Rectangle>{new Rectangle(edge,cy-D(20),w+D(12),D(40))});
                    last=cy;break;
                }
            }
        }
        // Small luminance samples track the scroll displacement across scans.
        // No screen image is retained between key presses.
        byte[] stripes;
        void SampleRows(){
            stripes=new byte[height*12];
            for(int y=0;y<height;y++)
                for(int i=0;i<12;i++)stripes[y*12+i]=data[at(width*(i+5)/20,y)+1];
        }
        int Displacement(byte[] before,int direction){
            if(before==null||before.Length!=stripes.Length)return 0;
            int best=0,min=int.MaxValue;
            for(int d=0;d<Math.Min(height*2/3,D(640));d++){
                int delta=d*direction,score=0,n=0;
                for(int y=D(125)+Math.Max(0,-delta);y<height-Math.Max(0,delta)-8;y+=9){
                    for(int i=0;i<12;i++)score+=Math.Min(50,Math.Abs(before[y*12+i]-stripes[(y+delta)*12+i]));
                    n++;
                }
                if(n>6&&score*100/n<min){min=score*100/n;best=delta;}
            }
            return best;
        }
        bool player,header,ranges;
        Rectangle clockButton;
        [DllImport("user32.dll")]static extern bool SetForegroundWindow(IntPtr h);
        [DllImport("user32.dll")]static extern bool IsWindowVisible(IntPtr h);
        // Focus only a newly opened QQLive player, never another foreground app.
        void AwaitPlayer(){
            int pid;GetWindowThreadProcessId(target,out pid);
            for(int i=0;i<24;i++){
                System.Threading.Thread.Sleep(50);
                var fg=GetForegroundWindow();
                if(fg==target)continue;
                int other;GetWindowThreadProcessId(fg,out other);
                if(pid!=other)return;
                var owner=GetWindow(fg,4);
                if(owner==IntPtr.Zero||owner==target||!IsWindowVisible(owner))return;
                GetWindowThreadProcessId(owner,out other);
                if(pid!=other)return;
                var info=A.FromHandle(owner).Current;
                if(info.ClassName=="EVO_WidgetWin_0"&&info.Name=="腾讯视频"&&info.BoundingRectangle.Width>=600&&info.BoundingRectangle.Height>=280&&GetForegroundWindow()==fg)
                    SetForegroundWindow(owner);
                return;
            }
        }
        Rectangle FindHistory(){
            int radius=D(7);
            for(int y=D(24);y<=D(28);y++)
            for(int x=width-D(415);x<=width-D(340);x++){
                int score=0;
                for(int i=0;i<16;i++){
                    double a=i*Math.PI/8;
                    int u=x+(int)Math.Round(radius*Math.Cos(a)),v=y+(int)Math.Round(radius*Math.Sin(a));
                    if(G(u,v)>66&&diff(u,v,x-u-radius/2,y-v+radius/2)>32)score++;
                }
                if(score<11||Math.Max(G(x,y-radius/2),G(x-1,y-radius/2))<90
                    ||Math.Max(G(x+radius/2,y),G(x+radius/2,y+1))<90)continue;
                return new Rectangle(x-D(19),y-D(14),D(38),D(43));
            }
            return Rectangle.Empty;
        }
        // A day in History may contain just one item. Look for the same
        // image boundaries as a confirmed full row, stopping at empty cells.
        void PartialRows(){
            var model=rows.FirstOrDefault(t=>t.Count>=4&&t[0].Left<D(235)&&t[0].Width>D(110)
                &&t[0].Height>t[0].Width*0.49&&t[0].Height<t[0].Width*0.64);
            if(model==null)return;
            int w=model[0].Width;
            Func<Rectangle,int,bool> image=(r,y)=>{
                if(r.Right+6>=width||r.Left<8||diff(r.Left-7,y,r.Width+13,0)>7)return false;
                int hits=0;
                for(int x=r.Left+9;x<r.Right-8;x+=8)
                    if(diff(x,y,r.Left-7-x,0)>12)hits++;
                return hits>w/27;
            };
            int start=-1;
            for(int y=D(80);y<height;y+=3){
                if(image(model[0],y)||start>=0&&y+6<height&&(image(model[0],y+3)||image(model[0],y+6))){if(start<0)start=y;continue;}
                int top=start;start=-1;
                if(top<0||y-top<w*0.50||y-top>w*0.61||rows.Any(t=>t[0].Top<y&&t[0].Bottom>top))continue;
                var extra=new List<Rectangle>();
                foreach(var tile in model){
                    int n=0;
                    for(int j=top+5;j<y-4;j+=6)if(image(tile,j))n++;
                    if(n*6<(y-top)*0.72)break;
                    extra.Add(new Rectangle(tile.X,top,w,y-top));
                }
                if(extra.Count>0)rows.Add(extra);
            }
            rows.Sort((a,b)=>a[0].Top.CompareTo(b[0].Top));
        }
        void CompleteRows(){
            PartialRows();
            // Only fill an omitted thumbnail when an adjacent grid confirms
            // its column and the gap contains image data at that position.
            foreach(var line in rows){
                if(line.Count<2||line[0].Width<D(85))continue;
                var first=line[0];
                var template=rows.FirstOrDefault(t=>t.Count>line.Count&&Math.Abs(t[0].Width-first.Width)<D(5)
                    &&line.All(r=>t.Any(v=>Math.Abs(v.Left-r.Left)<D(6))));
                if(template==null)continue;
                foreach(var tile in template){
                    if(tile.Left<7||tile.Right+6>=width||line.Any(r=>Math.Abs(r.Left-tile.Left)<D(6)))continue;
                    int count=0;
                    for(int y=first.Top+6;y<first.Bottom-5;y+=5)
                        if(diff(tile.Left+10,y,-16,0)>10&&diff(tile.Right-10,y,15,0)>10)count++;
                    if(count*5>first.Height*0.55)line.Add(new Rectangle(tile.Left,first.Top,tile.Width,first.Height));
                }
                line.Sort((a,b)=>a.Left.CompareTo(b.Left));
            }
        }
        bool channelPage;
        void ChannelIcons(){
            // A channel tile has a small bright icon over a label. Discover row
            // offsets independently: grouped rows start after the section title.
            int start=D(210),pitch=D(120),h=D(22);
            var found=new List<List<Rectangle>>();
            List<Rectangle> best=null;int until=0;
            for(int y=D(64);y<height-D(51);y++){
                if(best!=null&&y>until){found.Add(best);best=null;y+=D(55);continue;}
                var line=new List<Rectangle>();
                int left=-1,last=-1;
                for(int i=start;i<=width;i++){
                    bool ink=false;
                    if(i<width)for(int j=y;j<y+h;j+=3)if(G(i,j)>110){ink=true;break;}
                    if(ink){if(left<0)left=i;last=i;}
                    if(left<0||(i-last<D(6)&&i<width))continue;
                    int mid=(left+last)/2,w=last-left+1;
                    left=-1;
                    if(w<D(12)||w>D(26)||mid<D(254)||mid+pitch/2>width)continue;
                    int above=0,label=0,head=0;
                    for(int u=mid-D(19);u<=mid+D(19);u++){
                        if(G(u,y-D(6))>90)above++;if(G(u,y+D(7))>95)head++;
                        for(int j=y+D(31);j<y+D(47);j+=2)if(G(u,j)>105)label++;
                    }
                    if(head==0||above>1||label<9)continue;
                    if(line.Count>0&&Math.Abs((mid-line.Last().Left-D(50)+pitch/2)%pitch-pitch/2)>D(6))continue;
                    line.Add(new Rectangle(mid-D(50),y-D(6),D(100),D(57)));
                }
                if(line.Count<2)continue;
                if(best==null){best=line;until=y+D(10);}
                if(line.Count>=best.Count)best=line;
                if(y<until)continue;
                found.Add(best);best=null;y+=D(60);
            }
            if(best!=null)found.Add(best);
            if(found.Count>=2&&found.Any(r=>r.Count>=3)){channelPage=true;rows.AddRange(found);}
        }
        void PlayerRows(){
            // Infer the list inset from the panel/background boundary.
            int x=width-D(326),right=width-D(24);
            if(x<width/2-D(40))return;
            int floor=D(56),h=D(27);
            for(int y=floor;y<height-h;y++){
                if(y+h+2>=height)break;
                int bg=G(x-D(5),y);
                if(bg<47||bg>65)continue;
                var tabs=new List<Rectangle>();
                for(int i=x;i<right;){
                    int v=G(i,y);
                    if(v<bg+10||v>bg+30||Math.Abs(G(i,y+h-1)-v)>5){i++;continue;}
                    int a=i++;
                    while(i<right&&Math.Abs(G(i,y)-v)<5&&Math.Abs(G(i,y+h-1)-v)<5)i++;
                    if(i-a<D(16)||i-a>D(95))continue;
                    int mid=(a+i)/2;
                    if(Math.Abs(G(mid,y-3)-bg)>5||Math.Abs(G(mid,y+h+2)-bg)>5)continue;
                    int l=Math.Max(x,a-h/2),r=Math.Min(right,i+h/2);
                    if(tabs.Count>0)l=Math.Max(l,tabs.Last().Right+1);
                    if(r>l)tabs.Add(new Rectangle(l,y,r-l,h));
                }
                if(tabs.Count<2)continue;
                int tail=tabs.Last().Right;
                if(right-tail>D(46)&&right-tail<D(100)&&Enumerable.Range(tail,right-tail).Count(i=>G(i,y+h/2)>110)>4)
                    tabs.Add(new Rectangle(tail+D(5),y,right-tail-D(5),h));
                rows.Add(tabs);floor=y+h+D(6);y=floor-1;
            }
            ranges=false;
            if(rows.Count>0){
                // The expanded panel has three evenly spaced text columns.
                int firstRow=rows.Count,topInk=-1;
                for(int y=floor;y<Math.Min(height,floor+D(230));y++){
                    int colored=0,ink=0;
                    for(int i=x;i<right-D(6);i+=2){
                        int v=G(i,y);
                        if(v>=28&&v<=38)colored++;
                        if(v>100)ink++;
                    }
                    if(colored>(right-x)/4&&ink>=4){if(topInk<0)topInk=y;continue;}
                    if(topInk<0)continue;
                    int cy=(topInk+y)/2,span=y-topInk;topInk=-1;
                    if(span<D(6)||span>D(19)||cy<floor+D(8))continue;
                    var choices=new List<Rectangle>();
                    int pitch=(right-x)/3;
                    for(int c=0;c<3;c++){
                        int l=x+c*pitch,n=0;
                        for(int j=cy-D(4);j<=cy+D(4);j++)
                            for(int i=l+D(10);i<l+pitch-D(10);i+=2)
                                if(G(i,j)>100)n++;
                        if(n>D(12))choices.Add(new Rectangle(l+2,cy-D(15),pitch-4,D(30)));
                    }
                    if(choices.Count>0)rows.Add(choices);
                }
                if(rows.Count>=firstRow+2){ranges=true;return;}
                if(rows.Count>firstRow)rows.RemoveRange(firstRow,rows.Count-firstRow);
            }
            int top=-1,quiet=0;
            for(int y=floor;y<=height;y++){
                int n=0;
                if(y<height){
                    int bg=G(x-D(4),y);
                    if(bg>=45&&bg<=65)
                        for(int i=x+D(4);i<x+D(120);i+=3)
                            if(diff(i,y,x-D(4)-i,0)>9)n++;
                }
                if(n>15){if(top<0)top=y;quiet=0;continue;}
                if(++quiet<3&&y<height)continue;
                int end=y-quiet+1;
                if(top>=0&&end-top>=D(29)&&end-top<D(85)){
                    // Drama grids and thumbnail lists share the same panel. Require
                    // repeated square tiles separated by panel-coloured gutters.
                    var cells=new List<Rectangle>();
                    int pad=D(5),gap=D(8),span=(right-x+gap)/5;
                    for(int c=0;c<5;c++){
                        int left=x+(right-x+gap)*c/5,w=span-gap;
                        int probe=top+pad;
                        if(diff(left+pad,probe,x-D(4)-left-pad,0)<10
                            ||diff(left+w-pad,probe,x-D(4)-left-w+pad,0)<10
                            ||diff(left-gap/2,probe,x-D(4)-left+gap/2,0)>5)break;
                        cells.Add(new Rectangle(left,top,w,end-top));
                    }
                    bool prior=rows.Count>0&&rows.Last().Count==5&&rows.Last()[0].Width==span-gap;
                    if(cells.Count>=3||(prior&&cells.Count>0))rows.Add(cells);
                    else rows.Add(new List<Rectangle>{new Rectangle(x,top,right-x,end-top)});
                }
                top=-1;
            }
        }
        // Keep only a coarse cover signature in memory. History can reorder
        // after playback, so a row/column alone is not a reliable bookmark.
        readonly Dictionary<Rectangle,int[]> covers=new Dictionary<Rectangle,int[]>();
        void SampleCovers(){
            covers.Clear();
            if(player||grid)return;
            foreach(var line in rows)foreach(var r in line){
                if(r.Width<D(80)||r.Height<D(55)||r.Left<0||r.Top<0||r.Right>width||r.Bottom>height)continue;
                var a=new int[48];
                for(int i=0;i<a.Length;i++){
                    int x=r.Left+r.Width*(2*(i%8)+1)/16,y=r.Top+r.Height*(2*(i/8)+1)/12;
                    a[i]=(G(x-2,y)+G(x+2,y)+G(x,y-2)+G(x,y+2))/4;
                }
                covers[r]=a;
            }
        }
        bool watching,away;
        int[] cover;
        void Remember(){
            covers.TryGetValue(Selected(),out cover);
            watching=true;
        }
        bool Resume(){
            watching=false;away=false;
            idle.Restart();
            if(!RefreshLayout()||row<0)return false;
            if(cover!=null){
                int best=48*22;
                foreach(var item in covers){
                    int score=0;
                    for(int i=0;i<48;i++)score+=Math.Abs(item.Value[i]-cover[i]);
                    if(score>=best)continue;
                    best=score;
                    row=rows.FindIndex(line=>line.Contains(item.Key));
                    col=rows[row].IndexOf(item.Key);
                }
            }
            cover=null;Mark();return true;
        }
        bool Scan(){
            bounds=Window();width=bounds.Width;height=bounds.Height;
            scale=Math.Max(96,Math.Min(288,(int)GetDpiForWindow(target)));
            rows.Clear();side.Clear();
            if(width<D(620)||height<D(340)||(long)width*height>20000000)return false;
            using(var b=new Bitmap(width,height)){
                using(var g=Graphics.FromImage(b)){
                    var dc=g.GetHdc();try{if(!PrintWindow(target,dc,2))return false;}finally{g.ReleaseHdc(dc);}
                }
                var bits=b.LockBits(new Rectangle(0,0,width,height),System.Drawing.Imaging.ImageLockMode.ReadOnly,b.PixelFormat);
                try{int size=checked(bits.Stride*height);
                    data=scratch!=null&&scratch.Length==size?scratch:new byte[size];
                    scratch=null;Marshal.Copy(bits.Scan0,data,0,data.Length);}finally{b.UnlockBits(bits);}
            }
            try{channelPage=false;playlist=false;SampleRows();weekdays.Clear();categories.Clear();more.Clear();if(player)PlayerRows();else if(grid)GridRows();else{clockButton=FindHistory();Rail();Results();Cards();if(!searchLayout){FeedRows();Categories();Playlist();}CompleteRows();if(!searchLayout)WeekRows();if(rows.Count==0&&side.Count>0)ChannelIcons();}SampleCovers();}finally{
                if(data.Length<=24*1024*1024){Array.Clear(data,0,data.Length);scratch=data;}
                data=null;
            }
            return side.Count>0||rows.Count>0;
        }
        protected override bool ShowWithoutActivation{get{return true;}}
        protected override CreateParams CreateParams{get{var p=base.CreateParams;p.ExStyle|=0x080000A8;return p;}}
        TencentNav(IntPtr h){target=h;FormBorderStyle=FormBorderStyle.None;ShowInTaskbar=false;TopMost=true;StartPosition=FormStartPosition.Manual;AutoScaleMode=AutoScaleMode.None;BackColor=Color.FromArgb(40,159,255);}
        public static int Run(IntPtr h,bool test){
            int pid;GetWindowThreadProcessId(h,out pid);
            using(var p=Process.GetProcessById(pid))if(!p.ProcessName.Equals("QQLive",StringComparison.OrdinalIgnoreCase))return 16;
            if(A.FromHandle(h).Current.ClassName!="EVO_WidgetWin_0")return 16;
            using(var f=new TencentNav(h)){
                f.player=GetWindow(h,4)==IntPtr.Zero;
                try{
                    if(f.player&&!test){
                        // Wait for the renderer to hand off focus and the sidebar to reflow.
                        var wait=Stopwatch.StartNew();
                        int stable=0;
                        Rectangle previous=Rectangle.Empty;
                        while(wait.ElapsedMilliseconds<1900){
                            var fg=GetForegroundWindow();
                            if(fg!=h&&GetWindow(fg,4)!=h)return 16;
                            var rect=f.Window();
                            var monitor=Screen.FromHandle(h).Bounds;
                            if(fg==h&&rect==previous&&!(rect.Width>=monitor.Width-2&&rect.Height>=monitor.Height-2)){
                                if(++stable>=2&&f.Scan())break;
                            }else stable=0;
                            previous=rect;
                            System.Threading.Thread.Sleep(65);
                        }
                        if(f.rows.Count==0||GetForegroundWindow()!=h)return 16;
                    }else if(!f.Scan()){if(test)Console.WriteLine("empty "+f.bounds+" "+f.scale+" "+f.player);return 16;}}catch(Exception e){if(test)Console.WriteLine(e);throw;}
                if(test){
                    Console.WriteLine("history="+f.clockButton+" rail="+f.side.Count+" current="+f.index+" more="+f.more.Count);
                    foreach(var b in f.more)Console.WriteLine(b);
                    foreach(var r in f.rows)Console.WriteLine(r.Count+" "+r[0]+" .. "+r.Last());
                    if(Environment.GetEnvironmentVariable("MI_QQ_GRID_CHECK")=="1"){f.grid=true;f.Scan();foreach(var r in f.rows)Console.WriteLine("grid "+r.Count+" "+r[0]);}
                    return 0;
                }
                f.Listen();return 0;
            }
        }
        readonly Stopwatch age=Stopwatch.StartNew();
        readonly Stopwatch idle=Stopwatch.StartNew();
        bool dirty;
        bool initialized;
        Rectangle Selected(){
            if(header)return clockButton;
            if(row<0)return side.Count>index?side[index]:Rectangle.Empty;
            if(row>=rows.Count||col>=rows[row].Count)return Rectangle.Empty;
            return rows[row][col];
        }
        [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h, IntPtr after,int x,int y,int w,int size,uint flags);
        void Mark(){
            var r=Frame();if(r.IsEmpty){Hide();return;}
            r.Offset(bounds.Location);r.Inflate(3,3);
            bool resize=Size!=r.Size||Region==null;
            if(resize){
                Bounds=r;
                var area=new Region(ClientRectangle);
                int border=Math.Max(3,D(3));
                area.Exclude(new Rectangle(border,border,Width-2*border,Height-2*border));
                var old=Region;Region=area;if(old!=null)old.Dispose();
            }
            if(!Visible)Show();
            SetWindowPos(Handle,new IntPtr(-1),r.X,r.Y,r.Width,r.Height,0x50);
            if(resize)Refresh();
        }
        bool RefreshLayout(){
            if(!Scan()){row=-1;col=0;return false;}
            age.Restart();dirty=false;
            row=Math.Min(row,rows.Count-1);
            if(side.Count==0&&row<0)row=0;
            if(row>=0)col=Math.Min(col,rows[row].Count-1);
            return true;
        }
        bool ClickItem(){
            var r=Selected();
            if(r.IsEmpty||GetForegroundWindow()!=target||Window()!=bounds||Control.MouseButtons!=MouseButtons.None||Control.ModifierKeys!=Keys.None)return false;
            var p=new Point(bounds.Left+r.Left+r.Width/2,bounds.Top+r.Top+r.Height/2);
            if(GetAncestor(WindowFromPoint(p),2)!=target)return false;
            var old=Cursor.Position;
            try{
                Cursor.Position=p;System.Threading.Thread.Sleep(header?45:28);
                if(GetForegroundWindow()!=target||Window()!=bounds||Cursor.Position!=p||GetAncestor(WindowFromPoint(p),2)!=target)return false;
                mouse_event(6,0,0,0,UIntPtr.Zero);if(header)System.Threading.Thread.Sleep(90);
            }finally{if(Cursor.Position==p)Cursor.Position=old;}
            dirty=true;age.Restart();return true;
        }
        long scrollFinished,heldStart,railDue;
        bool Accept(int key,long stamp){
            if(key<10){heldStart=stamp;railDue=0;return true;}
            if(Stopwatch.GetTimestamp()-stamp>Stopwatch.Frequency/12)return false;
            if(row>=0)return true;
            if(stamp+Stopwatch.Frequency/200<railDue)return false;
            long step=Stopwatch.Frequency*((stamp-heldStart)*1000/Stopwatch.Frequency<720?100:75)/1000;
            railDue=(railDue==0||stamp-railDue>step?stamp:railDue)+step;
            return true;
        }
        void MoveRow(int next){
            var prev=Selected();
            bool week=Week(),episode=Episodes(),whole=episode&&!insideRow;
            row=next;
            if(week||Week()){
                int center=prev.Left+prev.Width/2;
                col=Enumerable.Range(0,rows[row].Count).OrderBy(i=>Math.Abs(rows[row][i].Left+rows[row][i].Width/2-center)).First();
                insideRow=Week()||col!=0;
            }else if(!grid&&episode!=Episodes()){
                int x=prev.Left+prev.Width/2;
                col=whole||Episodes()?0:Enumerable.Range(0,rows[row].Count)
                    .OrderBy(i=>Math.Abs(rows[row][i].Left+rows[row][i].Width/2-x)).First();
                insideRow=col!=0;
            }else col=Math.Min(col,rows[row].Count-1);
        }

        bool ScrollRows(int direction){
            if(grid||rows.Count==0||Window()!=bounds||GetForegroundWindow()!=target||Control.MouseButtons!=MouseButtons.None||Control.ModifierKeys!=Keys.None)return false;
            var rect=Selected();
            if(rect.IsEmpty)return false;
            var before=stripes;
            var at=new Point(bounds.Left+rect.Left+rect.Width/2,bounds.Top+rect.Top+rect.Height/2);
            if(GetAncestor(WindowFromPoint(at),2)!=target)return false;
            var old=Cursor.Position;
            try{
                Cursor.Position=at;
                if(Cursor.Position!=at||GetForegroundWindow()!=target||GetAncestor(WindowFromPoint(at),2)!=target)return false;
                int ticks=rect.Width<D(270)?2:3;
                for(int i=0;i<ticks;i++){
                    if(Cursor.Position!=at||GetForegroundWindow()!=target||GetAncestor(WindowFromPoint(at),2)!=target)break;
                    mouse_event(2048,0,0,unchecked((uint)(direction*120)),UIntPtr.Zero);
                    if(i+1<ticks)System.Threading.Thread.Sleep(12);
                }
            }finally{if(Cursor.Position==at)Cursor.Position=old;}
            System.Threading.Thread.Sleep(155);
            if(GetForegroundWindow()!=target||!RefreshLayout()||rows.Count==0)return false;

            scrollFinished=Stopwatch.GetTimestamp();
            int delta=Displacement(before,direction);
            if(direction>0&&delta==0&&!player&&!playlist&&!clockButton.IsEmpty){header=true;return true;}
            int edge=direction<0?rect.Bottom+delta:rect.Top+delta;
            // Choose the adjacent row, even if several rows entered the viewport.
            int next=direction<0?rows.FindIndex(line=>line[0].Top>=edge-5)
                                :rows.FindLastIndex(line=>line[0].Bottom<=edge+5);
            if(next<0)next=direction<0?rows.Count-1:0;
            row=next;
            col=Math.Min(col,rows[row].Count-1);
            return true;
        }
        void Key(int k){
            if(GetForegroundWindow()!=target){Close();return;}
            if(watching&&!Resume()){Close();return;}
            long idleGap=idle.ElapsedMilliseconds;idle.Restart();
            if(header){
                if(!Visible){if(RefreshLayout()&&!clockButton.IsEmpty)Mark();else Close();return;}
                if(k==4&&Visible){
                    var prior=clockButton;
                    if(!RefreshLayout()||!clockButton.Contains(prior.Left+prior.Width/2,prior.Top+prior.Height/2)){Close();return;}
                    if(!ClickItem())return;
                    Hide();System.Threading.Thread.Sleep(580);
                    if(GetForegroundWindow()!=target||!RefreshLayout()){Close();return;}
                    row=rows.FindIndex(t=>t[0].Height>D(65));col=0;insideRow=false;
                }else if(k==1){row=rows.Count>0?0:-1;col=0;insideRow=false;}
                else if(k==2||k==7){row=-1;index=0;}
                else return;
                header=false;Mark();return;
            }
            if(k==7){
                if(grid){ExitGrid();Mark();}
                else if(row>=0&&insideRow){insideRow=false;Mark();}
                else if(row>=0&&side.Count>0){lastRow=row;row=-1;Mark();}
                else Close();
                return;
            }
            if(player&&k==8){Mark();return;}
            if(k<0||k>4)return;
            if(k==4&&!Visible){Mark();return;}
            if(Window()!=bounds||(k!=4&&idleGap>600&&age.ElapsedMilliseconds>2000)||(dirty&&k==3)){
                if(dirty&&age.ElapsedMilliseconds<280)System.Threading.Thread.Sleep((int)(280-age.ElapsedMilliseconds));
                if(!RefreshLayout()){Close();return;}
            }
            if(k==4){
                if(Episodes()&&!insideRow){insideRow=true;Mark();return;}
                if(row<0 && Visible){
                    var r=Selected();int want=index;
                    if(!RefreshLayout()){Close();return;}
                    lastRow=0;
                    if(row<0 && want==index && Selected().Contains(r.Left+r.Width/2,r.Top+r.Height/2)){
                        ClickItem();
                    }
                    Mark();return;
                }
                if(row>=0&&Visible){
                    var old=Selected();
                    if(RefreshLayout()&&row>=0&&Selected().Contains(old.Left+old.Width/2,old.Top+old.Height/2)
                        && Math.Abs(Selected().Width-old.Width)<old.Width/4){
                        if(more.Contains(Selected())){HoverMore(Selected());Mark();}
                        else if(player||playlist){
                            if(ClickItem()){
                                if(playlist&&!player){Remember();Hide();AwaitPlayer();if(GetForegroundWindow()!=target)return;watching=false;}
                                System.Threading.Thread.Sleep(280);
                                bool wasRange=ranges;
                                if(GetForegroundWindow()==target&&RefreshLayout()){
                                    if(ranges&&!wasRange&&rows.Count>1){row=1;col=0;}
                                    if(wasRange&&!ranges){row=0;col=0;}
                                    Mark();
                                }else Close();
                            }
                        }else if(ClickItem()){
                            if(Week()){dirty=false;age.Restart();Mark();return;}
                            if(channelPage){Close();return;}
                            Remember();Hide();if(!Episodes())AwaitPlayer();
                        }
                    }else Mark();
                }
                return;
            }
            if(row<0){
                if(k==3){
                    if(rows.Count==0 && GetForegroundWindow()==target){
                        System.Threading.Thread.Sleep(150);
                        if(!RefreshLayout()){Close();return;}
                    }
                    if(rows.Count>0){
                        row=Math.Min(lastRow,rows.Count-1);
                        var line=rows[row];
                        // Skip the extra-wide membership offer on entry.
                        col=categories.Contains(line[0])&&line[0].Width>line[1].Width*1.6?1:0;
                        insideRow=false;
                    }
                }
                else if(k==0&&index==0&&!clockButton.IsEmpty){header=true;}
                else if(k<2){index=Math.Max(0,Math.Min(side.Count-1,index+(k==0?-1:1)));}
            }else{
                if(k==2&&!grid&&!Week()&&(!insideRow||col==0)&&side.Count>0){lastRow=row;row=-1;insideRow=false;}
                else if(k==3&&Episodes()&&!insideRow){insideRow=true;}
                else if(k>=2){
                    col=Math.Max(0,Math.Min(rows[row].Count-1,col+(k==2?-1:1)));
                    insideRow=grid||col!=0||Episodes();
                }
                else {
                    int next=row+(k==0?-1:1);
                    if(next>=0&&next<rows.Count){
                        MoveRow(next);
                    }else if(!grid)ScrollRows(k==0?1:-1);
                }
            }
            Mark();
        }
        void Listen(){
            if(GetForegroundWindow()!=target)return;

            if(side.Count==0)row=0;
            FormClosed+=(s,e)=>{if(grid&&Cursor.Position==hoverPoint)Cursor.Position=hoverOrigin;};
            var handle=Handle;
            var reader=new System.Threading.Thread(()=>{
                try{
                    string line;
                    while((line=Console.ReadLine())!=null){
                        int key;if(!int.TryParse(line,out key))continue;
                        int cmd=key>=10?key-10:key;
                        long stamp=Stopwatch.GetTimestamp();
                        BeginInvoke(new Action(()=>{try{
                            if((key>=10&&stamp<scrollFinished)||!Accept(key,stamp))return;
                            if(cmd==4||Stopwatch.GetTimestamp()-stamp<Stopwatch.Frequency/4)Key(cmd);
                        }catch{Close();}}));
                    }
                    BeginInvoke(new Action(Close));
                }catch{}
            });
            reader.IsBackground=true;
            using(var timer=new Timer{Interval=150}){
                timer.Tick+=(s,e)=>{
                    try{
                        if(idle.ElapsedMilliseconds>1800)scratch=null;
                        if(watching){
                            if(GetForegroundWindow()!=target){away=true;return;}
                            if(away){away=false;if(!Resume())Close();return;}
                            if(age.ElapsedMilliseconds<2200)return;
                            watching=false;
                        }
                        if(GetForegroundWindow()!=target||(!player&&idle.ElapsedMilliseconds>18000)){Close();return;}
                        if(grid && Cursor.Position!=hoverPoint){Close();return;}
                        if(Window()!=bounds){if(grid)Close();else if(RefreshLayout())Mark();else Close();}
                        if(!player&&idle.ElapsedMilliseconds>5500)Hide();
                    }catch{Close();}
                };
                FormClosed+=(s,e)=>Application.ExitThread();
                timer.Start();reader.Start();Application.Run();
            }
        }
    }
}
