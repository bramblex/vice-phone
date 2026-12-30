<div align="center">

<img src="brand/logo.png" width="84" height="84" alt="Vice Phone">

# Vice Phone

**把应用、本地音乐与实时通知，装进角色手里的那块手机。**<br>
Apps, local music, and live alerts — on the phone in your character’s hand.

`1.0 RC1` · `LarpCity v1.4.0 (ebb48959)` · `Windows x64` · `NVIDIA` · `WebView2` · `GTA VI 1.0.2.1`

<p>
  <a href="https://github.com/bramblex/vice-phone/releases/tag/larp-v1.4.0-v1.0.0-rc.1"><strong>下载 RC1 / Download RC1</strong></a>
  &nbsp;·&nbsp;
  <a href="https://bramblex.github.io/vice-phone/">官网 / Website</a>
  &nbsp;·&nbsp;
  <a href="https://bramblex.github.io/vice-phone/#demo">静音演示 / Demo</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/bramblex/vice-phone-apps/releases/tag/v1.0.0-rc.1">应用商店 (7) / Apps</a>
  &nbsp;·&nbsp;
  <a href="docs/START-HERE.md">安装指南 / Setup</a>
</p>

<p>
  <a href="#简体中文"><strong>简体中文</strong></a>
  &nbsp;|&nbsp;
  <a href="#english"><strong>English</strong></a>
  &nbsp;|&nbsp;
  <a href="#开发者与协议入口">开发与协议</a>
  &nbsp;/&nbsp;
  <a href="#developers--protocol">Developers</a>
</p>

</div>

![GTA VI 车内实机画面：角色手持运行 Vice Phone 首页的手机 / Vice Phone running on the in-game handset inside a car overlooking Leonida](docs/images/hero-car.jpg)

<p align="center"><sub>游戏实拍 · 首页同步显示游戏时间、天气、原生提醒事项、已装应用与底部音乐条。需自备 GTA VI 1.0.2.1、音乐与 ROM，整合包不含上述文件。 / In-game capture · Live game clock, weather, native Reminders, installed apps, and persistent Music widget. Supply your own GTA VI 1.0.2.1, music, and ROMs.</sub></p>

---

## 简体中文

Vice Phone 直接渲染在 GTA VI 角色手里的手机屏幕上：保留游戏原生「提醒事项」与可用应用，同时加入多页桌面、小组件、本地同步歌词音乐、`Larp` 原生悬浮胶囊和独立 `.lpa` 应用生态。**方向盘、油门、刹车、摇杆和鼠标视角始终归 GTA VI。**

### 同一块手机，轻按随时切回原生

![同机位实拍对比：左侧原生手机，右侧 Vice Phone（短按 C / MMB / R3 切换）](docs/images/native-vs-vice.jpg)

- **即切即记**：在自由行动场景按 `↑` 或十字键上掏出手机；如果看到原生界面，短按 `C`、鼠标中键或 `R3` 切换，下次举起自动记住选择。
- **首帧覆盖与断流保护**：选择 Vice 模式后，Larp 从首帧开始覆盖原生锁屏、解锁过渡和桌面；推流中断时持续显示最后一帧或内置加载页。即使手机进程退出，仍可短按 `C` / `MMB` / `R3` 切回原生，缓存桌面或加载页本身不会接管输入。
- **暂停与切出不丢状态**：暂停游戏、收起手机或暂时失去渲染目标时保留当前运行的应用，重新显示后无缝恢复。长按强退必须在游戏处于前台且手机可见时开始；暂停期间按住的按键需松开重按。
- **实时同步游戏状态**：在 GTA VI `1.0.2.1` 下，桌面、音乐、设置和加载页同步游戏内时间；右上角在 Larp 提供新数据时显示游戏天气图标与摄氏温度，无数据时留空。独立运行（`--always-open`）或时钟不可用时回退 Windows 本地时间。
- **兼容 LarpCity 原生应用**：「聊么（WhatUp）」直达短信列表；游戏开放原生手机设置后，可从 **设置 → 系统 → 原生手机设置** 进入。首页「提醒事项」卡片的条数只来自 Larp，与应用红点和 Vice 通知无关，暂缺条数时仍可点击打开游戏提醒面板（首排图标按 `↑` 选中，确认打开，`↓` 回到原图标）。其他原生入口排在已安装应用与 Vice 设置之后，可用图标随角色或场景变化。原生页面由游戏控制，逐级返回至手机首页后自动恢复 Vice。

### 打开手机就能用的功能

![Vice Phone 游戏内应用实拍：第 2 页与 2×1 备忘录组件、VICE RADIO 同步歌词、红果短剧目录、原生 Rust 60 FPS GBA 掌机](docs/images/apps-showcase.jpg)

