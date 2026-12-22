use super::*;
use std::process::{Child,ChildStdin,Command,Stdio};
use std::os::windows::process::CommandExt;
use std::io::Write;
pub const OPEN:usize=0x3002;
pub const WATCH:usize=68;
pub struct Desk {child:Child,input:ChildStdin,window:usize,actions:Vec<usize>,started:Instant}
impl Drop for Desk{
    fn drop(&mut self){let _=self.child.kill();let _=self.child.wait();}
}
impl App{
    pub(super) unsafe fn launch_desk(&mut self,h:HWND){
        if self.desk.is_some()||self.author_busy||self.paused||self.test||self.pointer.active||!self.direct||self.guard.is_some()||h.is_null(){return}
        let mut labels=vec!["元素导航".to_string(),"鼠标模式".into(),"任务视图".into(),"上一场景".into(),"播放 / 暂停".into(),"下一场景".into()];
        let mut actions=Vec::new();
        for slot in 0..3{
            let id=self.prefs.tiles[slot];
            if let Some(flow)=self.c.flows.get(&id).filter(|f|f.name==self.prefs.tile_names[slot]){
                labels.push(flow.name.clone());actions.push(id);
            }else{
                labels.push(["音量 −","静音","音量 ＋"][slot].into());actions.push([7,8,6][slot]);
            }
        }
        if let Ok(mut child)=Command::new(self.path.with_file_name("MiVoice.exe")).arg("--desk").arg((h as usize).to_string()).args(labels).creation_flags(0x08000000).stdin(Stdio::piped()).spawn(){
            let input=child.stdin.take().unwrap();
            self.desk=Some(Desk{input,child,window:h as usize,actions,started:Instant::now()});
            self.g=Default::default();
            SetTimer(self.h,WATCH,60,None);
        }
    }
    pub(super) unsafe fn desk_key(&mut self,code:u16,down:bool){
        if let Some(d)=self.desk.as_mut(){
            if down{
                if let Some(k)=self.c.codes.iter().position(|v|*v==code){
                    if d.input.write_all(&[k as u8]).is_err(){self.desk.take();}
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
                    1=>self.pointer_mode(true),
                    2=>{send(flows::HOME);},
                    x @ (3|5)=>{self.c.cycle(x==5);self.temporary_scene=Some(self.ctx.window);self.blocked=false;self.refresh();self.operation_notice(&self.c.scenes[self.c.selected].name);},
                    4=>{send(15);},
                    n @ 6..=8=>{let a=actions[n as usize-6];if a>=flows::BASE{self.run_flow(a,fg);}else{send(a);}},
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
