import Cocoa
import IOKit.hid
import Speech
import CoreBluetooth

struct BatteryPermission: Equatable {
  let authorization: CBManagerAuthorization
  let enabled: Bool
  let available: Bool
  let value: Int?
  var presentation: (String,String?) {
    switch authorization {
    case .notDetermined: return ("待授权","请求授权…")
    case .denied: return ("未开启","打开设置…")
    case .restricted: return ("系统限制",nil)
    case .allowedAlways:
      if !enabled {return ("已授权 · 未启用","启用读取")}
      if !available {return ("已授权 · 等待设备",nil)}
      if let n=value {return ("已授权 · "+String(n)+"%","刷新电量")}
      return ("已授权 · 暂无读数","读取电量")
    @unknown default: return ("状态未知",nil)
    }
  }
}

struct AccessState: Equatable {
  let input: Bool
  let control: Bool
  let mic: AVAuthorizationStatus
  let speech: SFSpeechRecognizerAuthorizationStatus
  let battery:BatteryPermission
  static var current: Self {
    AccessState(
      input: IOHIDCheckAccess(kIOHIDRequestTypeListenEvent) == kIOHIDAccessTypeGranted,
      control: AXIsProcessTrusted(), mic: AVCaptureDevice.authorizationStatus(for: .audio),
      speech: SFSpeechRecognizer.authorizationStatus(),
      battery:BatteryPermission(authorization:CBManager.authorization,enabled:prefs.bool(forKey:"readBattery"),
        available:levels.supported,value:levels.percent))
  }
  var flags: [Bool] { [input, control, mic == .authorized, speech == .authorized, battery.authorization == .allowedAlways] }
  var missing: Bool { !flags.prefix(4).allSatisfy { $0 } || (battery.enabled && !flags[4]) }
}
final class AccessPanel: NSObject, NSWindowDelegate {
  let window = NSWindow(
    contentRect: NSRect(x: 0, y: 0, width: 640, height: 553), styleMask: [.titled, .closable],
    backing: .buffered, defer: false)
  var state: AccessState?
  let titles = ["输入监控", "辅助功能", "麦克风", "语音识别", "蓝牙电量读取"]
  let hints = ["读取小米遥控器的实体按键", "执行映射、定位编辑框和控制应用", "听写使用 Mac 默认输入设备", "Apple 普通话转写，可能联网", "可选，仅读取已连接的 00A4 遥控器电量"]
  let panes = ["ListenEvent", "Accessibility", "Microphone", "SpeechRecognition"]
  var indicators = [NSTextField](), buttons = [NSButton]()
  let summary = NSTextField(labelWithString: "")
  let help = NSTextField(wrappingLabelWithString: "")
  let selected = Bundle.main.bundleURL
  var timer: Timer?
  override init() {
    super.init()
    window.title = "MiScenes  ·  权限与设备"
    window.isReleasedWhenClosed = false
    window.delegate = self
    let v = Surface(frame: window.contentView!.bounds)
    window.contentView = v
    for i in 0..<5 { v.box(16, 62 + CGFloat(i * 65), 608, 58) }

    func text(
      _ l: NSTextField, _ x: Int, _ y: Int, _ w: Int, _ h: Int, _ size: CGFloat,
      _ bold: Bool = false
    ) {
      l.frame = NSRect(x: x, y: 553 - y - h, width: w, height: h)
      l.font = .systemFont(ofSize: size, weight: bold ? .semibold : .regular)
      v.addSubview(l)
    }
    func button(_ title: String, _ tag: Int, _ x: Int, _ y: Int, _ w: Int) -> NSButton {
      let b = v.btn(title, tag, CGFloat(x), CGFloat(553 - y - 34), CGFloat(w), "", tag == 8 ? 2 : 0)
      b.target = self
      b.action = #selector(click(_:))
      b.tag = tag
      b.bezelStyle = .rounded

      v.addSubview(b)
      return b
    }
    text(summary, 26, 489, 580, 40, 22, true)
    for i in 0..<5 {
      let y = 434 - i * 65
      text(NSTextField(labelWithString: titles[i]), 27, y + 18, 135, 25, 16, true)
      text(NSTextField(labelWithString: hints[i]), 27, y - 2, 330, 22, 13)
      let label = NSTextField(labelWithString: "")
      text(label, 352, y, 128, 28, 13, true)
      indicators.append(label)
      buttons.append(button("", i, 481, y, 140))
    }
    text(help, 27, 74, 590, 71, 13)
    _ = button("在访达中显示", 5, 18, 24, 138)
    _ = button("复制应用路径", 6, 157, 24, 138)
    _ = button("重新检查", 7, 382, 24, 110)
    _ = button("返回主窗口", 8, 490, 24, 130)
    window.center()
  }
  func show() {
    update(true)
    window.makeKeyAndOrderFront(nil)
    NSApp.activate(ignoringOtherApps: true)
    timer?.invalidate()
    timer = Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [weak self] _ in
      self?.update(false)
    }
  }
  func windowWillClose(_ notification: Notification) {
    timer?.invalidate()
    timer = nil
  }
  func update(_ force: Bool) {
    let a = AccessState.current
    guard force || a != state else { return }
    let old = state
    state = a
    let n = a.flags.filter { $0 }.count
    summary.stringValue = n == 5 ? "权限已就绪  ·  5/5" : "权限检查  ·  已开启 \(n)/5"
    for i in 0..<5 {
      let ok = a.flags[i]
      if i == 4 {
        let (label,action)=a.battery.presentation
        indicators[i].stringValue=label
        indicators[i].textColor=ok ? .systemGreen : .systemOrange
        buttons[i].isHidden=action==nil
        buttons[i].title=action ?? ""
        continue
      }
      let ask = (i == 2 && a.mic == .notDetermined) || (i == 3 && a.speech == .notDetermined)
      let restricted = (i == 2 && a.mic == .restricted) || (i == 3 && a.speech == .restricted)
      indicators[i].stringValue = ok ? "✓ 已开启" : (restricted ? "系统限制" : (ask ? "待授权" : "未开启"))
      indicators[i].textColor = ok ? .systemGreen : .systemOrange
      buttons[i].isHidden = ok || restricted
      buttons[i].title = ask ? "请求授权…" : "打开设置…"
    }
    help.stringValue =
      !a.input || !a.control
      ? "在系统设置中打开 MiScenes。列表中没有时点 ＋，按 ⇧⌘G 粘贴下方按钮复制的应用路径。若更新后开关已开但仍未生效，请移除旧条目再添加当前应用，并按系统提示退出重开。"
      : "按键控制权限已开启。麦克风和语音识别仅用于听写。可随时在主窗口的「权限检查」中返回这里。"
    if old?.input == false && a.input && !controller.active && !controller.paused && !simulation {
      controller.connect()
    }
    controller.refresh()
    if !simulation {
      diagnose(
        "permissions input=\(a.input) ax=\(a.control) mic=\(a.mic.rawValue) speech=\(a.speech.rawValue) bluetooth=\(a.battery.authorization.rawValue)"
      )
    }
  }
  @objc func click(_ b: NSButton) {
    let a = AccessState.current
    switch b.tag {
    case 2 where a.mic == .notDetermined:
      AVCaptureDevice.requestAccess(for: .audio) { _ in
        DispatchQueue.main.async { self.update(true) }
      }
    case 3 where a.speech == .notDetermined:
      SFSpeechRecognizer.requestAuthorization { _ in DispatchQueue.main.async { self.update(true) }
      }
    case 0...3: controller.openSettings("com.apple.preference.security?Privacy_" + panes[b.tag])
    case 4:
      levels.refresh(true)
      update(true)
    case 5: workspace.activateFileViewerSelecting([selected])
    case 6:
      NSPasteboard.general.clearContents()
      NSPasteboard.general.setString(selected.path, forType: .string)
      help.stringValue = "已复制 " + selected.path + "。在系统设置的添加窗口按 ⇧⌘G，再按 ⌘V。"
    case 7: update(true)
    case 8:
      window.close()
      controller.studio.show()
    default: break
    }
  }
}
func diagnose(_ line: String) {
  guard !simulation else { return }
  let dir = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent(
    "Library/Logs/MiScenes")
  try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
  let path = dir.appendingPathComponent("status.log")
  let data = Data(("\(Date()) " + line + "\n").utf8)
  if let f = try? FileHandle(forWritingTo: path) {
    defer { try? f.close() }
    if let count = try? f.seekToEnd(), count > 128000 {
      try? f.truncate(atOffset: 0)
      try? f.seek(toOffset: 0)
    }
    try? f.write(contentsOf: data)
  } else {
    try? data.write(to: path)
  }
}
