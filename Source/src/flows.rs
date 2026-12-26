use super::*;
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::process::{Command,Stdio};
use std::sync::atomic::{AtomicBool,Ordering};
pub const DONE:u32=WM_APP+49;
pub const WAKE:usize=0x3000;
pub const HOME:usize=0x3001;
pub const BASE:usize=0x4000;
static EDITING:AtomicBool=AtomicBool::new(false);
pub fn editing()->bool{EDITING.load(Ordering::Acquire)}
#[derive(Clone,Debug,PartialEq,serde::Deserialize,serde::Serialize)]
pub struct Flow{pub name:String,pub steps:Vec<Step>}
#[derive(Clone,Debug,PartialEq,serde::Deserialize,serde::Serialize)]
pub struct Step{pub kind:String,pub value:String,pub app:String,#[serde(default)] disabled:bool}
impl Flow{
    pub fn valid(&self)->bool{
        !self.name.trim().is_empty() && self.name.chars().count()<=20 && !self.name.chars().any(char::is_control)
        && (1..=32).contains(&self.steps.len()) && self.steps.iter().all(|s|
        matches!(s.kind.as_str(),"app"|"file"|"folder"|"url"|"delay"|"keys"|"volume"|"wait"|"play"|"mouse"|"ready"|"text"|"if"|"unless"|"focus"|"click"|"quicker"|"point"|"rightPoint"|"ifTitle"|"unlessTitle"|"waitTitle")
        && s.value.len()<=8192&&s.app.len()<=4096&&!s.value.chars().chain(s.app.chars()).any(char::is_control))
    }
}
impl Config{
    pub fn mapped(&self,key:usize)->[usize;3]{
        std::array::from_fn(|j|self.resolve_slot(&self.scenes[self.selected],key,j))
    }
    pub fn label(&self,a:usize)->String{
        self.flows.get(&a).map(|f|f.name.clone()).unwrap_or_else(||action_name(a))
    }
    pub fn prune(&mut self){
        let mut used=std::collections::BTreeSet::new();
        for row in self.global.iter().chain(self.scenes.iter().flat_map(|s|s.keys.iter())){used.extend(row.iter().copied());}
        self.flows.retain(|k,_|used.contains(k));
    }
}
enum Running { Idle, Starting, Active(std::process::ChildStdin), Stopping }
static RUN:std::sync::Mutex<Running>=std::sync::Mutex::new(Running::Idle);
pub fn interrupt()->bool {
    let mut run=RUN.lock().unwrap();
    match &*run {
        Running::Idle=>false,
        Running::Active(input)=>{let _=input;*run=Running::Stopping;true},
        _=>{*run=Running::Stopping;true}
    }
}
static QUEUE:std::sync::Mutex<Vec<Reply>>=std::sync::Mutex::new(Vec::new());
type Edit=(usize,usize,usize,bool);
struct Reply{rules:bool,find:bool,center:Option<bool>,run:bool,edit:Option<Edit>,ok:bool,msg:String}
unsafe extern "system" fn find_codex(h:HWND,out:isize)->i32{
    use windows_sys::Win32::System::Threading::*;
    if IsWindowVisible(h)==0||GetWindowTextLengthW(h)==0||!GetWindow(h,GW_OWNER).is_null(){return 1}
    let mut pid=0;GetWindowThreadProcessId(h,&mut pid);
    let p=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,0,pid);
    if p.is_null(){return 1}
    let mut path=[0;1024];let mut n=1024;
    let ok=QueryFullProcessImageNameW(p,0,path.as_mut_ptr(),&mut n);CloseHandle(p);
    if ok!=0{
        let s=String::from_utf16_lossy(&path[..n as usize]).to_lowercase();
        if s.ends_with("\\codex.exe")||s.ends_with("\\chatgpt.exe")&&s.contains("\\openai.codex_"){
            *(out as *mut HWND)=h;return 0
        }
    }
    1
}
fn log_focus(msg:&str){
    use std::fs::OpenOptions;
    if std::env::var_os("MISCENES_FOCUS_TEST").is_some(){
        if let Ok(mut f)=OpenOptions::new().append(true).create(true).open(std::env::temp_dir().join("MiScenes-focus-test02.txt")){
            let _=writeln!(f,"{}",msg);
        }
    }
}
impl App{
    pub(super) unsafe fn mode_notice(&self,text:&str){
        if !self.prefs.quiet_mode { self.operation_notice(text); }
    }
    pub(super) unsafe fn scene_notice(&self){
        self.mode_notice(&format!("场景 · {}",self.c.scenes[self.c.selected].name));
    }
    pub(super) unsafe fn operation_notice(&self,text:&str){
        if !self.prefs.hide_osd{view::osd::notice(text);}
    }
    pub(super) unsafe fn recall(&mut self,talk:bool){
        let mut h:HWND=nil();
        EnumWindows(Some(find_codex),&mut h as *mut _ as isize);
        log_focus(&format!("request foreground={:?} codex={:?} talk={}",GetForegroundWindow(),h,talk));
        if h.is_null(){self.text(18,"请先打开 Codex 窗口");self.operation_notice("请先打开 Codex");return}
        let from=GetForegroundWindow() as usize;
        if IsIconic(h)!=0{ShowWindowAsync(h,SW_RESTORE);}
        if GetForegroundWindow()!=h && SetForegroundWindow(h)==0{
            // Explicit remote command, just like a task switch. Verify before UIA or audio.
            SwitchToThisWindow(h,1);
            log_focus("foreground declined");
        }
        self.recall_target=Some((h as usize,talk,Instant::now(),from,false));
        SetTimer(self.h,64,35,None);
    }
    pub(super) unsafe fn recall_tick(&mut self){
        let Some((target,talk,t,from,retried))=self.recall_target else{return};
        if t.elapsed().as_millis()<1400 && (GetForegroundWindow() as usize!=target||IsIconic(target as HWND)!=0){
            if !retried&&t.elapsed().as_millis()>100&&GetForegroundWindow() as usize==from{
                self.recall_target=Some((target,talk,t,from,true));
                self.flow_process(vec![target.to_string(),"--activate-window".into(),from.to_string()],String::new(),None);
            }
            return
        }
        KillTimer(self.h,64);self.recall_target=None;
        log_focus(&format!("result={:?} ms={}",GetForegroundWindow(),t.elapsed().as_millis()));
        if self.paused||self.test||self.pointer.active||self.guard.is_some()||self.learn.is_some()||editing(){return}
        if GetForegroundWindow() as usize!=target{self.operation_notice("未能切换到 Codex");return}
        self.sync();
        if self.ctx.window!=target||!matches!(self.ctx.exe.as_str(),"codex.exe"|"chatgpt.exe"){return}
        self.started_for=target;
        if talk{
            if self.pressed.contains(&self.c.codes[5]){self.act(28,5);}
        }else{
            self.home_session=target;
            self.flow_process(vec![target.to_string(),"--focus-editor".into()],String::new(),None);
        }
    }
    pub(super) fn mapped_keys(&self,k:usize)->[usize;3]{
        let mut keys=self.c.mapped(k);
        if self.direct&&k==8&&keys[2]==0&&!self.prefs.disable_desk{keys[2]=desktop::OPEN;}
        if self.direct&&k==6&&(self.prefs.home_task||self.prefs.home_codex)&&keys[0]==0{keys[0]=HOME;}
        if self.direct&&k==5&&(self.prefs.voice_codex||(self.home_session!=0&&self.home_session==self.ctx.window&&self.prefs.home_codex))&&self.c.global[5][2]==0{
            if matches!(self.ctx.exe.as_str(),"chatgpt.exe"|"codex.exe"){
                keys[2]=28;
                if self.c.scenes[self.c.selected].kind!=Some(9)&&self.c.global[5][0]==0{keys[0]=29;}
            }else{keys[2]=WAKE;}
        }
        for j in 0..3 {
            if self.c.scenes[self.c.selected].policy[k][j]!=0 {keys[j]=self.c.mapped(k)[j];}
        }
        keys
    }
    pub(super) fn effective(&self,k:usize)->[usize;3]{
        if self.guard.is_some(){return safe_keys(k)}
        let keys=self.mapped_keys(k);
        if k==8 && self.chat_available(k) {
            return [field::CHAT_TOGGLE,keys[1],keys[2]];
        }
        if self.c.auto&&self.blocked&&unsafe{GetForegroundWindow()}!=self.h{
            if self.direct && self.c.universal.enabled && self.c.global[k]==[0;3] {
                if let Some(a)=shell_hold(&self.ctx.exe,k){return a;}
            }
            let mut fallback=if self.direct&&matches!(k,8..=10){smart::direct_fallback(k)}else{[0;3]};
            for j in 0..3{
                if self.c.global[k][j]!=0 {fallback[j]=self.c.global[k][j];}
                else if matches!(keys[j],HOME|WAKE|26|desktop::OPEN){fallback[j]=keys[j];}
            }
            return fallback
        }
        keys
    }
    pub(super) unsafe fn edit_flow(&mut self,app:bool){
        let Some(p)=self.picker else{return};
        let k=self.key();let slot=p.slot;let i=self.c.selected;
        let id=if p.global{self.c.global[k][slot]}else{self.c.scenes[i].keys[k][slot]};
        let data=self.c.flows.get(&id).map(|f|serde_json::to_string(f).unwrap()).unwrap_or_default();
        let caption=format!("{} · {} · {}",if p.global{"全局"}else{&self.c.scenes[i].name},KEYS[k],["单击","双击","长按"][slot]);
        self.picker=None;self.g=Default::default();
        EDITING.store(true,Ordering::Release);
        EnableWindow(self.h,0);
        self.flow_process(vec!["--flow-edit".into(),if app{"app"}else{"sequence"}.into(),caption],data,Some((i,k,slot,p.global)));
    }
    pub(super) unsafe fn open_universal(&mut self){
        if editing(){return}
        EDITING.store(true,Ordering::Release);
        EnableWindow(self.h,0);
        self.g=Default::default();
        self.flow_process(vec!["--flow-rules".into()],serde_json::to_string(&self.c.universal).unwrap(),None);
    }
    pub(super) unsafe fn find_mappings(&mut self){
        if editing(){return}
        let data=mapping_index(&self.c,self.direct);
        EDITING.store(true,Ordering::Release);
        EnableWindow(self.h,0);
        self.flow_process(vec!["--flow-find".into()],data.to_string(),None);
    }
    pub(super) unsafe fn begin_center(&mut self,panel:bool,data:String){
        EDITING.store(true,Ordering::Release);
        EnableWindow(self.h,0);
        self.g=Default::default();
        self.flow_process(vec!["--center".into(),if panel{"panel"}else{"apps"}.into()],data,None)
    }
    pub(super) unsafe fn launch_app_tile(&self,path:String,h:HWND){
        let f=Flow{name:"启动应用".into(),steps:vec![Step{kind:"app".into(),value:path,app:String::new(),disabled:false}]};
        if f.valid(){self.flow_process(vec!["--flow-run".into(),(h as usize).to_string()],serde_json::to_string(&f).unwrap(),None);}
    }
    unsafe fn flow_process(&self,args:Vec<String>,data:String,edit:Option<Edit>){
        let path=self.path.with_file_name("MiVoice.exe");let window=self.h as usize;
        let running=args[0]=="--flow-run";
        let dark=view::dark_mode();
        if running {
            let mut state=RUN.lock().unwrap();
            if !matches!(*state,Running::Idle){return}
            *state=Running::Starting;
        }
        std::thread::spawn(move||{
            let r=(||->std::io::Result<_>{
                let mut cmd=Command::new(path);
                cmd.args(&args).env("MISCENES_DARK",if dark{"1"}else{"0"});
                if running {cmd.arg("--interruptible");}
                let mut p=cmd.creation_flags(0x08000000).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
                let _=AllowSetForegroundWindow(p.id());
                let mut input=p.stdin.take().unwrap();
                if running {
                    if matches!(*RUN.lock().unwrap(),Running::Stopping) {
                        drop(input);
                    } else {
                        writeln!(input,"{}",data)?;
                        let mut state=RUN.lock().unwrap();
                        if matches!(*state,Running::Starting){*state=Running::Active(input);}
                    }
                }else{input.write_all(data.as_bytes())?;drop(input);}
                p.wait_with_output()
            })();
            if running {*RUN.lock().unwrap()=Running::Idle;}
            let (ok,msg)=match r{Ok(o)=>(o.status.success(),String::from_utf8_lossy(&o.stdout).into_owned()),Err(e)=>(false,e.to_string())};
            QUEUE.lock().unwrap().push(Reply{rules:args[0]=="--flow-rules",find:args[0]=="--flow-find",center:(args[0]=="--center").then(||args[1]=="panel"),run:args[0]=="--flow-run",edit,ok,msg});
            PostMessageW(window as HWND,DONE,0,0);
        });
    }
    pub(super) unsafe fn flow_done(&mut self){
        let Some(Reply{rules,find,center,run,edit,ok,msg})=QUEUE.lock().unwrap().pop() else{return};
        if rules||find||edit.is_some()||center.is_some(){EnableWindow(self.h,1);SetForegroundWindow(self.h);EDITING.store(false,Ordering::Release);}
        if rules {
            if !ok {alert(self.h,"无法打开通用控制设置。");}
            else if !msg.trim().is_empty(){
                match serde_json::from_str::<universal::Rules>(&msg) {
                    Ok(value) if value.valid()=>{
                        let mut c=self.c.clone();c.universal=value;self.commit(c);
                    }
                    _=>alert(self.h,"排除规则无效，原设置已保留。")
                }
            }
            return
        }
        if find {
            if !ok { alert(self.h,"无法打开映射搜索"); }
            return;
        }
        if let Some(panel)=center{
            if !ok{alert(self.h,"无法打开设置窗口，请检查 MiVoice.exe")}
            else if let Err(e)=self.save_center(panel,&msg){alert(self.h,e)}
            return
        }
        if run&&!self.prefs.quiet_ops{self.operation_notice(if msg.contains("已取消"){"组合操作已中止"}else if ok{"操作已完成"}else{"操作失败，请检查映射"});}
        if !ok{self.text(18,if msg.is_empty(){"操作未完成，请检查目标窗口或稍后再试"}else{&msg});return}
        if let Some((i,k,j,global))=edit{
            if msg.is_empty(){return}
            let Ok(f)=serde_json::from_str::<Flow>(&msg) else{return};
            if !f.valid()||i>=self.c.scenes.len(){return}
            let mut c=self.c.clone();
            let id=(BASE..BASE+2048).find(|x|!c.flows.contains_key(x)).unwrap();
            c.flows.insert(id,f);
            if global{c.global[k][j]=id;}else{c.scenes[i].policy[k][j]=1;c.scenes[i].keys[k][j]=id;}
            self.commit(c);
        }
    }
    pub(super) unsafe fn run_flow(&self,id:usize,h:HWND){
        if let Some(f)=self.c.flows.get(&id){
            self.flow_process(vec!["--flow-run".into(),(h as usize).to_string()],serde_json::to_string(f).unwrap(),None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn global_preserves_local_and_copied_steps(){
        let mut c=Config::default();
        let original=c.scenes[0].keys[6];
        c.global[6][0]=BASE;
        assert!(!c.valid());
        c.flows.insert(BASE,Flow{name:"浏览器".into(),steps:vec![Step{kind:"url".into(),value:"https://example.org".into(),app:String::new(),disabled:false}]});
        assert!(c.valid());
        let mut c:Config=serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
        assert_eq!(c.mapped(6),[BASE,original[1],original[2]]);
        c.scenes[1].keys[1][1]=BASE;
        c.global[6][0]=0;c.prune();assert_eq!(c.mapped(6),original);assert_eq!(c.flows.len(),1);
        c.scenes[1].keys[1][1]=0;c.prune();assert!(c.flows.is_empty());
    }
    #[test]
    fn home_and_voice_gestures(){
        let mut g=Gesture::default();
        for (row,hold) in [([HOME,0,26],26),([8,0,WAKE],WAKE)]{
            assert_eq!(g.input(0,Some(true),row,false),None);
            assert_eq!(g.input(90,Some(false),row,false),Some(row[0]));
            assert_eq!(g.input(200,Some(true),row,false),None);
            assert_eq!(g.input(1200,None,row,false),Some(hold));
            assert_eq!(g.input(1250,Some(false),row,false),None);
        }
    }
    #[test]
    #[ignore]
    fn live_codex(){
        unsafe{
            let mut h:HWND=nil();EnumWindows(Some(find_codex),&mut h as *mut _ as isize);
            assert!(!h.is_null());println!("Codex window {}",h as usize);
        }
    }
}

#[test]
fn flow_compatibility(){
    let old=r#"{"name":"旧操作","steps":[{"kind":"delay","value":"300","app":""}]}"#;
    let mut f:Flow=serde_json::from_str(old).unwrap();
    assert!(!f.steps[0].disabled);
    f.steps[0].disabled=true;
    f.steps.push(Step{kind:"url".into(),value:"https://example.org".into(),app:"@previous".into(),disabled:false});
    assert_eq!(f,serde_json::from_slice(&serde_json::to_vec(&f).unwrap()).unwrap());
}

fn mapping_index(c:&Config,direct:bool)->serde_json::Value {
    let mut rows=Vec::new();
    for scene in &c.scenes {
        let power=direct&&scene.policy[11][0]==0 && (0..3).all(|j|c.resolve_slot(scene,11,j)==0);
        let effective=|i:usize,j:usize| if power&&i==11&&j==0 {8}
            else {c.resolve_slot(scene,i,j)};
        for (i,key) in KEYS.iter().enumerate(){
            for (j,gesture) in ["单击","双击","长按"].iter().enumerate(){
                let a=scene.keys[i][j];let g=if scene.policy[i][j]==0 {c.global[i][j]}else{0};
                let action=effective(i,j);
                if action==0 {continue}
                let mut note=if power&&i==11 {"默认".to_string()}else if g==0 {String::new()}else if a!=0&&a!=g {format!("冲突 · 覆盖 {}",c.label(a))}else{"全局".to_string()};
                let same:Vec<_>=KEYS.iter().enumerate().filter(|(n,_)|*n!=i&&effective(*n,j)==action).map(|(_,k)|*k).collect();
                if !same.is_empty(){note=format!("重复 · {} {}",same.join("、"),note);}
                rows.push([scene.name.clone(),key.to_string(),gesture.to_string(),c.label(action),note]);
            }
        }
    }
    serde_json::json!(rows)
}
#[test]
fn mapping_conflicts(){
    let mut c=Config::default();
    c.scenes[0].keys[0][0]=1;
    c.global[0][0]=2;
    let r=mapping_index(&c,true);
    assert_eq!(r[0][3],c.label(2));
    assert!(r[0][4].as_str().unwrap().contains("冲突"));
}

#[test]
fn detects_implicit_mute_and_keeps_hold_repeat(){
    let mut c=Config::default();
    c.scenes.truncate(1);
    c.scenes[0].keys=[[0;3];12];
    c.scenes[0].keys[5]=[8,0,0];
    c.scenes[0].keys[2]=[4,0,4];
    let r=mapping_index(&c,true);
    let count=|v:&serde_json::Value|v.as_array().unwrap().iter().filter(|row|row[4].as_str().unwrap().starts_with("重复")).count();
    assert_eq!(count(&r),2);
    c.global[5][0]=23;
    assert_eq!(count(&mapping_index(&c,true)),0);
}

#[test]
fn migration_snapshot(){
    let Some(dir)=std::env::var_os("MISCENES_MIGRATION_FIXTURE") else {return};
    let path=std::path::PathBuf::from(dir);
    let mut c:Config=serde_json::from_slice(&fs::read(path.join("before.json")).unwrap()).unwrap();
    let original=c.clone();
    c.distinct_defaults();
    assert!(c.valid());
    assert_eq!(c.global,original.global);
    assert_eq!(c.codes,original.codes);
    assert_eq!(c.selected,original.selected);
    assert_eq!(c.auto,original.auto);
    for (a,b) in c.scenes.iter().zip(&original.scenes){
        assert_eq!(a.apps,b.apps);
        if a.kind==Some(9)||a.kind.is_none(){assert_eq!(a,b);}
    }
    fs::write(path.join("after.json"),serde_json::to_vec_pretty(&c).unwrap()).unwrap();
    fs::write(path.join("rows.json"),serde_json::to_vec_pretty(&mapping_index(&c,true)).unwrap()).unwrap();
}
