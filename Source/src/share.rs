use super::*;
use std::collections::BTreeMap;
use std::os::windows::process::CommandExt;
use std::io::Write;
const STOCK:&[u8]=include_bytes!("../../App/scenes.json");
fn fresh(c:&Config)->Result<usize,String>{
    (flows::BASE..flows::BASE+2048).find(|i|!c.flows.contains_key(i)).ok_or("组合操作已满".into())
}
fn unique(c:&Config,base:&str)->String{
    if c.scenes.iter().all(|s|s.name!=base){return base.into()}
    for n in 2..100{
        let name=format!("{} ({})",base.chars().take(18).collect::<String>(),n);
        if c.scenes.iter().all(|s|s.name!=name){return name}
    }
    unreachable!()
}
fn single(c:&Config)->Config{
    let mut x=c.clone();
    x.scenes=vec![x.scenes.remove(x.selected)];x.selected=0;
    x.scenes[0].kind=None;x.codes=[0;12];x.global=[[0;3];12];x.prune();x
}
fn merge(c:&Config,mut src:Config)->Result<Config,String>{
    let mut out=c.clone();
    if !src.valid()||out.scenes.len()+src.scenes.len()>40{return Err("配置无效或超过 40 个场景".into())}
    src.global=[[0;3];12];src.prune();
    let mut ids=BTreeMap::new();
    for (id,flow) in src.flows{
        let new=fresh(&out)?;ids.insert(id,new);out.flows.insert(new,flow);
    }
    for mut scene in src.scenes{
        scene.name=unique(&out,&scene.name);scene.kind=None;
        for a in scene.keys.iter_mut().flatten(){if let Some(new)=ids.get(a){*a=*new;}}
        out.scenes.push(scene);
    }
    if !out.valid(){return Err("场景校验未通过".into())}
    Ok(out)
}
unsafe fn menu(h:HWND,items:&[String])->usize{
    let m=CreatePopupMenu();if m.is_null(){return 0}
    for (i,item) in items.iter().enumerate(){AppendMenuW(m,MF_STRING,i+1,w(&item.replace('&',"&&")).as_ptr());}
    let mut pt:POINT=zeroed();GetCursorPos(&mut pt);
    let n=TrackPopupMenu(m,TPM_RETURNCMD|TPM_NONOTIFY,pt.x,pt.y,0,h,nil()) as usize;
    DestroyMenu(m);n
}
unsafe fn ask(h:HWND,text:&str)->bool{
    MessageBoxW(h,w(text).as_ptr(),w("MiScenes · 确认操作").as_ptr(),MB_YESNO|MB_ICONWARNING|MB_DEFBUTTON2)==IDYES
}
fn review(c:&mut Config)->Result<String,String>{
    let mut paths=Vec::new();
    for f in c.flows.values(){
        for s in &f.steps{
            if matches!(s.kind.as_str(),"app"|"wait"){paths.push(s.value.clone())}
            if s.app.ends_with(".exe"){paths.push(s.app.clone())}
        }
    }
    paths.retain(|v|v.to_ascii_lowercase().ends_with(".exe")&&!std::path::Path::new(v).is_file());
    if paths.is_empty(){return Ok(String::new())}
    let mut p=std::process::Command::new(std::env::current_exe().unwrap().with_file_name("MiVoice.exe"))
        .arg("--flow-paths").creation_flags(0x08000000).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().map_err(|e|e.to_string())?;
    p.stdin.take().unwrap().write_all(&serde_json::to_vec(&paths).unwrap()).map_err(|e|e.to_string())?;
    let data=p.wait_with_output().map_err(|e|e.to_string())?;
    let map:BTreeMap<String,String>=serde_json::from_slice(&data.stdout).map_err(|_|"应用路径校验失败")?;
    let mut note=String::new();
    for v in paths{
        if let Some(new)=map.get(&v){
            note+=&format!("\n路径替换 {v} → {new}");
            for s in c.flows.values_mut().flat_map(|f|f.steps.iter_mut()){
                if s.app==v{s.app=new.clone()}
                if matches!(s.kind.as_str(),"app"|"wait")&&s.value==v{s.value=new.clone()}
            }
        }else{note+=&format!("\n未找到 {v}，请手动修改");}
    }
    Ok(note)
}
impl App{
    pub(super) unsafe fn toolbox(&mut self){
        if let Err(e)=self.tools_inner(){alert(self.h,&e)}
    }
    unsafe fn tools_inner(&mut self)->Result<(),String>{
        if self.test||self.learn.is_some()||self.pointer.active||self.author_busy{return Err("请先结束当前操作".into())}
        let mut prefs=self.prefs.clone();
        let state=|on|if on{"开"}else{"关"};
        let items=vec![
            format!("导出当前场景 · {}",self.c.scenes[self.c.selected].name),
            "预览并合并场景…".into(),"导出一个组合操作…".into(),"导入组合操作到当前按键…".into(),
            "恢复当前内置场景的键位…".into(),"从内置模板创建场景…".into(),
            format!("长按菜单打开面板 · {}",state(!prefs.disable_desk)),
            "设置面板底行 · 绑定组合操作…".into(),
            format!("鼠标吸附 · {}",state(prefs.snap)),
            format!("加速曲线 · {}",["标准","平缓","快速"][prefs.accel.min(2)]),
            format!("模式提示 · {}",state(!prefs.quiet_mode)),format!("操作提示 · {}",state(!prefs.quiet_ops)),
            format!("语音异常提示 · {}",state(!prefs.quiet_voice)),"设备与兼容性…".into(),
            "检查并修复应用路径…".into(),format!("鼠标按住与侧键布局 · {}",state(prefs.mouse_hold))];
        let id=menu(self.h,&items);
        let mut c=self.c.clone();let i=c.selected;
        let choices=c.flows.iter().map(|(id,f)|(*id,format!("{} · {}",id,f.name))).collect::<Vec<_>>();
        match id{
            1|3=>{
                let payload=if id==1{serde_json::to_vec_pretty(&single(&c)).unwrap()}else{
                    if choices.is_empty(){return Err("尚无组合操作".into())}
                    let n=menu(self.h,&choices.iter().map(|x|x.1.clone()).collect::<Vec<_>>());if n==0{return Ok(())}
                    serde_json::to_vec_pretty(&c.flows[&choices[n-1].0]).unwrap()
                };
                if !ask(self.h,"只导出所选内容，不包含设备绑定。配置可能含个人路径、预设文字和网址，请检查后再分享。继续吗？"){return Ok(())}
                if let Some(path)=settings::choose(self.h,true){
                    if path.parent()==self.path.parent(){return Err("请将分享文件保存到程序目录之外".into())}
                    fs::write(path,payload).map_err(|e|e.to_string())?;
                }
                return Ok(())
            }
            2|4=>{
                let Some(path)=settings::choose(self.h,false) else{return Ok(())};
                if fs::metadata(&path).map_err(|e|e.to_string())?.len()>1048576{return Err("文件过大".into())}
                let mut src=if id==2{settings::read_scenes(&path).map_err(|e|e.to_string())?}else{
                    let f:flows::Flow=serde_json::from_slice(&fs::read(path).map_err(|e|e.to_string())?).map_err(|_|"组合操作格式错误")?;
                    if !f.valid(){return Err("组合操作无效".into())}
                    let mut tmp=single(&c);tmp.flows.clear();tmp.scenes[0].keys=[[0;3];12];tmp.flows.insert(flows::BASE,f);tmp
                };
                let note=review(&mut src)?;
                let summary=src.flows.values().map(|f|format!("{} · {} 步",f.name,f.steps.len())).collect::<Vec<_>>().join("\n");
                let title=if id==2{
                    let start=c.scenes.len();c=merge(&c,src)?;
                    format!("将新增场景（不覆盖全局和设备）\n{}",c.scenes[start..].iter().map(|s|s.name.as_str()).collect::<Vec<_>>().join("、"))
                }else{
                    let n=menu(self.h,&["单击".into(),"双击".into(),"长按".into()]);if n==0{return Ok(())}
                    let code=fresh(&c)?;c.flows.insert(code,src.flows.remove(&flows::BASE).unwrap());
                    c.scenes[i].keys[self.key()][n-1]=code;
                    format!("覆盖 {} · {} · {}",c.scenes[i].name,KEYS[self.key()],["单击","双击","长按"][n-1])
                };
                if !ask(self.h,&format!("{title}\n{summary}{note}\n导入内容可能执行操作，请仅使用已检查过的可信文件。继续吗？")){return Ok(())}
            }
            5|6=>{
                let stock:Config=serde_json::from_slice(STOCK).map_err(|_|"模板不可用")?;
                if id==5{
                    let scene=stock.scenes.iter().find(|s|s.kind.is_some()&&s.kind==c.scenes[i].kind).ok_or("请选择内置场景")?;
                    if !ask(self.h,"恢复此场景的原始按键？应用关联和全局按键不变。"){return Ok(())}
                    c.scenes[i].keys=scene.keys;
                }else{
                    let n=menu(self.h,&stock.scenes.iter().map(|s|s.name.clone()).collect::<Vec<_>>());
                    if n==0{return Ok(())}
                    if c.scenes.len()>=40{return Err("场景已满".into())}
                    let mut scene=stock.scenes[n-1].clone();scene.kind=None;scene.apps.clear();scene.name=unique(&c,&scene.name);
                    c.scenes.push(scene);c.selected=c.scenes.len()-1;
                }
            }
            7=>prefs.disable_desk=!prefs.disable_desk,
            8=>{
                let slot=menu(self.h,&["左".into(),"中".into(),"右".into()]);if slot==0{return Ok(())}
                let mut labels=vec!["还原默认".into()];labels.extend(choices.iter().map(|x|x.1.clone()));
                let n=menu(self.h,&labels);if n==0{return Ok(())}
                let key=if n==1{0}else{choices[n-2].0};
                prefs.tiles[slot-1]=key;prefs.tile_names[slot-1]=c.flows.get(&key).map(|x|x.name.clone()).unwrap_or_default();
            }
            9=>prefs.snap=!prefs.snap,
            10=>prefs.accel=(prefs.accel.min(2)+1)%3,
            11=>prefs.quiet_mode=!prefs.quiet_mode,
            12=>prefs.quiet_ops=!prefs.quiet_ops,
            13=>prefs.quiet_voice=!prefs.quiet_voice,
            14=>{alert(self.h,&format!("小米 D79C100127AC5 · S.V. 3.6.0.4\n2717 / 32B8 / 0004 · {}\n\n小米 2 Pro、Chromecast 尚未验证。请勿给不匹配的设备安装驱动。",if self.direct{"直连中"}else{"未连接"}));return Ok(())},
            16=>prefs.mouse_hold=!prefs.mouse_hold,
            15=>{let note=review(&mut c)?;if note.is_empty(){alert(self.h,"未发现失效的 EXE 路径");return Ok(())}if !ask(self.h,&format!("应用以下修复？{note}")){return Ok(())}},
            _=>return Ok(())
        }
        if prefs!=self.prefs{
            prefs.save(&self.path.with_file_name("settings.json")).map_err(|e|e.to_string())?;
            self.prefs=prefs;self.g=Default::default();view::update(self);
        }else if c!=self.c{
            if !c.valid(){return Err("无效配置".into())}
            self.commit(c);
        }
        Ok(())
    }
}
#[test]
fn merge_remaps_actions_and_keeps_binding(){
    let mut a:Config=serde_json::from_slice(STOCK).unwrap();
    let f:flows::Flow=serde_json::from_str(r#"{"name":"Test","steps":[{"kind":"text","value":"test","app":""}]}"#).unwrap();
    a.flows.insert(flows::BASE,f);a.scenes[a.selected].keys[0][0]=flows::BASE;
    let x=single(&a);assert_eq!(x.codes,[0;12]);assert!(x.valid());
    let b=merge(&a,x).unwrap();assert_eq!(a.codes,b.codes);
    assert_ne!(b.scenes.last().unwrap().keys[0][0],flows::BASE);
    assert!(b.scenes.last().unwrap().kind.is_none());
}
