use super::*;
use std::process::{Child,ChildStdin,Command,Stdio};
use std::os::windows::process::CommandExt;
use std::io::Write;
pub const OPEN:usize=0x3002;
pub const WATCH:usize=68;
pub const FAILED:u32=WM_APP+107;
pub struct Desk {child:Child,input:ChildStdin,window:usize,actions:Vec<center::Tile>,started:Instant}
impl Drop for Desk{
    fn drop(&mut self){let _=self.child.kill();let _=self.child.wait();}
}
impl App{
    pub(super) unsafe fn launch_desk(&mut self,h:HWND){
        if self.desk.is_some()||self.author_busy||self.paused||self.test||self.pointer.active||!self.direct||self.guard.is_some()||h.is_null(){return}
        let actions=center::pages(&self.c,&self.prefs);
        let labels=actions.iter().take(9).map(|t|t.name.clone());
        let mask=actions.iter().take(9).enumerate().filter(|(_,t)|t.id==center::NAV).fold(0usize,|m,(i,_)|m|(1<<i));
        if let Ok(mut child)=Command::new(self.path.with_file_name("MiVoice.exe")).arg("--desk-grid").arg((h as usize).to_string()).arg(mask.to_string()).args(labels)
            .env("MI_DESK_GRID",serde_json::to_string(&actions.iter().map(|a|serde_json::json!({"id":a.id,"name":a.name})).collect::<Vec<_>>()).unwrap_or_default())
            .env("MI_DESK_APPS",serde_json::to_string(&self.prefs.launchers).unwrap_or_default())
            .env("MI_DESK_BROWSER",if matches!(self.ctx.exe.as_str(),"chrome.exe"|"msedge.exe"|"firefox.exe"|"brave.exe"|"vivaldi.exe"|"opera.exe"){"1"}else{"0"}).env("MI_DESK_MODE",if self.c.uniform{"全局"}else if self.c.auto{"智能"}else{"固定"}).creation_flags(0x08000000).stdin(Stdio::piped()).spawn(){
            let input=child.stdin.take().unwrap();
            self.desk=Some(Desk{input,child,window:h as usize,actions,started:Instant::now()});
            self.g=Default::default();
            SetTimer(self.h,WATCH,60,None);
        }
    }
    pub(super) unsafe fn desk_key(&mut self,code:u16,down:bool){
        if let Some(d)=self.desk.as_mut(){
            if let Some(k)=self.c.codes.iter().position(|v|*v==code){
                if down || k<4{
                    if d.input.write_all(&[k as u8 | if down{0}else{128}]).is_err(){self.desk.take();}
                }
            }
        }
    }
    pub(super) unsafe fn desk_watch(&mut self){
        let fg=GetForegroundWindow();
        if let Some(d)=self.desk.as_mut(){
            if self.direct&&!self.paused&&!self.test&&self.guard.is_none()&&fg as usize==d.window&&d.started.elapsed().as_secs()<50{
                let Ok(Some(status))=d.child.try_wait() else{return};
                let actions=d.actions.clone();
                self.desk.take();
                match status.code().unwrap_or(0){
                    n @ (30..=38|120..=164)=>{
                        let tile=&actions[if n>=120{n as usize-120}else{n as usize-30}];
                        match tile.id {
                            26=>self.pointer_mode(true),
                            x @ (18|19)=>{
                                if self.c.uniform {self.operation_notice("全局模式 · 请先切换模式");KillTimer(self.h,WATCH);return;} else if self.c.auto {
                                    self.c.cycle(x==18);
                                    self.temporary_scene=Some(self.ctx.window);
                                    self.scene_top=scene_top(self.scene_top,self.c.scenes.len(),self.c.selected);
                                    self.blocked=false;
                                    self.refresh();
                                } else {
                                    let mut fixed=self.c.clone();
                                    fixed.cycle(x==18);
                                    self.commit(fixed);
                                }
                                self.scene_notice();
                            }
                            center::APP=>self.launch_app_tile(tile.path.clone(),fg),
                            a if a>=flows::BASE=>self.run_flow(a,fg),
                            center::NAV=>{},
                            a=>{if !send(a){self.operation_notice("操作未完成")}},
                        }
                    }
                    n @ 60..=62=>{
                        self.cmd([35,461,462][(n-60) as usize],0);
                        self.sync();
                        self.scene_notice();
                    }
                    68=>self.cmd(21,0),
                    n @ 80..=88=>{
                        let mut cmd=Command::new(self.path.with_file_name("MiVoice.exe"));
                        cmd.arg("--desk-open").arg((fg as usize).to_string()).arg((n-80).to_string())
                            .env("MI_DESK_APPS",serde_json::to_string(&self.prefs.launchers).unwrap_or_default())
                            .creation_flags(0x08000000);
                        if let Ok(mut child)=cmd.spawn(){
                            AllowSetForegroundWindow(child.id());
                            let owner=self.h as usize;
                            std::thread::spawn(move||{
                                if !matches!(child.wait().ok().and_then(|s|s.code()),Some(0|2)){
                                    PostMessageW(owner as _,FAILED,0,0);
                                }
                            });
                        }else{self.operation_notice("无法启动应用");}
                    }
                    n @ 90..=98=>{
                        let a=[7,8,6,16,15,17,4,25,5][(n-90) as usize];
                        if matches!(a,4|5|25) {self.act(a,4);}else if !send(a){self.operation_notice("操作未完成")}
                    }
                    64=>self.pointer_mode(true),
                    n @ (50..=58|63|65..=67|70..=78)=>{
                        let keys:&[u16]=match n{
                            50=>&[91,65],51=>&[91,17,86],52=>&[91,78],
                            53=>&[91,16,83],54=>&[91,86],55=>&[91,75],
                            56=>&[17,16,27],57=>&[91,73],58=>&[91,80],
                            63=>&[91,68],65=>&[18,9],66=>&[91,83],67=>&[91,69],
                            70=>&[17,16,9],71=>&[17,84],72=>&[17,9],
                            73=>&[17,70],74=>&[17,16,84],75=>&[17,76],
                            76=>&[17,189],77=>&[17,48],78=>&[17,187],_=>unreachable!(),
                        };
                        if !send_keys(keys,fg){self.operation_notice("操作未完成")}
                    }
                    41=>self.operation_notice("已插入指令 · 未发送"),
                    42=>self.operation_notice("请确认原对话、输入框及选中文字"),

                    20|21=>self.operation_notice("控件不可用 · 可切换鼠标模式"),
                    _=>{}
                }
            }
        }
        self.desk.take();KillTimer(self.h,WATCH);
    }
    pub(super) unsafe fn snap_once(&self){
        if !self.prefs.snap||self.pointer.dragging{return}
        let mut p:POINT=zeroed();if GetCursorPos(&mut p)==0{return}
        let h=GetForegroundWindow() as usize;let path=self.path.with_file_name("MiVoice.exe");
        std::thread::spawn(move||{
            std::thread::sleep(std::time::Duration::from_millis(120));
            let mut now:POINT=zeroed();
            if GetCursorPos(&mut now)==0||now.x!=p.x||now.y!=p.y||h!=GetForegroundWindow() as usize{return}
            let _=Command::new(path).arg("--desk-snap").arg(h.to_string()).arg(p.x.to_string()).arg(p.y.to_string()).creation_flags(0x08000000).status();
        });
    }
}
