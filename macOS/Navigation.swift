import Cocoa

func axRead(_ e: AXUIElement, _ key: String) -> CFTypeRef? {
  var a: CFTypeRef?
  guard AXUIElementCopyAttributeValue(e, key as CFString, &a) == .success else { return nil }
  return a
}
func element(_ e: AXUIElement, _ key: String) -> AXUIElement? {
  guard let v = axRead(e, key), CFGetTypeID(v) == AXUIElementGetTypeID() else { return nil }
  return (v as! AXUIElement)
}
func editable(_ e: AXUIElement) -> Bool {
  ["AXTextArea", "AXTextField", "AXComboBox"].contains(attr(e, "AXRole") ?? "")
    && attr(e, "AXSubrole") != "AXSecureTextField" && axRead(e, "AXEnabled") as? Bool != false
}
func nameOf(_ e: AXUIElement) -> String {
  for a in ["AXTitle", "AXDescription", "AXValue"] {
    if let t = attr(e, a), !t.isEmpty { return t }
  }
  return ""
}
func bounds(_ e: AXUIElement) -> CGRect? {
  var p = CGPoint.zero
  var s = CGSize.zero
  guard let a = axRead(e, "AXPosition"), let b = axRead(e, "AXSize"),
    CFGetTypeID(a) == AXValueGetTypeID(), CFGetTypeID(b) == AXValueGetTypeID(),
    AXValueGetValue(a as! AXValue, .cgPoint, &p), AXValueGetValue(b as! AXValue, .cgSize, &s),
    s.width > 0, s.height > 0
  else { return nil }
  return CGRect(origin: p, size: s)
}
func conversationRoute(_ raw: String) -> Bool {
  guard let url = URLComponents(string: raw) else { return false }
  var path = url.path
  if url.scheme == "codex", let host = url.host { path = "/" + host + path }
  if let fragment = url.fragment, fragment.hasPrefix("/") { path = fragment }
  let parts = path.split(separator: "/")
  guard parts.count == 2 else { return false }
  if parts[0] == "local" { return UUID(uuidString: String(parts[1])) != nil }
  return ["thread","threads","conversation","chat","chats","c"].contains(String(parts[0]))
    && parts[1].range(of: "^[a-zA-Z0-9_-]{6,}$", options: .regularExpression) != nil
}
func threadButton(_ classes: [String]) -> Bool {
  classes.contains("sidebar-item") && classes.contains { $0.hasPrefix("row-") }
}
func classesOf(_ e: AXUIElement) -> [String] {
  axRead(e,"AXDOMClassList") as? [String] ?? []
}
struct Tree {
  var sidebarButtons=[AXUIElement](), nextPending=[AXUIElement]()
  var expanded:Bool { !rows.isEmpty || sidebarVisible }
  var sidebarVisible=false
  var dictationButtons = [AXUIElement]()
  var sections = [AXUIElement]()
  var region: AXUIElement?
  var anchors = [AXUIElement]()
  var anchorNames = [String]()
  var currentRow: AXUIElement?
  var anchored: Bool { region != nil && anchors.count == 2 && anchorNames.count == 2 }
  var bound: Bool { identity != nil || anchored }
  func matches(_ other: Tree, navigation:Bool=false) -> Bool {
    guard (bound && other.bound) || (navigation && currentRow != nil), CFEqual(window,other.window), identity == other.identity,
      questionLabels == other.questionLabels, anchorNames == other.anchorNames,
      anchors.count == other.anchors.count,
      zip(anchors,other.anchors).allSatisfy({ CFEqual($0.0,$0.1) }) else { return false }
    if (card == nil) != (other.card == nil) { return false }
    if let c = card { guard let b = other.card,CFEqual(c,b) else { return false } }
    if let r = region { guard let b = other.region, CFEqual(r,b) else { return false } }
    if let row = currentRow { guard let b = other.currentRow, CFEqual(row,b) else { return false } }
    return (currentRow == nil) == (other.currentRow == nil)
  }
  var webAreas = 0, documents = 0, candidates = 0
  let window: AXUIElement
  var nodes = [AXUIElement]()
  var card: AXUIElement?
  var rows = [AXUIElement](), choices = [AXUIElement](), editors = [AXUIElement](),
    submit = [AXUIElement](), bars = [AXUIElement]()
  var identity: String?
  var questionLabels = [String]()
  init?() {
    guard let app = front else { return nil }
    let root = AXUIElementCreateApplication(app.processIdentifier)
    AXUIElementSetMessagingTimeout(root, 0.15)
    guard let w = element(root, "AXFocusedWindow"), let frame = bounds(w) else { return nil }
    window = w
    let codex = isCodex(app.bundleIdentifier)
    var stack = [(w,false)]
    var regions = [AXUIElement]()
    var headings = [AXUIElement]()
    var urls = Set<String>()
    let deadline = Date().addingTimeInterval(0.65)
    while let (e,inside) = stack.popLast() {
      guard nodes.count < 2000, Date() < deadline else { return nil }
      nodes.append(e)
      let role = attr(e, "AXRole") ?? ""
      let body = codex && role == "AXGroup" && attr(e,"AXSubrole") == "AXLandmarkRegion" && classesOf(e).contains("thread-scroll-container")
      if body { regions.append(e) }
      if codex && role == "AXGroup" && attr(e,"AXSubrole") == "AXLandmarkNavigation",
        let r=bounds(e),r.intersection(frame).width>90,r.midX<frame.midX { sidebarVisible=true }
      if inside && role == "AXHeading" { headings.append(e) }
      if role == "AXWebArea" || CFEqual(e, w) {
        if role == "AXWebArea" { webAreas += 1 }
        for key in ["AXURL","AXDocument"] {
          let value = axRead(e, key)
          if let u = (value as? URL)?.absoluteString ?? (value as? String), !u.isEmpty {
            documents += 1
            if conversationRoute(u) { urls.insert(u) }
          }
        }
      }
      if attr(e, "AXSubrole") == "AXDialog" || role == "AXDialog" { card = e }
      if role == "AXButton", ["跳过", "Skip"].contains(nameOf(e)), let group = element(e, "AXParent"),
        attr(group, "AXRole") == "AXGroup",
        let children = axRead(group, "AXChildren") as? [AXUIElement],
        children.contains(where: {
          attr($0, "AXRole") == "AXButton"
            && ["Next", "下一步", "下一题", "Send", "发送", "发送消息"].contains(nameOf($0))
        })
      {
        card = group
      }
      if let kids = axRead(e, "AXChildren") as? [AXUIElement] {
        stack.append(contentsOf: kids.reversed().map { ($0, inside || body) })
      }
    }
    if regions.count == 1 {
      region = regions.first
      sections = headings
      if headings.count >= 2 {
        anchors = Array(headings.suffix(2))
        anchorNames = anchors.map(nameOf).filter { !$0.isEmpty }
      }
    }
    candidates = urls.count
    if urls.count == 1 { identity = urls.first }
    if CommandLine.arguments.contains("--editor-check"), app.bundleIdentifier == "local.miscenes.editorfixture",
      app.bundleURL?.lastPathComponent == "Editor.app" { identity = "offline-\(app.processIdentifier)" }
    for e in nodes {
      guard let r = attr(e, "AXRole"),
        [
          "AXTextField", "AXTextArea", "AXComboBox", "AXButton", "AXRadioButton", "AXLink", "AXRow",
          "AXScrollBar",
        ].contains(r), let rect = bounds(e), rect.intersects(frame)
      else { continue }
      if codex && r == "AXButton" && buttonKind(e) != nil { dictationButtons.append(e) }
      if codex && r == "AXButton" {
        let classes=classesOf(e)
        let label=nameOf(e)
        if classes.contains("group/sidebar-trigger") || ["切换侧边栏","切换侧栏","打开侧边栏","关闭侧边栏","Toggle sidebar","Show sidebar","Hide sidebar"].contains(label) {
          sidebarButtons.append(e);continue
        }
        if ["下一待处理对话","下一条待处理对话","Next pending conversation","Next thread requiring attention"].contains(label) {
          nextPending.append(e);continue
        }
        if rect.midX < frame.midX, rect.intersection(frame).width>50, !label.isEmpty,
          threadButton(classes) || classes.contains("sidebar-row-focus") || (classes.contains("sidebar-item") && ["新建对话","New chat","New thread","显示更多","Show more","更多","Show less","收起"].contains(label)) {
          rows.append(e);continue
        }
      }
      if let card = card, let cr = bounds(card), !cr.contains(CGPoint(x: rect.midX, y: rect.midY)) {
        continue
      }
      if editable(e), attr(e, "AXSubrole") != "AXSearchField",
        rect.midX > frame.minX + frame.width * 0.28
      {
        editors.append(e)
      }
      if r == "AXScrollBar", rect.midX > frame.midX, rect.height > rect.width { bars.append(e) }
      if r == "AXRadioButton" { choices.append(e) }
      if r == "AXButton",
        submitLabel(nameOf(e),card != nil)
      {
        submit.append(e)
      }
      if !codex, card == nil, rect.midX < frame.minX + frame.width * 0.40,
        ["AXRow", "AXLink"].contains(r) || (r == "AXButton" &&
          (attr(e, "AXIdentifier") ?? "").range(of: "(thread|conversation)[-_][a-fA-F0-9-]{36}$", options: .regularExpression) != nil),
        !nameOf(e).isEmpty
      {
        rows.append(e)
      }
    }
    if card != nil { choices.sort { (bounds($0)?.minY ?? 0) < (bounds($1)?.minY ?? 0) } }
    questionLabels = choices.map(nameOf)
    if let c = card {
      questionLabels.append(nameOf(c))
      if let rect = bounds(c) {
        questionLabels += nodes.filter { attr($0,"AXRole") == "AXHeading" && (bounds($0).map(rect.intersects) ?? false) }.map(nameOf)
      }
    }
    if codex {
      let active = rows.filter {threadButton(classesOf($0))}.filter { row in
        attr(row,"AXARIACurrent") == "page" || axRead(row,"AXSelected") as? Bool == true
      }
      if active.count == 1 { currentRow = active.first }
      if active.count > 1 || urls.count > 1 { return nil }
    }
    if urls.isEmpty {
      let selected = rows.filter { axRead($0, "AXSelected") as? Bool == true }
      if selected.count == 1,
        let link = (axRead(selected[0], "AXURL") as? URL)?.absoluteString
          ?? attr(selected[0], "AXIdentifier"),
        link.range(of: "[0-9a-fA-F]{8}-[0-9a-fA-F-]{27,}", options: .regularExpression) != nil
      {
        identity = link
      }
    }
    if card == nil {
      rows.sort { (bounds($0)?.minY ?? 0) < (bounds($1)?.minY ?? 0) }
    }
  }
  func editor() -> AXUIElement? {
    if let focused = focus(), editors.contains(where: { CFEqual($0, focused) }) { return focused }
    return editors.count == 1 ? editors.first : nil
  }
}
func verticalPosition(_ e: AXUIElement) -> CGFloat? {
  var p = CGPoint.zero
  guard let a = axRead(e,"AXPosition"), CFGetTypeID(a) == AXValueGetTypeID(),
    AXValueGetValue(a as! AXValue,.cgPoint,&p) else { return nil }
  return p.y
}
func gradedInterval(_ base:Double,_ elapsed:Double)->Double {
  let scale:Double = elapsed<1 ? 1 : elapsed<1.8 ? 0.8 : elapsed<2.8 ? 0.65 : 0.50
  return max(0.035,base*scale)
}
func navigationInterval(_ elapsed:Double)->Double? {
  elapsed>=15 ? nil : elapsed<0.65 ? 0.09 : gradedInterval(0.06,elapsed)
}
func submitLabel(_ name:String,_ card:Bool)->Bool {
  ["发送","发送消息","Send","Send message"].contains(name) ||
    (card ? ["下一步","下一题","Next"] : ["引导","Steer"]).contains(name)
}
func predictedInsertion(_ before:String,_ text:String,_ range:NSRange?)->String? {
  guard let r=range else {return before+text}
  guard let selected=Range(r,in:before) else {return nil}
  return before.replacingCharacters(in:selected,with:text)
}
func insertedText(_ e:AXUIElement,_ before:String,_ text:String)->String? {
  var r=CFRange()
  if let v=axRead(e,"AXSelectedTextRange"),CFGetTypeID(v)==AXValueGetTypeID(),
     AXValueGetValue(v as! AXValue,.cfRange,&r),r.location>=0,r.length>=0,
     r.location<=before.utf16.count,r.length<=before.utf16.count-r.location {
    return predictedInsertion(before,text,NSRange(location:r.location,length:r.length))
  }
  return before+text
}
extension Controller {
  func restoreScroll() {
    restoreTimer?.invalidate()
    defer {scrollPoint=nil;scrollOrigin=nil}
    if let pt=scrollPoint,let origin=scrollOrigin,let p=CGEvent(source:nil)?.location,
      abs(p.x-pt.x)<2 && abs(p.y-pt.y)<2 && NSEvent.pressedMouseButtons==0 {
      CGWarpMouseCursorPosition(origin)
    }
  }
  func endBrowsing() {
    browsing=nil
    if scrollTicks>0 {diagnose("scroll completed ticks=\(scrollTicks)");scrollTicks=0}
  }
  func scrollPane(_ up: Bool, snapshot:Tree?=nil) {
    guard let tree=snapshot ?? Tree() else {note("未识别窗口");return}
    if let body=tree.region, let frame=bounds(tree.window),let clip=bounds(body)?.intersection(frame),
      let pid=owner,pid==front?.processIdentifier,tree.card==nil {
      guard !simulation,clip.width>80,clip.height>80,NSEvent.pressedMouseButtons==0,
        NSEvent.modifierFlags.intersection([.control,.option,.shift,.command]).isEmpty,
        let origin=CGEvent(source:nil)?.location,
        let event=CGEvent(scrollWheelEvent2Source:nil,units:.pixel,wheelCount:1,wheel1:up ? 96 : -96,wheel2:0,wheel3:0)
        else {return}
      let pt=CGPoint(x:clip.midX,y:clip.midY)
      if let old=scrollPoint,abs(old.x-origin.x)>2 || abs(old.y-origin.y)>2 {
        timer?.invalidate();restoreScroll();endBrowsing();return
      }
      var hit:AXUIElement?
      var hitPID:pid_t=0
      guard AXUIElementCopyElementAtPosition(AXUIElementCreateSystemWide(),Float(pt.x),Float(pt.y),&hit) == .success,
        let hit=hit,AXUIElementGetPid(hit,&hitPID) == .success,hitPID==pid,let win=element(AXUIElementCreateApplication(pid),"AXFocusedWindow"),CFEqual(win,tree.window),front?.processIdentifier==pid else {return}
      if scrollOrigin==nil {scrollOrigin=origin}
      scrollPoint=pt
      if abs(pt.x-origin.x)>1 || abs(pt.y-origin.y)>1 {
        CGWarpMouseCursorPosition(pt)
        CGEvent(mouseEventSource:nil,mouseType:.mouseMoved,mouseCursorPosition:pt,mouseButton:.left)?.post(tap:.cghidEventTap)
      }
      event.location=pt
      event.post(tap:.cghidEventTap)
      scrollTicks+=1
      restoreTimer?.invalidate()
      restoreTimer=Timer.scheduledTimer(withTimeInterval:0.52,repeats:false){_ in self.restoreScroll()}
      return
    }
    guard let bar = tree.bars.last, let n = axRead(bar, "AXValue") as? Double
    else {
      note("未找到可滚动区域")
      return
    }
    if AXUIElementSetAttributeValue(
      bar, "AXValue" as CFString, NSNumber(value: min(1, max(0, n + (up ? -0.08 : 0.08)))))
      != .success
    {
      note("无法滚动该区域")
    }
  }
  func navigate(_ i: Int, _ chat: Bool) {

    if let prior=browsing {
      guard let pid=owner,front?.processIdentifier==pid,
        let window=element(AXUIElementCreateApplication(pid),"AXFocusedWindow"),CFEqual(window,prior.window)
      else {timer?.invalidate();endBrowsing();return}
    }
    guard let t = browsing ?? Tree() else {
      note("无法识别前台窗口")
      return
    }
    if !chat {
      guard isCodex(front?.bundleIdentifier), owner == front?.processIdentifier else {return}
      if held != nil && i<2 && t.card==nil {browsing=t}
      switch routeCodex(i,choices:!t.choices.isEmpty,expanded:t.expanded) {
      case "sidebar":toggleSidebar(t);return
      case "pending":pendingThread(t);return
      case "scroll":
        selectedRow=nil
        if i<2 {scrollPane(i==0,snapshot:t)}
        return
      default:break
      }
    }
    if i == 5 {
      selectedRow = nil
      guard let editor = t.editor() else {
        note("未找到唯一编辑框")
        return
      }
      AXUIElementSetAttributeValue(editor, "AXFocused" as CFString, kCFBooleanTrue)
      if let f = focus(), CFEqual(editor, f), front?.processIdentifier == owner { stroke((51, [])) }
      return
    }
    if !chat && t.card != nil && t.choices.isEmpty { note("请在问题卡中选择"); return }
    var rows = chat ? t.rows.filter { attr($0,"AXRole") == "AXRow" } : (t.choices.isEmpty ? t.rows : t.choices)
    if chat && rows.isEmpty {
      note("未识别会话列表，未执行操作")
      return
    }
    if !chat && !t.choices.isEmpty && t.submit.count==1,let b=t.submit.first,
      t.card != nil,axRead(b,"AXEnabled") as? Bool == true {rows.append(b)}
    if !chat, browsing==nil, let old=selectionTree, !old.matches(t,navigation:true) { selectedRow=nil }
    let previous =
      chat
      ? rows.firstIndex { axRead($0, "AXSelected") as? Bool == true }
      : rows.firstIndex { e in
        selectedRow.map { CFEqual(e, $0) } == true && nameOf(e) == selectedName
      }
    if i == 4 && previous == nil {
      note("请先预选，或听写后确认")
      return
    }
    guard !rows.isEmpty else {
      note("没有可操作的会话或选项")
      return
    }
    let start = previous ?? rows.firstIndex { row in t.currentRow.map { CFEqual(row,$0) } == true }
    let idx =
      i == 4
      ? previous!
      : start.map { min(rows.count-1,max(0,$0+(i==0 ? -1 : 1))) } ?? (i==0 && !t.choices.isEmpty ? t.choices.count-1 : 0)
    let row = rows[idx]
    if chat || i == 4 {
      selectedRow = nil
      guard owner == front?.processIdentifier else { return }
      if chat {
        guard attr(row,"AXRole") == "AXRow" else { note("未确认会话行"); return }
        AXUIElementSetAttributeValue(row,"AXSelected" as CFString,kCFBooleanTrue)
        return
      }
      if t.submit.contains(where:{ CFEqual(row,$0) }) {
        guard t.card != nil, !t.choices.isEmpty, let fresh=Tree(), t.matches(fresh), fresh.submit.count==1,
          CFEqual(fresh.submit[0],row), owner==front?.processIdentifier else {note("问题已变化，取消确认");return}
      }
      if AXUIElementPerformAction(row, "AXPress" as CFString) != .success {
        AXUIElementSetAttributeValue(row, "AXSelected" as CFString, kCFBooleanTrue)
      }
    } else {
      if let frame=bounds(t.window),let rect=bounds(row),!frame.contains(rect) {
        _=AXUIElementPerformAction(row,"AXScrollToVisible" as CFString)
      }
      selectedRow = row
      selectionTree=t
      selectedName = nameOf(row)
      if let r=bounds(row) {selectionFrame.show(r)}
      if showing == .ready {hide()}
    }
  }
  func prepare() -> AXUIElement? {
    session = nil
    original = nil
    selectedRow = nil
    gate = Gate()
    if !isCodex(front?.bundleIdentifier) { return focus() }
    guard let t = Tree(), let e = t.editor(),owner == front?.processIdentifier else { return nil }
    guard t.bound else { return nil }
    AXUIElementSetAttributeValue(e, "AXFocused" as CFString, kCFBooleanTrue)
    guard let f = focus(), CFEqual(f, e) else { return nil }
    session = t
    original = attr(e, "AXValue")
    return e
  }
  func unchanged() -> Bool {
    guard sameTarget() else { return false }
    guard let t = session else { return !isCodex(front?.bundleIdentifier) }
    guard let now = Tree(), t.matches(now),
      let e = now.editor(), let target = target, CFEqual(e, target)
    else { return false }
    if let card = t.card { return now.card.map { CFEqual(card, $0) } == true }
    return now.card == nil
  }
  func rescue(_ text: String, _ message: String) {
    reset()
    diagnose("voice recovery " + message)
    guard !text.isEmpty else { note("未识别到文字"); return }
    draft.cancel()
    draft.locking = true
    draft.text.string += (draft.text.string.isEmpty ? "" : "\n") + text
    draft.locking = false
    draft.status.stringValue = message + "，已取消确认。请核对原输入框，避免重复粘贴。"
    note(message+" · 未发送，文字保存在菜单栏「语音草稿」")
  }
  func transcribed(_ text: String) {
    guard !text.isEmpty, unchanged(), let e = target,
      session == nil || (original != nil && attr(e, "AXValue") == original)
    else {
      rescue(text,"目标或草稿变化")
      return
    }
    let before = attr(e, "AXValue") ?? ""
    let token = serial
    if session != nil {
      expectedInsertion=insertedText(e,before,text)
      guard pasteOnce(text, pid, {
        self.serial == token && self.sameTarget() && attr(e,"AXValue") == before
      }) else { rescue(text,"无法安全粘贴"); return }
      diagnose("voice paste dispatched")
    } else {
      guard AXUIElementSetAttributeValue(e,"AXSelectedText" as CFString,text as CFString) == .success else {
        rescue(text,"输入框不支持写入"); return
      }
    }
    verifyInsertion(e, before, text, token, Date().addingTimeInterval(2.2))
  }
  func verifyInsertion(_ e: AXUIElement, _ before: String, _ text: String, _ token: Int, _ deadline: Date) {
    DispatchQueue.main.asyncAfter(deadline:.now()+0.15) {
      guard self.serial == token else { return }
      guard self.sameTarget() else { self.rescue(text,"输入焦点变化"); return }
      let result = attr(e,"AXValue")
      if Date() < deadline && (result == nil || result == before || !(result?.contains(text) ?? false)) {
        self.verifyInsertion(e,before,text,token,deadline)
        return
      }
      guard let current = result, current != before, current.contains(text), self.unchanged() else {
        self.rescue(text,"无法核对写入")
        return
      }
      self.gate.pending = false
      diagnose("voice verified exact=\(current == self.expectedInsertion)")
      if self.session?.bound == true && current == self.expectedInsertion {
        self.draftText = current
        self.draftUntil = Date().addingTimeInterval(60)
        if self.gate.queued { self.confirm(); return }
      } else { self.gate = Gate() }
      if self.draftUntil>Date() {self.note("核对后按确定或轻点话筒提交",.ready)}
      else if self.session != nil {self.note("文字已写入，请在输入框手动确认")}
      else {self.hide()}
    }
  }
  func confirm() {
    guard Date() < draftUntil, session?.bound == true, !gate.consumed, !simulation else {
      note("请在原输入框手动确认")
      return
    }
    gate.queued = true
    gate.pending = true
    draftUntil = .distantPast
    attempt(serial, Date().addingTimeInterval(5))
  }
  func attempt(_ token: Int, _ deadline: Date) {
    guard serial == token, gate.pending, gate.queued, !gate.consumed else { return }
    let fixture=CommandLine.arguments.contains("--editor-check") && front?.bundleIdentifier=="local.miscenes.editorfixture" && front?.bundleURL?.lastPathComponent=="Editor.app" && session?.identity=="offline-\(pid)"
    guard let t = session, let e = target, t.bound,
      fixture ? (sameTarget() && draftText?.isEmpty==false && attr(e,"AXValue")==draftText && Date()<deadline) : canSend(
        front?.bundleIdentifier, attr(e, "AXValue"), draftText, sameTarget(), Date() < deadline),
      let now = Tree(), t.matches(now),
      now.submit.count <= 1, let editor = now.editor(), CFEqual(editor, e),
      t.card == nil && now.card == nil
        || (t.card != nil && now.card != nil && CFEqual(t.card!, now.card!)),
      t.questionLabels == now.questionLabels
    else {
      diagnose("voice confirm cancelled deadline=\(Date()>=deadline) focused=\(sameTarget())")
      reset()
      note("会话、问题或草稿变化，已取消")
      return
    }
    diagnose("voice confirm candidates=\(now.submit.count)")
    guard let button = now.submit.first, axRead(button, "AXEnabled") as? Bool == true else {
      DispatchQueue.main.asyncAfter(deadline: .now() + 0.22) { self.attempt(token, deadline) }
      return
    }
    guard (fixture ? (front?.bundleIdentifier=="local.miscenes.editorfixture" && t.identity=="offline-\(pid)") : isCodex(front?.bundleIdentifier)),
      submitLabel(nameOf(button),t.card != nil),
      sameTarget(), attr(e, "AXValue") == draftText, Date() < deadline, gate.take(true)
    else {
      reset()
      note("未确认提交目标")
      return
    }
    let status=AXUIElementPerformAction(button,"AXPress" as CFString)
    diagnose("voice confirm status=\(status.rawValue)")
    if status != .success {note("提交失败，请手动检查")} else {note("已执行确认",.done)}
  }
}

