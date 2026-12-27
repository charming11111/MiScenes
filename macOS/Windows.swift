import Cocoa

// IDs follow model.rs::ACT. Columns use the Mac physical key order.
// 100+ are local equivalents of platform shortcuts and dynamic contexts.
let winKeys: [[[Int]]] = [
 [],
 [[2],[3],[4],[5],[22,0,101],[10,0,102],[0,0,26],[15],[103],[6,0,16],[7,0,17]],
 [[30],[31],[32],[33],[34],[35],[0,0,26],[15],[29,0,28],[6,0,16],[7,0,17]],
 [[11],[12],[4,0,13],[5,0,14],[22,0,23],[10],[0,0,26],[101],[15,19,18],[6],[7]],
 [[11],[12],[4],[5],[104],[10],[0,0,26],[101],[15,19,18],[6],[7]],
 [[2],[3],[4],[5],[22],[10],[0,0,26],[101],[15,19,18],[6],[7]],
 [[2],[3],[4,16,4],[5,17,5],[15,25],[10],[0,0,26],[101],[105,19,18],[6],[7]],
 [[110],[111],[],[112],[],[],[0,0,26],[113],[],[6],[7]],
 [[110],[111],[],[112],[],[],[0,0,26],[113],[],[6],[7]],
 [[2],[3],[16],[17],[15],[10],[0,0,26],[101],[104,19,18],[6],[7]],
 [[2],[3],[4],[5],[22,23],[10],[0,0,26],[101],[15,19,18],[6],[7]],
 [[20],[21],[4,0,4],[5,0,5],[1,25],[10],[0,0,26],[27],[0,19,18],[6],[7]],
 [[2],[3],[4,16,4],[5,17,5],[1,25],[10],[0,0,26],[101],[23,19,18],[6],[7]],
 [[2],[3],[4,0,4],[5,0,5],[1,25],[10],[0,0,26],[101],[23,19,18],[6],[7]],
 [[2],[3],[4,0,4],[5,0,5],[1,22],[10],[0,0,26],[],[],[6],[7]],
 [[2],[3],[4],[5],[22,0,101],[13,0,106],[0,0,26],[107],[104],[6,0,16],[7,0,17]]
]
func winAction(_ scene:Int,_ key:Int,_ gesture:Int) -> Int {
  guard winKeys.indices.contains(scene),winKeys[scene].indices.contains(key) else {return 0}
  if key == 7 && gesture == 2 {return 108}
  if key == 6 && gesture == 0 {return 109}
  let slots=winKeys[scene][key]
  return slots.indices.contains(gesture) ? slots[gesture] : 0
}
let winNames:[Int:String] = [
  0:"无动作",1:"播放或暂停",2:"上",3:"下",4:"左",5:"右",6:"音量＋",7:"音量－",10:"退出键",11:"上一页",12:"下一页",13:"后退",14:"前进",15:"媒体播放或暂停",16:"上一首",17:"下一首",18:"下一个场景",19:"上一个场景",20:"向上滚动",21:"向下滚动",22:"回车",23:"全屏",25:"切换全屏",26:"切换鼠标模式",27:"打开作者作品",28:"按住听写",29:"确认听写",30:"上一项或向上浏览",31:"下一项或向下浏览",32:"展开或收起侧栏",33:"下一待处理对话",34:"确认预选",35:"退格",101:"上下文菜单",102:"切换应用",103:"系统搜索",104:"查找",105:"打开文件",106:"上级文件夹",107:"图标视图",108:"打开快捷面板",109:"唤起 Codex",110:"上一会话或向上滚动",111:"下一会话或向下滚动",112:"进入消息阅读",113:"切换会话和阅读"
]
let winStrokes:[Int:Stroke] = [1:(49,[]),2:(126,[]),3:(125,[]),4:(123,[]),5:(124,[]),10:(53,[]),11:(116,[]),12:(121,[]),13:(33,.maskCommand),14:(30,.maskCommand),22:(36,[]),23:(3,[.maskCommand,.maskControl]),25:(3,[]),102:(48,.maskCommand),103:(49,.maskCommand),104:(3,.maskCommand),105:(31,.maskCommand),106:(126,.maskCommand),107:(18,.maskCommand)]
func mediaKey(_ a:Int) {
  guard !simulation,let key = [6:0,7:1,8:7,15:16,16:18,17:17][a] else { return }
  for phase in [10,11] {
    NSEvent.otherEvent(with:.systemDefined,location:.zero,modifierFlags:NSEvent.ModifierFlags(rawValue:UInt(phase<<8)),timestamp:ProcessInfo.processInfo.systemUptime,windowNumber:0,context:nil,subtype:8,data1:(key<<16)|(phase<<8),data2:-1)?.cgEvent?.post(tap:.cghidEventTap)
  }
}
func videoKind(_ url:URL,full:Bool) -> Int {
  guard videoSite(url) else {return 3}
  if url.host == "douyin.com" || url.host?.hasSuffix(".douyin.com") == true {return 11}
  return full ? 12 : 13
}
func webScene() -> Int {
  guard var e=focus(),!editable(e) else {return 3}
  for _ in 0..<28 {
    if attr(e,"AXRole") == "AXWebArea",let u=axRead(e,"AXURL") as? URL {
      let w=element(e,"AXWindow")
      return videoKind(u,full:w.map { axRead($0,"AXFullScreen") as? Bool == true } ?? false)
    }
    guard let next=element(e,"AXParent") else {break}
    e=next
  }
  return 3
}
func panelPage(_ p:Int,_ dir:Int) -> Int {
  // storage order stays compatible: center, top, left, bottom, right
  if dir<2 {return dir==0 ? (p==1 ? 3 : p==3 ? 0 : 1) : (p==3 ? 1 : p==1 ? 0 : 3)}
  return dir==2 ? (p==2 ? 4 : p==4 ? 0 : 2) : (p==4 ? 2 : p==2 ? 0 : 4)
}
func panelEdge(_ n:Int,_ dir:Int) -> Bool { [n<3,n>=6,n%3==0,n%3==2][dir] }
extension Config {
  func inherited(_ s:Int,_ k:Int,_ g:Int) -> Int {
    guard let first=resolved(s,k,g)?.first else {return s}
    return first.hasPrefix("默认#") ? Int(first.dropFirst(3)) ?? s : -1
  }
  func builtIn(_ s:Int,_ k:Int,_ g:Int) -> Int {winAction(inherited(s,k,g),k,g)}
  func uses(_ s:Int,_ k:Int,_ g:Int) -> Bool {hasGesture(s,k,g) || builtIn(s,k,g) != 0}
  mutating func migrateWindows() {
    guard names.count>=11,Array(names.prefix(11))==Array(builtin.prefix(11)),Array(names.prefix(builtin.count)) != builtin else {return}
    let offset=builtin.count-11
    func shift(_ n:Int)->Int {n<11 ? n : n+offset}
    var old=Array(names.dropFirst(11))
    for i in old.indices where builtin.contains(old[i]) {
      var title=old[i]+"（自建）"
      while old.contains(title) {title += "·"}
      old[i]=title
    }
    names=builtin+old
    selected=shift(selected); mode=shift(mode)
    associations=associations.mapValues(shift)
    var result=[String:[String]]()
    for (key,v) in bindings {
      let parts=key.split(separator:"/")
      guard parts.count==3,let idx=Int(parts[0]) else {return}
      result["\(shift(idx))/\(parts[1])/\(parts[2])"]=v.map {
        guard $0.hasPrefix("默认#"),let n=Int($0.dropFirst(3)) else {return $0}
        return "默认#"+String(shift(n))
      }
    }
    bindings=result
  }
}

