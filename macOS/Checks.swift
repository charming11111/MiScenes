import Cocoa

func logicChecks() {
  checks04()
  let gaps=[0.5,1.0,1.8,2.8].map {gradedInterval(0.13,$0)}
  precondition(gaps[0]>gaps[1] && gaps[1]>gaps[2] && gaps[2]>gaps[3])
  precondition(gradedInterval(0.06,3)==0.035)
  try! updateChecks()
  precondition(navigationInterval(0.3)==0.09 && navigationInterval(0.649)==0.09 && navigationInterval(0.65)==0.06 && navigationInterval(15)==nil)
  precondition(submitLabel("引导",false) && submitLabel("Steer",false) && !submitLabel("引导",true) && !submitLabel("停止",false) && !submitLabel("Next",false) && submitLabel("下一题",true))
  precondition(predictedInsertion("甲乙","中",NSRange(location:1,length:0))=="甲中乙")
  precondition(predictedInsertion("甲乙","中",NSRange(location:1,length:1))=="甲中")
  precondition(predictedInsertion("甲","中",NSRange(location:3,length:0))==nil)
  print("PASS navigation repeat, Codex submit roles and exact selection replacement")
  precondition(threadButton(["sidebar-item","row-jglhIe"]))
  precondition(!threadButton(["sidebar-item","sidebar-row-focus"]))
  precondition(!threadButton(["row-jglhIe"]))
  print("PASS Codex thread buttons and exclusion of project controls")
  let id = UUID().uuidString
  for prefix in ["app://desktop/local/", "app://desktop/#/local/", "codex://threads/", "/thread/"] {
    precondition(conversationRoute(prefix + id))
  }
  for invalid in ["/local/new", "/local/entities", "/local/" + id + "/more", "/?x=/local/" + id] {
    precondition(!conversationRoute(invalid))
  }
  print("PASS Codex conversation routes and invalid paths")
  precondition(!validRemoteUsage(7, UInt32.max))
  for (n, i) in [
    (82, 0), (81, 1), (80, 2), (79, 3), (40, 4), (241, 5), (101, 7), (62, 8), (128, 9), (129, 10),
  ] {
    let keys = decoded(1, [1, 0, 0, UInt8(n), 0, 0, 0, 0, 0])
    precondition(keys.count == 1 && defaults[keys.first!] == i)
  }
  precondition(decoded(1, [UInt8](repeating: 0, count: 9)).isEmpty)
  print("PASS synthetic 00A4 reports, release and array filter")
  precondition(shortMic(0.1) && !shortMic(0.35) && !shortMic(1))
  precondition(shortcut("⌘C|8|1048576")?.1 == .maskCommand)
  precondition(shortcut("无动作") == nil)
  var override=Config()
  override.bindings["0/0/0"]=["复制"]
  override.bindings["3/0/0"]=["粘贴"]
  precondition(override.resolved(3,0,0)==["复制"] && override.valid)
  precondition(appID("启动 Safari|app|com.apple.Safari")=="com.apple.Safari")
  var cfg = Config()
  cfg.bindings[cfg.path(2, 0, 0)] = ["复制", "等待 300 毫秒", "粘贴"]
  precondition(cfg.create("副本", copy: true) && cfg.mode == 0)
  precondition(cfg.get(builtin.count, 0, 0) == cfg.get(2, 0, 0))
  cfg.associations["demo"] = builtin.count
  precondition(
    cfg.index("demo") == builtin.count && cfg.index("com.tencent.xinWeChat") == 7
      && cfg.index("com.tencent.WeWorkMac") == 8)
  cfg.mode = 1
  precondition(cfg.index("demo") == 1)
  let decoded = try! JSONDecoder().decode(Config.self, from: JSONEncoder().encode(cfg))
  precondition(decoded.bindings == cfg.bindings && decoded.names == cfg.names)
  cfg.remove()
  precondition(cfg.associations.isEmpty && cfg.names == builtin)
  var lock = SourceLock()
  precondition(lock.accept(4, false) && !lock.accept(164, true) && lock.accept(164, false))
  for count in 0...4 {
    for valid in [true, false] {
      var g = Gate()
      g.start()
      for _ in 0..<count { g.ask() }
      precondition(g.take(valid) == (valid && count > 0))
      precondition(!g.take(true))
    }
  }
  precondition(pages.allSatisfy { $0.count == 9 })
  print("PASS copy, delete, association, JSON roundtrip, dual source lock, 10 queue cases")
}
func windowChecks(_ c: Controller) {
  let ui = c.studio
  func click(_ tag: Int) {
    let b = NSButton()
    b.tag = tag
    ui.click(b)
  }
  precondition(ui.win.isVisible && ui.buttons.count >= 11)
  (ui.scroll.documentView as! NSTableView).selectRowIndexes(
    IndexSet(integer: 2), byExtendingSelection: false)
  precondition(config.mode == 0 && config.selected == 3)
  click(7)
  click(104)
  precondition(config.mode == 4)
  click(200)
  click(301)
  ui.popup.selectItem(withTitle: "下一标签")
  click(11)
  click(14)
  precondition(config.get(4, 0, 1) == ["下一标签"])
  click(13)
  precondition(config.get(4, 0, 1) == nil)
  click(6)
  click(102)
  click(204)
  ui.flash(4, true)
  precondition(ui.feedback.stringValue.contains("确定"))
  ui.flash(4, false)
  c.panelKey(7)
  c.panelKey(7)
  precondition(c.page == 1 && c.cell == 4)
  c.panelKey(0)
  precondition(c.cell == 1)
  c.panelKey(5)
  precondition(c.page < 0)
  c.active = true
  config.mode = 3
  c.input("7.82", true, 4)
  c.input("7.81", true, 164)
  c.input("7.81", false, 164)
  precondition(c.held == "7.82" && c.testActions.isEmpty)
  c.input("7.82", false, 4)
  precondition(c.testActions == [[0, 3, 0]])
  config.bindings["3/1/1"] = ["复制"]
  for _ in 0..<2 {
    c.input("7.81", true, 164)
    c.input("7.81", false, 164)
  }
  precondition(c.testActions.last == [1, 3, 1])
  config.bindings["3/2/2"] = ["粘贴"]
  c.input("7.80", true, 4)
  c.timer?.fire()
  c.input("7.80", false, 4)
  precondition(c.testActions.last == [2, 3, 2])
  c.gate.start()
  for _ in 0..<2 {
    c.input("7.40", true, 4)
    c.input("7.40", false, 4)
  }
  precondition(c.gate.take(true) && !c.gate.take(true))
  if c.speech != nil {
    c.gate.start()
    c.input("12.207", true, 4)
    c.queueTime = Date().addingTimeInterval(-1)
    c.input("12.207", false, 4)
    precondition(!c.gate.queued)
    c.input("12.207", true, 4)
    c.input("12.207", false, 4)
    precondition(c.gate.queued)
  }
  c.active = false
  c.reset()
  config = Config()
  ui.render()
  print(
    "PASS HID dispatch, busy rejection, idle handover, tap/double/hold, queued OK and mic duration")
  let win = NSWindow(
    contentRect: NSRect(x: 0, y: 0, width: 400, height: 200), styleMask: [.titled],
    backing: .buffered, defer: false)
  win.title = "离线模拟 · 不联网"
  win.isReleasedWhenClosed = false
  let field = NSTextField(frame: NSRect(x: 20, y: 70, width: 300, height: 35))
  win.contentView?.addSubview(field)
  win.makeKeyAndOrderFront(nil)
  win.makeFirstResponder(field)
  for mask in 0..<32 {
    var g = Gate()
    g.start()
    if mask & 1 != 0 {
      g.ask()
      g.ask()
    }
    let before = "本地草稿"
    field.stringValue = mask & 2 != 0 ? before : "已改变"
    let ok = canSend("com.openai.codex", field.stringValue, before, mask & 4 != 0, mask & 8 != 0)
    let success = g.take(ok && mask & 16 != 0)
    precondition(success == (mask == 31) && !g.take(true))
  }
  win.orderOut(nil)
  if let path = ProcessInfo.processInfo.environment["MI_PREVIEW"], let view = ui.win.contentView,
    let bitmap = view.bitmapImageRepForCachingDisplay(in: view.bounds)
  {
    view.cacheDisplay(in: view.bounds, to: bitmap)
    try! bitmap.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path))
  }
  print(
    "PASS local NSWindow, smart/fixed, custom gesture, remote feedback, panel, 32 simulated confirmations"
  )
}
func screenshots(_ c: Controller) {
  guard let dir = ProcessInfo.processInfo.environment["MI_SCREENS"] else { return }
  let ui = c.studio
  markPreview(dir)
  levels.percent = 85
  c.active = true
  defer { levels.percent = nil; c.active = false }
  func capture(_ name: String, _ w: NSWindow) {
    w.displayIfNeeded()
    let v = w.contentView!
    v.layoutSubtreeIfNeeded()
    v.displayIfNeeded()
    let b = v.bitmapImageRepForCachingDisplay(in: v.bounds)!
    v.cacheDisplay(in: v.bounds, to: b)
    try! b.representation(using: .png, properties: [:])!.write(
      to: URL(fileURLWithPath: dir + "/" + name + ".png"))
  }
  for place in 0...3 {for large in [true,false] {for opacity in 0...2 {
    let style=HUDStyle(placement:place,large:large,opacity:opacity)
    let area=CGRect(x:-1280,y:100,width:1280,height:640)
    let view=VoiceHUD.build("正在听写",.record,style,area.width-32)
    precondition(area.contains(CGRect(origin:style.origin(area,view.frame.size),size:view.frame.size)))
    precondition(view.bounds.width<=308 && view.bounds.height<=64 && style.alpha>=0.74)
  }}}
  print("PASS 24 HUD combinations and secondary screen bounds")
  for theme in ["light", "dark"] {
    NSApp.appearance = NSAppearance(named: theme == "light" ? .aqua : .darkAqua)
    let pre = theme + "-"
    c.draft.show()
    c.draft.text.string = ""
    c.draft.status.stringValue = "按住话筒说话，松开转写。确认只在本窗口生效。"
    capture(pre + "draft", c.draft.win)
    c.draft.win.close()
    config = Config()
    ui.win.setContentSize(NSSize(width: 1020, height: 666))
    ui.key = 4
    ui.gesture = 0
    ui.render()
    ui.connection.stringValue = "共享 · 1 台"
    ui.connection.textColor = .systemGreen
    capture(pre + "main", ui.win)
    ui.key = 8
    ui.render()
    capture(pre + "voice", ui.win)
    ui.key = 0
    ui.render()
    ui.steps = ["复制", "等待 300 毫秒", "粘贴"]
    ui.stepIndex = 1
    ui.render(true)
    capture(pre + "mapping", ui.win)
    ui.win.setContentSize(NSSize(width: 850, height: 602))
    ui.render(true)
    capture(pre + "small", ui.win)
    c.access.show()
    capture(pre + "permissions", c.access.window)
    c.access.window.close()
    for (i, key) in ["scene", "tiles", "device", "version", "floating"].enumerated() {
      ui.extra.show(i)
      capture(pre + key, ui.extra.win)
    }
    ui.extra.win.close()
    c.panelKey(7)
    capture(pre + "panel", c.grid)
    c.closePanel()
    for (id,text,kind) in [("record","正在听写 · Mac 默认输入 · 松开转写",Controller.Notice.record),
      ("ready","核对后按确定或轻点话筒提交",.ready),
      ("error","目标或草稿变化 · 未发送，文字保存在菜单栏「语音草稿」",.warning)] {
      c.note(text,kind)
      precondition(c.hud.ignoresMouseEvents && !c.hud.isKeyWindow && c.hud.styleMask.contains(.nonactivatingPanel))
      capture(pre+"hud-"+id,c.hud)
      c.hide()
    }
    c.note("已切换至鼠标模式",.mode)
    capture(pre + "hud", c.hud)
    c.hide()
  }
}
func checks03(_ c: Controller) {
  for state in RemoteMark.allCases { precondition(state.image.isTemplate && state.image.size == NSSize(width:23,height:18)) }
  c.updateMark()
  precondition(c.item.button?.title == "" && c.item.button?.image?.isTemplate == true)
  print("PASS menu template, dimensions and icon-only status")
  let stamps = MatchBuffer()
  let key = Stamp(time: 125, code: 36, down: true)
  stamps.put(key)
  precondition(!stamps.match(Stamp(time: 126, code: 36, down: true), wait: 0))
  precondition(!stamps.match(Stamp(time: 125, code: 36, down: false), wait: 0))
  precondition(stamps.match(key, wait: 0) && stamps.matched(key) && !stamps.matched(key))
  let u = c.studio
  u.key = 0
  u.steps = ["复制", "等待 300 毫秒", "粘贴"]
  u.stepIndex = 1
  func press(_ i: Int) {
    let b = NSButton()
    b.tag = i
    u.click(b)
  }
  press(30)
  precondition(u.steps.first == "等待 300 毫秒")
  press(31)
  press(32)
  precondition(u.steps.count == 4)
  press(33)
  precondition(u.steps.count == 3)
  var x = Config()
  x.tiles = ["0/0": "粘贴"]
  precondition(x.valid)
  x.mode = 101
  precondition(!x.valid)
  let d = c.draft
  d.show()
  precondition(d.win.isVisible)
  d.mockFocus = true
  for k in 0...2 {
    d.original = ""
    d.text.string = ""
    c.localSession = true
    c.gate.start()
    if k > 0 {
      d.accept()
      d.accept()
    }
    if k == 2 { d.text.string = "改动" }
    d.complete("离线草稿")
    if k == 0 {
      precondition(d.count == 0)
      d.accept()
      d.accept()
    }
    precondition(d.count == (k == 0 ? 1 : 2))
  }
  d.handoff(12)
  d.cancel()
  precondition(d.keyDownAt == nil && d.inputOwner == nil && !c.listening)
  print("PASS early release cancels local handoff")
  c.gate.start()
  c.gate.ask()
  d.text.string = "旧草稿"
  c.rescue("本地转写","无法核对写入")
  precondition(d.text.string == "旧草稿\n本地转写" && !c.gate.pending && !c.gate.queued && c.draftText == nil)
  print("PASS preserve transcript and cancel pending confirmation")
  for n in [0,20,21,79,80,85,100] {
    u.batteryBadge.value = n
    precondition(!u.batteryBadge.isHidden && batteryBand(n) == (n < 21 ? 0 : n > 79 ? 2 : 1))
  }
  u.batteryBadge.value = nil
  precondition(u.batteryBadge.isHidden)
  print("PASS battery threshold bands and hidden unknown state")
  d.mockFocus = false
  d.win.close()
  c.reset()
  u.show()
  print(
    "PASS exact event correlation, sequence reorder, invalid config, local delayed draft, single confirmation and changed draft cancellation"
  )
}