extension Controller {
  func probeCodex() {
    guard isCodex(front?.bundleIdentifier), AXIsProcessTrusted() else { return }
    guard let t = Tree() else {
      diagnose("Codex AX unavailable")
      note("未读取到完整的 Codex 窗口")
      return
    }
    nativeAvailable = t.dictation(.start) != nil
    let stable = Tree().map { t.matches($0) } ?? false
    let result =
      "会话" + (t.identity != nil ? "已识别" : (t.anchored ? "正文已定位" : "未确认"))
      + " · 编辑框 \(t.editors.count) · 选项 \(t.choices.count) · 侧栏 \(t.rows.count)"
    diagnose(
      "Codex AX expanded=\(t.expanded) switches=\(t.sidebarButtons.count) dictation=\(nativeAvailable) anchors=\(t.anchorNames.count) stable=\(stable) current=\(t.currentRow != nil) web=\(t.webAreas) docs=\(t.documents) routes=\(t.candidates) identity=\(t.identity != nil) editors=\(t.editors.count) options=\(t.choices.count) rows=\(t.rows.count) submit=\(t.submit.count)"
    )
    note(result,.info)
  }
}

// Restore all materialized types only while the temporary pasteboard is still ours.
func pasteOnce(_ text: String, _ pid: pid_t, _ valid: () -> Bool) -> Bool {
  let board = NSPasteboard.general
  let initial = board.changeCount
  var saved = [NSPasteboardItem]()
  for item in board.pasteboardItems ?? [] {
    let copy = NSPasteboardItem()
    for type in item.types {
      guard let data = item.data(forType:type), copy.setData(data,forType:type) else { return false }
    }
    saved.append(copy)
  }
  guard let down = CGEvent(keyboardEventSource:nil,virtualKey:9,keyDown:true),
    let up = CGEvent(keyboardEventSource:nil,virtualKey:9,keyDown:false),
    valid(), front?.processIdentifier == pid, board.changeCount == initial else { return false }
  board.clearContents()
  guard board.setString(text,forType:.string) else {
    if !saved.isEmpty { board.writeObjects(saved) }
    return false
  }
  let stamp = board.changeCount
  let restore = {
    guard board.changeCount == stamp else { return }
    board.clearContents()
    if !saved.isEmpty { board.writeObjects(saved) }
  }
  guard valid(), front?.processIdentifier == pid, board.changeCount == stamp else { restore(); return false }
  down.flags = .maskCommand
  up.flags = .maskCommand
  if pid == ProcessInfo.processInfo.processIdentifier && CommandLine.arguments.contains("--paste-check") && !CGPreflightPostEventAccess() {
    diagnose("paste isolated AppKit event injection")
    for kind in [NSEvent.EventType.keyDown,.keyUp] {
      if let ev = NSEvent.keyEvent(with:kind,location:.zero,modifierFlags:.command,timestamp:ProcessInfo.processInfo.systemUptime,windowNumber:NSApp.keyWindow?.windowNumber ?? 0,context:nil,characters:"v",charactersIgnoringModifiers:"v",isARepeat:false,keyCode:9) { NSApp.postEvent(ev,atStart:false) }
    }
  } else {
    down.postToPid(pid)
    up.postToPid(pid)
  }
  DispatchQueue.main.asyncAfter(deadline:.now()+0.85,execute:restore)
  return true
}