final class SelectionFrame {
  private let panel=NSPanel(contentRect:.zero,styleMask:[.borderless,.nonactivatingPanel],backing:.buffered,defer:false)
  var expiry:Timer?
  init() {
    panel.isOpaque=false
    panel.backgroundColor = .clear
    panel.ignoresMouseEvents=true
    panel.level = .floating
    panel.collectionBehavior=[.canJoinAllSpaces,.fullScreenAuxiliary]
    panel.contentView?.wantsLayer=true
    panel.contentView?.layer?.cornerRadius=8
    panel.contentView?.layer?.borderWidth=3
    panel.contentView?.layer?.borderColor=NSColor.systemBlue.cgColor
  }
  func hide(){expiry?.invalidate();panel.orderOut(nil)}
  func show(_ r:CGRect) {
    guard let top=NSScreen.screens.first?.frame.maxY else {return}
    panel.setFrame(CGRect(x:r.minX,y:top-r.maxY,width:r.width,height:r.height).insetBy(dx:-2,dy:-2),display:true)
    panel.orderFrontRegardless()
    expiry?.invalidate()
    expiry=Timer.scheduledTimer(withTimeInterval:20,repeats:false){ _ in controller.selectedRow=nil }
  }
}
func routeCodex(_ key:Int, choices:Bool, expanded:Bool) -> String {
  if key==2 {return "sidebar"}
  if key==3 {return "pending"}
  if key==5 {return "delete"}
  if choices {return "question"}
  if key<2 && !expanded {return "scroll"}
  return "rows"
}
func isPending(_ row:AXUIElement)->Bool {
  var todo=[row]
  for _ in 0..<32 {
    guard let e=todo.popLast() else {break}
    if attr(e,"AXSubrole")=="AXApplicationStatus" || attr(e,"AXRole")=="AXImage" {
      let name=nameOf(e).lowercased()
      if ["等待审批","需要输入","等待回复","待处理","需要批准","waiting for approval","needs input","needs attention","awaiting approval"].contains(where:name.contains) {return true}
    }
    todo += axRead(e,"AXChildren") as? [AXUIElement] ?? []
  }
  return false
}
extension Controller {
  func toggleSidebar(_ t:Tree) {
    selectedRow=nil
    draftUntil = .distantPast
    guard owner == front?.processIdentifier,isCodex(front?.bundleIdentifier),
      t.sidebarButtons.count==1,let button=t.sidebarButtons.first,axRead(button,"AXEnabled") as? Bool != false else {note("未识别侧栏开关"); return}
    let status=AXUIElementPerformAction(button,"AXPress" as CFString)
    diagnose("sidebar toggle old=\(t.expanded) status=\(status.rawValue)")
    if status != .success { note("未切换侧栏") }
  }
  func pendingThread(_ t:Tree) {
    selectedRow=nil
    guard owner==front?.processIdentifier,isCodex(front?.bundleIdentifier) else {return}
    if t.nextPending.count==1,let b=t.nextPending.first {
      _=AXUIElementPerformAction(b,"AXPress" as CFString);return
    }
    let threads=t.rows.filter{threadButton(classesOf($0))}
    let start=threads.firstIndex { row in t.currentRow.map {CFEqual($0,row)} == true } ?? -1
    for n in threads.indices {
      let idx=(n+start+1)%threads.count
      let row=threads[idx]
      if idx != start && isPending(row) && owner==front?.processIdentifier {
        _=AXUIElementPerformAction(row,"AXPress" as CFString);return
      }
    }
    note("未找到可识别的待处理对话")
  }
}

