import Cocoa
import Speech
import UniformTypeIdentifiers

let builtin = ["智能切换", "通用", "Codex", "网页", "文档", "幻灯片", "影音", "微信", "企业微信", "音乐", "看图", "抖音", "视频全屏", "在线长视频", "腾讯视频", "访达"]
let actions = [
  "无动作", "选择应用…", "重新载入", "关闭标签", "恢复标签", "切换静音", "后退", "前进", "上", "下", "左", "右", "回车", "退出键", "退格",
  "空格", "上一页", "下一页", "复制", "粘贴", "撤销", "查找", "上一标签",
  "新建标签", "下一标签", "地址栏", "播放或暂停", "音量＋", "音量－", "静音", "鼠标左击", "鼠标右击", "向上滚动", "向下滚动", "唤起 Codex",
  "媒体播放或暂停", "上一首", "下一首", "上下文菜单", "打开 MiScenes", "系统搜索", "访达", "上一窗口", "显示桌面", "鼠标模式", "快捷面板", "全屏", "等待 300 毫秒",
]
struct Config: Codable {
  var names = builtin
  var bindings = [String: [String]]()
  var associations = [String: Int]()
  var tiles: [String: String]?
  var local = false
  var native: Bool?
  var selected = 2
  var mode = 0
  func index(_ id: String) -> Int { mode == 0 ? (associations[id] ?? scene(0, id)) : mode }
  func path(_ s: Int, _ k: Int, _ g: Int) -> String { "\(s)/\(k)/\(g)" }
  func get(_ s: Int, _ k: Int, _ g: Int) -> [String]? { bindings[path(s, k, g)] }
  func resolved(_ s: Int, _ k: Int, _ g: Int) -> [String]? { get(0, k, g) ?? get(s, k, g) }
  func hasGesture(_ s: Int, _ i: Int, _ g: Int) -> Bool {
    guard let first = resolved(s, i, g)?.first else { return false }
    return !first.hasPrefix("默认#") && first != "无动作"
  }
  mutating func create(_ name: String, copy: Bool) -> Bool {
    guard !name.isEmpty, name.count <= 24, !names.contains(name), names.count < 48 else {
      return false
    }
    let next = names.count
    for k in keys.indices {
      for g in 0...2 {
        let source = get(selected, k, g) ?? (copy ? ["默认#\(selected)"] : ["无动作"])
        bindings[path(next, k, g)] = copy ? source : ["无动作"]
      }
    }
    names.append(name)
    selected = next
    if mode != 0 { mode = next }
    return true
  }
  mutating func remove() {
    guard selected >= builtin.count else { return }
    let i = selected
    names.remove(at: i)
    for key in Array(bindings.keys) {
      guard let values = bindings[key] else { continue }
      bindings[key] = values.map { name in
        guard name.hasPrefix("默认#"), let old = Int(name.dropFirst(3)),old >= i else { return name }
        return old == i ? "无动作" : "默认#" + String(old-1)
      }
    }
    for s in i...names.count {
      for k in keys.indices { for g in 0...2 { bindings[path(s, k, g)] = get(s + 1, k, g) } }
    }
    associations = associations.filter { $0.value != i }.mapValues { $0 > i ? $0 - 1 : $0 }
    if mode == i { mode = 1 } else if mode > i { mode -= 1 }
    selected = 1
  }
}
let simulation =
  CommandLine.arguments.contains("--smoke") || CommandLine.arguments.contains("--test")
