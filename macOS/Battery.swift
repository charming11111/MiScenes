import Cocoa
import CoreBluetooth
import IOKit.hid

func batteryPercent(_ data: Data?) -> Int? {
  guard let data = data, data.count == 1, let value = data.first, value <= 100 else { return nil }
  return Int(value)
}

let levels = BatteryReader()
final class BatteryReader: NSObject, CBCentralManagerDelegate, CBPeripheralDelegate {
  let service = CBUUID(string:"180F"), level = CBUUID(string:"2A19")
  var central: CBCentralManager?
  var peer: CBPeripheral?
  var percent: Int?
  var timer: Timer?
  var subscribing=false
  var supported: Bool {
    guard controller.devices.count == 1, let d = controller.devices.first else { return false }
    return (IOHIDDeviceGetProperty(d,"VersionNumber" as CFString) as? Int) == 164
  }
  func updateUI() {
    controller.studio.batteryBadge.value = controller.batteryReading
    controller.updateMark()
    let view = controller.studio.extra
    if view.section == 2 && view.win.isVisible { view.render() }
  }
  func stop() {
    timer?.invalidate()
    timer = nil
    if let p = peer { p.delegate = nil; central?.cancelPeripheralConnection(p) }
    subscribing=false
    percent = nil
    peer = nil
  }
  func refresh(_ explicit: Bool = false) {
    guard !simulation else {return}
    guard explicit || supported else {stop();return}
    if explicit { prefs.set(true,forKey:"readBattery") }
    guard prefs.bool(forKey:"readBattery") else { return }
    if CBManager.authorization == .denied || CBManager.authorization == .restricted {
      if explicit { workspace.open(URL(string:"x-apple.systempreferences:com.apple.preference.security?Privacy_Bluetooth")!) }
      return
    }
    if central == nil {
      guard explicit || CBManager.authorization == .allowedAlways else { return }
      central = CBCentralManager(delegate:self,queue:nil,options:[CBCentralManagerOptionShowPowerAlertKey:false])
      return
    }
    guard supported else {stop();return}
    guard let central = central, central.state == .poweredOn else { return }
    timer?.invalidate()
    timer = Timer.scheduledTimer(withTimeInterval:60,repeats:false) { _ in levels.refresh() }
    if let peer=peer {
      if peer.state == .connecting {return}
      if peer.state == .connected {
        if let s=peer.services?.first(where:{$0.uuid==service}) {
          if s.characteristics?.contains(where:{$0.uuid==level}) == true {read(peer)}
          else {peer.discoverCharacteristics([level],for:s)}
        } else {peer.discoverServices([service])}
        return
      }
    }
    let found = central.retrieveConnectedPeripherals(withServices:[service]).filter { $0.name == "小米蓝牙语音遥控器" }
    guard found.count == 1, let p = found.first else { percent = nil; updateUI(); return }
    peer = p
    p.delegate = self
    central.connect(p)
  }
  func centralManagerDidUpdateState(_ c:CBCentralManager) {
    if c.state == .poweredOn { refresh() } else { stop() }
    updateUI()
  }
  func centralManager(_ c:CBCentralManager,didConnect p:CBPeripheral) {
    guard p === peer, supported else { return }
    p.discoverServices([service])
  }
  func centralManager(_ c:CBCentralManager,didDisconnectPeripheral p:CBPeripheral,error:Error?) {
    if p === peer { subscribing=false; peer = nil; percent = nil; updateUI() }
  }
  func peripheral(_ p:CBPeripheral,didDiscoverServices error:Error?) {
    if let s = p.services?.first(where:{$0.uuid == service}) { p.discoverCharacteristics([level],for:s) }
  }
  func peripheral(_ p:CBPeripheral,didDiscoverCharacteristicsFor service:CBService,error:Error?) { read(p) }
  func read(_ p:CBPeripheral) {
    guard p === peer, supported, let ch=p.services?.first(where:{$0.uuid==service})?.characteristics?.first(where:{$0.uuid==level}) else {return}
    if !subscribing && !ch.isNotifying && (ch.properties.contains(.notify) || ch.properties.contains(.indicate)) {
      subscribing=true
      p.setNotifyValue(true,for:ch)
    }
    if ch.properties.contains(.read) {p.readValue(for:ch)}
  }
  func peripheral(_ p:CBPeripheral,didUpdateNotificationStateFor ch:CBCharacteristic,error:Error?) {
    guard p === peer,ch.uuid==level else {return}
    subscribing=false
    diagnose("battery notifications enabled=\(ch.isNotifying && error==nil)")
  }
  func peripheral(_ p:CBPeripheral,didUpdateValueFor c:CBCharacteristic,error:Error?) {
    guard p === peer,supported,c.uuid == level else { return }
    percent = error == nil ? batteryPercent(c.value) : nil
    diagnose("battery read valid=\(percent != nil)")
    updateUI()
  }
}

func batteryBand(_ percent:Int) -> Int {
  percent <= 20 ? 0 : (percent < 80 ? 1 : 2)
}
final class LevelBadge: Surface {
  var value: Int? {
    didSet {
      isHidden = value == nil
      if let n = value {
        toolTip = "遥控器剩余电量 \(n)%"
        setAccessibilityLabel(toolTip)
      }
      needsDisplay = true
    }
  }
  override func draw(_ dirtyRect:NSRect) {
    guard let n = value else { return }
    let band = batteryBand(n)
    let tint = [pair(0xffe6ea,0x482432),pair(0xfff7c5,0x463915),pair(0xe1faeb,0x153c30)][band]
    let fg = [pair(0x992032,0xffadb8),pair(0x735100,0xffdf6e),pair(0x086339,0x75e9a9)][band]
    let fill = [ink(0xf03443),ink(0xe6b300),ink(0x0caf59)][band]
    tint.setFill()
    NSBezierPath(roundedRect:bounds,xRadius:8,yRadius:8).fill()
    fg.setStroke()
    NSBezierPath(roundedRect:NSRect(x:11.5,y:8.5,width:23,height:12),xRadius:3,yRadius:3).stroke()
    fg.setFill()
    NSBezierPath(roundedRect:NSRect(x:36,y:12,width:2,height:5),xRadius:1,yRadius:1).fill()
    fill.setFill()
    NSBezierPath(roundedRect:NSRect(x:13.5,y:10.5,width:19*CGFloat(n)/100,height:8),xRadius:1.5,yRadius:1.5).fill()
    let style:[NSAttributedString.Key:Any] = [.font:NSFont.systemFont(ofSize:12,weight:.medium),.foregroundColor:fg]
    ("遥控器" as NSString).draw(at:NSPoint(x:44,y:6),withAttributes:style)
    let label = "\(n)%" as NSString
    let digits:[NSAttributedString.Key:Any] = [.font:NSFont.monospacedDigitSystemFont(ofSize:13,weight:.semibold),.foregroundColor:fg]
    label.draw(at:NSPoint(x:bounds.width-label.size(withAttributes:digits).width-10,y:6),withAttributes:digits)
  }
}
extension Controller {
  var batteryReading:Int? {
    if simulation {return levels.percent}
    guard devices.count == 1,let d = devices.first else {return nil}
    return levels.percent ?? battery(d)
  }
}