extension Controller {
  func contextMenu() {
    guard !simulation, let e=focus(),owner==front?.processIdentifier,
      AXUIElementPerformAction(e,"AXShowMenu" as CFString) == .success else {note("当前控件没有上下文菜单");return}
  }
  func openAuthor() {
    guard !simulation, var area=focus() else {return}
    for _ in 0..<28 {
      if attr(area,"AXRole")=="AXWebArea" {break}
      guard let parent=element(area,"AXParent") else {break}
      area=parent
    }
    guard attr(area,"AXRole")=="AXWebArea",let url=axRead(area,"AXURL") as? URL,
      videoKind(url,full:false)==11,let frame=bounds(area) else {note("未识别抖音网页");return}
    var todo=[area], links=[URL:AXUIElement]()
    for _ in 0..<600 {
      guard let e=todo.popLast() else {break}
      if attr(e,"AXRole")=="AXLink",let r=bounds(e),frame.intersects(r),
        let u=axRead(e,"AXURL") as? URL,u.host==url.host,u.scheme=="https",u.path.hasPrefix("/user/") {links[u]=e}
      todo += axRead(e,"AXChildren") as? [AXUIElement] ?? []
    }
    guard todo.isEmpty,links.count==1,let link=links.values.first,owner==front?.processIdentifier,
      AXUIElementPerformAction(link,"AXPress" as CFString) == .success else {note("无法确定唯一作者");return}
  }
}
