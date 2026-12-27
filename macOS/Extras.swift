import Cocoa
import IOKit.hid
import UniformTypeIdentifiers

func tile(_ p: Int, _ i: Int) -> String { config.tiles?["\(p)/\(i)"] ?? pages[p][i] }
func battery(_ d: IOHIDDevice) -> Int? {
  for key in ["BatteryPercent", "BatteryLevel"] {
    if let n = IOHIDDeviceGetProperty(d, key as CFString) as? Int, (0...100).contains(n) {
      return n
    }
  }
  return nil
}
extension Config {
  var valid: Bool {
    guard names.count >= builtin.count, names.count <= 48,
      Array(names.prefix(builtin.count)) == builtin, Set(names).count == names.count,
      names.allSatisfy({ !$0.isEmpty && $0.count <= 24 }), names.indices.contains(selected),
      selected > 0, names.indices.contains(mode),
      associations.values.allSatisfy({ $0 > 0 && names.indices.contains($0) })
    else { return false }
    for (k, v) in bindings {
      let a = k.split(separator: "/").compactMap { Int($0) }
      guard a.count == 3, k == a.map(String.init).joined(separator:"/"), a[0] >= 0, names.indices.contains(a[0]), keys.indices.contains(a[1]),
        (0...2).contains(a[2]), v.count <= 8
      else { return false }
      for item in v {
        if actions.contains(item) || shortcut(item) != nil || appID(item) != nil { continue }
        if item.hasPrefix("默认#"), let n = Int(item.dropFirst(3)), names.indices.contains(n) {
          continue
        }
        return false
      }
    }
    return tiles?.allSatisfy { key, name in
      let parts = key.split(separator:"/").compactMap { Int($0) }
      return parts.count == 2 && key == parts.map(String.init).joined(separator:"/") &&
        pages.indices.contains(parts[0]) && (0..<9).contains(parts[1]) && (actions.contains(name) || pages.joined().contains(name))
    } ?? true
  }
}
class Extra: NSObject {
  let win = NSWindow(
    contentRect: NSRect(x: 0, y: 0, width: 588, height: 454), styleMask: [.titled, .closable],
    backing: .buffered, defer: false)
  var section = 0, p = 0, i = 4
  var popup = NSPopUpButton(), group = NSPopUpButton()
  var cached: Config?
  func show(_ n: Int) {
    section = n
    win.title = "MiScenes"
    win.isReleasedWhenClosed = false
    render()
    win.center()
    win.makeKeyAndOrderFront(nil)
  }
  func render() {
    let v = Surface(frame: NSRect(x: 0, y: 0, width: 588, height: 454))
    win.contentView = v
    func b(_ text: String, _ id: Int, _ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ st: Int = 0) {
      let a = v.btn(text, id, x, y, w, "", st)
      a.target = self
      a.action = #selector(press(_:))
    }
    for (n, t) in ["场景管理", "快捷面板", "设备", "备份与版本", "浮窗"].enumerated() {
      b(t, 100 + n, 18 + CGFloat(n * 111), 16, 107, n == section ? 1 : 0)
    }
    let card = v.box(18, 65, 552, 368)
    switch section {
    case 0:
      card.text(scenes[config.selected], 20, 20, 360, 20, .semibold)
      card.text(
        config.selected < builtin.count ? "内置场景" : "自建场景", 20, 53, 260, 13, .medium,
        .secondaryLabelColor)
      b("新建", 1, 38, 159, 112)
      b("复制当前场景", 2, 159, 159, 130)
      if config.selected >= builtin.count {
        b("重命名", 3, 301, 159, 112)
        b("删除", 4, 424, 159, 112)
      }
      card.text("关联应用", 20, 159, 200, 15, .semibold)
      let matches = config.associations.filter { $0.value == config.selected }.keys.sorted()
      let l = NSTextField(
        wrappingLabelWithString: matches.isEmpty
          ? "未手动指定应用，智能模式使用内置规则。" : matches.joined(separator: "  ·  "))
      l.frame = NSRect(x: 20, y: 192, width: 504, height: 98)
      card.addSubview(l)
      b("选择应用", 10, 38, 373, 132, 2)
      if !matches.isEmpty { b("清除关联", 11, 181, 373, 132) }
    case 1:
      for (n, t) in pageNames.enumerated() {
        b(t, 200 + n, 35 + CGFloat(n * 104), 84, 97, p == n ? 1 : 0)
      }
      for j in 0...8 {
        b(
          caption(tile(p, j)), 300 + j, 36 + CGFloat(j % 3 * 172), 141 + CGFloat(j / 3 * 53), 164,
          j == i ? 1 : 0)
      }
      popup = NSPopUpButton(frame: NSRect(x: 34, y: 308, width: 296, height: 32))
      popup.addItems(withTitles: actions.filter { $0 != "等待 300 毫秒" && $0 != "选择应用…" })
      for action in pages.joined() where popup.item(withTitle:caption(action)) == nil {
        popup.addItem(withTitle:caption(action))
        popup.lastItem?.representedObject=action
      }
      popup.selectItem(withTitle: caption(tile(p, i)))
      v.addSubview(popup)
      b("保存到第 \(i+1) 格", 12, 344, 307, 200, 2)
      b("恢复本页", 13, 36, 373, 120)
      card.text("长按菜单打开，短按菜单翻页。", 166, 314, 355, 13, .regular, .secondaryLabelColor)
    case 2:
      card.text(controller.connectionText, 20, 20, 500, 19, .semibold)
      card.text("小米蓝牙语音遥控器  ·  2717 / 32B8", 20, 56, 500, 14)
      if controller.devices.isEmpty {
        card.text("等待 0004 或 00A4 连接。配对后可自动发现。", 20, 103, 510, 14, .regular, .secondaryLabelColor)
      }
      for (n, d) in controller.devices.prefix(2).enumerated() {
        let rev = IOHIDDeviceGetProperty(d, "VersionNumber" as CFString) as? Int ?? 0
        let level = (levels.percent ?? battery(d)).map { "   ·   电量 \($0)%" } ?? ""
        card.text(
          String(format: "%04X", rev) + "   ·   蓝牙低功耗" + level, 20, 100 + CGFloat(n * 40), 500, 14,
          .medium, accent)
      }
      if levels.supported { b(levels.percent == nil ? "读取电量" : "刷新电量", 26, 380, 205, 148) }
      card.text("语音输入", 20, 193, 500, 15, .semibold)
      card.text("Mac 默认麦克风  ·  遥控器话筒键控制开始与结束", 20, 223, 510, 13)
      b("蓝牙设置", 14, 36, 370, 128)
      b("权限检查", 15, 178, 370, 128, 2)
      b("重新检测", 16, 320, 370, 124)
    case 4:
      let style=HUDStyle.current
      let preview=card.box(18,16,516,86,soft,14)
      let sample=VoiceHUD.build("正在听写",.record,style,480)
      sample.setFrameOrigin(NSPoint(x:round((516-sample.frame.width)/2),y:round((86-sample.frame.height)/2)))
      preview.addSubview(sample)
      let rows=[("位置",["顶部居中","左上角","右上角","底部居中"],style.placement),
        ("大小",["紧凑","标准"],style.large ? 1:0),
        ("背景",["半透明","更透明","不透明"],style.opacity)]
      for (n,row) in rows.enumerated() {
        let y=119+CGFloat(n*53)
        card.text(row.0,22,y+7,70,14,.medium)
        for (j,label) in row.1.enumerated() {
          b(label,500+n*10+j,108+CGFloat(j*110),65+y,103,j==row.2 ? 1:0)
        }
      }
      b("预览位置",530,38,360,112,2)
      b("恢复默认",531,160,360,112)
      card.text(NSWorkspace.shared.accessibilityDisplayShouldReduceTransparency ? "已按系统设置减少透明度" : "只调整背景，文字保持清晰",269,302,254,12,.medium,.secondaryLabelColor)
    default:
      card.text(
        "MiScenes  " + (Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? ""),
        20, 20, 490, 20, .semibold)
      #if arch(arm64)
        let arch = "Apple Silicon"
      #else
        let arch = "Intel"
      #endif
      card.text(arch + "  ·  本地测试版  ·  临时签名", 20, 57, 500, 14, .regular, .secondaryLabelColor)
      card.text("配置文件", 20, 114, 500, 16, .semibold)
      card.text("包含场景、快捷键、应用关联及面板布局，不包含录音。", 20, 147, 510, 13)
      b("导出配置", 17, 38, 263, 130, 2)
      b("导入配置", 18, 180, 263, 130)
      if cached != nil { b("撤销导入", 19, 322, 263, 130) }
      if MacFeed.current != nil { b("检查更新", 27, 333, 373, 155, 2) }
      b("使用说明", 90, 38, 373, 122)
      b("在访达中显示", 91, 171, 373, 144)
    }
  }
  @objc func press(_ a: NSButton) {
    let t = a.tag
    switch t {
    case 500...503,510...511,520...522,530,531:
      if t==530 {
        guard !controller.listening && !controller.nativeRecording && !controller.gate.pending else {return}
        controller.note("浮窗位置预览",.info);return
      }
      if !simulation {
        if t<510 {prefs.set(t-500,forKey:"hud.position")}
        else if t<520 {prefs.set(t==511,forKey:"hud.large")}
        else if t<530 {prefs.set(t-520,forKey:"hud.opacity")}
        else {for key in ["hud.position","hud.large","hud.opacity"] {prefs.removeObject(forKey:key)}}
      }
      render();return
    case 100...104: section = t - 100
    case 200...204: p = t - 200
    case 300...308: i = t - 300
    case 1...4, 10:
      win.close()
      controller.studio.click(a)
      return
    case 11: config.associations = config.associations.filter { $0.value != config.selected }
    case 12:
      if config.tiles == nil { config.tiles = [:] }
      config.tiles?["\(p)/\(i)"] = (popup.selectedItem?.representedObject as? String) ?? popup.titleOfSelectedItem
    case 13: for j in 0...8 { config.tiles?["\(p)/\(j)"] = nil }
    case 14:
      controller.openSettings("com.apple.Bluetooth")
      return
    case 15:
      controller.access.show()
      return
    case 16:
      if !controller.active {
        controller.paused = false
        controller.connect()
      }
    case 17:
      let d = NSSavePanel()
      d.allowedContentTypes = [.json]
      d.nameFieldStringValue = "MiScenes.json"
      guard d.runModal() == .OK, let u = d.url else { return }
      do { try JSONEncoder().encode(config).write(to: u, options: .atomic) } catch {
        controller.note("无法保存文件")
      }
      return
    case 18:
      let d = NSOpenPanel()
      d.allowedContentTypes = [.json]
      guard d.runModal() == .OK, let u = d.url else { return }
      guard let data = try? Data(contentsOf: u), data.count < 2_000_000,
        var c = try? JSONDecoder().decode(Config.self, from: data)
      else {
        controller.note("文件损坏或配置不兼容")
        return
      }
      c.migrateWindows()
      guard c.valid else {controller.note("配置不兼容");return}
      let confirm = NSAlert()
      confirm.messageText = "替换当前场景及快捷键？"
      confirm.informativeText = "只导入可信配置。快捷键将实际操作前台应用。"
      confirm.addButton(withTitle: "导入")
      confirm.addButton(withTitle: "取消")
      guard confirm.runModal() == .alertFirstButtonReturn else { return }
      cached = config
      config = c
      controller.reset()
      controller.studio.render()
    case 19:
      if let c = cached {
        config = c
        cached = nil
        controller.reset()
        controller.studio.render()
      }
    case 27: Task { @MainActor in MacFeed.current?.start() }; return
    case 26: levels.refresh(true)
    case 90:
      let m = NSMenuItem()
      m.tag = 90
      controller.action(m)
      return
    case 91:
      workspace.activateFileViewerSelecting([Bundle.main.bundleURL])
      return
    default: break
    }
    save()
    render()
  }
}
