import Cocoa
import IOKit.hid
import Speech

final class Bench: NSObject, NSWindowDelegate {
  let w = NSWindow(
    contentRect: NSRect(x: 0, y: 0, width: 660, height: 370), styleMask: [.titled, .closable],
    backing: .buffered, defer: false)
  let heading = NSTextField(labelWithString: "正在检查权限")
  let status = NSTextField(wrappingLabelWithString: "未开始")
  let history = NSTextField(wrappingLabelWithString: "")
  let draft = NSTextField(wrappingLabelWithString: "本地草稿 · 不会发送到其他应用")
  let folder = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent(
    "Library/Logs/MiScenes")
  lazy var logURL = folder.appendingPathComponent("events.log")
  var stage = "keys", slot = 1
  var recording = false, heldMic = false
  var gate = Gate()
  var voiceKey = "12.545"
  var engine = AVAudioEngine()
  var request: SFSpeechAudioBufferRecognitionRequest?
  var task: SFSpeechRecognitionTask?
  var recognizer = SFSpeechRecognizer(locale: Locale(identifier: "zh-CN"))
  var generation = 0
  var hasDraft = false
  func readStage() {
    guard
      let raw = try? String(contentsOf: folder.appendingPathComponent("stage.txt"), encoding: .utf8)
    else { return }
    let next = raw.trimmingCharacters(in: .whitespacesAndNewlines)
    guard next != stage else { return }
    if let data = try? Data(contentsOf: folder.appendingPathComponent("labels.json")),
      let names = try? JSONDecoder().decode([String: String].self, from: data)
    {
      labels = names
    }
    stage = next
    if next.hasPrefix("voice ") {
      voiceKey = String(next.dropFirst(6))
      heading.stringValue = "本地草稿 · Mac 默认麦克风"
    } else {
      clearVoice()
      heading.stringValue = "00A4 实测 · " + next
    }
    log("stage=" + stage)
  }
  func clearVoice() {
    generation += 1
    if recording {
      engine.stop()
      engine.inputNode.removeTap(onBus: 0)
    }
    recording = false
    heldMic = false
    request?.endAudio()
    request = nil
    task?.cancel()
    task = nil
    gate = Gate()
    hasDraft = false
  }
  func accept() {
    if gate.pending {
      gate.ask()
      log("local queue")
      return
    }
    if hasDraft && !gate.consumed {
      gate.queued = true
      if gate.take(true) {
        log("local commit once")
        draft.stringValue = "仅本地已确认 · " + draft.stringValue
        hasDraft = false
      }
    }
  }
  func startVoice() {
    guard !gate.pending, heldMic, AVCaptureDevice.authorizationStatus(for: .audio) == .authorized,
      SFSpeechRecognizer.authorizationStatus() == .authorized, let sr = recognizer, sr.isAvailable
    else {
      log("speech unavailable")
      return
    }
    clearVoice()
    heldMic = true
    let n = engine.inputNode
    let f = n.outputFormat(forBus: 0)
    guard f.channelCount > 0, f.sampleRate > 0 else {
      log("no input")
      return
    }
    let r = SFSpeechAudioBufferRecognitionRequest()
    request = r
    r.shouldReportPartialResults = false
    let token = generation
    task = sr.recognitionTask(with: r) { result, error in
      DispatchQueue.main.async {
        guard token == self.generation else { return }
        if error != nil {
          self.clearVoice()
          self.log("speech failed")
          return
        }
        guard let result = result, result.isFinal else { return }
        guard self.gate.pending, !result.bestTranscription.formattedString.isEmpty else {
          self.clearVoice()
          self.log("no final")
          return
        }
        self.draft.stringValue = result.bestTranscription.formattedString
        self.gate.pending = false
        self.hasDraft = true
        self.log("local draft length=\(self.draft.stringValue.count)")
        if self.gate.queued { self.accept() }
      }
    }
    n.installTap(onBus: 0, bufferSize: 1024, format: f) { b, _ in r.append(b) }
    recording = true
    do {
      try engine.start()
      log("Mac mic start")
      status.stringValue = "正在使用 Mac 默认麦克风 · 松开停止"
    } catch {
      clearVoice()
      log("engine failed")
    }
    DispatchQueue.main.asyncAfter(deadline: .now() + 15) {
      if self.generation == token && (self.recording || self.gate.pending) {
        self.clearVoice()
        self.log("speech timeout")
      }
    }
  }
  @objc func grant() {
    log("permission clicked")
    status.stringValue = "正在检查授权…"
    if AVCaptureDevice.authorizationStatus(for: .audio) == .notDetermined {
      AVCaptureDevice.requestAccess(for: .audio) { ok in
        DispatchQueue.main.async {
          self.status.stringValue = ok ? "麦克风已允许，请再点一次语音授权" : "麦克风未授权"
          self.log("mic allowed=\(ok)")
        }
      }
    } else if SFSpeechRecognizer.authorizationStatus() == .notDetermined {
      SFSpeechRecognizer.requestAuthorization { v in
        DispatchQueue.main.async {
          self.status.stringValue = v == .authorized ? "语音识别已允许" : "语音识别未授权"
          self.log("speech permission=\(v.rawValue)")
        }
      }
    } else {
      status.stringValue =
        AVCaptureDevice.authorizationStatus(for: .audio) == .authorized
          && SFSpeechRecognizer.authorizationStatus() == .authorized
        ? "麦克风和语音识别已授权" : "请查看系统隐私设置中的麦克风与语音识别"
    }
  }

