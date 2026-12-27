import Cocoa
import IOKit.hid
import Speech

func validRemoteUsage(_ page: UInt32, _ usage: UInt32) -> Bool {
  usage > 0 && usage <= 0xffff && (page == 7 || page == 12 || page >= 0xff00)
}
let keys = ["上", "下", "左", "右", "确定", "返回", "主页", "菜单", "话筒", "音量＋", "音量－", "电源"]
let defaults = [
  "7.62": 8, "7.241": 5, "7.128": 9, "7.129": 10,
  "7.82": 0, "7.81": 1, "7.80": 2, "7.79": 3, "7.40": 4, "7.41": 5, "7.74": 6, "7.101": 7,
  "12.65": 4, "12.548": 5, "12.547": 6, "12.64": 7, "12.207": 8, "12.545": 8, "12.233": 9,
  "12.234": 10, "12.48": 11, "12.66": 0, "12.67": 1, "12.68": 2, "12.69": 3,
]
func isCodex(_ id: String?) -> Bool { id?.lowercased() == "com.openai.codex" }
func canSend(_ id: String?, _ text: String?, _ expected: String?, _ focused: Bool, _ valid: Bool)
  -> Bool
{
  guard focused, valid, isCodex(id), let expected = expected, !expected.isEmpty else {
    return false
  }
  return text == expected
}
func scene(_ mode: Int, _ id: String) -> Int {
  if mode != 0 { return mode }
  if isCodex(id) { return 2 }
  let s = id.lowercased()
  if s == "com.tencent.xinwechat" || s == "com.tencent.wechat" { return 7 }
  if s == "com.tencent.weworkmac" || s == "com.tencent.wework" { return 8 }
  if s == "com.apple.finder" {return 15}
  if s == "com.tencent.tenvideo" || s == "com.tencent.qqlive" {return 14}
  if s == "com.apple.music" { return 9 }
  if s == "com.apple.photos" { return 10 }
  for (i, names) in [
    (3, ["safari", "chrome", "firefox", "edgemac", "brave"]),
    (4, ["preview", "word", "pages", "acrobat"]), (5, ["keynote", "powerpoint"]),
    (6, ["quicktime", "vlc", "iina", "music"]),
  ] {
    if names.contains(where: s.contains) { return i }
  }
  return 1
}
typealias Stroke = (CGKeyCode, CGEventFlags)
func stroke(_ pair: Stroke) {
  for down in [true, false] {
    let e = CGEvent(keyboardEventSource: nil, virtualKey: pair.0, keyDown: down)
    e?.flags = pair.1
    e?.post(tap: .cghidEventTap)
  }
}
func focus() -> AXUIElement? {
  var v: CFTypeRef?
  guard
    AXUIElementCopyAttributeValue(
      AXUIElementCreateSystemWide(), kAXFocusedUIElementAttribute as CFString, &v) == .success,
    let v = v, CFGetTypeID(v) == AXUIElementGetTypeID()
  else { return nil }
  return (v as! AXUIElement)
}
func attr(_ el: AXUIElement, _ name: String) -> String? {
  var v: CFTypeRef?
  AXUIElementCopyAttributeValue(el, name as CFString, &v)
  return (v as? String) ?? (v as? NSAttributedString)?.string
}
let prefs = UserDefaults.standard
let workspace = NSWorkspace.shared
var front: NSRunningApplication? { workspace.frontmostApplication }
let manager = IOHIDManagerCreate(nil, 0)
class Controller: NSObject, NSMenuDelegate {
  let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
  let menu = NSMenu()
  let engine = AVAudioEngine()
  let speech = SFSpeechRecognizer(locale: Locale(identifier: "zh-CN"))
  var task: SFSpeechRecognitionTask?
  var request: SFSpeechAudioBufferRecognitionRequest?
  var target: AXUIElement?
  var pid: pid_t = 0
  var draftText: String?
  var draftUntil = Date.distantPast
  var serial = 0
  var listening = false
  var earlyFinal: String?
  var nativeRecording = false, nativeAvailable = false
  var mode: Int {
    get { config.mode }
    set {
      config.mode = newValue
      save()
    }
  }
  lazy var studio = Studio()
  lazy var draft = Draft()
  var localSession = false
  var mouse = false, reading = false, deferred = false, didHold = false
  var source = SourceLock(), gate = Gate()
  var testActions = [[Int]]()
  var queueTime = Date.distantPast
  var queueKey: String?, waiting: String?, tap: Timer?
  var sequence = 0, pressScene = 1, page = -1, cell = 4
  var panelOwner: pid_t?
  var session: Tree?, original: String?, selectedName = ""
  let selectionFrame=SelectionFrame()
  var selectionTree:Tree?
  var selectedRow:AXUIElement? { didSet { if selectedRow == nil {selectionTree=nil;selectionFrame.hide()} } }
  var mouseSpeed=0
  let grid = NSPanel(
    contentRect: NSRect(x: 0, y: 0, width: 390, height: 160),
    styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
  var learn: Int?

  var devices = Set<IOHIDDevice>()
  var active = false
  var last = "等待遥控器"
  var held: String?
  var browsing:Tree?
  var scrollOrigin:CGPoint?,scrollPoint:CGPoint?
  var restoreTimer:Timer?
  var scrollTicks=0
  var expectedInsertion:String?
  var timer: Timer?
  var owner: pid_t?
  let hud = NSPanel(
    contentRect: NSRect(x: 0, y: 0, width: 360, height: 56),
    styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
  enum Notice {
    case mode,record,transcribe,ready,queued,warning,info,done
    var symbol:String {
      switch self {
      case .mode:return "switch.2"
      case .record:return "mic.fill"
      case .transcribe:return "waveform"
      case .ready:return "text.bubble.fill"
      case .queued:return "clock.fill"
      case .warning:return "exclamationmark.triangle.fill"
      case .done:return "checkmark.circle.fill"
      case .info:return "info.circle.fill"
      }
    }
    var duration:Double {
      switch self {
      case .record:return 56
      case .transcribe,.queued:return 13
      case .mode,.done:return 1.5
      case .warning,.info:return 4.5
      case .ready:return 5
      }
    }
  }
  var showing:Notice?
  var hideTimer:Timer?
  var lastNoticeTime=Date.distantPast
  func note(_ text:String,_ kind:Notice = .warning) {
    if !simulation && localSession && draft.win.isVisible {
      draft.status.stringValue=text
      return
    }
    if !simulation && last==text && showing==kind && Date().timeIntervalSince(lastNoticeTime)<1.2 {return}
    if kind == .mode && hud.isVisible && showing != .mode {return}
    last=text
    lastNoticeTime=Date()
    showing=kind
    hideTimer?.invalidate()
    hud.level = .floating
    hud.ignoresMouseEvents = true
    hud.collectionBehavior = [.canJoinAllSpaces,.fullScreenAuxiliary,.ignoresCycle]
    hud.isOpaque=false
    hud.backgroundColor = .clear
    hud.hasShadow=true
    let screen=NSScreen.main ?? NSScreen.screens.first!
    let area=screen.visibleFrame
    let style=HUDStyle.current
    let bg=VoiceHUD.build(text,kind,style,area.width-32)
    hud.setFrame(NSRect(origin:style.origin(area,bg.frame.size),size:bg.frame.size),display:false)
    hud.contentView=bg
    hud.orderFrontRegardless()
    hideTimer=Timer.scheduledTimer(withTimeInterval:kind.duration,repeats:false){[weak self] _ in self?.hide()}
  }
  @objc func hide() {hideTimer?.invalidate();showing=nil;hud.orderOut(nil)}
  func start() {
    item.menu = menu
    updateMark()
    menu.delegate = self
    installHID()
    connect()
  }
  var sharedDevices = Set<IOHIDDevice>()
  var shared: Bool { !sharedDevices.isEmpty }
  var paused = false
  var systemVolumeKey:String?
  var filterPort: CFMachPort?
  var blocked = Set<Int64>()
  lazy var access = AccessPanel()
  func reset() {
    hide()
    if nativeRecording {
      nativeRecording = false
      if front?.processIdentifier == pid, let t = session, let now = Tree(), t.matches(now), let b = now.dictation(.cancel) {
        _ = AXUIElementPerformAction(b,"AXPress" as CFString)
      } else { note("已取消确认，请检查 Codex 原生录音") }
    }
    localSession = false
    gate = Gate()
    queueKey = nil
    sequence += 1
    waiting = nil
    tap?.invalidate()
    selectedRow = nil
    closePanel()
    session = nil
    original = nil
    draftText = nil
    target = nil
    endBrowsing()
    held = nil
    systemVolumeKey=nil
    timer?.invalidate()
    learn = nil
    cancel()
    draftUntil = .distantPast
  }
  func menuNeedsUpdate(_ menu: NSMenu) {
    menu.removeAllItems()
    func add(_ name: String, _ tag: Int, _ m: NSMenu) -> NSMenuItem {
      let a = m.addItem(withTitle: name, action: #selector(action(_:)), keyEquivalent: "")
      a.target = self
      a.tag = tag
      return a
    }
    func group(_ title: String) -> NSMenu {
      let m = NSMenu()
      let a = NSMenuItem()
      a.title = title
      a.submenu = m
      menu.addItem(a)
      return m
    }
    _ = add("打开 MiScenes 主窗口", 98, menu)
    _ = add(menuDescription + " · 设备详情", 87, menu)
    if !studio.undoStack.isEmpty { _ = add("撤销场景或映射修改", 84, menu) }
    if !studio.redoStack.isEmpty { _ = add("重做场景或映射修改", 85, menu) }
    if AXIsProcessTrusted() && isCodex(front?.bundleIdentifier) {
      _ = add("检查 Codex 控件", 86, menu)
      if !nativeRecording && !gate.pending && !listening { nativeAvailable = Tree()?.dictation(.start) != nil }
    }
    if speech != nil { _ = add("语音草稿", 88, menu) }
    _ = add("权限检查…", 89, menu)
    _ = add(last + "  ·  查看说明", 90, menu)
    if !AXIsProcessTrusted() { _ = add("打开辅助功能设置", 91, menu) }
    if IOHIDCheckAccess(kIOHIDRequestTypeListenEvent) != kIOHIDAccessTypeGranted {
      _ = add("打开输入监控设置", 92, menu)
    }
    if speech != nil
      && (AVCaptureDevice.authorizationStatus(for: .audio) != .authorized
        || SFSpeechRecognizer.authorizationStatus() != .authorized)
    {
      _ = add("启用麦克风与语音识别…", 93, menu)
    }
    if devices.isEmpty { _ = add("配对小米遥控器…", 94, menu) }
    _ = add(active ? "暂停并释放遥控器" : "启用遥控器", 95, menu)
    let m = group("场景 · " + scenes[config.index(front?.bundleIdentifier ?? "")])
    for i in scenes.indices { add(scenes[i], 400 + i, m).state = mode == i ? .on : .off }
    let l = group("学习按键")
    for i in keys.indices where i != 8 || speech != nil { _ = add(keys[i], 20 + i, l) }
    _ = add("恢复默认键位", 96, l)
    _ = add("唤起 Codex", 97, menu)
    _ = add("退出 MiScenes", 99, menu)
  }
  func openSettings(_ pane: String) {
    workspace.open(URL(string: "x-apple.systempreferences:" + pane)!)
  }
  @objc func action(_ a: NSMenuItem) {
    switch a.tag {
    case 84, 85: studio.history(a.tag == 84)
    case 87: NSApp.activate(ignoringOtherApps:true); studio.extra.show(2)
    case 86: probeCodex()
    case 98: studio.show()
    case 88: draft.show()
    case 400...448:
      mode = a.tag - 400
      if mode > 0 {
        config.selected = mode
        save()
      }

      reset()
      note(scenes[mode],.mode)
      if studio.win.isVisible { studio.render() }
    case 20...31:
      guard active && !devices.isEmpty else {
        note("请先连接并启用遥控器")
        return
      }
      reset()
      learn = a.tag - 20
      note("10 秒内按下「" + keys[learn!] + "」",.info)
      timer = Timer.scheduledTimer(withTimeInterval: 10, repeats: false) { _ in self.learn = nil }
    case 90:
      if let url = Bundle.main.url(forResource: "使用说明", withExtension: "txt") {
        workspace.open(url)
      }
    case 91, 92:
      openSettings(
        "com.apple.preference.security?Privacy_" + (a.tag == 91 ? "Accessibility" : "ListenEvent"))
    case 93:
      if AVCaptureDevice.authorizationStatus(for: .audio) == .notDetermined {
        AVCaptureDevice.requestAccess(for: .audio) { _ in }
      } else if AVCaptureDevice.authorizationStatus(for: .audio) != .authorized {
        openSettings("com.apple.preference.security?Privacy_Microphone")
      } else if SFSpeechRecognizer.authorizationStatus() == .notDetermined {
        SFSpeechRecognizer.requestAuthorization { _ in }
      } else {
        openSettings("com.apple.preference.security?Privacy_SpeechRecognition")
      }
    case 94: openSettings("com.apple.Bluetooth")
    case 95:
      paused = active
      if active { closeHID() } else { connect() }
    case 89: access.show()
    case 96:
      prefs.removeObject(forKey: "bindings")
      reset()
      note("已恢复默认键位",.done)
    case 97: codex()
    case 99: NSApp.terminate(nil)
    default: break
    }
  }
  func codex() {
    if let app = workspace.runningApplications.first(where: { isCodex($0.bundleIdentifier) }) {
      app.activate(options: [.activateAllWindows])
    } else if let url = workspace.urlForApplication(withBundleIdentifier: "com.openai.codex") {
      workspace.openApplication(at: url, configuration: .init())
    } else {
      note("未找到 Codex 桌面应用")
    }
  }
  func learnKey(_ code: String, _ down: Bool) {
    guard active else { return }
    var map = prefs.dictionary(forKey: "bindings") as? [String: Int] ?? [:]
    if down, let i = learn {
      map[code] = i
      prefs.set(map, forKey: "bindings")
      learn = nil
      timer?.invalidate()
      note(keys[i] + " · 已学习",.done)
      return
    }
  }
  func sameTarget() -> Bool {
    guard let a = target, let b = focus(), pid == front?.processIdentifier else { return false }
    return CFEqual(a, b)
  }
  func cancel() {
    earlyFinal = nil
    serial += 1
    if listening {
      engine.stop()
      engine.inputNode.removeTap(onBus: 0)
    }
    listening = false
    request?.endAudio()
    request = nil
    task?.cancel()
    task = nil
    refresh()
  }
  func begin() {
    if !localSession && config.native == true && isCodex(front?.bundleIdentifier) && pressScene == 2 {
      draftUntil = .distantPast
      nativeBegin()
      return
    }
    diagnose("voice begin local=\(localSession)")
    draftUntil = .distantPast
    guard AVCaptureDevice.authorizationStatus(for: .audio) == .authorized,
      SFSpeechRecognizer.authorizationStatus() == .authorized
    else {
      note("请在 Mi 菜单启用语音权限")
      return
    }
    guard let speech = speech, speech.isAvailable else {
      note("语音服务暂不可用")
      return
    }
    if !localSession {
      guard let app = front, owner == app.processIdentifier, let el = prepare(), editable(el) else {
        if isCodex(front?.bundleIdentifier), owner == front?.processIdentifier, let device = source.source, held != nil {
          draft.handoff(device)
        } else {
          note("请先聚焦普通输入框")
        }
        return
      }
      diagnose("voice target bound=\(session != nil) readable=\(original != nil)")
      target = el
      pid = app.processIdentifier
    }
    let node = engine.inputNode
    let fmt = node.outputFormat(forBus: 0)
    guard fmt.sampleRate > 0, fmt.channelCount > 0 else {
      note("未找到麦克风")
      return
    }
    let req = SFSpeechAudioBufferRecognitionRequest()
    if config.local && (session != nil || localSession) {
      guard speech.supportsOnDeviceRecognition else {
        note("本机识别不可用")
        return
      }
      req.requiresOnDeviceRecognition = true
    }
    req.shouldReportPartialResults = false
    request = req
    let token = serial
    task = speech.recognitionTask(with: req) { result, error in
      DispatchQueue.main.async {
        guard token == self.serial else { return }
        if let result = result, result.isFinal {
          if self.listening {
            self.earlyFinal = result.bestTranscription.formattedString
            diagnose("voice early final, waiting for release")
            return
          }
          diagnose("voice final")
          let str = result.bestTranscription.formattedString
          self.cancel()
          if self.localSession { self.draft.complete(str) } else { self.transcribed(str) }
        } else if let error = error, self.earlyFinal == nil {
          diagnose("voice error code=\((error as NSError).code)")
          if self.localSession { self.draft.status.stringValue = "听写中断，请重试。" }
          self.reset()
          self.note("听写中断，请重试")
        }
      }
    }
    node.installTap(onBus: 0, bufferSize: 1024, format: fmt) { buffer, _ in req.append(buffer) }
    listening = true
    do {
      try engine.start()
      diagnose("voice recording")
      note("正在听写 · Mac 默认输入 · 松开转写",.record)
      updateMark()
    } catch {
      cancel()
      note("麦克风启动失败")
    }
    DispatchQueue.main.asyncAfter(deadline: .now() + 55) {
      if token == self.serial && self.listening {
        self.reset()
        self.draft.cancel()
        self.note("听写超时")
      }
    }
  }
  func finish() {
    diagnose("voice release")
    gate.start()
    engine.stop()
    engine.inputNode.removeTap(onBus: 0)
    listening = false
    request?.endAudio()
    refresh()
    note("正在转写…",.transcribe)
    if let ready = earlyFinal {
      cancel()
      if localSession { draft.complete(ready) } else { transcribed(ready) }
      return
    }
    let token = serial
    DispatchQueue.main.asyncAfter(deadline: .now() + 12) {
      if token == self.serial {
        self.reset()
        self.note("转写超时")
      }
    }
  }
}
if CommandLine.arguments.contains("--test") {
  logicChecks()
  precondition(
    scene(0, "com.openai.codex") == 2 && scene(0, "com.apple.Safari") == 3 && scene(4, "Codex") == 4
  )
  precondition(defaults["12.207"] == 8 && winAction(2,5,0)==35 && winAction(3,7,0)==101)
  for s in 1...6 { for k in keys.indices { _ = winAction(s,k,0) } }
  precondition(scene(0, "other.codex") == 1 && scene(0, "com.apple.iWork.Keynote") == 5)
  precondition(winAction(5,0,0)==2 && winAction(6,4,0)==15 && winAction(4,1,0)==12)
  for mask in 0..<16 {
    let allowed = canSend(
      mask & 1 == 1 ? "com.openai.codex" : "other", mask & 2 == 2 ? "草稿" : "改写", "草稿",
      mask & 4 == 4, mask & 8 == 8)
    precondition(allowed == (mask == 15))
  }
  print("PASS scene selection, HID defaults, 72 mapping lookups, 16 send conditions")
  exit(0)
}
let app = NSApplication.shared
if CommandLine.arguments.contains("--bench") {
  app.setActivationPolicy(.accessory)
  bench.start()
  app.run()
  exit(0)
}
let controller = Controller()
app.setActivationPolicy(.accessory)
if CommandLine.arguments.contains("--editor-check") {
  guard AXIsProcessTrusted(),let app = front,app.bundleIdentifier == "local.miscenes.editorfixture",
    app.bundleURL?.lastPathComponent == "Editor.app",let t = Tree() else {
      diagnose("fixture unavailable");exit(2)
    }
  diagnose("fixture editors=\(t.editors.count) options=\(t.choices.count) card=\(t.card != nil)")
  guard let e = t.editor(), let f = focus(), CFEqual(e,f), (attr(e,"AXValue") ?? "").isEmpty else {
    diagnose("fixture focus unavailable"); exit(2)
  }
  let pid = app.processIdentifier
  let sample = "本地语音校验一二三"
  controller.target = e
  controller.pid = pid
  controller.owner = pid
  controller.session = t
  controller.original = attr(e,"AXValue")
  controller.gate.start()
  controller.transcribed(sample)
  RunLoop.current.run(until:Date().addingTimeInterval(3.1))
  let match = attr(e,"AXValue") == sample && controller.draftText == sample && !controller.gate.queued && !controller.gate.consumed
  diagnose("fixture production readback=\(match)")
  if CommandLine.arguments.contains("--local-confirm") {
    guard match,controller.sameTarget(),front?.bundleIdentifier=="local.miscenes.editorfixture" else {exit(3)}
    controller.active=true
    let key=t.card==nil ? "7.62":"7.40"
    guard prefs.dictionary(forKey:"bindings")?[key]==nil,config.get(0,4,0)==nil else {exit(4)}
    controller.input(key,true,164);controller.input(key,false,164)
    RunLoop.current.run(until:Date().addingTimeInterval(0.5))
    guard controller.gate.consumed else {exit(5)}
    controller.confirm()
    diagnose("fixture confirm consumed=true")
  }
  exit(match ? 0 : 1)
}
if CommandLine.arguments.contains("--paste-check") {
  let menu = NSMenu(), edit = NSMenu()
  menu.addItem(withTitle:"MiScenes",action:nil,keyEquivalent:"").submenu = NSMenu()
  let root = menu.addItem(withTitle:"编辑",action:nil,keyEquivalent:"")
  root.submenu = edit
  edit.addItem(withTitle:"粘贴",action:#selector(NSText.paste(_:)),keyEquivalent:"v")
  app.mainMenu = menu
  _ = NSEvent.addLocalMonitorForEvents(matching:.keyDown) { event in
    if event.keyCode == 9 { diagnose("paste key received command=\(event.modifierFlags.contains(.command))") }
    return event
  }
  let d = controller.draft
  DispatchQueue.main.async {
    d.show()
    d.win.makeFirstResponder(d.text)
  }
  DispatchQueue.main.asyncAfter(deadline:.now()+0.65) {
  let pid = ProcessInfo.processInfo.processIdentifier
  let sample = "本地语音校验一二三"
  diagnose("paste preflight key=\(d.win.isKeyWindow) focused=\(d.win.firstResponder === d.text) active=\(front?.processIdentifier == pid) items=\(NSPasteboard.general.pasteboardItems?.count ?? 0)"); let sent = pasteOnce(sample,pid) { d.win.isKeyWindow && d.win.firstResponder === d.text && d.text.string.isEmpty }
  DispatchQueue.main.asyncAfter(deadline:.now()+1.3) {
  diagnose("voice local paste check dispatch=\(sent) exact=\(d.text.string == sample)")
  exit(d.text.string == sample ? 0 : 1)
  }
  }
  app.run()
  exit(1)
}
if CommandLine.arguments.contains("--sidebar-check") {
  guard AXIsProcessTrusted(),isCodex(front?.bundleIdentifier),let pid=front?.processIdentifier,
    let t=Tree(),t.card==nil,t.choices.isEmpty,t.sidebarButtons.count==1 else {exit(2)}
  controller.owner=pid
  if CommandLine.arguments.contains("--holds") {
    func wait(_ seconds:Double) {RunLoop.current.run(until:Date().addingTimeInterval(seconds))}
    func current()->Tree? {
      guard front?.processIdentifier==pid,let tree=Tree(),CFEqual(tree.window,t.window),
        tree.card==nil,tree.choices.isEmpty,tree.sidebarButtons.count==1 else {return nil}
      return tree
    }
    func sidebar(_ visible:Bool) {
      guard let tree=current() else {exit(6)}
      if tree.expanded != visible {
        controller.toggleSidebar(tree)
        wait(0.85)
      }
      guard current()?.expanded==visible else {exit(7)}
    }
    func hold(_ key:Int,_ duration:Double,_ list:Bool) {
      guard let first=current(),first.expanded==list else {exit(6)}
      let code=key==0 ? "7.82":"7.81"
      let middle=first.region.flatMap(bounds)?.midY ?? bounds(first.window)?.midY ?? 0
      let markers=first.sections.compactMap { el in verticalPosition(el).map{(el,$0)} }
        .sorted{abs($0.1-middle)<abs($1.1-middle)}.prefix(7)
      func delta()->String {
        let ds=markers.compactMap { el,y in verticalPosition(el).map {Int(($0-y).rounded())} }.sorted()
        return ds.isEmpty ? "unknown":String(ds[ds.count/2])
      }
      func index()->Int {
        guard let row=controller.selectedRow ?? first.currentRow else {return -1}
        return first.rows.firstIndex{CFEqual(row,$0)} ?? -1
      }
      let initial=index()
      var times=[Int](),rows=[Int]()
      controller.held=code
      let start=ProcessInfo.processInfo.systemUptime
      func move() {
        guard front?.processIdentifier==pid else {controller.timer?.invalidate();return}
        times.append(Int(((ProcessInfo.processInfo.systemUptime-start)*1000).rounded()))
        controller.navigate(key,false)
        if list {rows.append(index())}
      }
      move()
      controller.repeatNavigation(start,code,move)
      wait(max(0,duration-(ProcessInfo.processInfo.systemUptime-start)))
      let ticks=controller.scrollTicks
      controller.held=nil;controller.timer?.invalidate();controller.endBrowsing()
      let n=times.count
      wait(0.15)
      let before=list ? String(index()):delta()
      wait(0.47)
      let after=list ? String(index()):delta()
      diagnose("hold check expanded=\(list) key=\(key) seconds=\(duration) ticks=\(ticks) ms=\(times) initial=\(initial) rows=\(rows) markers=\(markers.count) settled=\(before) final=\(after) stopped=\(times.count==n && before==after && after != "unknown")")
    }
    sidebar(true)
    guard let list=current(),list.rows.count>=2 else {sidebar(t.expanded);exit(8)}
    let atBottom=list.currentRow.map{CFEqual($0,list.rows.last!)} ?? false
    let first=atBottom ? 0:1
    hold(first,0.12,true);hold(1-first,0.12,true)
    hold(0,1.2,true);hold(1,1.2,true)
    sidebar(false)
    hold(0,0.12,false);hold(1,0.12,false);hold(0,1.2,false);hold(1,1.2,false)
    sidebar(t.expanded)
    diagnose("hold check restored=\(current()?.expanded==t.expanded)")
    exit(0)
  }
  guard !t.rows.isEmpty else {exit(2)}
  for key in [2,0,1,2,1] {
    guard front?.processIdentifier==pid,let tree=Tree(),tree.card==nil else {exit(3)}
    if key==2 || !tree.expanded || key==1 {
      controller.navigate(key,false)
      RunLoop.current.run(until:Date().addingTimeInterval(1))
    }
    diagnose("nav check key=\(key) expanded=\(Tree()?.expanded == true) selected=\(controller.selectedRow != nil)")
    if key==2 && tree.expanded && Tree()?.expanded != false {exit(4)}
  }
  exit(0)
}
if CommandLine.arguments.contains("--inspect-codex") {
  guard AXIsProcessTrusted(), isCodex(front?.bundleIdentifier) else { exit(2) }
  controller.probeCodex()
  exit(0)
}
if CommandLine.arguments.contains("--smoke") {
  app.finishLaunching()
  controller.access.show()
  precondition(
    controller.access.buttons.count == 5
      && controller.access.buttons.prefix(4).enumerated().allSatisfy {
        $0.element.isHidden == AccessState.current.flags[$0.offset]
      })
  controller.access.window.close()
  precondition(controller.access.buttons[4].tag == 4 && controller.access.buttons[4].isHidden == (AccessState.current.battery.presentation.1 == nil))
  precondition(BatteryPermission(authorization:.notDetermined,enabled:false,available:false,value:nil).presentation.1=="请求授权…")
  precondition(BatteryPermission(authorization:.denied,enabled:true,available:false,value:nil).presentation.1=="打开设置…")
  precondition(BatteryPermission(authorization:.restricted,enabled:true,available:true,value:nil).presentation.1==nil)
  precondition(BatteryPermission(authorization:.allowedAlways,enabled:false,available:false,value:nil).presentation.1=="启用读取")
  precondition(BatteryPermission(authorization:.allowedAlways,enabled:true,available:false,value:nil).presentation.0.contains("等待设备"))
  precondition(BatteryPermission(authorization:.allowedAlways,enabled:true,available:true,value:nil).presentation.1=="读取电量")
  precondition(BatteryPermission(authorization:.allowedAlways,enabled:true,available:true,value:85).presentation.0.contains("85%"))
  print("PASS five permission rows, seven Bluetooth states and status flags")
  controller.studio.show()
  controller.studio.win.displayIfNeeded()
  windowChecks(controller)
  checks03(controller)
  controller.menuNeedsUpdate(controller.menu)
  let groups = controller.menu.items.compactMap { $0.submenu }
  precondition(
    groups.count == 2 && groups[0].items.count == scenes.count && groups[1].items.count >= 12)
  precondition(Bundle.main.url(forResource: "使用说明", withExtension: "txt") != nil)
  precondition(!controller.active && controller.request == nil)
  screenshots(controller)
  print("PASS AppKit menu, resources, idle state")
  exit(0)
}
controller.start()
controller.studio.show()
controller.access.update(true)
if AccessState.current.missing { controller.access.show() }
Timer.scheduledTimer(withTimeInterval: 2, repeats: true) { _ in
  let access = AccessState.current
  if access != controller.access.state { controller.access.update(true) }
  if !access.input && controller.active { controller.closeHID() }
  if access.control && controller.active { controller.setFilter() }
}

workspace.notificationCenter.addObserver(
  forName: NSWorkspace.didActivateApplicationNotification, object: nil, queue: .main
) { _ in
  controller.reset()
  controller.reading = false
}
app.run()
