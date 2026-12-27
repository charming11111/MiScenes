import Cocoa
import IOKit.hid

func ink(_ rgb: Int) -> NSColor {
  NSColor(
    srgbRed: CGFloat(rgb >> 16) / 255, green: CGFloat((rgb >> 8) & 255) / 255,
    blue: CGFloat(rgb & 255) / 255, alpha: 1)
}
func pair(_ light: Int, _ dark: Int) -> NSColor {
  NSColor(name: nil) { a in ink(a.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua ? dark : light) }
}
let canvas = pair(0xf3f5fa, 0x101420)
let paper = pair(0xffffff, 0x1a2030)
let soft = pair(0xe9edf6, 0x252d40)
let selectedTint = pair(0xe0e7ff, 0x303e69)
let accent = pair(0x3553d6, 0xa3b5ff)
let brand = ink(0x475ce4)
let sceneIcons = [
  "sparkles", "square.grid.2x2", "terminal", "safari", "doc.text", "rectangle.on.rectangle",
  "play.rectangle", "bubble.left.and.bubble.right", "briefcase", "music.note", "photo","music.quarternote.3","arrow.up.left.and.arrow.down.right","play.tv","film","folder",
]
let keyIcons = [
  "chevron.up", "chevron.down", "chevron.left", "chevron.right", "circle.fill",
  "arrow.uturn.backward", "house", "line.3.horizontal", "mic.fill", "plus", "minus", "power",
]
func sf(_ s: String, _ size: CGFloat = 14) -> NSImage? {
  NSImage(systemSymbolName: s, accessibilityDescription: nil)?.withSymbolConfiguration(
    .init(pointSize: size, weight: .medium))
}
class Surface: NSView {
  override var isFlipped: Bool { true }
  var color: NSColor = canvas
  var radius: CGFloat = 0
  override func draw(_ dirtyRect: NSRect) {
    color.setFill()
    NSBezierPath(roundedRect: bounds, xRadius: radius, yRadius: radius).fill()
  }
  override func viewDidChangeEffectiveAppearance() {
    super.viewDidChangeEffectiveAppearance()
    needsDisplay = true
  }
  @discardableResult func box(
    _ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat, _ fill: NSColor = paper,
    _ r: CGFloat = 14
  ) -> Surface {
    let v = Surface(frame: NSRect(x: x, y: y, width: w, height: h))
    v.color = fill
    v.radius = r
    addSubview(v)
    return v
  }
  @discardableResult func text(
    _ str: String, _ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ size: CGFloat = 13,
    _ weight: NSFont.Weight = .regular, _ tint: NSColor = .labelColor
  ) -> NSTextField {
    let t = NSTextField(labelWithString: str)
    t.font = .systemFont(ofSize: size, weight: weight)
    t.textColor = tint
    t.lineBreakMode = .byTruncatingTail
    t.frame = NSRect(x: x, y: y, width: w, height: ceil(size * 1.55))
    addSubview(t)
    return t
  }
  @discardableResult func btn(
    _ name: String, _ tag: Int, _ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ icon: String = "",
    _ style: Int = 0, _ h: CGFloat = 32
  ) -> Pill {
    let b = Pill(frame: NSRect(x: x, y: y, width: w, height: h))
    b.isBordered = false
    b.title = name
    b.tag = tag
    b.icon = icon
    b.kind = style
    b.target = controller.studio
    b.action = #selector(Studio.click(_:))
    b.setAccessibilityLabel(name)
    addSubview(b)
    return b
  }
}
class Pill: NSButton {
  var kind = 0, icon = "", lit = false
  override func draw(_ dirtyRect: NSRect) {
    let pressed = isHighlighted || lit
    let bg: NSColor =
      pressed
      ? ink(0x008b79)
      : [soft, selectedTint, brand, .clear, ink(0x353a45), ink(0x252933), ink(0x334b9c)][kind]
    let fg: NSColor =
      pressed || kind >= 4 || kind == 2 ? .white : (kind == 1 ? accent : .labelColor)
    let r: CGFloat =
      (kind >= 4 || (200...211).contains(tag)) ? min(bounds.height, bounds.width) / 2 : 9
    bg.setFill()
    NSBezierPath(roundedRect: bounds, xRadius: r, yRadius: r).fill()
    let font = NSFont.systemFont(ofSize: kind >= 4 ? 12 : 13, weight: .medium)
    let attrs: [NSAttributedString.Key: Any] = [
      .font: font, .foregroundColor: icon == "power" && !pressed ? ink(0xff9a69) : fg,
    ]
    let s = title as NSString
    let size = s.size(withAttributes: attrs)
    let offset: CGFloat = icon.isEmpty ? 0 : (title.isEmpty ? 17 : 23)
    let x = (bounds.width - size.width - offset) / 2
    if let image = sf(icon, kind >= 4 ? 13 : 14) {
      let tint = NSImage(size: image.size, flipped: false) { rect in
        image.draw(in: rect)
        (self.icon == "power" ? ink(0xff9360) : fg).setFill()
        rect.fill(using: .sourceAtop)
        return true
      }
      let scale = min(17 / image.size.width, 16 / image.size.height)
      let w = image.size.width * scale
      let h = image.size.height * scale
      tint.draw(
        in: NSRect(x: x + (17 - w) / 2, y: (bounds.height - h) / 2, width: w, height: h),
        from: .zero, operation: .sourceOver, fraction: 1, respectFlipped: true, hints: nil)
    }
    s.draw(at: NSPoint(x: x + offset, y: (bounds.height - size.height) / 2), withAttributes: attrs)
  }
}
class Backdrop: Surface {
  override func draw(_ rect: NSRect) {
    NSGraphicsContext.saveGraphicsState()
    NSBezierPath(roundedRect: bounds, xRadius: 16, yRadius: 16).addClip()
    NSGradient(starting: pair(0xe4eaff, 0x1a2142), ending: pair(0xcde8f2, 0x103047))!.draw(
      in: bounds, angle: 70)
    for j in 1...8 {
      let r = CGFloat(j * 31)
      NSColor.white.withAlphaComponent(0.15).setStroke()
      NSBezierPath(
        ovalIn: NSRect(x: bounds.midX - r, y: bounds.height * 0.37 - r, width: r * 2, height: r * 2)
      ).stroke()
    }
    NSGraphicsContext.restoreGraphicsState()
  }
}
class SceneRow: NSTableRowView {
  override func drawSelection(in dirtyRect: NSRect) {
    selectedTint.setFill()
    NSBezierPath(roundedRect: bounds.insetBy(dx: 3, dy: 2), xRadius: 9, yRadius: 9).fill()
  }
}
extension Studio: NSTableViewDataSource, NSTableViewDelegate {
  func numberOfRows(in tableView: NSTableView) -> Int { scenes.count - 1 }
  func tableView(_ tableView: NSTableView, rowViewForRow row: Int) -> NSTableRowView? { SceneRow() }
  func tableView(_ t: NSTableView, viewFor column: NSTableColumn?, row: Int) -> NSView? {
    let s = row + 1
    guard scenes.indices.contains(s) else { return nil }
    let row = Surface(frame: NSRect(x: 0, y: 0, width: t.bounds.width, height: 36))
    row.color = .clear
    let image = NSImageView(frame: NSRect(x: 13, y: 9, width: 18, height: 18))
    image.image = sf(s < sceneIcons.count ? sceneIcons[s] : "square.stack")
    image.contentTintColor = s == config.selected ? accent : .secondaryLabelColor
    row.addSubview(image)
    row.text(
      scenes[s], 41, 8, max(84, t.bounds.width - 49), 14,
      s == config.selected ? .semibold : .regular, s == config.selected ? accent : .labelColor)
    return row
  }
  @objc func pick(_ t: NSTableView) {
    guard t.selectedRow >= 0 else { return }
    choose(t.selectedRow + 1)
  }
  func tableViewSelectionDidChange(_ notification: Notification) {
    guard !rebuilding, let t = notification.object as? NSTableView, t === scroll.documentView,
      t.selectedRow >= 0, t.selectedRow + 1 != config.selected
    else { return }
    choose(t.selectedRow + 1)
  }
  func choose(_ s: Int) {
    guard scenes.indices.contains(s), s != config.selected else { return }
    config.selected = s
    if config.mode != 0 { config.mode = s }
    save()
    render()
  }
  func sidebar(_ root: Surface, _ width: CGFloat, _ height: CGFloat) {
    let side = root.box(0, 0, width, height, paper, 0)
    let logo = NSImageView(frame: NSRect(x: 16, y: 19, width: 34, height: 34))
    logo.image = NSApp.applicationIconImage
    side.addSubview(logo)
    side.text("MiScenes", 57, 17, width - 63, 18, .bold)
    connection = side.text(
      controller.connectionText, 58, 41, width - 62, 11, .medium,
      controller.active ? .systemGreen : .secondaryLabelColor)
    batteryBadge.removeFromSuperview()
    batteryBadge.frame = NSRect(x:14,y:66,width:width-28,height:29)
    batteryBadge.value = controller.batteryReading
    side.addSubview(batteryBadge)
    side.text(
      "我的场景   " + String(scenes.count - 1), 20, 108, width - 62, 12, .semibold, .secondaryLabelColor)
    side.btn("", 1, width - 43, 101, 30, "plus", 0, 28).toolTip = "新建场景"
    scroll = NSScrollView(frame: NSRect(x: 9, y: 138, width: width - 18, height: height - 282))
    scroll.hasVerticalScroller = true
    scroll.autohidesScrollers = true
    scroll.drawsBackground = false
    let t = NSTableView()
    let col = NSTableColumn(identifier: .init("scenes"))
    col.width = width - 22
    t.addTableColumn(col)
    t.headerView = nil
    t.rowHeight = 36
    t.intercellSpacing = NSSize(width: 0, height: 2)
    t.backgroundColor = .clear
    t.style = .plain
    t.columnAutoresizingStyle = .lastColumnOnlyAutoresizingStyle
    t.allowsEmptySelection = false
    t.dataSource = self
    scroll.documentView = t
    side.addSubview(scroll)
    t.delegate = self
    t.reloadData()
    t.selectRowIndexes(IndexSet(integer: config.selected - 1), byExtendingSelection: false)
    t.scrollRowToVisible(config.selected - 1)
    let w = (width - 38) / 2
    side.btn("新建", 1, 14, height - 132, w, "plus")
    side.btn("复制", 2, 24 + w, height - 132, w, "doc.on.doc")
    side.btn("权限检查", 18, 14, height - 88, width - 28, "checkmark.shield", 0)
    side.btn("设备与设置", 5, 14, height - 48, width - 28, "ellipsis.circle", 3)
  }
  func remote(_ root: Surface, _ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat) {
    let bg = Backdrop(frame: NSRect(x: x, y: y, width: w, height: h))
    root.addSubview(bg)
    let scale = min((h - 66) / 454, (w - 32) / 136, 1.38)
    let body = bg.box(
      (w - 134 * scale) / 2, (h - 454 * scale - 27) / 2, 134 * scale, 454 * scale, ink(0x181b23),
      22 * scale)
    func circle(_ cx: CGFloat, _ cy: CGFloat, _ d: CGFloat, _ color: Int) {
      body.box(
        (cx - d / 2) * scale, (cy - d / 2) * scale, d * scale, d * scale, ink(color), d * scale / 2)
    }
    circle(67, 152, 118, 0x0f1117)
    circle(67, 152, 114, 0x2c303b)
    circle(67, 152, 55, 0x12151b)
    body.box(49 * scale, 269 * scale, 36 * scale, 84 * scale, ink(0x303540), 18 * scale)
    let poses: [(CGFloat, CGFloat, CGFloat)] = [
      (67, 110, 28), (67, 194, 28), (25, 152, 28), (109, 152, 28), (67, 152, 47), (67, 236, 32),
      (26, 236, 32), (108, 236, 32), (67, 69, 33), (67, 289, 32), (67, 333, 32), (67, 26, 29),
    ]
    for (i, (cx, cy, d)) in poses.enumerated() where i != 8 || controller.speech != nil {
      let b = body.btn(
        i == 4 ? "OK" : "", 200 + i, (cx - d / 2) * scale, (cy - d / 2) * scale, d * scale,
        i == 4 ? "" : keyIcons[i], key == i ? 2 : (i < 4 ? 5 : 4), d * scale)
      b.toolTip = keys[i]
      b.setAccessibilityLabel(keys[i])
      buttons[i] = b
    }
    feedback = bg.text("点击按键编辑映射", 8, h - 33, w - 16, 12, .medium, .secondaryLabelColor)
    feedback.alignment = .center
  }
}
let pageNames = ["常用", "当前应用", "自定义", "影音", "启动"]
func caption(_ a: String) -> String { String(a.split(separator: "|").first ?? "") }
func defaultTitle(_ s:Int,_ k:Int,_ g:Int)->String {
  if g==2 && [3,4].contains(s) && k<2 { return "连续滚动" }
  if g==2 && winAction(s,k,0)==winAction(s,k,2) && winAction(s,k,0) != 0 {return "连续执行"}
  if g==2 && winAction(s,k,2)==0 && [6,7,20,21,30,31,35,110,111].contains(winAction(s,k,0)) {return "连续执行"}
  return winNames[winAction(s,k,g)] ?? "无动作"
}
extension Studio {
  func windowDidResize(_ notification: Notification) {
    if win.contentView is Surface { render(true) }
  }
  func render(_ keep: Bool = false) {
    guard !rebuilding else { return }
    rebuilding = true
    defer { rebuilding = false }
    stopRecording()
    let s = config.selected
    if !keep {
      steps = config.get(global ? 0 : s, key, gesture) ?? []
      stepIndex = max(0, steps.count - 1)
    }
    let root = Surface(frame: win.contentView!.bounds)
    root.autoresizingMask = [.width, .height]
    win.contentView = root
    buttons.removeAll()
    let w = root.bounds.width
    let h = root.bounds.height
    let sw = min(224, max(174, w * 0.2))
    sidebar(root, sw, h)
    let x = sw + 20
    let y: CGFloat = 88
    let rw = min(344, (w - sw - 55) * 0.35)
    let right = x + rw + 16
    let cw = w - right - 20
    root.text(scenes[s], x, 16, w - x - 382, 22, .bold)
    root.text(
      config.mode == 0 ? "智能匹配  ·  当前仅编辑" : "固定场景", x, 49, w - x - 372, 12, .regular,
      .secondaryLabelColor)
    root.btn("智能", 6, w - 370, 25, 66, "", config.mode == 0 ? 1 : 0)
    root.btn("固定", 7, w - 302, 25, 66, "", config.mode != 0 ? 1 : 0)
    root.btn("鼠标", 8, w - 222, 25, 84, "cursorarrow", controller.mouse ? 1 : 0)
    powerButton = root.btn(
      controller.active ? "暂停映射" : "启用映射", 9, w - 126, 25, 106,
      controller.active ? "pause.fill" : "play.fill", controller.active ? 0 : 2)
    remote(root, x, y, rw, h - y - 18)
    let voice = s == 2 && controller.speech != nil
    let height = h - y - 18 - (voice ? 105 : 0)
    let pane = root.box(right, y, cw, height)
    pane.text(keys[key] + "键", 18, 17, cw - 238, 19, .semibold)
    pane.btn("关联应用", 10, cw - 199, 14, 105, "link")
    pane.btn("管理", 19, cw - 86, 14, 70, "slider.horizontal.3")
    let locked = key == 8 || (s == 2 && [4, 5].contains(key))
    if locked {
      let tips: [(String, String, String)]
      if key == 8 && s != 2 {
        tips = [("mic","编辑框内长按","在普通输入框听写，松开转写"),
          ("hand.tap","其他位置短按",defaultTitle(s,key,0)),
          ("repeat","双击或长按",defaultTitle(s,key,1)+" / "+defaultTitle(s,key,2))]
      } else if key == 8 {
        tips = [
          ("mic", "长按开始听写", config.native == true && s == 2 ? "看到 Codex 录音提示后说话" : "看到提示后，对着 Mac 默认麦克风说话"), ("waveform", "松开转写", "仅写入草稿，等待确认"),
          ("checkmark", "短按确认", "Codex 中最多确认一次"),
        ]
      } else if key == 5 {
        tips = [
          ("arrow.uturn.backward", "返回编辑", "自动定位当前对话的编辑框"), ("delete.left", "短按删除", "删除光标前的一个字符"),
          ("repeat", "长按连删", "松开停止，切换应用自动取消"),
        ]
      } else {
        tips = [
          ("list.bullet", "方向键预选", "左键切换侧栏，收起后上下浏览正文"), ("checkmark.circle", "短按确认", "打开预选项，或确认已核对的草稿"),
          ("clock", "转写中确认", "只排队一次，目标发生变化时取消"),
        ]
      }
      let row = min(110, (height - 132) / 3)
      for (j, d) in tips.enumerated() {
        let v = pane.box(16, 62 + CGFloat(j) * row, cw - 32, row - 8, soft, 11)
        let im = NSImageView(frame: NSRect(x: 14, y: (row - 32) / 2, width: 24, height: 24))
        im.image = sf(d.0, 19)
        im.contentTintColor = accent
        v.addSubview(im)
        v.text(d.1, 52, (row - 52) / 2, cw - 100, 14, .semibold)
        v.text(d.2, 52, (row - 52) / 2 + 23, cw - 92, 12, .regular, .secondaryLabelColor)
      }
      pane.text("受保护按键  ·  避免误发和重复执行", 19, 64 + 3 * row, cw - 38, 12, .medium, accent)
      pane.btn("权限检查", 18, 16, height - 48, 116, "shield")
      pane.btn("快捷面板", 20, cw - 132, height - 48, 116, "square.grid.3x3")
    } else {
      let seg = (cw - 44) / 3
      for i in 0...2 {
        pane.btn(
          ["单击", "双击", "长按"][i], 300 + i, 16 + CGFloat(i) * (seg + 6), 62, seg, "",
          gesture == i ? 1 : 0)
      }
      let title = gesture == 0 ? "单击动作" : gesture == 1 ? "双击动作 · 300 毫秒内" : "长按动作 · 600 毫秒"
      pane.text(title, 18, 108, cw - 155, 13, .medium)
      pane.btn("录入快捷键", 17, cw - 135, 100, 119, "keyboard", 3)
      popup = NSPopUpButton(frame: NSRect(x: 13, y: 139, width: cw - 127, height: 30))
      popup.addItems(withTitles: actions)
      pane.addSubview(popup)
      pane.btn("追加", 11, cw - 102, 136, 86, "plus")
      let tray = pane.box(16, 181, cw - 32, height - 291, soft, 10)
      let list = NSScrollView(frame: tray.bounds.insetBy(dx: 5, dy: 3))
      let stride: CGFloat = height < 420 ? 32 : 36
      list.drawsBackground = false
      list.hasVerticalScroller = true
      list.autohidesScrollers = true
      let doc = Surface(
        frame: NSRect(
          x: 0, y: 0, width: tray.bounds.width - 22, height: max(38, CGFloat(steps.count) * stride))
      )
      doc.color = .clear
      if steps.isEmpty || steps.first?.hasPrefix("默认#") == true {
        let inherited = steps.first.flatMap { Int($0.dropFirst(3)) } ?? s
        doc.text(
          global ? "沿用各场景操作" : "默认  ·  " + defaultTitle(inherited, key, gesture), 10, 8,
          doc.bounds.width - 18, 13,
          .medium)
      } else {
        for (j, a) in steps.enumerated() {
          doc.btn(
            "\(j+1)   " + caption(a), 500 + j, 0, stride * CGFloat(j), doc.bounds.width, "",
            stepIndex == j ? 1 : 3, stride - 2)
        }
      }
      list.documentView = doc
      tray.addSubview(list)
      doc.scrollToVisible(NSRect(x: 0, y: stride * CGFloat(stepIndex), width: 10, height: 32))
      pane.btn(global ? "范围 · 全局" : "范围 · 当前场景", 22, 16, height - 103, 136, "", global ? 1 : 3)
        .toolTip = "点击切换。全局覆盖同一手势，恢复默认可移除覆盖。"

      for (j, icon) in ["arrow.up", "arrow.down", "plus.square.on.square", "trash"].enumerated() {
        pane.btn("", 30 + j, cw - 176 + CGFloat(41 * j), height - 103, 36, icon, 3).toolTip =
          ["上移", "下移", "复制", "删除"][j]
      }
      pane.btn("恢复默认", 13, 16, height - 52, 103)
      pane.btn("面板", 20, 126, height - 52, 76, "square.grid.3x3", 3)
      pane.btn("保存映射", 14, cw - 126, height - 52, 110, "checkmark", 2)
    }
    if voice {
      let v = root.box(right, h - 110, cw, 92)
      v.text("语音识别", 17, 12, 95, 14, .semibold)
      v.btn("语音草稿", 21, cw - 104, 4, 95, "waveform", 3)
      v.text(config.native == true ? "Codex 音频输入" : "Mac 默认麦克风", 101, 13, cw - 213, 12, .regular, .secondaryLabelColor).alignment =
        .right
      var modes = [("Apple 自动",15)]
      if controller.speech?.supportsOnDeviceRecognition == true { modes.append(("仅本机",16)) }
      if controller.nativeAvailable && !simulation { modes.append(("Codex 听写",28)) }
      let width = (cw - 32 - CGFloat(modes.count-1)*6) / CGFloat(modes.count)
      let selected = config.native == true ? 28 : (config.local ? 16 : 15)
      for (i,m) in modes.enumerated() {
        v.btn(m.0,m.1,16+CGFloat(i)*(width+6),44,width,"",m.1 == selected ? 1 : 0)
      }
    }
  }
}