- **4×6 多页桌面与小组件**：首页首行为游戏「提醒事项」，每页末行固定音乐入口且顶部音乐气泡始终居中。翻页自动选中目标页首个应用图标并跳过小组件。应用可在清单中声明 `2×1` 或 `4×1` 桌面组件并推送单行状态摘要。
- **VICE RADIO 本地音乐**：双 Tab 内置播放器，在管理窗口指定本地音乐目录后即可播放；支持 `.lrc` 外挂歌词与音频内嵌歌词，内置自适应响度均衡。
- **`.lpa` 扩展应用生态**：基于系统 WebView2 运行远程网页、静态 H5 或托管本地后端（零 Electron / 零内置浏览器膨胀），也支持纯原生直连双命名管道的高帧率应用（如 60 FPS GBA 掌机模拟器）。
- **游戏内 3-Tab 设置与热重启**：边玩边换壁纸、调胶囊位置与语言。手机无响应时，在 **设置 → 系统 → 重启 Vice Phone** 确认即可关闭手机应用并重连运行中的游戏（按返回取消），无需退出 GTA VI。

![原生单行胶囊 Overlay 实拍：收起手机后在游戏画面右上角显示 App 通知](docs/images/overlay-in-game.jpg)

- **原生单行胶囊 Overlay**：举起手机自动隐藏，收起手机或切回原生画面后显示实时同步歌词或 App 通知；支持 **6 个锚点、水平/垂直像素偏移与 50%–250% 缩放**，胶囊总开关与音乐歌词开关彼此独立。

### 配套桌面端：启动器与管理窗口

![左侧为原生零黑框 Launcher.exe 启动器，右侧为 manager.larpphone.local 桌面管理窗口](docs/images/launcher-and-manager.jpg)

| 工具 | 作用 |
| --- | --- |
| **`Launcher.exe`** | 原生 WebView2 零黑框启动器：选择包含 `game_scarlett_master.exe` 的游戏目录，切换 **Xbox Series S**（推荐）/ **Series X** 预设、跳过开场（`-skipToIIS`）与自动启动 Vice Phone，支持一键创建桌面图标、打开管理窗口和中英切换。 |
| **管理窗口** (`manager.larpphone.local`) | 独立内置 WebView2 窗口（不拉起外部浏览器）：应用商店一键安装、拖入本地 `.lpa`（上限 256 MiB）、自定义 `apps_dir` 与音乐目录、拖拽排序、6 宫格胶囊实时预览与测试通知、Profile 管理以及应用独立登录窗口。 |

### 3 步开始玩

