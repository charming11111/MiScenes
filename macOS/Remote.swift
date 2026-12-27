import Cocoa
import IOKit.hid

// Only consume a native key when its keyboard code and hardware timestamp
// match a report from our filtered HID manager. Never store other keyboards' input.
let nativeCodes: [String: Int64] = [
  "7.82": 126, "7.81": 125, "7.80": 123, "7.79": 124, "7.40": 36, "7.62": 96, "7.74": 115,
  "7.101": 110, "7.128": 72, "7.129": 73, "7.41": 53,
]
struct Stamp: Equatable {
  let time: UInt64
  let code: Int64
  let down: Bool
}
final class MatchBuffer {
  let condition = NSCondition()
  var stamps = [Stamp]()
  var consumed = [Stamp]()
  func matched(_ t: Stamp) -> Bool {
    condition.lock()
    defer { condition.unlock() }
    guard let pos = consumed.firstIndex(of: t) else { return false }
    consumed.remove(at: pos)
    return true
  }
  func put(_ stamp: Stamp) {
    condition.lock()
    defer { condition.unlock() }
    stamps.append(stamp)
    if stamps.count > 40 { stamps.removeFirst() }
    condition.broadcast()
  }
  func match(_ stamp: Stamp, wait: TimeInterval) -> Bool {
    condition.lock()
    defer { condition.unlock() }
    let deadline = Date().addingTimeInterval(wait)
    repeat {
      if let i = stamps.firstIndex(of: stamp) {
        stamps.remove(at: i)
        consumed.append(stamp)
        if consumed.count > 40 { consumed.removeFirst() }
        return true
      }
    } while wait > 0 && condition.wait(until: deadline)
    return false
  }
}
let stamps = MatchBuffer()