  let report = UnsafeMutablePointer<UInt8>.allocate(capacity: 64)
  var rawPage = Set<UInt32>()
  var pressed = Set<String>()
  var labels = [String: String]()
  func raw(_ id: UInt32, _ data: [UInt8]) {
    guard device != nil, [1, 241].contains(id), data.count <= 9 else { return }
    log("report " + String(id) + " " + data.map { String(format: "%02x", $0) }.joined())
    rawPage.insert(id == 1 ? 7 : 12)
    let keys = decoded(id, data)
    let page = id == 1 ? "7." : "12."
    let prior = pressed.filter { $0.hasPrefix(page) }
    for code in prior.subtracting(keys) { event(code, false) }
    for code in keys.subtracting(prior) { event(code, true) }
    pressed.subtract(prior)
    pressed.formUnion(keys)
  }
  var focused = false
  var device: IOHIDDevice?
  var held = [String: Double]()
  var lines = [String]()
  var started = ProcessInfo.processInfo.systemUptime
  func log(_ text: String) {
    let line = String(format: "%.3f ", ProcessInfo.processInfo.systemUptime - started) + text
    lines.append(line)
    try? (lines.joined(separator: "\n") + "\n").write(to: logURL, atomically: true, encoding: .utf8)
    history.stringValue = lines.suffix(7).joined(separator: "\n")
  }
  func windowWillClose(_ n: Notification) {
    stop()
    NSApp.terminate(nil)
  }
  func stop() {
    clearVoice()
    rawPage.removeAll()
    pressed.removeAll()
    held.removeAll()
    if let d = device {
      IOHIDDeviceClose(d, 0)
      device = nil
      log("released")
    }
    heading.stringValue = "已停止 · 请勿按键"
  }
  func check() {
    let access = IOHIDCheckAccess(kIOHIDRequestTypeListenEvent)
    log(
      "AX=\(AXIsProcessTrusted()) HID=\(access.rawValue) granted=\(access==kIOHIDAccessTypeGranted) mic=\(AVCaptureDevice.authorizationStatus(for:.audio).rawValue) speech=\(SFSpeechRecognizer.authorizationStatus().rawValue)"
    )
    guard access == kIOHIDAccessTypeGranted else {
      heading.stringValue = "输入监控未授权 · 请勿按键"
      status.stringValue = "未打开设备，请按对话提示操作。"
      return
    }
    if device != nil { return }
    IOHIDManagerSetDeviceMatching(
      manager,
      [
        "VendorID": 0x2717, "ProductID": 0x32b8, "VersionNumber": 164,
        "Transport": "Bluetooth Low Energy",
      ] as CFDictionary)
    let ds = (IOHIDManagerCopyDevices(manager) as? Set<IOHIDDevice>) ?? []
    log("matched=\(ds.count)")
    guard ds.count == 1, let d = ds.first else {
      heading.stringValue = "未唯一匹配 00A4 · 请勿按键"
      return
    }
    let code = IOHIDDeviceOpen(d, IOOptionBits(kIOHIDOptionsTypeSeizeDevice))
    log("exclusive=\(code)")
    if code != 0 {
      let shared = IOHIDDeviceOpen(d, 0)
      log("shared=\(shared)")
      guard shared == 0 else {
        heading.stringValue = "设备打开失败 · 请勿按键"
        return
      }
    }
    device = d
    IOHIDDeviceRegisterRemovalCallback(
      d,
      { _, _, _ in
        bench.log("disconnect")
        bench.stop()
      }, nil)
    IOHIDDeviceRegisterInputReportCallback(
      d, report, 64,
      { _, r, _, _, id, p, n in
        if r == 0, n > 0, n <= 9 { bench.raw(id, Array(UnsafeBufferPointer(start: p, count: n))) }
      }, nil)
    IOHIDDeviceRegisterInputValueCallback(
      d,
      { _, r, _, v in
        guard r == 0, bench.device != nil, IOHIDValueGetLength(v) <= 8 else { return }
        let e = IOHIDValueGetElement(v)
        let p = IOHIDElementGetUsagePage(e)
        let u = IOHIDElementGetUsage(e)
        guard p == 7 || p == 12, validRemoteUsage(p, u) else { return }
        let down = IOHIDValueGetIntegerValue(v) != 0
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.04) {
          if !bench.rawPage.contains(p) && bench.device != nil { bench.event("\(p).\(u)", down) }
        }
      }, nil)
    IOHIDDeviceScheduleWithRunLoop(d, CFRunLoopGetMain(), CFRunLoopMode.commonModes.rawValue)
    heading.stringValue = code == 0 ? "00A4 已独占 · 等待对话提示" : "00A4 共享读取 · 等待对话提示"
    status.stringValue = "只检测按键。禁止电源键。未启动麦克风，无全局输出。"
  }
  func event(_ code: String, _ down: Bool) {
    let t = ProcessInfo.processInfo.systemUptime
    let old = held[code]
    if down { if old == nil { held[code] = t } } else { held[code] = nil }
    let name = labels[code] ?? defaults[code].map { keys[$0] } ?? "未映射"
    let msg =
      down
      ? (old == nil ? "按下" : "重复按下")
      : (old.map { String(format: "释放 %.0f ms", (t - $0) * 1000) } ?? "孤立释放")
    log("\(code) \(name) \(msg)")
    status.stringValue = name + "  " + msg
    if stage == "scene", down, old == nil {
      if name == "上" { slot = max(0, slot - 1) }
      if name == "下" { slot = min(2, slot + 1) }
      draft.stringValue = "本地场景 · " + (name == "确定" ? "确认" : "预选") + String(slot + 1)
      log("local slot=" + String(slot))
    }
    if stage.hasPrefix("voice ") && w.isKeyWindow {
      if code == voiceKey {
        if down && old == nil {
          heldMic = true
          DispatchQueue.main.asyncAfter(deadline: .now() + 0.35) {
            if self.heldMic && self.held[code] == t && !self.gate.pending { self.startVoice() }
          }
        } else if !down, let start = old {
          heldMic = false
          if recording {
            engine.stop()
            engine.inputNode.removeTap(onBus: 0)
            recording = false
            gate.start()
            request?.endAudio()
            log("Mac mic stop")
          } else if shortMic(t - start) {
            accept()
          }
        }
      } else if name == "确定" && down && old == nil {
        accept()
      }
    }

  }
  func start() {
    try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    let b = NSButton(title: "语音授权…", target: self, action: #selector(grant))
    b.frame = NSRect(x: 510, y: 305, width: 132, height: 38)
    w.title = "MiScenes  ·  00A4 实机隔离测试"
    w.isReleasedWhenClosed = false
    w.delegate = self
    for (l, y, h) in [(heading, 307, 40), (status, 256, 44), (history, 78, 170), (draft, 16, 46)] {
      l.frame = NSRect(x: 22, y: y, width: y > 300 ? 470 : 616, height: h)
      l.font = .systemFont(ofSize: y > 300 ? 22 : 15, weight: .medium)
      w.contentView?.addSubview(l)
    }
    w.contentView?.addSubview(b)
    precondition(w.contentView?.hitTest(NSPoint(x: b.frame.midX, y: b.frame.midY)) === b)
    log("permission button hit test OK")
    // The bench window has no text inputs or default buttons. Consume local keyboard navigation only.
    NSEvent.addLocalMonitorForEvents(matching: [.keyDown, .keyUp]) { [weak self] e in
      guard self?.w.isKeyWindow == true else { return e }
      if [36, 76, 123, 124, 125, 126, 53, 48, 49].contains(e.keyCode) { return nil }
      return e
    }
    w.center()
    w.makeKeyAndOrderFront(nil)
    NSApp.activate(ignoringOtherApps: true)
    check()
    Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { _ in
      if self.device != nil {
        self.readStage()
        if self.w.isKeyWindow != self.focused {
          self.focused = self.w.isKeyWindow
          if !self.focused { self.clearVoice() }
          self.log("window active=\(self.focused)")
        }
      }
      if self.device == nil && self.lines.count < 20
        && IOHIDCheckAccess(kIOHIDRequestTypeListenEvent) == kIOHIDAccessTypeGranted
      {
        self.check()
      }
      if ProcessInfo.processInfo.systemUptime - self.started > 2400 {
        self.stop()
        NSApp.terminate(nil)
      }
    }
  }
}
let bench = Bench()

func decoded(_ id: UInt32, _ data: [UInt8]) -> Set<String> {
  if id == 1, data.count >= 8 {
    return Set(data.suffix(6).filter { $0 > 3 }.map { "7." + String($0) })
  }
  if id == 241, data.count >= 3 {
    let usages = [
      181, 182, 183, 205, 226, 229, 231, 233, 234, 338, 339, 340, 341, 387, 394, 402, 404, 545, 547,
      548, 549, 550, 551, 554,
    ]
    let bits = Array(data.suffix(3))
    return Set(
      usages.indices.filter { bits[$0 / 8] & (1 << ($0 % 8)) != 0 }.map {
        "12." + String(usages[$0])
      })
  }
  return []
}