1. **下载并解压**：前往 [RC1 发布页](https://github.com/bramblex/vice-phone/releases/tag/larp-v1.4.0-v1.0.0-rc.1) 下载整合包与校验文件，核对 SHA-256 后解压到**可写的新目录**（使用红果短剧时，请避开以 `.` 开头的文件夹名）。
2. **启动游戏**：双击 `Launcher.exe`，选择包含 `game_scarlett_master.exe` 的游戏目录，先用 **Series S** 启动（显存充足再尝试 Series X）。想先装应用可先在启动器打开 **Vice Phone 管理窗口**。
3. **掏出手机**：进入可自由行动的场景，按 `↑` 或十字键上举起手机。若显示原生界面，短按 `C`、鼠标中键或 `R3` 切换。

完整新手与故障恢复文档见 [docs/START-HERE.md](docs/START-HERE.md)。

### 按键速查

开启 Vice Phone 后**仅接管下表按键**；`LT`/`RT`、摇杆、`WASD`、`Space`、`Shift` 与鼠标视角始终留给 GTA VI。在主页按返回收起手机并记住 Vice 模式；在应用或子页面按返回仅作用于当前界面。

| 操作 | 键鼠 | 手柄 | 透传给 App |
| --- | --- | --- | --- |
| 切换原生 / Vice Phone（自动记忆） | 短按 `C` / 鼠标中键 (`MMB`) | 短按 `R3` | 否（系统开关） |
| **强制退出任意应用回主页** | **长按 `C` / `MMB`（≥ 0.55 s）** | **长按 `R3`（≥ 0.55 s）** | 否（系统 Home 键） |
| 上下左右导航 | 方向键 `↑↓←→` + 滚轮（上下） | 十字键 `D-Pad` | 是（`up`/`down`/`left`/`right`） |
| 确认 / 播放 / 暂停 | `Enter` / 鼠标左键 (`LMB`) | `A` | 是（`confirm`） |
| 返回 / 取消（主页收起手机） | `Backspace` / 鼠标右键 (`RMB`) | `B`（即时触发） | 应用前台时透传（`back`） |
| 功能键 1 / 功能键 2 | `R` / `F` | `X` / `Y` | 是（`fn1` / `fn2`） |
| 翻页 / 切标签 / GBA L·R | `Q` / `E` / `Mouse4` / `Mouse5` | `LB` / `RB` | 是（`lb` / `rb`） |

### 7 款 RC1 首发应用（协议 v2）

全部包可在 [vice-phone-apps RC1 发布页](https://github.com/bramblex/vice-phone-apps/releases/tag/v1.0.0-rc.1) 下载或在管理窗口商店一键安装。部分应用包含本地代码；请仅安装可信的 `.lpa` 包，本地安装前对照 `SHA256SUMS.txt` 校验。在线服务可能需要通过管理窗口登录，可用性与内容取决于网络和地区。

| 应用 | 类型 | RC1 版本 | 大小 | 说明 |
| --- | --- | --- | --- | --- |
| **红果短剧** (Hongguo) | WebApp | `v0.3.0-rc.1` | 43.33 MB | 竖屏短剧目录与选集，内置独立 Node.js 运行时（目录名勿以 `.` 开头） |
| **黄果短剧** (HGhub) | WebApp | `v0.3.0-rc.1` | 5.46 MB | 多源短剧聚合与收藏，静态前端 + 内置 Rust API 后端 |
| **GBA 掌机** (GBA Emulator) | Native | `v2.0.0-rc.1` | 0.44 MB | 纯 Rust 60 FPS 模拟器，含 HLE BIOS 与测试卡带，支持 `.sav` 存档与自备 ROM |
| **抖音** (Douyin) | WebApp | `v0.2.0-rc.1` | 0.02 MB | 零 `.exe` 声明式包，竖屏推荐流、清屏/弹幕切换与桌面扫码登录窗 |
| **优酱直播** (Bilibili Live) | WebApp | `v0.3.0-rc.1` | 0.04 MB | 零 `.exe` 声明式包，B 站竖屏直播间，支持房间号热重载与聊天区 |
| **X (Twitter)** | WebApp | `v0.3.0-rc.1` | 0.01 MB | 零 `.exe` 声明式包，竖屏时间线、代理配置与独立桌面登录窗 |
| **TikTok** | WebApp | `v0.3.0-rc.1` | <0.01 MB | 零 `.exe` 声明式包，竖屏短视频流、代理配置与独立桌面登录窗 |

> **从旧版升级前请先备份**
> 1. 退出游戏和管理窗口，完整备份旧目录，尤其是 `data`、`larp-phone` 和自定义 `apps_dir`。
> 2. 将 RC1 解压到**独立新目录**并保留旧版以便回退，勿整目录覆盖。
> 3. **协议 v1 应用已不兼容**，请从 RC1 商店重新安装 v2 版本；先验证运行再按各应用说明恢复数据。
> 4. 管理窗口中的编号表示已启用应用的相对顺序，最终桌面布局还取决于原生图标与小组件。
> 5. 若应用升级中断，请关闭该应用后重新安装以恢复原数据，恢复完成前**保留隐藏的 `.upgrade_*` 目录**。

### 常见问题

<details>
<summary>怎么播放自己的本地音乐和歌词？</summary>

在管理窗口指定音乐文件夹并保存，再打开手机底部的音乐组件进入 **VICE RADIO**。支持 `.lrc` 与音频内嵌歌词及自适应响度均衡；开启胶囊后，收起手机即可在画面上方查看同步歌词。
</details>

<details>
<summary>应用一直卡在加载页，或手机无响应怎么办？</summary>

按返回可取消加载，或长按 `C` / `MMB` / `R3` ≥ 0.55 秒强制回主页。检查应用是否为协议 v2、网络是否通畅以及管理窗口登录状态。若仍无响应，可在 **设置 → 系统 → 重启 Vice Phone** 中确认重启，无需关闭游戏。
</details>

<details>
<summary>商店目录为空怎么办？</summary>

检查网络连接与目录版本。也可从 [应用商店 RC1 发布页](https://github.com/bramblex/vice-phone-apps/releases/tag/v1.0.0-rc.1) 手动下载 `.lpa` 包，对照 `SHA256SUMS.txt` 校验后在管理窗口进行本地安装。
</details>

<details>
<summary>中英双语如何切换？</summary>

默认 `auto` 通过 `LPST (+48..64)` 实时同步 `larp` F10 菜单显示语言（离线回退 `settings.ini` 与 Windows 系统语言），也可在启动器、管理窗口和手机设置中手动覆盖。
</details>

<details>
<summary>如何提交问题反馈？</summary>

请在 [Issues](https://github.com/bramblex/vice-phone/issues) 附上版本号、复现步骤与去除个人信息的日志，**切勿上传存档、Cookie 或整个配置目录**。
</details>

### 开发者与协议入口

| 文档 / 资源 | 内容 |
| --- | --- |
| [架构与协议规范](docs/larp-phone-app-architecture.md) | 单二进制宿主、VirtualHost 安全域名、双 Named Pipe、`.lpa` v2 契约 |
| [胶囊 Overlay 与通知协议](docs/overlay-and-notification-design.md) | `Local\LarpPhoneHud` (`LPHD`) 布局、通知优先级、音乐与设置解耦 |
| [桌面小组件协议](docs/widgets.md) | `widget_v1`、`app.json` 声明 `2×1`/`4×1`、`setWidget` 与原生消息 |
| [安装与恢复指南](docs/START-HERE.md) | 首次使用、升级、校验与故障排查精简文档 |
| [AI 适配 Skill](.agents/skills/larp-phone-app-adapter/SKILL.md) | 含 `validate_lpa.py` 与 `mock_phone_verifier.py` 验证脚本 |
| 示例应用 | [`examples/static-notes/`](examples/static-notes/)（纯 H5 + 组件） · [`examples/python-backend-demo/`](examples/python-backend-demo/)（托管本地后端） |

- **应用协议 v2（必读）**：`app.json` 中 `min_phone_protocol` 必须设为 `2`（拒绝 v1）。WebApp 在每次加载新文档且初始界面渲染完成后调用 `window.larpPhoneApp.ready()`；原生应用收到 `welcome` 后发送 `{"type":"ready","epoch":1}`，等待相同编号的 `ready_ack` 再推帧。首帧到达前保持加载动画，按返回可取消。
- **桌面小组件（`widget_v1`）**：在 `app.json` 加入 `"widget": {"columns": 2}` 或 `4`；WebApp 调用 `window.larpPhoneApp.setWidget("已完成 2 / 5 项")`，原生应用发送 `{"type":"widget","text":"..."}`（最长 96 字符，空串恢复副标题）。
- **实时能力广播**：宿主通过 `i18n_v1`（`Welcome.locale`、`type: "locale"`、`window.larpPhoneApp.locale` / `onLocale`、`LARP_PHONE_LOCALE`）与 `input_mode_v1`（`inputMode` / `onInputMode` / `keyHints`）实时推送语言与输入设备变化。底层使用 `LPS1` 三槽无锁三缓冲共享内存、`LPHD` 胶囊共享内存、`LPST` 遥测，以及双命名管道 `\\.\pipe\LarpPhoneCtrl`（NDJSON）与 `\\.\pipe\LarpPhoneFrame`（`LPH1`/`LPF1`，零 WebSocket）。

<details>
<summary>程序与子命令、`.lpa` 运行时模式</summary>

| 程序 / 调用方式 | 作用 |
| --- | --- |
| `Launcher.exe` | 原生 WebView2 零黑框启动器（游戏目录、Series S/X、跳过开场、管理窗与桌面快捷方式）。 |
| `larp-phone.exe [--config <path>] [--watch-pid <pid>] [--always-open]` | 手机 OS 宿主：隐藏 WebView2 渲染 `http://os.larpphone.local/os`，管理 `LPS1`/`LPHD` 共享内存与 `LPST` 遥测，负责输入路由与双 Named Pipe 服务。 |
| `larp-phone.exe manager [--config <path>]` | 独立 WebView2 桌面管理窗口（`http://manager.larpphone.local/`）。 |
| `larp-phone.exe test-app <id> [--config <path>]` | 游戏手机未运行时独立测试已启用应用（如 `gba-emu`），也可在管理窗口卡片点击 **独立测试**。使用当前应用数据，窗口失焦停止接收输入，关窗结束，一次仅运行一个测试窗口。 |
| `larp-phone.exe webapp-host ...` | 隔离 WebApp 宿主：托管 `http://<app_id>.larpphone.local/` 与可选嵌套 Windows Job Object 本地后端，注入冻结的 `window.larpPhoneApp` SDK 并通过 `LarpPhoneFrame` 推流 `512×1024` BGRA8 帧。 |
| `larp-phone.exe app <install\|list\|remove\|profile>` | CLI 应用管理工具（本地文件或 HTTPS URL 安装 `.lpa`、列出、卸载、读写 Profile）。 |

`.lpa` 运行时模式（`runtime` 默认 `"webapp"`）：
1. **WebApp**：远程 URL（可选脚本/样式与 `login_url`，零 `.exe`） / 静态 H5（`static_dir`） / 托管本地后端（`python`/`node`/`.exe`，`port: 0` 动态端口并反向代理 HTTP/Range/SSE/WebSocket） / 混合模式（`static_dir` + `backend` + `api_prefix`）。
2. **Native**（`"runtime": "native"`）：直连双命名管道的高性能原生模式（如 `gba-emu`）。
</details>

<details>
<summary>游戏运行中抓取手机纹理（调试用）</summary>

启用手机推流后，在本仓库执行 `./larp-patch/capture-phone.ps1 -Count 12`，再打开手机；独立安装可加 `-LarpDir 'D:\Games\Larp'`。也可在当前 `phone-stream.ini` 同目录创建 `phone-capture.request`，写入 ASCII 数字 `1`–`120`（写入 `0` 取消后续采样），通常在 500 ms 内生效。

每次纹理更新会在 `phone-captures/<timestamp>-<pid>/` 保存一对 `512×1024` RGBA8 文件（每对 4 MiB），包含序号、呈现计数、累计跳过次数及 `.before.rgba` / `.after.rgba`；回读缓冲区忙时会跳过采样。抓取结果仅含动态纹理，模型自带锁屏键盘在 Vice 模式下单独替换且切换模式不会重载已驻留贴图，检查过渡请同时核对最终录屏。采样默认关闭，文件可能包含私人消息，请仅保留在本地。
</details>

<details>
<summary>源码编译（Windows）</summary>

```powershell
# 按需编译补丁版 LarpCity (larp.exe)
.\larp-patch\apply-and-build.ps1 -Test
cargo test --locked --workspace
cargo build --locked --release --workspace
.\target\release\Launcher.exe
```
</details>

---

## English

Vice Phone runs directly on the handset your character holds in GTA VI — keeping native Reminders and available game apps while adding multi-page desktops, widgets, synced local music, a native HUD capsule overlay, and the `.lpa` app ecosystem. **Steering, throttle, sticks, movement keys, and camera look always stay with GTA VI.**

### Same handset. Tap to swap back anytime.

![Side-by-side in-game capture: Native phone on the left, Vice Phone on the right (tap C / MMB / R3 to switch)](docs/images/native-vs-vice.jpg)

- **Instant toggle with memory**: In free roam, raise the phone with `↑` or D-pad Up. If the native screen appears, tap `C`, middle click (`MMB`), or `R3` to switch — your choice is remembered next time.
- **First-frame cover & stall fallback**: In Vice mode, Larp covers the native lock screen, unlock transition, and home screen from the very first frame. If the stream stops, the last frame or built-in Vice splash stays visible. Tap `C` / `MMB` / `R3` to switch back to native even if the phone process has exited; a cached desktop or splash alone never captures input.
- **Preserves state across pause**: Pausing the game, putting the phone away, or temporarily losing the phone render target keeps the running app selected and resumes it when the phone reappears. A force-exit hold must start while the game is focused and the phone is visible; a button held through the pause menu must be released and pressed again.
- **Live game clock & weather**: On GTA VI `1.0.2.1`, Home, Music, Settings, and the loading screen follow the in-game clock; the upper right shows the weather icon and temperature in °C when Larp supplies fresh data (blank otherwise). Standalone mode (`--always-open`) or an unavailable clock falls back to Windows local time.
- **Native LarpCity apps**: The Vice desktop lists native apps currently available on the in-game phone (availability can vary by character or scene). **WhatUp** opens the inbox; when available, native phone settings live under **Settings → System → In-game Phone Settings**. The page-one Reminders card reads its count strictly from Larp (unrelated to Vice notifications or app badges) and still opens the reminder panel if the count is unavailable (press Up from row 1 to focus, Confirm to open, Down to return). Other native shortcuts appear after installed apps and Vice settings. Native screens are controlled by the game; back out to phone home to return to Vice.

### Built for actual play

![In-game app strip: Home Page 2 with 2x1 widget, VICE RADIO synced lyrics, Hongguo drama browser, and native Rust 60 FPS GBA emulator](docs/images/apps-showcase.jpg)

- **4×6 multi-page desktop & widgets**: Page one keeps Reminders on the top row, every page pins the Music widget on the bottom row, and the music indicator stays centered. Changing pages selects the first app icon, skipping widgets. Apps can replace their icon with a `2×1` or `4×1` live status widget.
- **VICE RADIO local music**: Two-tab built-in player fed by the music folder you pick in Manager, supporting `.lrc` and embedded lyrics with loudness normalization.
- **`.lpa` app runtime**: Powered by system WebView2 with isolated VirtualHost origins for remote sites, static H5, or managed local backends — zero bundled browser bloat — plus direct dual Named Pipe native apps such as a 60 FPS Rust GBA emulator.
- **3-tab in-phone Settings & hot restart**: Swap wallpapers, tune the capsule, or change language mid-game. If the phone stalls, confirm **Settings → System → Restart Vice Phone** to close phone apps and reconnect to the running game (Back cancels).

![Native single-line HUD capsule overlay displaying an app notification at top right while the phone is put away](docs/images/overlay-in-game.jpg)

- **Native single-line HUD capsule**: Hides automatically while Vice Phone is raised; displays synced lyrics or app notifications once put away. Configure **6 anchors, X/Y pixel offsets, and 50%–250% scale**, with independent master and lyrics toggles.

### Desktop companions: Launcher & Manager

![Zero-console GUI Launcher.exe on the left and built-in manager.larpphone.local window on the right](docs/images/launcher-and-manager.jpg)

| Tool | Role |
| --- | --- |
| **`Launcher.exe`** | Zero-console WebView2 GUI Launcher: pick your `game_scarlett_master.exe` folder, choose **Xbox Series S** (recommended) or **Series X**, toggle Skip Intro (`-skipToIIS`) and Auto Vice Phone, create a Desktop shortcut, open Manager, and switch `zh-CN` / `en-US`. |
| **Manager** (`manager.larpphone.local`) | Built-in WebView2 desktop window (no external browser): one-click RC1 store install, drag-and-drop `.lpa` install (up to 256 MiB), custom `apps_dir` and music folder, drag reordering, 6-anchor overlay preview + test alert, Profiles, and dedicated app login windows. |

### Up and running in three steps

1. **Extract & verify**: Download the bundle and checksums from the [RC1 release](https://github.com/bramblex/vice-phone/releases/tag/larp-v1.4.0-v1.0.0-rc.1), verify SHA-256, and extract into a **new writable folder** (for Hongguo, avoid folder names starting with `.`).
2. **Launch**: Run `Launcher.exe`, pick the folder containing `game_scarlett_master.exe`, and start with **Series S** (try Series X if VRAM allows). Open **Vice Phone Manager** first if you want to install apps before entering the game.
3. **Raise the phone**: In free roam, press `↑` or D-pad Up. If the native screen appears, tap `C`, middle click, or `R3` to switch.

See [docs/START-HERE.md](docs/START-HERE.md) for the concise setup and recovery guide.

### Controls

While Vice Phone is active, **only** the bindings below are hijacked from GTA VI. Triggers (`LT`/`RT`), analog sticks, `WASD`, `Space`, `Shift`, and mouse look stay free for the game. On Home, Back puts the phone away and remembers Vice Phone; inside an app or submenu, Back stays local.

| Action | Keyboard & Mouse | Gamepad | Delivered to App? |
| --- | --- | --- | --- |
| Toggle Native / Vice Phone (remembered) | Tap `C` / `MMB` | Tap `R3` | No (OS toggle) |
| **Force-exit any app to Home** | **Hold `C` / `MMB` (≥ 0.55 s)** | **Hold `R3` (≥ 0.55 s)** | No (OS Home key) |
| Navigate Up / Down / Left / Right | Arrow keys + Wheel (`up`/`down`) | `D-Pad` | Yes (`up`/`down`/`left`/`right`) |
| Confirm / Play / Pause | `Enter` / `LMB` | `A` | Yes (`confirm`) |
| Back / Cancel (puts phone away from Home) | `Backspace` / `RMB` | `B` (instant) | Yes, while an app is active (`back`) |
| Function 1 / Function 2 | `R` / `F` | `X` / `Y` | Yes (`fn1` / `fn2`) |
| Page / Tab / GBA L·R | `Q` / `E` / `Mouse4` / `Mouse5` | `LB` / `RB` | Yes (`lb` / `rb`) |

### 7 RC1 apps (protocol v2)

Install from the in-app store or download from the [vice-phone-apps RC1 release](https://github.com/bramblex/vice-phone-apps/releases/tag/v1.0.0-rc.1). Some packages execute local code; only install trusted `.lpa` files and verify local downloads against `SHA256SUMS.txt`. Online services may require sign-in in Manager and vary by network and region.

| App | Runtime | RC1 Version | Size | Notes |
| --- | --- | --- | --- | --- |
| **Hongguo** (`红果短剧`) | WebApp | `v0.3.0-rc.1` | 43.33 MB | Vertical short-drama browser with standalone Node.js runtime (avoid dot-prefixed folders) |
| **HGhub** (`黄果短剧`) | WebApp | `v0.3.0-rc.1` | 5.46 MB | Multi-source drama aggregator (static UI + built-in Rust API backend) |
| **GBA Emulator** (`GBA 掌机`) | Native | `v2.0.0-rc.1` | 0.44 MB | Pure Rust 60 FPS emulator with HLE BIOS, test ROM, `.sav` saves; supply your own ROMs |
| **Douyin** (`抖音`) | WebApp | `v0.2.0-rc.1` | 0.02 MB | Zero-`.exe` portrait feed with danmaku/clean-view toggle and desktop QR login |
| **Bilibili Live** (`优酱直播`) | WebApp | `v0.3.0-rc.1` | 0.04 MB | Zero-`.exe` vertical live viewer with room hot-reload and live chat |
| **X (Twitter)** | WebApp | `v0.3.0-rc.1` | 0.01 MB | Zero-`.exe` vertical timeline with proxy config and desktop login window |
| **TikTok** | WebApp | `v0.3.0-rc.1` | <0.01 MB | Zero-`.exe` vertical short-video feed with proxy config and desktop login window |

> **Before upgrading**
> 1. Close the game and Manager. Back up your entire previous folder, especially `data`, `larp-phone`, and any custom `apps_dir`.
> 2. Extract RC1 into a **separate new folder** and keep the old build for rollback; do not overwrite in place.
> 3. **Protocol v1 apps cannot run.** Reinstall protocol v2 versions from the RC1 catalog, verify first, and follow each app’s data restoration notes.
> 4. Manager numbers indicate relative order of enabled apps; native icons and widgets determine the final layout.
> 5. After an interrupted app update, close the app and retry installation to restore prior data — **keep the hidden `.upgrade_*` folder** until recovery finishes.

### FAQ

<details>
<summary>How do I play my own local music and lyrics?</summary>

Select a music folder in Manager, save, and open the bottom music widget for **VICE RADIO**. Supports `.lrc` and embedded lyrics plus loudness normalization. With the overlay enabled, synced lyrics display in the top HUD capsule when the phone is put away.
</details>

<details>
<summary>What if an app gets stuck loading or stops responding?</summary>

Press Back to cancel loading, or hold `C` / `MMB` / `R3` for ≥ 0.55 s to force Home. Verify protocol v2 compatibility, network connectivity, and sign-in inside Manager. If needed, restart Vice Phone from **Settings → System → Restart Vice Phone** without closing GTA VI.
</details>

<details>
<summary>Why is the app catalog empty?</summary>

Check connectivity and catalog version. You can download packages manually from the [RC1 app catalog release](https://github.com/bramblex/vice-phone-apps/releases/tag/v1.0.0-rc.1), check `SHA256SUMS.txt`, and install locally in Manager.
</details>

<details>
<summary>How does bilingual language switching work?</summary>

`auto` syncs live with `larp`’s F10 display language via `LPST (+48..64)` (offline fallback to `settings.ini` and Windows UI language). You can override it manually in Launcher, Manager, and Phone Settings.
</details>

<details>
<summary>What should I include when reporting a bug?</summary>

Open an issue on [GitHub Issues](https://github.com/bramblex/vice-phone/issues) with versions, reproduction steps, and redacted logs. **Never upload saves, cookies, or full profile folders.**
</details>

### Developers & Protocol

| Doc / Resource | Scope |
| --- | --- |
| [Architecture Specification](docs/larp-phone-app-architecture.md) | Single-binary host, VirtualHost origins, dual Named Pipes, `.lpa` v2 contract |
| [Overlay & Notification Design](docs/overlay-and-notification-design.md) | `Local\LarpPhoneHud` (`LPHD`) layout, alert priority, Music vs Settings decoupling |
| [Desktop Widgets Spec](docs/widgets.md) | `widget_v1`, `2×1`/`4×1` manifest declaration, `setWidget`, native control message |
| [Setup & Recovery Guide](docs/START-HERE.md) | Concise first-launch, upgrade, checksum, and troubleshooting reference |
| [AI Adapter Skill](.agents/skills/larp-phone-app-adapter/SKILL.md) | Includes `validate_lpa.py` and `mock_phone_verifier.py` |
| Examples | [`examples/static-notes/`](examples/static-notes/) (static H5 + widget) · [`examples/python-backend-demo/`](examples/python-backend-demo/) (managed backend) |

- **App protocol v2 (required)**: Set `"min_phone_protocol": 2` in `app.json` (v1 apps are rejected). WebApps call `window.larpPhoneApp.ready()` once initial UI renders on every new document. Native apps send `{"type":"ready","epoch":1}` after `welcome` and wait for the matching `ready_ack` before sending frames. The loading screen stays until the first frame; Back cancels loading.
- **Desktop widgets (`widget_v1`)**: Add `"widget": {"columns": 2}` or `4` to `app.json`. Call `window.larpPhoneApp.setWidget("2 / 5 done")` in WebApps or send `{"type":"widget","text":"2 / 5 done"}` from native apps (max 96 chars; empty string restores the subtitle).
- **Live broadcasts & IPC**: The host broadcasts `i18n_v1` (`Welcome.locale`, `type: "locale"`, `window.larpPhoneApp.locale` / `onLocale`, `LARP_PHONE_LOCALE`) and `input_mode_v1` (`inputMode` / `onInputMode` / `keyHints`). Transport uses lock-free 3-slot `LPS1` SHM, `LPHD` HUD SHM, `LPST` telemetry, and dual Named Pipes (`\\.\pipe\LarpPhoneCtrl` NDJSON + `\\.\pipe\LarpPhoneFrame` `LPH1`/`LPF1`, zero WebSocket).

<details>
<summary>Binaries, subcommands & `.lpa` runtime modes</summary>

| Binary / Invocation | Role |
| --- | --- |
| `Launcher.exe` | Zero-console WebView2 GUI Launcher (game dir picker, Series S/X presets, skip intro, Manager & Desktop shortcut). |
| `larp-phone.exe [--config <path>] [--watch-pid <pid>] [--always-open]` | Phone OS Host: renders `http://os.larpphone.local/os` via hidden WebView2, owns `LPS1`/`LPHD` SHM, observes `LPST` telemetry, routes input, and serves Dual Named Pipes. |
| `larp-phone.exe manager [--config <path>]` | Dedicated WebView2 Desktop Manager window on `http://manager.larpphone.local/`. |
| `larp-phone.exe test-app <id> [--config <path>]` | With the game phone closed, select **Test app** in Manager or pass an enabled ID (e.g. `gba-emu`). One test window runs at a time using current app data; input pauses on focus loss; close the window to end. |
| `larp-phone.exe webapp-host ...` | Hidden WebApp Host: serves `http://<app_id>.larpphone.local/`, supervises optional backends under nested Windows Job Objects, injects frozen `window.larpPhoneApp`, and streams `512×1024` BGRA8 frames over `LarpPhoneFrame`. |
| `larp-phone.exe app <install\|list\|remove\|profile>` | CLI app manager (install local or HTTPS `.lpa`, list, remove, inspect/edit Profiles). |

`.lpa` runtime modes (`runtime` defaults to `"webapp"`):
1. **WebApp**: Remote URL (optional scripts/styles & `login_url`, zero `.exe`) / Static H5 (`static_dir`) / Managed Local Backend (`python`/`node`/`.exe`, `port: 0` ephemeral reverse proxy with HTTP/Range/SSE/WebSocket) / Hybrid (`static_dir` + `backend` + `api_prefix`).
2. **Native** (`"runtime": "native"`): opt-in direct Named Pipe mode for emulators and native engines (e.g. `gba-emu`).
</details>

<details>
<summary>Capture phone textures during play (debugging)</summary>

With the phone stream enabled, run `./larp-patch/capture-phone.ps1 -Count 12` from this repository, then open the phone (add `-LarpDir 'D:\Games\Larp'` for a separate installation). Alternatively, write an ASCII integer from `1` to `120` to `phone-capture.request` beside the active `phone-stream.ini` (`0` cancels pending captures); picked up normally within 500 ms.

Each update writes a pair of `512×1024` RGBA8 files (4 MiB per pair) under `phone-captures/<timestamp>-<pid>/` with sequence number, present counter, skipped count, and `.before.rgba` / `.after.rgba`. Busy readback pools skip samples. Captures cover the dynamic texture only; the model’s baked keypad is replaced separately on upload in Vice mode and switching modes does not reload a resident model texture — use a screen recording for transition checks. Captures are off by default and may contain private messages; keep them local.
</details>

<details>
<summary>Build from source (Windows)</summary>

```powershell
# Build patched LarpCity (larp.exe)
.\larp-patch\apply-and-build.ps1 -Test
cargo test --locked --workspace
cargo build --locked --release --workspace
.\target\release\Launcher.exe
```
</details>

---

<div align="center">

<sub>
  <strong>GPL-3.0-only</strong> · <a href="LICENSE">LICENSE</a> ·
  <a href="https://github.com/bramblex/vice-phone">GitHub</a> ·
  <a href="https://bramblex.github.io/vice-phone/">Website</a> ·
  <a href="https://github.com/bramblex/vice-phone/releases/tag/larp-v1.4.0-v1.0.0-rc.1">RC1 Release</a> ·
  <a href="https://github.com/bramblex/vice-phone-apps/releases/tag/v1.0.0-rc.1">App Catalog</a> ·
  <a href="https://github.com/bramblex/vice-phone/issues">Issues</a>
</sub>

</div>