var config: Config = {
  if !simulation, let data = prefs.data(forKey: "studio2"),
    var c = try? JSONDecoder().decode(Config.self, from: data)
  {
    c.migrateWindows()
    if c.valid { return c }
  }
  return Config()
}()
var scenes: [String] { config.names }
func save() { if !simulation { prefs.set(try? JSONEncoder().encode(config), forKey: "studio2") } }
class Studio: NSObject, NSWindowDelegate {
  let win = NSWindow(
    contentRect: NSRect(x: 0, y: 0, width: 1020, height: 666),
    styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
  lazy var extra = Extra()
  var rebuilding = false
  var stepIndex = 0
  var global = false
  var undoStack = [Config](), redoStack = [Config]()
  func remember() {
    undoStack.append(config)
    if undoStack.count > 32 { undoStack.removeFirst() }
    redoStack.removeAll()
  }
  func history(_ undo: Bool) {
    if undo, let c = undoStack.popLast() {
      redoStack.append(config)
      config = c
    } else if !undo, let c = redoStack.popLast() {
      undoStack.append(config)
      config = c
    } else {
      return
    }
    save()
    controller.reset()
    render()
  }

  var key = 4, gesture = 0
  var buttons = [Int: NSButton]()
  var steps = [String]()
  var popup = NSPopUpButton()
  let batteryBadge = LevelBadge()
  var connection = NSTextField()
  var powerButton: Pill?
  var feedback = NSTextField()
  var inlineStatus:String?
  var listOffset: CGFloat = 0
  var monitor: Any?
  func stopRecording() {
    if let m = monitor {
      NSEvent.removeMonitor(m)
      monitor = nil
    }
  }
  var scroll = NSScrollView()
  override init() {
    super.init()
    win.title = "MiScenes   ·   蓝牙遥控器"
    win.isReleasedWhenClosed = false
    win.delegate = self
    win.contentMinSize = NSSize(width: 850, height: 602)
    if !simulation { win.setFrameAutosaveName("MiScenesStudio03") }
    win.center()
  }
  func show() {
    render()
    win.makeKeyAndOrderFront(nil)
    NSApp.activate(ignoringOtherApps: true)
  }
  func windowWillClose(_ notification: Notification) {
    stopRecording()
    listOffset = scroll.contentView.bounds.minY
  }
  func flash(_ i: Int, _ down: Bool) {
    (buttons[i] as? Pill)?.lit = down
    buttons[i]?.needsDisplay = true
    if down { feedback.stringValue = "收到按键  ·  " + keys[i] }
  }
  @objc func click(_ b: NSButton) {
    let t = b.tag
    switch t {
    case 22: global.toggle()
    case 500...507:
      stepIndex = t - 500
      render(true)
      return
    case 30...33:
      guard steps.indices.contains(stepIndex), steps.first?.hasPrefix("默认#") != true else { return }
      switch t {
      case 30:
        if stepIndex > 0 {
          steps.swapAt(stepIndex, stepIndex - 1)
          stepIndex -= 1
        }
      case 31:
        if stepIndex + 1 < steps.count {
          steps.swapAt(stepIndex, stepIndex + 1)
          stepIndex += 1
        }
      case 32:
        if steps.count < 8 {
          steps.insert(steps[stepIndex], at: stepIndex + 1)
          stepIndex += 1
        }
      default:
        steps.remove(at: stepIndex)
        stepIndex = max(0, min(stepIndex, steps.count - 1))
      }
      render(true)
      return
    case 21:
      controller.draft.show()
      return
    case 19:
      extra.show(0)
      return
    case 20:
      extra.show(1)
      return
    case 17:
      stopRecording()
      b.title = "请按键 · Esc 取消"
      monitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] e in
        guard let self = self, self.win.isKeyWindow else { return e }
        self.stopRecording()
        if e.keyCode != 53 {
          let flags = e.modifierFlags.intersection([.command, .control, .shift, .option])
          let name =
            (flags.contains(.command) ? "⌘" : "") + (flags.contains(.control) ? "⌃" : "")
            + (flags.contains(.shift) ? "⇧" : "") + (flags.contains(.option) ? "⌥" : "")
          if self.steps.first?.hasPrefix("默认#") == true { self.steps = [] }
          if self.steps.count < 8 {
            let key = e.charactersIgnoringModifiers?.uppercased() ?? ""
            self.steps.append(
              name + (key.isEmpty || key.first?.isLetter != true ? "键码 " + String(e.keyCode) : key)
                + "|" + String(e.keyCode) + "|" + String(flags.rawValue))
          }
        }
        self.render(true)
        return nil
      }
      return
    case 1...3:
      let alert = NSAlert()
      alert.messageText = b.title
      let field = NSTextField(frame: NSRect(x: 0, y: 0, width: 270, height: 26))
      field.placeholderString = "不重复的名称，最多 24 字"
      alert.accessoryView = field
      alert.addButton(withTitle: "保存")
      alert.addButton(withTitle: "取消")
      alert.window.initialFirstResponder = field
      guard alert.runModal() == .alertFirstButtonReturn else { return }
      let n = field.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
      guard !n.isEmpty, n.count <= 24, !scenes.contains(n) else {
        controller.note("名称无效或重复")
        return
      }
      remember()
      if t == 3 {
        config.names[config.selected] = n
      } else if !config.create(n, copy: t == 2) {
        controller.note("已达到 48 个场景")
        return
      }
    case 4:
      let a = NSAlert()
      a.messageText = "删除 " + scenes[config.selected] + "？"
      a.addButton(withTitle: "删除")
      a.addButton(withTitle: "取消")
      guard a.runModal() == .alertFirstButtonReturn else { return }
      remember()
      config.remove()
    case 18:
      controller.access.show()
      return
    case 5:
      extra.show(2)
      return
    case 6: config.mode = 0
    case 7: config.mode = config.selected
    case 8: controller.mouse.toggle()
    case 9:
      let m = NSMenuItem()
      m.tag = 95
      controller.action(m)
    case 10:
      let p = NSOpenPanel()
      p.allowedContentTypes = [.applicationBundle]
      p.canChooseDirectories = false
      guard p.runModal() == .OK, let u = p.url, let id = Bundle(url: u)?.bundleIdentifier else {
        return
      }
      remember()
      if config.associations[id] == config.selected {
        config.associations[id] = nil
        inlineStatus="已恢复自动匹配"
      } else {
        config.associations[id] = config.selected
        inlineStatus="已关联 " + u.lastPathComponent
      }
    case 11:
      if steps.first?.hasPrefix("默认#") == true { steps = [] }
      if steps.count < 8 {
        guard var next = popup.titleOfSelectedItem else { return }
        if next == "选择应用…" {
          let panel = NSOpenPanel()
          panel.allowedContentTypes = [.applicationBundle]
          guard panel.runModal() == .OK, let url = panel.url,
            let id = Bundle(url: url)?.bundleIdentifier
          else { return }
          next = "启动 " + url.deletingPathExtension().lastPathComponent + "|app|" + id
        }
        steps.append(next)
        stepIndex = steps.count - 1
      }
      render(true)
      return
    case 12:
      if !steps.isEmpty { steps.removeLast() }
      render(true)
      return
    case 13:
      steps = []
      remember()
      config.bindings[config.path(global ? 0 : config.selected, key, gesture)] = nil
    case 14:
      remember()
      config.bindings[config.path(global ? 0 : config.selected, key, gesture)] =
        steps.isEmpty ? nil : steps
      inlineStatus="映射已保存"
    case 15, 16: config.local = t == 16; config.native = false
    case 28: guard controller.nativeAvailable else { return }; config.native = true
    case 101...148:
      config.selected = t - 100
      if config.mode != 0 { config.mode = config.selected }
    case 200...211: key = t - 200
    case 300...302: gesture = t - 300
    default: return
    }
    save()
    render()
    if let text=inlineStatus {
      feedback.stringValue=text
      feedback.textColor=accent
      inlineStatus=nil
    }
  }
}
