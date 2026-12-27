import Cocoa

func videoSite(_ url: URL) -> Bool {
  guard ["http","https"].contains(url.scheme?.lowercased()),let host = url.host?.lowercased() else { return false }
  let path = url.path
  func site(_ s:String) -> Bool { host == s || host.hasSuffix("." + s) }
  if site("dm84.top") {return path.hasPrefix("/p/") && path.hasSuffix(".html")}
  if site("hhplayer.com") {return true}
  if site("youtube.com") { return path == "/watch" || path.hasPrefix("/shorts/") }
  if site("bilibili.com") { return path.hasPrefix("/video/") || path.hasPrefix("/bangumi/play/") }
  if site("douyin.com") { return path == "/" || path.hasPrefix("/video/") || path.hasPrefix("/jingxuan") || path.hasPrefix("/recommend") }
  if site("v.qq.com") { return path.hasPrefix("/x/") }
  return site("iqiyi.com") && path.hasPrefix("/v_")
}
func activeVideo() -> Bool {
  guard var e = focus(), !editable(e) else { return false }
  for _ in 0..<28 {
    if attr(e,"AXRole") == "AXWebArea" {
      guard let url = axRead(e,"AXURL") as? URL else { return false }
      return videoSite(url)
    }
    guard let parent = element(e,"AXParent") else { break }
    e = parent
  }
  return false
}
func shiftPoint(_ point:CGPoint,_ i:Int,_ bounds:CGRect,step:CGFloat=16) -> CGPoint {
  guard (0..<4).contains(i) else { return point }
  let x = point.x + [0,0,-step,step][i] as CGFloat
  let y = point.y + [-step,step,0,0][i] as CGFloat
  return CGPoint(x:min(max(bounds.minX,x),bounds.maxX-1),y:min(max(bounds.minY,y),bounds.maxY-1))
}
func protectedStroke(_ id:String,_ key:CGKeyCode) -> Bool {
  (isCodex(id) || [7,8].contains(scene(0,id))) && [36,76].contains(key)
}
func canContinue(_ planned:pid_t?,_ current:pid_t?,_ start:Int,_ token:Int) -> Bool {
  planned != nil && planned == current && start == token
}
func supportsRemoteAudioFrame(_ data:Data) -> Bool {
  guard data.count == 61 else { return false }
  let b = Array(data.prefix(6))
  return (6...8).contains(b[0]) && b[1] == 1 && [8,56,200,248].contains(b[2]) && b[3...] == [173,0,0]
}
func checks04() {
  precondition(videoRepeat(11)==0.105 && videoRepeat(13)==0.13)
  precondition(episodePosition("00:04 / 24:53",false)==0)
  precondition(episodePosition("00:00 / 00:00",true)==nil)
  precondition(episodePosition("05:48 / 24:53",true)==CGFloat(358)/1493)
  precondition(episodePosition("01:00 / 01:00",true)==CGFloat(59)/60)
  precondition(episodeURL(URL(string:"https://hhjx.hhplayer.com/")!))
  precondition(!episodeURL(URL(string:"https://dm84.top.fake.org/p/1.html")!))
  precondition(dictationButton("Dictate") == .start && dictationButton("停止听写") == .insert)
  for label in ["Transcribe and send","Finish dictation and submit","转写并发送","发送","停止听写并发送"] {
    precondition(dictationButton(label) == nil)
  }
  var saved = Config()
  saved.native = true
  let copy = try! JSONDecoder().decode(Config.self,from:JSONEncoder().encode(saved))
  precondition(copy.native == true && copy.valid)
  saved.tiles = ["5/0":"复制"]
  precondition(!saved.valid)
  print("PASS native speech mode, reject send controls, invalid panel index")
  for (name,expected) in [("com.tencent.WeWorkMac",8),("com.tencent.xinWeChat",7),("com.google.Chrome",3),("com.apple.Safari",3),("org.videolan.vlc",6),("com.apple.Music",9),("com.apple.Preview",4),("com.apple.iWork.Keynote",5)] {
    precondition(scene(0,name)==expected)
    precondition(protectedStroke(name,36) == [7,8].contains(expected))
  }
  for path in ["dm84.top/p/4342-1-173.html","www.youtube.com/watch?v=x","www.bilibili.com/video/test","v.qq.com/x/cover/a","www.douyin.com/video/1","www.iqiyi.com/v_1"] { precondition(videoSite(URL(string:"https://"+path)!)) }
  for path in ["dm84.top/list-1.html","youtube.com.example.org/watch","notbilibili.com/video/1","youtube.com/results"] { precondition(!videoSite(URL(string:"https://"+path)!)) }
  precondition(canContinue(15,15,1,1) && !canContinue(15,16,1,1) && !canContinue(15,15,1,2))
  precondition(shiftPoint(.zero,2,CGRect(x:0,y:0,width:500,height:500)) == .zero)
  precondition(shiftPoint(.zero,3,CGRect(x:0,y:0,width:500,height:500)).x == 16)
  precondition(pages.count == 5 && pages.allSatisfy { $0.count == 9 })
  precondition(batteryPercent(Data([85])) == 85 && batteryPercent(Data([255])) == nil)
  var frame = Data([6,1,8,173,0,0]+Array(repeating:0,count:55))
  precondition(supportsRemoteAudioFrame(frame))
  frame[3]=0
  precondition(!supportsRemoteAudioFrame(frame) && !supportsRemoteAudioFrame(Data(count:9)))
  print("PASS sites, chat guards, media, sequence cancellation, pointer, pages, battery, 61-byte packet header")
}

