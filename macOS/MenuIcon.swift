import Cocoa

enum RemoteMark: String, CaseIterable {
  case ready = "已连接", waiting = "等待连接", paused = "已暂停", recording = "听写中"
  func draw(in context:CGContext, color:NSColor) {
    context.saveGState()
    defer { context.restoreGState() }
    context.setFillColor(color.cgColor)
    context.setStrokeColor(color.cgColor)
    context.setLineCap(.round)
    context.setLineJoin(.round)
    context.saveGState()
    context.translateBy(x:7,y:9)
    context.rotate(by: -CGFloat.pi/10)
    let shape = CGMutablePath()
    shape.addRoundedRect(in:CGRect(x:-4.55,y:-8.45,width:9.1,height:16.9),cornerWidth:3.15,cornerHeight:3.15)
    shape.addEllipse(in:CGRect(x:-3,y:0,width:6,height:6))
    shape.addEllipse(in:CGRect(x:-1.25,y:1.75,width:2.5,height:2.5))
    shape.addRoundedRect(in:CGRect(x:-2.4,y:-3.35,width:4.8,height:1.65),cornerWidth:0.82,cornerHeight:0.82)
    shape.addEllipse(in:CGRect(x:-0.8,y:-6.35,width:1.6,height:1.6))
    context.addPath(shape)
    context.drawPath(using:.eoFill)
    context.restoreGState()
    func bar(_ x:CGFloat,_ start:CGFloat,_ end:CGFloat,_ w:CGFloat) {
      context.setLineWidth(w)
      context.move(to:CGPoint(x:x,y:start))
      context.addLine(to:CGPoint(x:x,y:end))
      context.strokePath()
    }
    switch self {
    case .ready:
      for radius:CGFloat in [5,8.7] {
        context.setLineWidth(1.65)
        context.addArc(center:CGPoint(x:11.25,y:8.2),radius:radius,startAngle:-0.60,endAngle:0.60,clockwise:false)
        context.strokePath()
      }
    case .waiting:
      for x:CGFloat in [12,16,20] { context.fillEllipse(in:CGRect(x:x-1.15,y:3.35,width:2.3,height:2.3)) }
    case .paused:
      bar(14,3,10,2.35)
      bar(18.5,3,10,2.35)
    case .recording:
      for (i,h) in [3.0,8.0,5.0,10.0].enumerated() {
        bar(12.8+CGFloat(i)*2.7,7-h/2,7+h/2,1.65)
      }
    }
  }
  var image:NSImage {
    let icon = NSImage(size:NSSize(width:23,height:18),flipped:false) { _ in
      guard let ctx = NSGraphicsContext.current?.cgContext else { return false }
      self.draw(in:ctx,color:.black)
      return true
    }
    icon.isTemplate = true
    icon.accessibilityDescription = "MiScenes · " + rawValue
    return icon
  }
}
extension Controller {
  var mark: RemoteMark {
    if listening || nativeRecording { return .recording }
    if paused { return .paused }
    return active && (!devices.isEmpty || simulation && levels.percent != nil) ? .ready : .waiting
  }
  var menuDescription: String {
    let state = mark == .recording ? mark.rawValue : connectionText
    return "MiScenes · " + state + (batteryReading.map { " · 电量 \($0)%" } ?? "")
  }
  func updateMark() {
    guard let b = item.button else { return }
    b.title = ""
    b.image = mark.image
    b.imagePosition = .imageOnly
    b.toolTip = menuDescription
    b.setAccessibilityLabel(menuDescription)
  }
}
func markPreview(_ folder:String) {
  let view = NSImage(size:NSSize(width:440,height:148))
  view.lockFocus()
  for dark in [false,true] {
    let y:CGFloat = dark ? 0 : 74
    let tint:NSColor = dark ? .white : ink(0x151923)
    (dark ? ink(0x202432) : ink(0xf3f5fa)).setFill()
    NSRect(x:0,y:y,width:440,height:74).fill()
    for (index,mark) in RemoteMark.allCases.enumerated() {
      let x = CGFloat(index)*110 + 55
      let ctx = NSGraphicsContext.current!.cgContext
      ctx.saveGState()
      ctx.translateBy(x:x-11.5,y:y+39)
      mark.draw(in:ctx,color:tint)
      ctx.restoreGState()
      let attrs:[NSAttributedString.Key:Any] = [.font:NSFont.systemFont(ofSize:12,weight:.medium),.foregroundColor:tint]
      let title = mark.rawValue as NSString
      title.draw(at:NSPoint(x:x-title.size(withAttributes:attrs).width/2,y:y+12),withAttributes:attrs)
    }
  }
  view.unlockFocus()
  try! NSBitmapImageRep(data:view.tiffRepresentation!)!.representation(using:.png,properties:[:])!.write(to:URL(fileURLWithPath:folder+"/menu-icons.png"))
}