// The shell alone is translucent. Labels and glyphs keep their full contrast.
struct HUDStyle {
  var placement:Int
  var large:Bool
  var opacity:Int
  static var current:Self {
    Self(placement:min(3,max(0,prefs.integer(forKey:"hud.position"))),
         large:prefs.bool(forKey:"hud.large"),
         opacity:min(2,max(0,prefs.integer(forKey:"hud.opacity"))))
  }
  var alpha:CGFloat {NSWorkspace.shared.accessibilityDisplayShouldReduceTransparency ? 1 : [0.88,0.74,1][opacity]}
  func origin(_ area:CGRect,_ size:CGSize)->CGPoint {
    let x=placement==1 ? area.minX+14 : placement==2 ? area.maxX-size.width-14 : area.midX-size.width/2
    let y=placement==3 ? area.minY+14 : area.maxY-size.height-12
    return CGPoint(x:round(x),y:round(y))
  }
}
final class VoiceHUD:Surface {
  var tone=ink(0x69f6d5)
  var mix=ink(0x73aaff)
  var opacity:CGFloat=0.88
  var wave=false, phase:CGFloat=0
  var animation:Timer?
  override func viewDidMoveToWindow() {
    super.viewDidMoveToWindow()
    animation?.invalidate()
    if window != nil && wave && !simulation && !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion {
      animation=Timer.scheduledTimer(withTimeInterval:1/24,repeats:true){[weak self] t in
        guard let v=self,v.window?.isVisible==true else { t.invalidate();return }
        v.phase+=0.22;v.needsDisplay=true
      }
    }
  }
  override func draw(_ dirtyRect:NSRect) {
    let h=bounds.height,w=bounds.width
    let r=min(h/2,22)
    let outline=NSBezierPath(roundedRect:bounds.insetBy(dx:0.6,dy:0.6),xRadius:r,yRadius:r)
    NSGraphicsContext.saveGraphicsState()
    outline.addClip()
    NSGradient(colors:[ink(0x162033).withAlphaComponent(opacity),ink(0x090e1b).withAlphaComponent(opacity),ink(0x161830).withAlphaComponent(opacity)])?.draw(in:bounds,angle:8)
    for (x,c) in [(CGFloat(24),tone),(w-10,mix)] {
      NSGradient(starting:c.withAlphaComponent(0.23),ending:c.withAlphaComponent(0))?.draw(fromCenter:CGPoint(x:x,y:0),radius:0,toCenter:CGPoint(x:x,y:0),radius:82,options:[])
    }
    NSGraphicsContext.restoreGraphicsState()
    outline.lineWidth=1
    NSGraphicsContext.saveGraphicsState()
    let cg=NSGraphicsContext.current!.cgContext
    cg.addPath(CGPath(roundedRect:bounds.insetBy(dx:0.6,dy:0.6),cornerWidth:r,cornerHeight:r,transform:nil))
    cg.setLineWidth(1);cg.replacePathWithStrokedPath();cg.clip()
    NSGradient(colors:[tone.withAlphaComponent(0.83),NSColor.white.withAlphaComponent(0.16),mix.withAlphaComponent(0.72)])?.draw(in:bounds,angle:0)
    NSGraphicsContext.restoreGraphicsState()
    let ring=NSRect(x:9,y:h/2-14,width:28,height:28)
    tone.withAlphaComponent(0.12).setFill()
    NSBezierPath(ovalIn:ring).fill()
    tone.withAlphaComponent(0.4).setStroke()
    let edge=NSBezierPath(ovalIn:ring);edge.lineWidth=0.8;edge.stroke()
    if wave {
      for i in 0..<11 {
        let f=CGFloat(i)/10
        let amp=4+sin(f * .pi)*(8+7*sin(phase+CGFloat(i)*1.4))+3*abs(cos(phase*0.75+CGFloat(i)))
        let bar=NSRect(x:w-56+CGFloat(i)*4,y:(h-amp)/2,width:2.3,height:amp)
        (tone.blended(withFraction:f,of:mix) ?? tone).setFill()
        NSBezierPath(roundedRect:bar,xRadius:1.2,yRadius:1.2).fill()
      }
    }
  }
  static func build(_ text:String,_ kind:Controller.Notice,_ style:HUDStyle,_ maxWidth:CGFloat)->VoiceHUD {
    let v=VoiceHUD(frame:.zero)
    v.opacity=style.alpha
    var title=text,detail=""
    switch kind {
    case .record:
      let native=text.hasPrefix("Codex")
      title=native ? "Codex 听写" : "正在听写"
      detail=native ? "松开插入文字" : "Mac 默认输入 · 松开转写"
      v.wave=true
    case .transcribe: title="正在转写";detail="等待识别结果";v.wave=true
    case .queued: title="已记录确认";detail="核对通过后提交一次"
    case .ready: title="请核对文字";detail="按确定或轻点话筒提交"
    case .warning:
      v.tone=ink(0xffc16f);v.mix=ink(0xff8078)
      if let split=text.range(of:" · 未发送，") {
        title=String(text[..<split.lowerBound]);detail="未发送 · 请查看语音草稿"
      }
    default:break
    }
    if [.ready,.mode,.info,.queued,.transcribe].contains(kind) {
      v.tone=ink(0x91daff);v.mix=ink(0xbb91ff)
    }
    let first=NSTextField(wrappingLabelWithString:title)
    first.font = .systemFont(ofSize:style.large ? 15 : 13,weight:.semibold)
    first.textColor = .white
    let second=NSTextField(labelWithString:detail)
    second.font = .systemFont(ofSize:style.large ? 13 : 11,weight:.medium)
    second.textColor=ink(0xd4dfee)
    let padding:CGFloat=v.wave ? 110 : 64
    let w=min(maxWidth,style.large ? 356:308,max(144,ceil(max(first.fittingSize.width,second.fittingSize.width))+padding))
    first.preferredMaxLayoutWidth=w-padding
    let fh=ceil(first.fittingSize.height)
    let dh=detail.isEmpty ? 0 : ceil(second.fittingSize.height)+1
    let h=max(style.large ? CGFloat(52):40,fh+dh+(style.large ? 19:13))
    v.frame=NSRect(x:0,y:0,width:w,height:h)
    let y=floor((h-fh-dh)/2)
    first.frame=NSRect(x:46,y:y,width:w-padding,height:fh)
    v.addSubview(first)
    if dh>0 {
      second.frame=NSRect(x:46,y:y+fh+1,width:w-padding,height:dh-1)
      v.addSubview(second)
    }
    let icon=NSImageView(frame:NSRect(x:15,y:h/2-8,width:16,height:16))
    icon.image=sf(kind.symbol,14);icon.contentTintColor=v.tone
    v.addSubview(icon)
    return v
  }
}