func videoRepeat(_ scene:Int)->TimeInterval { scene==11 ? 0.105 : 0.13 }
func episodeURL(_ url:URL)->Bool {
  guard videoSite(url),let host=url.host?.lowercased() else {return false}
  return ["dm84.top","hhplayer.com"].contains {host==$0 || host.hasSuffix("."+$0)}
}
func episodePosition(_ text:String,_ forward:Bool)->CGFloat? {
  func seconds(_ raw:Substring)->Int? {
    let fields=raw.trimmingCharacters(in:.whitespaces).split(separator:":")
    guard fields.count==2,let m=Int(fields[0]),let s=Int(fields[1]),
          (0..<6000).contains(m),(0..<60).contains(s) else {return nil}
    return 60*m+s
  }
  let parts=text.split(separator:"/")
  guard parts.count==2,let current=seconds(parts[0]),let total=seconds(parts[1]),
        total>1,current<=total else {return nil}
  return CGFloat(min(total-1,max(0,current+(forward ? 10 : -10))))/CGFloat(total)
}
func videoArea(outer:Bool)->AXUIElement? {
  guard var e=focus(),!editable(e),attr(e,"AXSubrole") != "AXSecureTextField" else {return nil}
  var result:AXUIElement?
  for _ in 0..<32 {
    if attr(e,"AXRole")=="AXWebArea",let url=axRead(e,"AXURL") as? URL {
      if !outer {return episodeURL(url) ? e : nil}
      result=e
    }
    guard let parent=element(e,"AXParent") else {break}
    e=parent
  }
  return result
}
extension Controller {
  func scrollVideoPage(_ up:Bool) {
    guard owner==front?.processIdentifier,let area=videoArea(outer:true),
      let url=axRead(area,"AXURL") as? URL,videoKind(url,full:false)==13,
      let r=bounds(area),NSEvent.pressedMouseButtons==0,
      NSEvent.modifierFlags.intersection([.control,.option,.command,.shift]).isEmpty,
      let event=CGEvent(scrollWheelEvent2Source:nil,units:.pixel,wheelCount:1,wheel1:up ? 96 : -96,wheel2:0,wheel3:0) else {return}
    let p=CGPoint(x:r.minX+r.width*0.05,y:r.midY)
    var hit:AXUIElement?
    var pid:pid_t=0
    guard AXUIElementCopyElementAtPosition(AXUIElementCreateSystemWide(),Float(p.x),Float(p.y),&hit) == .success,
      let target=hit,AXUIElementGetPid(target,&pid) == .success,pid==owner,front?.processIdentifier==pid else {return}
    event.location=p
    event.post(tap:.cghidEventTap)
  }
  func episodeAction(_ action:Int)->Bool {
    guard let area=videoArea(outer:false),let pid=owner,pid==front?.processIdentifier else {return false}
    var todo=[area],progress:AXUIElement?,position:CGFloat?
    let labels=action==1 ? ["播放","暂停","Play","Pause"] : ["全屏","退出全屏","取消全屏","Fullscreen","Exit fullscreen"]
    let seek=action==4 || action==5
    let deadline=ProcessInfo.processInfo.systemUptime+0.09
    for _ in 0..<400 {
      guard let e=todo.popLast(),ProcessInfo.processInfo.systemUptime<deadline else {break}
      let role=attr(e,"AXRole")
      if role=="AXWebArea",let url=axRead(e,"AXURL") as? URL,!episodeURL(url) {continue}
      let classes=classesOf(e)
      if seek {
        if classes.contains("art-progress") {progress=e}
        if role=="AXStaticText",let f=episodePosition(nameOf(e),action==5) {position=f}
        if progress != nil && position != nil {break}
      } else if labels.contains(nameOf(e)) && (role=="AXButton" || classes.contains(action==1 ? "art-icon" : "art-control-fullscreen")) {
        guard pid==front?.processIdentifier else {return true}
        return AXUIElementPerformAction(e,"AXPress" as CFString) == .success
      }
      let kids=axRead(e,"AXChildren") as? [AXUIElement] ?? []
      todo += kids.reversed()
    }
    guard seek,let bar=progress,let f=position,let r=bounds(bar),r.width>120,
      let frame=bounds(area),frame.contains(r),NSEvent.pressedMouseButtons==0,
      NSEvent.modifierFlags.intersection([.control,.option,.command,.shift]).isEmpty else {return false}
    let p=CGPoint(x:r.minX+max(1,min(r.width-1,f*r.width)),y:r.midY)
    var hit:AXUIElement?
    guard AXUIElementCopyElementAtPosition(AXUIElementCreateSystemWide(),Float(p.x),Float(p.y),&hit) == .success,
          var node=hit else {return false}
    for _ in 0..<6 {
      if CFEqual(node,bar) {
        guard pid==front?.processIdentifier,
          let down=CGEvent(mouseEventSource:nil,mouseType:.leftMouseDown,mouseCursorPosition:p,mouseButton:.left),
          let up=CGEvent(mouseEventSource:nil,mouseType:.leftMouseUp,mouseCursorPosition:p,mouseButton:.left) else {return true}
        down.post(tap:.cghidEventTap);up.post(tap:.cghidEventTap)
        return true
      }
      guard let parent=element(node,"AXParent") else {break}
      node=parent
    }
    return false
  }
}
