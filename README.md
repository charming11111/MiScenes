# MiScenes · Windows 和 macOS

**Windows** · [0.14 Beta 5 发布版](https://github.com/charming11111/MiScenes/releases/tag/v0.14-beta.5) · 当前主分支另含新版主界面和浮窗。可在「设置 → 常规 → 操作提示」调整位置、字号和透明度。已发布的 Beta 5 安装包不含本次界面更新。

**macOS 0.4.3 测试版** · [Apple Silicon](macOS/packages/0.4.3/MiScenes-arm64.zip) · [Intel](macOS/packages/0.4.3/MiScenes-x86_64.zip) · [SHA-256](macOS/packages/0.4.3/SHA256SUMS) · [使用与构建说明](macOS/README.md)

支持 macOS 13 及以上。两个包均为临时签名，未经 Apple 公证。Intel 已运行测试，Apple Silicon 尚未实机验证。Codex 侧栏上下选择已复测，正文滚动的实际位移仍待确认。00A4 遥控器内置麦克风尚未接通，可使用 Mac 麦克风。文档提到的本地硬件测试记录未随源码上传。

| Windows 开发版 | macOS 测试版 |
| --- | --- |
| ![Windows 主界面](docs/windows-codex.png) | ![macOS 主界面](docs/macos-codex.png) |

## Windows 0.14 Beta 5

**免费使用 · 源码公开 · 个人非商业许可**
MiScenes 独立开发，不收费、不捆绑销售。可按[项目许可](LICENSE)学习、修改和免费分享。第三方驱动、库与资源保留各自的授权条件。项目与所列品牌无隶属或官方合作关系。

[隐私与使用说明](PRIVACY.txt) · [第三方声明和依赖许可](App/libsbc-NOTICE.txt) · [Quarbor 驱动许可](Drivers/Quarbor/License)

Free for personal non-commercial use. Source available under the project license. Third-party licenses apply separately. Speech services may process audio online. Read the privacy notice before enabling voice input.

**0.14 Beta 5** · 首次语音操作先确认，不采集本次语音。点“否”仅取消本次，下次使用时再询问。同意后请重新按住话筒。语音中心新增授权管理和诊断清理。改进 Codex 场景下 Windows 听写的焦点检查和异常退出处理，改用自制提示音和无品牌设备示意图。仅使用按键无需语音授权。

**0.14 Beta 5** · Voice input now requires opt-in. Hold the microphone key again after approval. Manage consent and clear local diagnostic records in Voice Center. Improved Windows dictation focus and cleanup in Codex. Uses synthesized cues and an unbranded remote illustration.

**0.14 Beta 4** · 运行中自动发现已配对且驱动就绪的 0004 和 00A4 遥控器。当前设备断开时，空闲后切换到可用设备。Codex 场景的 Windows 听写会等待草稿稳定。关于页发现新版本时显示绿色「立即升级」按钮。

**0.14 Beta 4** · Detect paired 0004 and 00A4 remotes while running and switch to an available remote when idle after a disconnect. Windows dictation in Codex waits for a stable draft. A green upgrade button appears when an update is available.

**0.14 Beta 3** · 微信和企业微信新增独立场景。短按菜单在会话列表和消息阅读间切换，长按上下连续移动。 / Dedicated WeChat and WeCom scenes. Tap Menu to switch between chats and message scrolling. Hold Up or Down to repeat.

**0.14 Beta 2** · 关于页只保留一个更新按钮，发现新版后显示「立即升级」。 / The About page now has one button for checking and applying updates.

**0.14 Beta 1** · 设置 → 关于 → 在线升级。确认后只下载变化的应用模块，校验 SHA-256，备份配置，重启并检查新进程。旧版首次升级请使用 Setup。发布页的 Delta1 文件供程序使用，请勿单独运行。

**0.14 Beta 1** · Settings → About supports file-level updates with SHA-256 verification, configuration backup and automatic restart. Upgrade from older builds via Setup once. Delta1 assets are for the updater only.

**0.13 Beta 5** · 下载期间显示状态并防止重复操作。 / The About page shows download activity and prevents duplicate requests.

**0.13 Beta 4** · 设置 → 关于新增在线升级，可手动下载并校验安装包。腾讯视频「每日更新」支持方向键选日期。独立安装包需手动运行。 / Download and verify updates in Settings → About, then run Setup manually. Navigate Tencent Video weekday tabs with the D-pad.

**0.13 Beta 3 测试版** · 修复重新配对后找不到遥控器的问题。驱动仍已绑定、蓝牙地址和硬件版本唯一匹配时，MiScenes 可自动识别新的设备路径。

空闲时按任一已绑定遥控器即可切换并执行操作。按住按键或录音期间，其他遥控器不会抢占。两只同时在线时，00A4 收音可能间断。建议语音输入时只让一只保持蓝牙连接。

**0.13 Beta 3** · MiScenes now recovers after re-pairing when the driver is still bound and exactly one device matches the saved Bluetooth address and hardware revision.

Press a key on either bound remote to switch when idle. Held keys and recordings keep control. With both remotes connected, 00A4 audio may drop out. Keep only one connected for dictation.

[历史版本 / All releases](https://github.com/charming11111/MiScenes/releases)

录音提示音使用默认扬声器。使用遥控器麦克风时，请启用播放设备 CABLE Input 和录制设备 CABLE Output。CABLE In 16ch 可以禁用。

Voice cues play through the default speakers. Keep CABLE Input and CABLE Output enabled for remote audio. CABLE In 16ch is optional.

**用小米蓝牙语音遥控器控制 Windows 电脑**　·　[English](#english)　·　[使用说明](Guide.md)

> [!IMPORTANT]
> 已验证两款小米蓝牙语音遥控器。请在设备管理器 → 蓝牙 HID 设备 → 属性 → 详细信息 → 设备实例路径中核对 **VID&012717_PID&32B8_REV&0004**（D79C100127AC5，S.V. 3.6.0.4）或 **VID&012717_PID&32B8_REV&00A4**（背标型号未确认）。标识不符请勿安装驱动。
>
> **Tested Xiaomi Bluetooth Voice Remotes** · Check the Bluetooth HID instance path for **VID&012717_PID&32B8_REV&0004** (D79C100127AC5, S.V. 3.6.0.4) or **VID&012717_PID&32B8_REV&00A4** (part number unconfirmed). Do not bind a different revision.

**Beta 2** · 修复蓝牙断开后仍显示直连的问题。手动切换场景、暂停或恢复映射时显示带电量的浮窗。自动切换场景和日常按键不会新增弹窗。

**Beta 2** tracks Bluetooth disconnects separately from the driver. Manual scene changes and mapping pause/resume show the remote battery. Automatic scene changes stay quiet.

## 下载 Windows x64 测试版

| 版本 | 适合谁 |
| --- | --- |
| [MiScenes Setup](https://github.com/charming11111/MiScenes/releases/download/v0.14-beta.3/MiScenes-Setup-0.14-beta.3-x64.exe) | 推荐。带安装向导、开始菜单、可选桌面快捷方式和卸载入口 |
| [MiScenes Single](https://github.com/charming11111/MiScenes/releases/download/v0.14-beta.3/MiScenes-Single-0.14-beta.3-x64.exe) | 双击运行，首次自动展开到 %LOCALAPPDATA%\Programs\MiScenes |

只选其一。两个版本共用配置，应用界面为简体中文。[发布说明与 SHA-256 校验值](https://github.com/charming11111/MiScenes/releases/tag/v0.14-beta.3)。测试版应用未签名。驱动保留原厂签名，不需要关闭 Windows 安全功能。

![MiScenes 深色界面，添加场景菜单](docs/add-menu.png)

## 用遥控器做什么

- **自动识别前台应用**。内置抖音、全屏视频、网页、影音、在线长视频、音乐、幻灯片、文档、看图和 Codex 十个场景。场景超过十个后可在左栏滚动。点击场景只查看和编辑，切回应用时继续自动匹配。关闭智能模式后再选择场景即可固定。
- **调整按键**。在「添加场景」里选择空白新建或复制按键，用每行右侧的「⋯」重命名或删除自建场景。选中遥控器按键，点单击、双击或长按，再点「录制映射」，录入一组键盘快捷键、一次鼠标点击或一个滚轮方向，预览后保存。支持撤销和重做。
- **启动应用与组合操作**。搜索已安装或运行中的应用，也可手填 EXE 路径。组合编辑器可排序、复制、停用、单步测试。文件和网址可以沿用前一步的桌面程序。全局映射优先于同一手势的场景映射。测试会实际执行操作，请只导入可信配置。
- **快捷操作**。可选短按主页唤起已打开的 Codex 并聚焦输入框。默认电源键短按静音，按满 2 秒立即锁屏，松开可提前取消。详见[操作指南](Guide.md)。
- **离开书桌操作**。支持鼠标模式、媒体控制、长按连续快进快退和电量显示。抖音网页版中可以滚轮切换视频、查看作者作品并返回。
- **按住说话**。Codex 中按住话筒键听写，松开停止，检查文字后再短按发送。支持列表导航。应用界面变化可能影响自动操作。

![MiScenes 浅色界面，录制映射](docs/record-map.png)

## 首次连接

1. 建议 Windows 11 x64、蓝牙低功耗适配器及 .NET Framework 4.8。先在 Windows 蓝牙设置中配对，通常同时按住主页键和菜单键约 5 秒。核对上方硬件 ID。
2. 退出旧版，按方向键唤醒遥控器。运行 MiScenes，在提示中确认匹配的设备。原版 Quarbor 驱动按需安装，可能需要管理员授权。只保留一只匹配的遥控器在线。
3. 只做按键映射时可以跳过虚拟声卡。使用内置话筒时请从 [VB-Audio 官网](https://vb-audio.com/Cable/) 单独下载并安装 VB-CABLE，按厂商要求重启。MiScenes 自带 mSBC 解码器，无需另装 FFmpeg。

**隐私与声音**　按住说话期间会临时更改 Windows 默认录音设备，其他跟随系统默认输入的应用也可能收到声音。松开后程序尝试恢复原设备。桥接器在内存解码，不保存录音。听写由目标应用处理，可能联网。请勿在会议或其他录音中同时使用。换机前请导出场景，勿复制设备绑定。

## English

MiScenes maps the 12 buttons of a compatible Xiaomi Bluetooth voice remote to Windows controls. Scroll through profiles and select one to edit without disabling automatic switching. To pin a profile, turn off smart mode and select it. Use it to browse videos, navigate slides, control playback, move the pointer, or dictate into Codex. The UI is in Simplified Chinese.

**Compatibility first.** Only the unit identified at the top has been tested. In Device Manager, open the Bluetooth HID device, choose Properties → Details → Device instance path, and compare the VID, PID and revision. A matching name or case does not guarantee compatibility. Other firmware versions and ARM64 are untested.

1. Choose the [installer](https://github.com/charming11111/MiScenes/releases/download/v0.14-beta.3/MiScenes-Setup-0.14-beta.3-x64.exe) or [self-extracting EXE](https://github.com/charming11111/MiScenes/releases/download/v0.14-beta.3/MiScenes-Single-0.14-beta.3-x64.exe). Both use the same per-user folder. Windows 11 x64, BLE and .NET Framework 4.8 are recommended. The app is unsigned.
2. Pair in Windows Bluetooth settings, wake the remote and confirm the matching device in MiScenes. Allow the original Quarbor installer to bind only that remote. Driver installation may require administrator approval.
3. For push-to-talk, install [VB-CABLE](https://vb-audio.com/Cable/) separately. Button mapping works without it. The included mSBC decoder needs no FFmpeg. Hold the microphone button in Codex, release to stop, then check the transcript before tapping to send.
4. Select a remote button, choose single, double or long press, then click 录制映射. Record one keyboard shortcut, mouse button or scroll direction in the capture area. Preview before saving. Use 启动应用 to pick an installed or running app or type an EXE path. Choose 组合操作 to chain actions, reuse the previous desktop app, reorder or disable steps, and test individual steps or the entire sequence. Global bindings override the same gesture across scenes. Tests perform real actions. Only import trusted configurations.
5. Optionally focus an open Codex window with Home. With no custom power binding, tap Power to mute or hold for two seconds to lock immediately. Release early to cancel.

**Audio privacy.** The bridge temporarily changes the system default recording device and attempts to restore it afterwards. Other apps using that input may receive audio. Decoding runs in memory. The destination app handles transcription and may send audio to its service. Avoid concurrent calls or recordings.

## 许可与构建 · License and build

源码公开，仅限个人非商业使用。免费分享须保留署名和相同限制，修改版须标明修改人、日期和改动。禁止商用。第三方组件保留各自许可。

Source available for personal, non-commercial use only. Free redistribution requires attribution and the same terms. Mark changes with the modifier, date and description. Third-party components retain their own licenses.

[License](LICENSE) · [Build and dependencies](BUILD.md) · [Tests](docs/测试记录.md)

Independent project by [charming11111](https://github.com/charming11111). Not affiliated with Xiaomi, OpenAI, Quarbor or VB-Audio.




## 关于与更新 · About and updates

在「设置 → 关于」查看开发者 charming清风（[@charming11111](https://github.com/charming11111)）、项目、许可及反馈入口。自动检查默认开启，每 24 小时最多一次，读取 GitHub 公开发布列表（含测试版）。可关闭或手动检查。发现新版本只提醒，不自动下载或安装。请求不附带场景、设备绑定或语音数据。

Settings → About shows the developer, project, license and feedback links. Automatic checks query the public GitHub releases list, including pre-releases, at most once every 24 hours by default. You can disable them or check manually. Updates are notification-only. No device bindings, profiles or recordings are sent.

## 使用要点

- 遥控器直连时，如果菜单键长按未分配，长按菜单打开快捷面板。方向键选「元素导航」，按 OK 进入，再用方向键移动蓝框，OK 操作，返回退出。自绘界面可能没有可识别控件。
- 在「语音中心」检查虚拟通道、试录和本机回放。开始音播放期间先缓存遥控器语音，松开后等缓冲送完。第三方输入程序需要在本机安装并核对快捷键，版本差异可能导致不可用。
- 在「场景分享与高级设置」导出场景或单个组合操作，导入前核对程序、网址和预设文字。只使用可信配置，分享前移除个人路径和内容。换电脑后可检查失效路径。
- 组合操作支持等待控件、聚焦、填入文字和条件点击。先在空白文档测试，保持目标窗口在前台。

### Quick start

Hold an unassigned Menu button while directly connected to open the quick panel. Choose element navigation with OK, move with the arrows and press Back to leave. Custom controls may be inaccessible. Use Voice Center for a local recording and playback check. Third-party dictation tools require a compatible local installation and matching shortcuts. Review shared scenes and workflows before importing. They can launch apps, enter text and click controls. Remove private paths and text before sharing.