var previousReports = [Int: [UInt32: Set<String>]]()
let timeScale: (UInt64, UInt64) = {
  var info = mach_timebase_info_data_t()
  mach_timebase_info(&info)
  return (UInt64(info.numer), UInt64(info.denom))
}()
func timeNS(_ t: UInt64) -> UInt64 {
  (t / timeScale.1) * timeScale.0 + (t % timeScale.1) * timeScale.0 / timeScale.1
}
func report(_ d: IOHIDDevice, _ id: UInt32, _ data: [UInt8], _ tick: UInt64) {
  guard
    id == 1 && (data.count == 8 || data.count == 9)
      || id == 241 && (data.count == 3 || data.count == 4)
  else { return }
  let device = Int(bitPattern: CFHash(d))
  let next = decoded(id, data)
  let old = previousReports[device]?[id] ?? []
  previousReports[device, default: [:]][id] = next
  for (codes, down) in [(old.subtracting(next), false), (next.subtracting(old), true)] {
    for code in codes {
      if let native = nativeCodes[code], tick != 0 {
        stamps.put(Stamp(time: timeNS(tick), code: native, down: down))
      }
      DispatchQueue.main.asyncAfter(deadline: .now() + 0.025) {
        guard controller.active, controller.devices.contains(d) else { return }
        let confirmed =
          nativeCodes[code].map { stamps.matched(Stamp(time: timeNS(tick), code: $0, down: down)) }
          ?? false
        if controller.sharedDevices.contains(d) && down && ["7.40", "7.82", "7.81", "7.80", "7.79"].contains(code)
          && !confirmed && !controller.studio.win.isKeyWindow && !controller.draft.win.isKeyWindow
          && controller.learn == nil
        {
          if controller.gate.pending || controller.listening { controller.reset() }
          return
        }
        if controller.sharedDevices.contains(d), down, !confirmed, ["7.128","7.129"].contains(code),
           !controller.studio.win.isKeyWindow, controller.learn == nil,
           controller.page < 0, !controller.mouse, let i = defaults[code],
           config.resolved(config.index(front?.bundleIdentifier ?? ""),i,0) == nil {
          let s=config.index(front?.bundleIdentifier ?? "")
          guard controller.held==nil,config.uses(s,i,2) else {return}
          controller.input(code,true,device)
          if controller.held==code {controller.systemVolumeKey=code}
          return
        }
        controller.input(code, down, device)
      }
    }
  }
}
extension Controller {
  var connectionText: String {
    if simulation && levels.percent != nil { return "共享 · 1 台" }
    if !active { return paused ? "已暂停" : "请检查输入监控" }
    if devices.isEmpty { return "等待遥控器" }
    return (shared ? "共享" : "独占") + " · " + String(devices.count)
      + (AXIsProcessTrusted() ? " 台" : " 台 · 仅检测")
  }
  func installHID() {
    hidWorker.start()
    workspace.notificationCenter.addObserver(forName:NSWorkspace.willSleepNotification,object:nil,queue:.main) { _ in
      controller.closeHID()
      diagnose("sleep released")
    }
    workspace.notificationCenter.addObserver(forName:NSWorkspace.didWakeNotification,object:nil,queue:.main) { _ in
      DispatchQueue.main.asyncAfter(deadline:.now()+1) {
        controller.connect()
        diagnose("wake rescan")
      }
    }
  }
  func setFilter() {
    guard active, shared, AXIsProcessTrusted(), filterPort == nil else { return }
    let mask =
      (1 << CGEventType.keyDown.rawValue) | (1 << CGEventType.keyUp.rawValue) | (1 << 14) as CGEventMask
    guard
      let port = CGEvent.tapCreate(
        tap: .cgSessionEventTap, place: .headInsertEventTap, options: .defaultTap,
        eventsOfInterest: mask,
        callback: { _, type, e, _ in
          let pass = Unmanaged.passUnretained(e)
          if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
            if let port = controller.filterPort { CGEvent.tapEnable(tap: port, enable: true) }
            return pass
          }
          guard controller.active, controller.shared,
            e.getIntegerValueField(.eventSourceUnixProcessID)
              != Int64(ProcessInfo.processInfo.processIdentifier)
          else { return pass }
          if type.rawValue == 14 {
            guard let n = NSEvent(cgEvent:e), n.subtype.rawValue == 8 else { return pass }
            let key = (n.data1 >> 16) & 65535
            let state = (n.data1 >> 8) & 255
            guard [0,1].contains(key), [10,11].contains(state) else { return pass }
            let stamp = Stamp(time:e.timestamp,code:key == 0 ? 72 : 73,down:state == 10)
            return stamps.match(stamp,wait:0.005) ? nil : pass
          }
          let code = e.getIntegerValueField(.keyboardEventKeycode)
          guard nativeCodes.values.contains(code) else { return pass }
          let down = type == .keyDown
          let repeated = e.getIntegerValueField(.keyboardEventAutorepeat) != 0
          if repeated { return controller.blocked.contains(code) ? nil : pass }
          if stamps.match(Stamp(time: e.timestamp, code: code, down: down), wait: 0.005) {
            if down { controller.blocked.insert(code) } else { controller.blocked.remove(code) }
            if controller.studio.win.isKeyWindow {
              diagnose("matched native key \(code) down=\(down)")
            }
            return nil
          }
          controller.blocked.remove(code)
          return pass
        }, userInfo: nil)
    else {
      diagnose("event filter unavailable")
      return
    }
    filterPort = port
    CFRunLoopAddSource(
      CFRunLoopGetMain(), CFMachPortCreateRunLoopSource(nil, port, 0), .commonModes)
    CGEvent.tapEnable(tap: port, enable: true)
    diagnose("shared filter enabled")
  }
  func closeHID() {
    levels.stop()
    active = false
    blocked.removeAll()
    if let port = filterPort {
      CFMachPortInvalidate(port)
      filterPort = nil
    }
    hidWorker.enable(false)
    sharedDevices.removeAll()
    draft.cancel()
    devices.removeAll()
    reset()
    refresh()
  }
  func connect() {
    guard !active, !paused, AccessState.current.input else {
      refresh()
      return
    }
    active = true
    hidWorker.enable(true)
    refresh()
  }
  func refresh() {
    let text = connectionText
    studio.batteryBadge.value = batteryReading
    studio.connection.stringValue = text
    studio.connection.textColor = active && !devices.isEmpty ? .systemGreen : .secondaryLabelColor
    if let b = studio.powerButton {
      b.title = active ? "暂停映射" : "启用映射"
      b.icon = active ? "pause.fill" : "play.fill"
      b.kind = active ? 0 : 2
      b.needsDisplay = true
    }
    updateMark()
  }
}

