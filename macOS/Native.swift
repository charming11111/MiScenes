import Cocoa

enum DictationButton { case start, insert, cancel }
func dictationButton(_ name:String) -> DictationButton? {
  switch name.trimmingCharacters(in:.whitespacesAndNewlines) {
  case "Dictate","Start dictation","听写","开始听写","语音听写","语音输入","口述","开始口述","语音转文字","语音转文本": return .start
  case "Stop dictation","停止听写","结束听写","停止语音听写","停止口述": return .insert
  case "Cancel dictation","取消听写": return .cancel
  default:return nil
  }
}
func buttonKind(_ e: AXUIElement) -> DictationButton? {
  let labels = ["AXTitle","AXDescription","AXHelp"].compactMap {attr(e,$0)}.filter { !$0.isEmpty }
  guard !labels.contains(where:{ $0.contains("发送") || $0.contains("提交") || $0.lowercased().contains("send") || $0.lowercased().contains("submit") }) else {return nil}
  let kinds = labels.compactMap(dictationButton)
  guard let kind = kinds.first,kinds.allSatisfy({ $0 == kind }) else {return nil}
  return kind
}
extension Tree {
  func dictation(_ kind:DictationButton) -> AXUIElement? {
    let matches = dictationButtons.filter { buttonKind($0) == kind && (axRead($0,"AXEnabled") as? Bool) == true }
    return matches.count == 1 ? matches.first : nil
  }
}
extension Controller {
  func nativeBegin() {
    guard let app = front,isCodex(app.bundleIdentifier),app.processIdentifier == owner,
      let e = prepare(), let t = session, let button = t.dictation(.start),
      let before = original, attr(e,"AXValue") == before, front?.processIdentifier == owner,
      AXUIElementPerformAction(button,"AXPress" as CFString) == .success else {
      note("未定位原生听写，未启动录音")
      return
    }
    target = e
    pid = app.processIdentifier
    nativeRecording = true
    updateMark()
    note("Codex 听写 · 松开插入文字",.record)
    diagnose("native started")
    let token = serial
    DispatchQueue.main.asyncAfter(deadline:.now()+55) {
      if token == self.serial && self.nativeRecording { self.reset(); self.note("已取消，请检查 Codex 听写状态") }
    }
  }
  func nativeEnd() {
    nativeRecording = false
    updateMark()
    gate.start()
    let token = serial
    let deadline = Date().addingTimeInterval(2)
    func stop() {
      guard token == serial,gate.pending else {return}
      guard pid == front?.processIdentifier,let prior = session,let now = Tree(),prior.matches(now) else {
        reset(); note("会话变化，请手动检查 Codex 听写"); return
      }
      guard let button = now.dictation(.insert) else {
        if Date() < deadline {DispatchQueue.main.asyncAfter(deadline:.now()+0.15){stop()};return}
        reset();note("未找到停止听写，请在 Codex 手动结束");return
      }
      guard front?.processIdentifier == pid, AXUIElementPerformAction(button,"AXPress" as CFString) == .success else {
        reset();note("无法结束，请在 Codex 手动停止");return
      }
      diagnose("native insert requested")
      note("Codex 正在转写",.transcribe)
      pollNative(token,Date().addingTimeInterval(18),nil)
    }
    stop()
  }
  func pollNative(_ token:Int,_ until:Date,_ previous:String?) {
    DispatchQueue.main.asyncAfter(deadline:.now()+0.35) {
      guard self.serial == token,self.gate.pending else { return }
      guard self.pid == front?.processIdentifier,let old = self.session,let now = Tree(),old.matches(now),
        Date() < until,let before = self.original,let e = self.target else {
        self.reset();self.note("原生听写目标变化或超时，已取消确认");return
      }
      if let value = attr(e,"AXValue"),value != before,now.dictation(.start) != nil {
        if previous == nil { self.pollNative(token,until,value);return }
        guard previous == value,self.unchanged(),value.hasPrefix(before) else {
          self.reset();self.note("草稿已变化，请手动核对");return
        }
        self.gate.pending = false
        self.draftText = value
        self.draftUntil = Date().addingTimeInterval(60)
        // Native dictation does not provide an independent transcript.
        self.gate.queued = false
        self.note("核对后按确定或轻点话筒提交",.ready)
        return
      }
      self.pollNative(token,until,nil)
    }
  }
}
