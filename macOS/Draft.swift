import Cocoa
import Speech

// A local, editable scratchpad. Its confirmation never invokes an external application.
final class Draft: NSObject, NSWindowDelegate, NSTextViewDelegate {
  let win = NSWindow(
    contentRect: NSRect(x: 0, y: 0, width: 604, height: 413),
    styleMask: [.titled, .closable, .miniaturizable], backing: .buffered, defer: false)
  let text = NSTextView()
  var status = NSTextField()
  var mockFocus = false
  var focused: Bool { simulation ? mockFocus : win.isKeyWindow }
  var locking = false
  var original = "", verified: String?
  var until = Date.distantPast
  var keyDownAt: Date?
  var pendingHold: Timer?
  var inputOwner: Int?
  var count = 0
  override init() {
    super.init()
    win.title = "MiScenes  ·  语音草稿"
    win.isReleasedWhenClosed = false
    win.delegate = self
    win.center()
    let v = Surface(frame: win.contentView!.bounds)
    win.contentView = v
    v.text("语音草稿", 19, 16, 230, 21, .semibold)
    v.text("Mac 默认麦克风  ·  普通话", 285, 22, 297, 13, .medium, .secondaryLabelColor).alignment = .right
    status = v.text("按住话筒说话，松开转写。确认只在本窗口生效。", 20, 56, 566, 13, .medium, accent)
    let card = v.box(18, 92, 568, 238)
    let scroll = NSScrollView(frame: card.bounds.insetBy(dx: 12, dy: 12))
    scroll.hasVerticalScroller = true
    scroll.drawsBackground = false
    text.frame = scroll.contentView.bounds
    text.autoresizingMask = [.width]
    text.isRichText = false
    text.drawsBackground = false
    text.font = .systemFont(ofSize: 17)
    text.delegate = self
    text.allowsUndo = true
    text.textContainer?.widthTracksTextView = true
    text.isHorizontallyResizable = false
    text.isVerticallyResizable = true
    scroll.documentView = text
    card.addSubview(scroll)
    for (n, name) in ["权限检查", "清空", "复制草稿", "仅本地确认"].enumerated() {
      let b = v.btn(
        name, n, [18, 146, 324, 452][n], 352, n == 3 ? 134 : 116, "", n == 3 ? 2 : 0, 38)
      b.target = self
      b.action = #selector(click(_:))
    }
  }
  func show() {
    controller.reset()
    win.makeKeyAndOrderFront(nil)
    NSApp.activate(ignoringOtherApps: true)
  }
  func windowDidResignKey(_ n: Notification) { cancel() }
  func textDidChange(_ n: Notification) {
    if !locking {
      cancel()
      status.stringValue = "内容已编辑，已取消待确认请求。"
    }
  }
  func cancel() {
    pendingHold?.invalidate()
    keyDownAt = nil
    verified = nil
    until = .distantPast
    inputOwner = nil
    if controller.localSession { controller.reset() }
  }
  @objc func click(_ b: NSButton) {
    switch b.tag {
    case 0: controller.access.show()
    case 1:
      cancel()
      text.string = ""
      status.stringValue = "已清空"
    case 2:
      NSPasteboard.general.clearContents()
      NSPasteboard.general.setString(text.string, forType: .string)
      status.stringValue = "已复制到剪贴板"
    default: accept()
    }
  }
  func startLocal() {
    guard focused, keyDownAt != nil, !controller.gate.pending, !controller.listening else { return }
        original = text.string
        verified = nil
        controller.gate = Gate()
        controller.localSession = true
        controller.begin()
        if controller.listening {
          status.stringValue = "正在使用 Mac 麦克风，松开话筒结束。"
          diagnose("draft recording")
        } else {
          controller.localSession = false
          status.stringValue = controller.last
        }
  }
  func handoff(_ device: Int) {
    cancel()
    show()
    inputOwner = device
    keyDownAt = Date()
    status.stringValue = "无法核实会话，继续按住以录制本地草稿。"
    pendingHold = Timer.scheduledTimer(withTimeInterval: 0.2, repeats: false) { _ in
      guard self.focused, NSApp.isActive, self.inputOwner == device else {
        self.cancel()
        return
      }
      self.startLocal()
    }
  }
  func receive(_ key: Int, _ down: Bool, _ device: Int) {
    guard (inputOwner == nil || inputOwner == device) && win.isKeyWindow else { return }
    if key == 5 && down {
      cancel()
      text.deleteBackward(nil)
      return
    }
    if key == 4 && down {
      accept()
      return
    }
    guard key == 8 else { return }
    if down {
      guard keyDownAt == nil else { return }
      inputOwner = device
      keyDownAt = Date()
      pendingHold = Timer.scheduledTimer(withTimeInterval: 0.35, repeats: false) { _ in
        guard self.win.isKeyWindow, !controller.gate.pending else { return }
        self.startLocal()
      }
    } else if let start = keyDownAt {
      pendingHold?.invalidate()
      keyDownAt = nil
      if controller.listening && controller.localSession {
        controller.finish()
        status.stringValue = "正在转写，可按 OK 或短按话筒确认一次。"
        diagnose("draft processing")
      } else if shortMic(Date().timeIntervalSince(start)) {
        accept()
      }
      if !controller.gate.pending { inputOwner = nil }
    }
  }
  func complete(_ str: String) {
    guard focused, controller.localSession, controller.gate.pending, !str.isEmpty,
      text.string == original
    else {
      cancel()
      return
    }
    locking = true
    text.string = original + str
    locking = false
    verified = text.string
    until = Date().addingTimeInterval(60)
    controller.gate.pending = false
    inputOwner = nil
    status.stringValue = "草稿已生成。按 OK 或短按话筒仅在本地确认。"
    diagnose("draft ready queued=\(controller.gate.queued)")
    if controller.gate.queued { accept() }
  }
  func accept() {
    guard focused, controller.localSession else { return }
    if controller.gate.pending {
      guard !controller.gate.queued else { return }
      controller.gate.ask()
      status.stringValue = "已记录一次确认，等待转写。"
      diagnose("draft queued")
      return
    }
    guard let result = verified, text.string == result, Date() < until else { return }
    controller.gate.queued = true
    guard controller.gate.take(true) else { return }
    count += 1
    status.stringValue = "已在本地确认，未向其他应用发送。"
    diagnose("draft local confirmation")
    verified = nil
    controller.localSession = false
    inputOwner = nil
  }
}