final class HIDReader {
  let device: IOHIDDevice
  let buffer = UnsafeMutablePointer<UInt8>.allocate(capacity: 64)
  let shared: Bool
  init?(_ d: IOHIDDevice) {
    device = d
    let exclusive = IOHIDDeviceOpen(d, IOOptionBits(kIOHIDOptionsTypeSeizeDevice))
    shared = exclusive != 0
    let result = shared ? IOHIDDeviceOpen(d, 0) : exclusive
    DispatchQueue.main.async { diagnose("HID exclusive=\(exclusive) open=\(result)") }
    guard result == 0 else { return nil }
    IOHIDDeviceRegisterInputReportWithTimeStampCallback(
      d, buffer, 64,
      { context, r, _, _, id, data, n, stamp in
        guard r == 0, n > 0, n <= 9, let c = context else { return }
        let device = Unmanaged<IOHIDDevice>.fromOpaque(c).takeUnretainedValue()
        report(device, id, Array(UnsafeBufferPointer(start: data, count: n)), stamp)
      }, Unmanaged.passUnretained(d).toOpaque())
    IOHIDDeviceScheduleWithRunLoop(d, CFRunLoopGetCurrent(), CFRunLoopMode.commonModes.rawValue)
  }
  func close() {
    IOHIDDeviceUnscheduleFromRunLoop(
      device, CFRunLoopGetCurrent(), CFRunLoopMode.commonModes.rawValue)
    IOHIDDeviceClose(device, 0)
    previousReports[Int(bitPattern: CFHash(device))] = nil
  }
  deinit { buffer.deallocate() }
}
final class HIDWorker {
  var readers = [IOHIDDevice: HIDReader]()
  var enabled = false
  let loopReady = DispatchSemaphore(value: 0)
  var loop: CFRunLoop!
  let monitor = IOHIDManagerCreate(nil, 0x8 /* kIOHIDManagerOptionIndependentDevices */)
  func start() {
    Thread.detachNewThread {
      self.loop = CFRunLoopGetCurrent()
      IOHIDManagerSetDeviceMatchingMultiple(
        self.monitor,
        [4, 164].map {
          [
            "VendorID": 0x2717, "ProductID": 0x32b8, "VersionNumber": $0,
            "Transport": "Bluetooth Low Energy",
          ] as [String: Any]
        } as CFArray)
      IOHIDManagerRegisterDeviceMatchingCallback(
        self.monitor, { _, _, _, _ in hidWorker.sync() }, nil)
      IOHIDManagerRegisterDeviceRemovalCallback(
        self.monitor, { _, _, _, d in hidWorker.remove(d) }, nil)
      IOHIDManagerScheduleWithRunLoop(self.monitor, self.loop, CFRunLoopMode.commonModes.rawValue)
      Timer.scheduledTimer(withTimeInterval: 3, repeats: true) { _ in self.sync() }
      self.loopReady.signal()
      CFRunLoopRun()
    }
    loopReady.wait()
  }
  func enable(_ on: Bool) {
    CFRunLoopPerformBlock(loop, CFRunLoopMode.defaultMode.rawValue) {
      self.enabled = on
      self.sync()
    }
    CFRunLoopWakeUp(loop)
  }
  func remove(_ d: IOHIDDevice) {
    guard let old = readers.removeValue(forKey: d) else { return }
    old.close()
    DispatchQueue.main.async {
      controller.devices.remove(d)
      levels.refresh()
      levels.updateUI()
      controller.sharedDevices.remove(d)
      let id = Int(bitPattern: CFHash(d))
      if controller.draft.inputOwner == id { controller.draft.cancel() }
      if controller.source.source == id { controller.reset() }
      if !controller.shared {
        if let tap = controller.filterPort { CFMachPortInvalidate(tap) }
        controller.filterPort = nil
        controller.blocked.removeAll()
      }
      diagnose("detached count=\(controller.devices.count) shared=\(controller.shared)")
      controller.refresh()
    }
  }
  func sync() {
    let found = enabled ? (IOHIDManagerCopyDevices(monitor) as? Set<IOHIDDevice> ?? []) : []
    for d in Array(readers.keys) where !found.contains(d) { remove(d) }
    for d in found where readers[d] == nil {
      guard let reader = HIDReader(d) else { continue }
      readers[d] = reader
      let shared = readers.values.contains { $0.shared }
      DispatchQueue.main.async {
        guard controller.active else { return }
        controller.devices.insert(d)
        levels.refresh()
        levels.updateUI()
        if reader.shared { controller.sharedDevices.insert(d) }
        controller.setFilter()
        controller.refresh()
        diagnose("attached count=\(controller.devices.count) shared=\(shared)")
      }
    }
  }
}
let hidWorker = HIDWorker()
