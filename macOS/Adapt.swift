import Cocoa

func videoSite(_ url: URL) -> Bool {
  guard ["http","https"].contains(url.scheme?.lowercased()),let host = url.host?.lowercased() else { return false }
  let path = url.path
  func site(_ s:String) -> Bool { host == s || host.hasSuffix("." + s) }
  if site("dm84.top") {return path.hasPrefix("/p/") && path.hasSuffix(".html")}
  if site("hhplayer.com") {return true}
  if site("youtube.com") { return path == "/watch" || path.hasPrefix("/shorts/") }
  if site("bilibili.com") { return path.hasPrefix("/video/") || path.hasPrefix("/bangumi/play/") }
  if site("douyin.com") { return path == "/" || path.hasPrefix("/video/") || path.hasPrefix("/jingxuan") || path.hasPrefix("/recommend") }
  if site("v.qq.com") { return path.hasPrefix("/x/") }
  return site("iqiyi.com") && path.hasPrefix("/v_")
}
func activeVideo() -> Bool {
  guard var e = focus(), !editable(e) else { return false }
  for _ in 0..<28 {
    if attr(e,"AXRole") == "AXWebArea" {
      guard let url = axRead(e,"AXURL") as? URL else { return false }
      return videoSite(url)
    }
    guard let parent = element(e,"AXParent") else { break }
    e = parent
  }
  return false
}
func shiftPoint(_ point:CGPoint,_ i:Int,_ bounds:CGRect,step:CGFloat=16) -> CGPoint {
  guard (0..<4).contains(i) else { return point }
  let x = point.x + [0,0,-step,step][i] as CGFloat
  let y = point.y + [-step,step,0,0][i] as CGFloat
  return CGPoint(x:min(max(bounds.minX,x),bounds.maxX-1),y:min(max(bounds.minY,y),bounds.maxY-1))
}
func protectedStroke(_ id:String,_ key:CGKeyCode) -> Bool {
  (isCodex(id) || [7,8].contains(scene(0,id))) && [36,76].contains(key)
}
func canContinue(_ planned:pid_t?,_ current:pid_t?,_ start:Int,_ token:Int) -> Bool {
  planned != nil && planned == current && start == token
}
func supportsRemoteAudioFrame(_ data:Data) -> Bool {
  guard data.count == 61 else { return false }
  let b = Array(data.prefix(6))
  return (6...8).contains(b[0]) && b[1] == 1 && [8,56,200,248].contains(b[2]) && b[3...] == [173,0,0]
}
func checks04() {
  precondition(dictationButton("Dictate") == .start && dictationButton("停止听写") == .insert)
  for label in ["Transcribe and send","Finish dictation and submit","转写并发送","发送","停止听写并发送"] {
    precondition(dictationButton(label) == nil)
  }
  var saved = Config()
  saved.native = true
  let copy = try! JSONDecoder().decode(Config.self,from:JSONEncoder().encode(saved))
  precondition(copy.native == true && copy.valid)
  saved.tiles = ["5/0":"复制"]
  precondition(!saved.valid)
  print("PASS native speech mode, reject send controls, invalid panel index")
  for (name,expected) in [("com.tencent.WeWorkMac",8),("com.tencent.xinWeChat",7),("com.google.Chrome",3),("com.apple.Safari",3),("org.videolan.vlc",6),("com.apple.Music",9),("com.apple.Preview",4),("com.apple.iWork.Keynote",5)] {
    precondition(scene(0,name)==expected)
    precondition(protectedStroke(name,36) == [7,8].contains(expected))
  }
  for path in ["dm84.top/p/4342-1-173.html","www.youtube.com/watch?v=x","www.bilibili.com/video/test","v.qq.com/x/cover/a","www.douyin.com/video/1","www.iqiyi.com/v_1"] { precondition(videoSite(URL(string:"https://"+path)!)) }
  for path in ["dm84.top/list-1.html","youtube.com.example.org/watch","notbilibili.com/video/1","youtube.com/results"] { precondition(!videoSite(URL(string:"https://"+path)!)) }
  precondition(canContinue(15,15,1,1) && !canContinue(15,16,1,1) && !canContinue(15,15,1,2))
  precondition(shiftPoint(.zero,2,CGRect(x:0,y:0,width:500,height:500)) == .zero)
  precondition(shiftPoint(.zero,3,CGRect(x:0,y:0,width:500,height:500)).x == 16)
  precondition(pages.count == 5 && pages.allSatisfy { $0.count == 9 })
  precondition(batteryPercent(Data([85])) == 85 && batteryPercent(Data([255])) == nil)
  var frame = Data([6,1,8,173,0,0]+Array(repeating:0,count:55))
  precondition(supportsRemoteAudioFrame(frame))
  frame[3]=0
  precondition(!supportsRemoteAudioFrame(frame) && !supportsRemoteAudioFrame(Data(count:9)))
  print("PASS sites, chat guards, media, sequence cancellation, pointer, pages, battery, 61-byte packet header")
}
