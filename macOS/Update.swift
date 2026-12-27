import Cocoa
import CryptoKit

struct MacFeed {
  struct Envelope: Codable { let content:Data; let signature:Data }
  struct Release: Codable { let build:Int; let arch:String; let url:URL; let sha256:String; let size:Int }
  enum Failure:Error { case invalid, rejected, unavailable }
  let base: URL
  let key: Curve25519.Signing.PublicKey
  let team: String
  let build: Int
  #if arch(arm64)
  static let cpu = "arm64"
  #else
  static let cpu = "x86_64"
  #endif
  static var current: MacFeed? {
    guard !simulation, let dict = Bundle.main.infoDictionary,
      let name = dict["MacReleaseFeed"] as? String, let url = URL(string:name), url.scheme == "https", url.host != nil,
      let value = dict["MacReleaseKey"] as? String,let bytes = Data(base64Encoded:value),
      let key = try? Curve25519.Signing.PublicKey(rawRepresentation:bytes),
      let team = dict["MacReleaseTeam"] as? String, team.range(of:"^[A-Z0-9]{10}$",options:.regularExpression) != nil,
      let b = dict["CFBundleVersion"] as? String,let build = Int(b) else {return nil}
    return MacFeed(base:url,key:key,team:team,build:build)
  }
  func release(_ data:Data) throws -> Release {
    let doc = try JSONDecoder().decode(Envelope.self,from:data)
    guard key.isValidSignature(doc.signature,for:doc.content) else { throw Failure.invalid }
    let r = try JSONDecoder().decode(Release.self,from:doc.content)
    guard r.build > build, r.arch == Self.cpu, r.url.scheme == "https", r.url.host == base.host,
      r.url.port == base.port, r.url.user == nil, r.url.password == nil, r.url.lastPathComponent == "MiScenes-\(Self.cpu).zip",
      (1...50000000).contains(r.size) else { throw Failure.rejected }
    return r
  }
  static func digest(_ data:Data) -> String { SHA256.hash(data:data).map {String(format:"%02x",$0)}.joined() }
  func valid(_ r:Release,_ data:Data) -> Bool { data.count == r.size && Self.digest(data) == r.sha256 }
  func fetch(_ url:URL,_ limit:Int) async throws -> Data {
    let client = URLSession(configuration:.ephemeral)
    defer {client.invalidateAndCancel()}
    let (stream,response) = try await client.bytes(from:url)
    guard response.url == url,(response as? HTTPURLResponse)?.statusCode == 200,response.expectedContentLength <= limit else {throw Failure.unavailable}
    var data = Data()
    for try await byte in stream {
      if data.count >= limit {throw Failure.invalid}
      data.append(byte)
    }
    return data
  }
  func tool(_ path:String,_ args:[String]) throws -> String {
    let process = Process(),output = Pipe()
    process.executableURL = URL(fileURLWithPath:path)
    process.arguments = args
    process.standardOutput = output
    try process.run()
    let data = output.fileHandleForReading.readDataToEndOfFile()
    process.waitUntilExit()
    guard process.terminationStatus == 0 else {throw Failure.invalid}
    return String(decoding:data,as:UTF8.self).trimmingCharacters(in:.whitespacesAndNewlines)
  }
  func verify(_ app:URL,_ build:Int) throws {
    let bin = app.appendingPathComponent("Contents/MacOS/MiScenes")
    guard try tool("/usr/bin/lipo",["-archs",bin.path]) == Self.cpu,
      try tool("/usr/bin/plutil",["-extract","CFBundleVersion","raw",app.appendingPathComponent("Contents/Info.plist").path]) == String(build) else {throw Failure.invalid}
    let requirement = "anchor apple generic and identifier \"local.miscenes.mac\" and certificate leaf[subject.OU] = \"\(team)\""
    _ = try tool("/usr/bin/codesign",["--verify","--deep","--strict","-R="+requirement,app.path])
    _ = try tool("/usr/sbin/spctl",["--assess","--type","execute",app.path])
  }
  func stage(_ root:URL) async throws -> (Release,URL) {
    let r = try release(await fetch(base,65536))
    let bytes = try await fetch(r.url,r.size)
    guard valid(r,bytes) else {throw Failure.invalid}
    let zip = root.appendingPathComponent("release.zip")
    try bytes.write(to:zip,options:.withoutOverwriting)
    let entries = try tool("/usr/bin/unzip",["-Z1",zip.path]).split(separator:"\n")
    guard !entries.isEmpty,entries.allSatisfy({$0.hasPrefix("MiScenes.app/") && !$0.split(separator:"/").contains("..")}) else {throw Failure.invalid}
    _ = try tool("/usr/bin/ditto",["-x","-k",zip.path,root.path])
    let app = root.appendingPathComponent("MiScenes.app")
    try verify(app,r.build)
    return (r,app)
  }
  static func swap(_ app:URL,_ candidate:URL,_ check:() throws -> Void) throws {
    guard renamex_np(app.path,candidate.path,UInt32(RENAME_SWAP)) == 0 else {throw Failure.unavailable}
    do { try check() } catch {
      guard renamex_np(app.path,candidate.path,UInt32(RENAME_SWAP)) == 0 else {throw Failure.unavailable}
      throw error
    }
  }
  @MainActor func start() {
    let fm = FileManager.default
    let app = Bundle.main.bundleURL
    guard app.path == "/Applications/MiScenes.app", !controller.listening, !controller.gate.pending else {controller.note("请先结束听写并从应用程序启动");return}
    Task {
      do {
        let root = try fm.url(for:.itemReplacementDirectory,in:.userDomainMask,appropriateFor:app,create:true)
        let (r,candidate) = try await stage(root)
        let ask = NSAlert()
        ask.messageText = "已验证 Mac 构建 \(r.build)，安装并退出？"
        ask.informativeText = "将保留当前程序与偏好设置备份。请随后重新打开 MiScenes。"
        ask.addButton(withTitle:"安装")
        ask.addButton(withTitle:"取消")
        guard ask.runModal() == .alertFirstButtonReturn else {try? fm.removeItem(at:root);return}
        guard !controller.listening,!controller.gate.pending else {throw Failure.unavailable}
        let backup = try fm.url(for:.applicationSupportDirectory,in:.userDomainMask,appropriateFor:nil,create:true).appendingPathComponent("MiScenes/备份/"+UUID().uuidString)
        try fm.createDirectory(at:backup,withIntermediateDirectories:true,attributes:[.posixPermissions:448])
        try fm.copyItem(at:app,to:backup.appendingPathComponent("MiScenes.app"))
        let settings = prefs.persistentDomain(forName:"local.miscenes.mac") ?? [:]
        try PropertyListSerialization.data(fromPropertyList:settings,format:.binary,options:0).write(to:backup.appendingPathComponent("config.plist"))
        try verify(candidate,r.build)
        try Self.swap(app,candidate) {try verify(app,r.build)}
        NSApp.terminate(nil)
      } catch { controller.note("更新未完成，请检查版本与签名") }
    }
  }
}
func updateChecks() throws {
  let key = Curve25519.Signing.PrivateKey()
  let base = URL(string:"https://example.invalid/feed")!
  let f = MacFeed(base:base,key:key.publicKey,team:"TEST123456",build:7)
  let payload = Data("offline".utf8)
  func envelope(_ arch:String,_ build:Int,_ host:String) throws -> Data {
    let r = MacFeed.Release(build:build,arch:arch,url:URL(string:"https://"+host+"/MiScenes-"+arch+".zip")!,sha256:MacFeed.digest(payload),size:payload.count)
    let data = try JSONEncoder().encode(r)
    return try JSONEncoder().encode(MacFeed.Envelope(content:data,signature:key.signature(for:data)))
  }
  let doc = try envelope(MacFeed.cpu,8,"example.invalid")
  let r = try f.release(doc)
  precondition(f.valid(r,payload) && !f.valid(r,Data("altered".utf8)))
  let fake = MacFeed(base:base,key:Curve25519.Signing.PrivateKey().publicKey,team:f.team,build:7)
  precondition((try? fake.release(doc)) == nil)
  for bad in try [envelope("windows",8,"example.invalid"),envelope(MacFeed.cpu,7,"example.invalid"),envelope(MacFeed.cpu,8,"other.invalid")] {precondition((try? f.release(bad)) == nil)}
  let fm = FileManager.default,root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
  try fm.createDirectory(at:root,withIntermediateDirectories:true)
  defer { try? fm.removeItem(at:root) }
  let a = root.appendingPathComponent("old"),b = root.appendingPathComponent("new"),c = root.appendingPathComponent("settings")
  try Data([1]).write(to:a);try Data([2]).write(to:b);try payload.write(to:c)
  do {try MacFeed.swap(a,b) {throw MacFeed.Failure.invalid};fatalError()} catch MacFeed.Failure.invalid {}
  let old = try Data(contentsOf:a)
  precondition(old == Data([1]))
  try MacFeed.swap(a,b) {}
  let new = try Data(contentsOf:a),config = try Data(contentsOf:c)
  precondition(new == Data([2]) && config == payload)
  print("PASS offline signed manifest, digest, wrong key, downgrade, origin, platform, atomic rollback and settings")
}
