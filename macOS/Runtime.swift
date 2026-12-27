import Cocoa

struct Gate {
  var pending = false, queued = false, consumed = false
  mutating func start() {
    self = Gate()
    pending = true
  }
  mutating func ask() { if pending && !consumed { queued = true } }
  mutating func take(_ valid: Bool) -> Bool {
    guard !consumed else { return false }
    consumed = true
    pending = false
    return queued && valid
  }
}
struct SourceLock {
  var source: Int?
  mutating func accept(_ id: Int, _ busy: Bool) -> Bool {
    if busy, let source = source, source != id { return false }
    source = id
    return true
  }
}
let pages = [
  ["智能", "通用", "固定", "显示桌面", "鼠标模式", "上一窗口", "系统搜索", "访达", "打开 MiScenes"],
  ["上一标签", "新建标签", "下一标签", "地址栏", "查找", "全屏", "上一页", "空格", "下一页"],
  ["复制", "粘贴", "撤销", "查找", "空格", "退格", "上一页", "退出键", "下一页"],
  ["音量－", "静音", "音量＋", "上一首", "媒体播放或暂停", "下一首", "左", "全屏", "右"],
  ["启动 Safari|app|com.apple.Safari","启动 预览|app|com.apple.Preview","启动 音乐|app|com.apple.Music","访达","唤起 Codex","打开 MiScenes","启动 照片|app|com.apple.Photos","启动 日历|app|com.apple.iCal","启动 计算器|app|com.apple.calculator"],
]
func shortMic(_ elapsed: TimeInterval) -> Bool { elapsed >= 0 && elapsed < 0.35 }
func shortcut(_ name: String) -> Stroke? {
  let parts = name.split(separator: "|")
  guard parts.count == 3, let k = UInt16(parts[1]), let flags = UInt64(parts[2]) else { return nil }
  return (k, CGEventFlags(rawValue: flags))
}
func appID(_ action: String) -> String? {
  let parts = action.components(separatedBy: "|app|")
  guard parts.count == 2, parts[0].hasPrefix("启动 "), parts[1].contains("."),
    parts[1].range(of: "^[A-Za-z0-9.-]+$", options: .regularExpression) != nil
  else { return nil }
  return parts[1]
}
let presets: [String: Stroke] = [
  "重新载入": (15, .maskCommand), "关闭标签": (13, .maskCommand), "恢复标签": (17, [.maskCommand, .maskShift]),
  "切换静音": (74, []), "后退": (33, .maskCommand), "前进": (30, .maskCommand),
  "上": (126, []), "下": (125, []), "左": (123, []), "右": (124, []), "回车": (36, []), "退出键": (53, []),
  "退格": (51, []), "空格": (49, []), "上一页": (116, []), "下一页": (121, []), "复制": (8, .maskCommand),
  "粘贴": (9, .maskCommand), "撤销": (6, .maskCommand), "查找": (3, .maskCommand),
  "上一标签": (48, [.maskControl, .maskShift]), "下一标签": (48, .maskControl), "新建标签": (17, .maskCommand),
  "地址栏": (37, .maskCommand), "播放或暂停": (49, []), "音量＋": (72, []), "音量－": (73, []), "静音": (74, []),
  "全屏": (3, [.maskControl, .maskCommand]),
]
func wheel(_ up: Bool) {
  CGEvent(
    scrollWheelEvent2Source: nil, units: .line, wheelCount: 1, wheel1: up ? 4 : -4, wheel2: 0,
    wheel3: 0)?.post(tap: .cghidEventTap)
}
func pointer(_ i: Int) {
  guard var pt = CGEvent(source: nil)?.location else { return }
  if i < 4 {
    let desktop = NSScreen.screens.reduce(CGRect.null) { rect,screen in
      guard let id = screen.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? UInt32 else { return rect }
      return rect.union(CGDisplayBounds(id))
    }
    guard !desktop.isNull else { return }
    pt = shiftPoint(pt,i,desktop,step:[16,5,32][controller.mouseSpeed])
    CGEvent(
      mouseEventSource: nil, mouseType: .mouseMoved, mouseCursorPosition: pt, mouseButton: .left)?
      .post(tap: .cghidEventTap)
  } else {
    let types: [CGEventType] =
      i == 4 ? [.leftMouseDown, .leftMouseUp] : [.rightMouseDown, .rightMouseUp]
    for type in types {
      CGEvent(
        mouseEventSource: nil, mouseType: type, mouseCursorPosition: pt,
        mouseButton: i == 4 ? .left : .right)?.post(tap: .cghidEventTap)
    }
  }
}
extension Controller {
  func panelKey(_ i: Int, heldDirection:Bool=false) {
    if page < 0 {
      page = 0
      cell = 4
      panelOwner = front?.processIdentifier
    } else if panelOwner != front?.processIdentifier || i == 5 {
      closePanel()
      return
    } else if i == 7 || i == 9 || i == 10 {
      page = i == 7 ? [1,4,0,2,3][page] : panelPage(page,i == 9 ? 2 : 3)
      cell = 4
    } else if i == 4 {
      let name = tile(page, cell)
      closePanel()
      run([name])
      return
    } else if i < 4 {
      if heldDirection || panelEdge(cell,i) {page=panelPage(page,i);cell=4}
      else {cell += [-3,3,-1,1][i]}
    }
    grid.setContentSize(NSSize(width: 408, height: 218))
    let bg = Surface(frame: grid.contentView!.bounds)
    bg.radius = 16
    grid.contentView = bg
    grid.isOpaque = false
    grid.backgroundColor = .clear
    grid.hasShadow = true
    bg.text(pageNames[page], 17, 13, 232, 16, .semibold)
    bg.text("第 " + String(page + 1) + " / 5 页", 315, 16, 85, 12, .medium, .secondaryLabelColor)
    for j in 0...8 {
      bg.btn(
        caption(tile(page, j)), -1, 14 + CGFloat(j % 3 * 129), 49 + CGFloat(j / 3 * 54), 121, "",
        j == cell ? 2 : 0, 46)
    }
    grid.level = .floating
    grid.ignoresMouseEvents = true
    grid.center()
    grid.orderFrontRegardless()
  }
  func closePanel() {
    page = -1
    grid.orderOut(nil)
  }
  func run(_ seq: [String]) {
    guard !simulation else { return }
    sequence += 1
    let token = sequence
    let app = front?.processIdentifier
    func step(_ j: Int) {
      guard canContinue(app,front?.processIdentifier,token,sequence), j < seq.count else { return }
      let name = seq[j]
      if let id = appID(name) {
        guard let url = workspace.urlForApplication(withBundleIdentifier: id) else {
          note("未找到已配置的应用")
          return
        }
        workspace.openApplication(at: url, configuration: .init())
        return
      }
      if let action = ["音量＋":6,"音量－":7,"静音":8,"切换静音":8,"媒体播放或暂停":15,"上一首":16,"下一首":17][name] {
        mediaKey(action)
      } else if let pair = presets[name] ?? shortcut(name) {
        if protectedStroke(front?.bundleIdentifier ?? "",pair.0)
        {
          note("受保护场景禁止组合回车")
          return
        }
        stroke(pair)
      } else {
        switch name {
        case "智能", "固定", "通用":
          config.mode = name == "智能" ? 0 : (name == "通用" ? 1 : config.selected)
          save()
          note(scenes[config.mode],.mode)
        case "唤起 Codex": codex()
        case "打开 MiScenes": studio.show()
        case "系统搜索": stroke((49,.maskCommand))
        case "上一窗口": stroke((48,.maskCommand))
        case "显示桌面": stroke((103,[]))
        case "访达": workspace.open(FileManager.default.homeDirectoryForCurrentUser)
        case "上下文菜单": contextMenu()
        case "鼠标模式":
          mouse.toggle()
          note(mouse ? "鼠标模式" : "按键模式",.mode)
        case "快捷面板": panelKey(7)
        case "鼠标左击", "鼠标右击": pointer(name == "鼠标左击" ? 4 : 5)
        case "向上滚动", "向下滚动": wheel(name == "向上滚动")
        default: break
        }
      }
      DispatchQueue.main.asyncAfter(deadline: .now() + (name == "等待 300 毫秒" ? 0.3 : 0.07)) {
        step(j + 1)
      }
    }
    step(0)
  }
  func performKey(_ i: Int, _ s: Int, _ g: Int) {
    if simulation {
      testActions.append([i, s, g])
      return
    }
    if isCodex(front?.bundleIdentifier) && [4, 5].contains(i) {
      if g == 0 { navigate(i, false) }
      return
    }
    if let seq = config.resolved(s, i, g), let first = seq.first, !first.hasPrefix("默认#") {
      run(seq)
      return
    }
    let a=config.builtIn(s,i,g)
    let id=front?.bundleIdentifier ?? ""
    if [7,8].contains(scene(0,id)) && a==22 {return}
    if !simulation && [12,13].contains(s) && [1,4,5,25].contains(a) && episodeAction(a) {return}
    if let pair=winStrokes[a] {
      if a==25 && ![11,12,13].contains(s) {stroke((3,[.maskControl,.maskCommand]))}
      else if !protectedStroke(id,pair.0) {stroke(pair)}
      return
    }
    switch a {
    case 6,7,8,15,16,17: mediaKey(a)
    case 18,19:
      config.selected = (s-1+(a==18 ? 1 : scenes.count-2)) % (scenes.count-1)+1
      config.mode=config.selected;save();note(scenes[config.selected],.mode)
    case 20,21: wheel(a==20)
    case 26: run(["鼠标模式"])
    case 27: openAuthor()
    case 29: confirm()
    case 30...35: if isCodex(id) {navigate(i,false)}
    case 101: contextMenu()
    case 108: panelKey(7)
    case 109: codex()
    case 110,111:
      guard [7,8].contains(scene(0,id)) else {return}
      if reading { scrollPane(i == 0) } else { navigate(i, true) }
    case 112,113:
      reading = a == 112 || !reading
      note(reading ? "消息阅读 · 上下滚动" : "会话列表 · 上下切换",.mode)
    default:break
    }
  }
  func input(_ code: String, _ down: Bool, _ device: Int) {
    guard active else { return }
    if learn != nil {
      learnKey(code, down)
      return
    }
    guard
      let i = simulation
        ? defaults[code]
        : ((prefs.dictionary(forKey: "bindings") as? [String: Int])?[code] ?? defaults[code]),
      keys.indices.contains(i), i != 8 || speech != nil
    else { return }
    if i == 8 { diagnose("voice key down=\(down) mouse=\(mouse) panel=\(page >= 0)") }
    if !simulation && (draft.win.isKeyWindow || (!down && i == 8 && draft.inputOwner == device && draft.keyDownAt != nil)) {
      if !draft.win.isKeyWindow { draft.cancel(); return }
      draft.receive(i, down, device)
      return
    }
    if !down {
      guard source.source == device else { return }
      studio.flash(i, false)
      if queueKey == code {
        queueKey = nil
        if i == 8 && shortMic(Date().timeIntervalSince(queueTime)) {
          if gate.pending {
            gate.ask()
            note("已排队一次 · 核对通过后提交",.queued)
          } else if !gate.consumed {
            confirm()
          }
        }
        return
      }
      guard held == code else { return }
      let handledBySystem=systemVolumeKey==code
      systemVolumeKey=nil
      endBrowsing()
      held = nil
      timer?.invalidate()
      guard owner == front?.processIdentifier else {
        reset()
        return
      }
      if page >= 0 && i<4 && !didHold {panelKey(i);return}
      if mouse && i==8 && !didHold {mouseSpeed=(mouseSpeed+1)%3;note(["正常速度","精细速度","快速移动"][mouseSpeed],.mode);return}
      if i == 8 && nativeRecording { nativeEnd(); return }
      if i == 8 && listening {
        finish()
        return
      }
      if didHold || handledBySystem { return }
      if i == 8 && (isCodex(front?.bundleIdentifier) || Date()<draftUntil) {
        confirm()
        return
      }
      if deferred {
        let s = pressScene
        if config.uses(s, i, 1) {
          if waiting == code {
            tap?.invalidate()
            waiting = nil
            performKey(i, s, 1)
          } else {
            waiting = code
            let pid = owner
            let gap:TimeInterval = i==4 && [11,12,13].contains(s) && config.builtIn(s,i,1)==25 ? 0.42 : 0.3
            tap = Timer.scheduledTimer(withTimeInterval: gap, repeats: false) { _ in
              self.waiting = nil
              if pid == front?.processIdentifier { self.performKey(i, s, 0) }
            }
          }
        } else {
          performKey(i, s, 0)
        }
      }
      return
    }
    guard simulation || studio.win.isKeyWindow || AXIsProcessTrusted(),
      source.accept(
        device, held != nil || request != nil || gate.pending || waiting != nil || queueKey != nil)
    else { return }
    studio.flash(i, true)
    if !simulation && studio.win.isKeyWindow {
      diagnose("studio HID " + code + " " + keys[i])
      studio.feedback.stringValue = "测试按键 · " + keys[i]
      return
    }
    if !simulation && front?.processIdentifier == ProcessInfo.processInfo.processIdentifier {
      return
    }
    if filterPort == nil && !simulation && sharedDevices.contains(where: { Int(bitPattern: CFHash($0)) == device }) {
      note("共享模式需要辅助功能，请检查权限")
      return
    }
    if gate.pending && session == nil && !simulation { return }
    if gate.pending {
      guard queueKey == nil else { return }
      if (i == 4 || i == 8) && (session != nil || simulation) {
        queueKey = code
        queueTime = Date()
        if i == 8 { return }
        gate.ask()
        note("已排队一次 · 核对通过后提交",.queued)
      } else {
        reset()
        note("已取消转写")
      }
      return
    }
    guard held == nil, request == nil, queueKey == nil else { return }
    if let waiting = waiting, waiting != code {
      tap?.invalidate()
      self.waiting = nil
    }
    if waiting==code && owner==front?.processIdentifier {tap?.invalidate()}
    else if waiting != nil {tap?.invalidate();waiting=nil}
    held = code
    owner = front?.processIdentifier
    didHold = false
    deferred = false
    let appID = front?.bundleIdentifier ?? ""
    var s = config.index(appID)
    if s==3 && config.mode==0 && config.associations[appID]==nil && !simulation {s=webScene()}
    pressScene = s
    if page >= 0 {
      if i<4 {
        timer=Timer.scheduledTimer(withTimeInterval:0.36,repeats:false){_ in
          guard self.page>=0,self.held==code,self.owner==front?.processIdentifier else {return}
          self.didHold=true; self.panelKey(i,heldDirection:true)
        }
      } else {didHold=true;panelKey(i)}
      return
    }
    if mouse && i != 6 {
      didHold = true
      if i<4 {pointer(i);repeatKey {pointer(i)}}
      else if i==4 {pointer(4)}
      else if i==7 {pointer(5)}
      else if i==5 {run(["鼠标模式"])}
      else if i==8 {
        didHold=false
        timer=Timer.scheduledTimer(withTimeInterval:0.6,repeats:false){_ in
          self.didHold=true
          if self.owner==front?.processIdentifier { stroke((53,[])) }
        }
      } else if i==9 || i==10 {wheel(i==9);repeatKey(graded:true){wheel(i==9)}}
      return
    }
    if i==8 {
      reading=false
      let dictate=isCodex(appID) || (!simulation && focus().map(editable)==true)
      deferred=true
      timer=Timer.scheduledTimer(withTimeInterval:dictate ? (Date()<draftUntil ? 0.35 : 0.15) : 0.6,repeats:false){_ in
        guard self.owner==front?.processIdentifier else {return}
        self.didHold=true
        self.tap?.invalidate();self.waiting=nil
        if dictate {if !simulation {self.begin()}}
        else {self.performKey(i,s,2)}
      }
      return
    }
    if i == 4 && Date() < draftUntil {
      didHold = true
      confirm()
      return
    }
    if i != 4 { draftUntil = .distantPast }
    let first=config.builtIn(s,i,0)
    let pageScroll = i<2 && [3,4].contains(s) && [11,12].contains(first) && !config.uses(s,i,1) && !config.uses(s,i,2)
    let videoScroll = s==13 && i<2 && first==2+i && !config.uses(s,i,1) && !config.uses(s,i,2)
    if videoScroll {
      didHold=true
      performKey(i,s,0)
      timer=Timer.scheduledTimer(withTimeInterval:0.38,repeats:false){_ in
        guard self.held==code,self.owner==front?.processIdentifier else {return}
        let scroll = { if !simulation {self.scrollVideoPage(i==0)} }
        scroll()
        self.repeatKey(0.115,delay:0,graded:true,scroll)
      }
      return
    }
    let seek = [11,12,13].contains(s) && [4,5].contains(first) && config.builtIn(s,i,2)==first
    if seek && !config.uses(s,i,1) {
      didHold=true
      performKey(i,s,0)
      timer=Timer.scheduledTimer(withTimeInterval:0.45,repeats:false){_ in
        guard self.held==code,self.owner==front?.processIdentifier else {return}
        self.performKey(i,s,2)
        self.repeatKey(videoRepeat(s),delay:0,graded:true){self.performKey(i,s,2)}
      }
      return
    }
    deferred = pageScroll || config.uses(s,i,1) || config.uses(s,i,2)
    if isCodex(appID) && [4,5].contains(i) {deferred=false}
    if deferred {
      timer=Timer.scheduledTimer(withTimeInterval:pageScroll ? 0.30 : (seek ? 0.45 : 0.60),repeats:false){ _ in
        guard self.owner==front?.processIdentifier,self.held==code else {return}
        self.didHold=true;self.tap?.invalidate();self.waiting=nil
        if pageScroll {
          let scroll = { if !simulation {stroke((i==0 ? 126 : 125,[]))} }
          scroll()
          self.repeatKey(0.065,delay:0,graded:true,scroll)
        } else {
          self.performKey(i,s,2)
          if [4,5].contains(first) && config.builtIn(s,i,2)==first {
            self.repeatKey(seek ? videoRepeat(s) : 0.13,delay:0,graded:true){self.performKey(i,s,2)}
          }
        }
      }
    } else {
      let start=ProcessInfo.processInfo.systemUptime
      performKey(i,s,0)
      if [30,31].contains(first) && isCodex(appID) {
        // Give HID releases already queued during the AX scan priority over repeat.
        DispatchQueue.main.async {
          guard self.held==code,self.owner==front?.processIdentifier else {return}
          self.repeatNavigation(start,code) {self.performKey(i,s,0)}
        }
      } else if [6,7,20,21,35,110,111].contains(first) || ([1,9,15].contains(s) && i<4) {
        repeatKey(graded:[20,21,110,111].contains(first) || (i<4 && [2,3,4,5].contains(first))) { self.performKey(i,s,0) }
      }
    }
  }
  func repeatNavigation(_ start:TimeInterval,_ code:String,_ move:@escaping ()->Void) {
    let now=ProcessInfo.processInfo.systemUptime
    let delay=max(0.001,0.3-(now-start))
    func schedule(_ wait:Double) {
      timer=Timer.scheduledTimer(withTimeInterval:wait,repeats:false){_ in
        let elapsed=ProcessInfo.processInfo.systemUptime-start
        guard self.held==code,self.owner==front?.processIdentifier,
          let interval=navigationInterval(elapsed) else {self.endBrowsing();return}
        let before=ProcessInfo.processInfo.systemUptime
        move()
        if self.held==code {schedule(max(0.01,interval-(ProcessInfo.processInfo.systemUptime-before)))}
      }
    }
    schedule(delay)
  }
  func repeatKey(_ interval:TimeInterval=0.11,delay:TimeInterval=0.30,graded:Bool=false,_ f: @escaping () -> Void) {
    let start=ProcessInfo.processInfo.systemUptime
    guard let code=held else {return}
    func schedule(_ gap:TimeInterval) {
      timer=Timer.scheduledTimer(withTimeInterval:gap,repeats:false){_ in
        let elapsed=ProcessInfo.processInfo.systemUptime-start
        guard self.held==code,self.owner==front?.processIdentifier,elapsed<12 else {return}
        let before=ProcessInfo.processInfo.systemUptime
        if elapsed>delay {f()}
        let target=graded ? gradedInterval(interval,elapsed) : interval
        if self.held==code {schedule(max(0.015,target-(ProcessInfo.processInfo.systemUptime-before)))}
      }
    }
    schedule(interval)
  }
}
