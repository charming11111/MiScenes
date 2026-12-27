<p align="center"><img src="docs/icon.png" width="96" alt="MiScenes"></p>
<h1 align="center">MiScenes · 蓝牙遥控器场景助手</h1>
<p align="center">用小米蓝牙遥控器控制 Windows 和 Mac 上的应用、视频播放与语音输入。</p>

## 下载

| 系统 | 版本 | 安装包 |
| --- | --- | --- |
| Windows x64 | 0.14 Beta 9 | [安装版](https://github.com/charming11111/MiScenes/releases/download/v0.14-beta.9/MiScenes-Setup-0.14-beta.9-x64.exe) · [单文件版](https://github.com/charming11111/MiScenes/releases/download/v0.14-beta.9/MiScenes-Single-0.14-beta.9-x64.exe) |
| macOS · Apple 芯片 | 0.4.5 预览版 | [下载 arm64 DMG](https://github.com/charming11111/MiScenes/releases/download/mac-v0.4.5/MiScenes-0.4.5-arm64.dmg) |
| macOS · Intel | 0.4.5 预览版 | [下载 x86_64 DMG](https://github.com/charming11111/MiScenes/releases/download/mac-v0.4.5/MiScenes-0.4.5-x86_64.dmg) |

[Beta 9 长按加速说明](docs/Windows-0.14-Beta-9.md) · [全部版本和更新记录](https://github.com/charming11111/MiScenes/releases) · 增量包由应用自动处理，无需单独下载。

## 按应用切换操作

给常用应用设置独立的按键映射。看视频时用方向键控制进度，回到 Codex 时切换到对话操作。网页播放器可能需要先点击一次视频区域以获得焦点。

| Windows | macOS |
| --- | --- |
| ![Windows 场景配置](docs/windows-codex.png) | ![Mac 场景配置](docs/macos-codex.png) |

## Windows 首次使用

> 已验证两款小米蓝牙语音遥控器。请在设备管理器 → 蓝牙 HID 设备 → 属性 → 详细信息 → 设备实例路径中核对 **VID&012717_PID&32B8_REV&0004**（D79C100127AC5，S.V. 3.6.0.4）或 **VID&012717_PID&32B8_REV&00A4**（背标型号未确认）。标识不符请勿安装驱动。

> **Tested Xiaomi Bluetooth Voice Remotes** · Check the Bluetooth HID instance path for **VID&012717_PID&32B8_REV&0004** (D79C100127AC5, S.V. 3.6.0.4) or **VID&012717_PID&32B8_REV&00A4** (part number unconfirmed). Do not bind a different revision.

1. 建议 Windows 11 x64、蓝牙低功耗适配器及 .NET Framework 4.8。先在 Windows 蓝牙设置中配对，通常同时按住主页键和菜单键约 5 秒。核对上方硬件 ID。
2. 退出旧版，按方向键唤醒遥控器。运行 MiScenes，在提示中确认匹配的设备。原版 Quarbor 驱动按需安装，可能需要管理员授权。只保留一只匹配的遥控器在线。
3. 只做按键映射时可以跳过虚拟声卡。使用内置话筒时请从 [VB-Audio 官网](https://vb-audio.com/Cable/) 单独下载并安装 VB-CABLE，按厂商要求重启。MiScenes 自带 mSBC 解码器，无需另装 FFmpeg。

**隐私与声音**　按住说话期间会临时更改 Windows 默认录音设备，其他跟随系统默认输入的应用也可能收到声音。松开后程序尝试恢复原设备。桥接器在内存解码，不保存录音。听写由目标应用处理，可能联网。请勿在会议或其他录音中同时使用。换机前请导出场景，勿复制设备绑定。

安装版可在线检查更新。升级前建议导出自定义场景。

## Mac 首次使用

在「关于本机」确认芯片类型，打开对应 DMG，将 MiScenes 拖到「应用程序」。配对遥控器后，按功能提示授予辅助功能等权限。Mac 版仍在适配中，00A4 遥控器内置话筒暂不支持。当前构建使用临时签名，未经 Apple 公证，系统可能阻止打开或要求重新授权。

旧版用户请手动安装一次 0.4.5。之后打开「设备与设置 → 备份与版本 → 检查更新」，确认安装后重新打开应用。匹配版本和架构时优先使用增量包，否则下载完整包。在线流程已在 Intel Mac 验证，Apple 芯片版尚未实机验证。

## 许可与构建 · License and build

源码公开，仅限个人非商业使用。免费分享须保留署名和相同限制，修改版须标明修改人、日期和改动。禁止商用。第三方组件保留各自许可。

Source available for personal, non-commercial use only. Free redistribution requires attribution and the same terms. Mark changes with the modifier, date and description. Third-party components retain their own licenses.

[License](LICENSE) · [Build and dependencies](BUILD.md) · [Tests](docs/测试记录.md)

Independent project by [charming11111](https://github.com/charming11111). Not affiliated with Xiaomi, OpenAI, Quarbor or VB-Audio.

## Windows 关于与更新 · About and updates

在「设置 → 关于」查看开发者 charming清风（[@charming11111](https://github.com/charming11111)）、项目、许可及反馈入口。自动检查默认开启，每 24 小时最多一次，读取 GitHub 公开发布列表（含测试版）。可关闭或手动检查。发现新版本只提醒，不自动下载或安装。请求不附带场景、设备绑定或语音数据。

Settings → About shows the developer, project, license and feedback links. Automatic checks query the public GitHub releases list, including pre-releases, at most once every 24 hours by default. You can disable them or check manually. Installation requires confirmation. No device bindings, profiles or recordings are sent.

## 使用要点

- 遥控器直连时，如果菜单键长按未分配，长按菜单打开快捷面板。方向键选「元素导航」，按 OK 进入，再用方向键移动蓝框，OK 操作，返回退出。自绘界面可能没有可识别控件。
- 在「语音中心」检查虚拟通道、试录和本机回放。开始音播放期间先缓存遥控器语音，松开后等缓冲送完。第三方输入程序需要在本机安装并核对快捷键，版本差异可能导致不可用。
- 在「场景分享与高级设置」导出场景或单个组合操作，导入前核对程序、网址和预设文字。只使用可信配置，分享前移除个人路径和内容。换电脑后可检查失效路径。
- 组合操作支持等待控件、聚焦、填入文字和条件点击。先在空白文档测试，保持目标窗口在前台。

### Quick start

Hold an unassigned Menu button while directly connected to open the quick panel. Choose element navigation with OK, move with the arrows and press Back to leave. Custom controls may be inaccessible. Use Voice Center for a local recording and playback check. Third-party dictation tools require a compatible local installation and matching shortcuts. Review shared scenes and workflows before importing. They can launch apps, enter text and click controls. Remove private paths and text before sharing.
