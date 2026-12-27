<img src="brand/logo.png" width="96" height="96" alt="Vice Phone">

# Vice Phone

[English](#english) · [简体中文](#简体中文)

---

## English

**Desktop widgets** · The bottom row opens Music. Each app can replace its icon with a 2×1 or 4×1 widget by adding `"widget": {"columns": 2}` or `"widget": {"columns": 4}` to `app.json`. Call `window.larpPhoneApp.setWidget("2 / 5 done")` to update the status line. [Widget example](examples/static-notes/) · [Protocol](docs/widgets.md)

**Native apps on LarpCity** · The Vice desktop lists the apps currently available on the in-game phone. WhatUp opens the inbox. Open the game’s phone settings under Settings → System → In-game Phone Settings when available. Vice draws the first-page Reminders card using the native notification count supplied by Larp. If the count is unavailable, the card still opens the game’s reminder panel. App badges and Vice notifications do not determine its contents or count. On the first page, press Up from the first row of icons to focus the Reminders widget, then confirm to open the game's reminder panel. Down returns to the original icon. Other native shortcuts follow your installed apps and Vice settings. Use Q/E or LB/RB to switch pages. The game controls native screens. Back out to the phone home to return to Vice. Unavailable icons may change with the character or scene.

WebView2-unified in-game smartphone OS, native zero-console GUI Launcher (`Launcher.exe`), and **Vice Phone App** (`.lpa`) ecosystem for **GTA VI (LarpCity)**.


- **Unified Leonida / GTA VI UI**: `Launcher.exe`, Phone OS (4×6 desktop with Reminders on page one and music on every page, 2-Tab Music player with `.lrc`/embedded lyrics & loudness normalization, 3-Tab Settings), built-in Desktop Manager (`http://manager.larpphone.local/`), and native single-line in-game HUD Overlay (lyrics + App notifications, 6 anchors + pixel offset + scale).
- **Game clock**: Home, Music, Settings and the app loading screen follow the in-game time on game build 1.0.2.1. Standalone mode (`--always-open`) or an unavailable game clock uses Windows local time.
- **Bilingual i18n (`zh-CN` / `en-US`)**: Automatically syncs live with `larp`'s F10 display language via `LPST (+48..64)` (falling back offline to `settings.ini` and Windows UI language), with manual override in Launcher, Manager, and Phone Settings. Passes `locale` to third-party apps via `i18n_v1` (`Welcome.locale`, `type: "locale"`, `window.larpPhoneApp.locale` / `onLocale`, `LARP_PHONE_LOCALE`).
- **Web-First `.lpa` Runtime & Dual Named Pipes**: Permanent VirtualHost Secure Context (`http://<app_id>.larpphone.local/`), nested Windows Job Object supervision for optional managed backends, lock-free 3-slot triple-buffer `LPS1` SHM, and Dual Named Pipes (`\\.\pipe\LarpPhoneCtrl` NDJSON + `\\.\pipe\LarpPhoneFrame` `LPH1`/`LPF1`, zero WebSocket).

### Binaries & Subcommands

| Binary / Invocation | Role |
|---|---|
| `Launcher.exe` | **Zero-Console WebView2 GUI Launcher**: game directory picker (`game_scarlett_master.exe`), Xbox Series S / X presets, Skip Intro & Auto Vice Phone toggles, manual game launch, one-click Desktop shortcut creation, Vice Phone Manager button, and bilingual `zh-CN` / `en-US` UI. |
| `larp-phone.exe [--config <path>] [--watch-pid <pid>] [--always-open]` | **Phone OS Host**: renders OS Home / Music / Settings / Toast UI via hidden WebView2 (`http://os.larpphone.local/os`), owns `LPS1` & `LPHD` SHM, observes `LPST` telemetry (wheel, input mode, live `larp` language), routes Gamepad + PC KBM/Mouse inputs, and serves Dual Named Pipes. |
| `larp-phone.exe manager [--config <path>]` | **Built-in Desktop Manager Window**: dedicated WebView2 window on `http://manager.larpphone.local/` for App Store (`.lpa`), drag-and-drop install & reordering, custom `apps_dir` / music folder picker, Overlay tuning, Profiles, and App login windows. |
| `larp-phone.exe test-app <id> [--config <path>]` | With the game phone closed, select **Test app** on an installed app card or pass an enabled app ID such as `gba-emu`. One test window runs at a time using current app data. Input stops when the window loses focus. Close it to end the test. |
| `larp-phone.exe webapp-host ...` | **Hidden WebApp Host**: hosts `http://<app_id>.larpphone.local/`, supervises optional managed local backend, injects frozen `window.larpPhoneApp` JS SDK (`inputMode`, `locale`, `keyHints`, `onInputMode`, `onLocale`), and streams `512×1024` BGRA8 frames over `LarpPhoneFrame`. |
| `larp-phone.exe app <install\|list\|remove\|profile>` | **CLI App Manager**: install `.lpa` packages (local file or HTTPS URL), list, remove, or inspect/edit Profiles. |

### Vice Phone App (`.lpa`) Runtime Modes (`runtime` defaults to `"webapp"`)
1. **WebApp (`"runtime": "webapp"`, default)**:
   - **Mode 1 (Remote URL)**: remote web apps with optional scripts/styles & `login_url` (zero `.exe`).
   - **Mode 2 (Static H5)**: `static_dir` served at `http://<app_id>.larpphone.local/`.
   - **Mode 3 (Managed Local Backend)**: `backend` (`python`/`node`/`.exe`, `port: 0` ephemeral allocation) reverse-proxied under `http://<app_id>.larpphone.local/` (HTTP/Range/SSE/WebSocket).
   - **Mode 4 (Hybrid)**: `static_dir` + `backend` + `api_prefix`.
2. **Native (`"runtime": "native"`)**: opt-in direct Named Pipe mode for emulators or native engines (e.g. `gba-emu`).

Docs & Examples:
- [Vice Phone & Vice Phone App Architecture Specification](docs/larp-phone-app-architecture.md)
- [Overlay Capsule, App Notification Protocol & 3-Tab Settings Design](docs/overlay-and-notification-design.md)
- AI Adapter Skill: [`.agents/skills/larp-phone-app-adapter/SKILL.md`](.agents/skills/larp-phone-app-adapter/SKILL.md) (with `validate_lpa.py` and `mock_phone_verifier.py`)
- Examples: [`examples/static-notes`](examples/static-notes/) · [`examples/python-backend-demo`](examples/python-backend-demo/)

### Controls (Gamepad & Native PC KBM/Mouse Aligned)

In Vice mode, Larp covers the native home screen even before the first stream frame. If the stream stops, the last frame or the built-in Vice splash stays visible indefinitely. Native app screens remain unchanged. Short-press `R3`, `C` or the middle mouse button to switch back even if the phone process has exited. A cached desktop or splash alone cannot capture input.

While Vice Phone is active, **only** the phone bindings below are hijacked from GTA VI. Triggers (`LT`/`RT`), analog sticks, `WASD`, `Space`, `Shift`, and mouse camera look always stay free for GTA VI. On the home screen, Back puts the phone away and remembers Vice Phone. In an app or submenu, Back stays local. Active device (`input_mode_v1`) and locale (`i18n_v1`) are broadcast live to connected apps.

| Action | Gamepad | PC Keyboard & Mouse | Delivered to App? |
|---|---|---|---|
| Toggle Vice Phone On / Off (remembered on re-open) | Short press `R3` | Short press `C` / `MMB` | No (OS toggle) |
| **Force-exit any App to Vice Phone Home** | **Hold `R3` (≥ 550 ms)** | **Hold `C` / `MMB` (≥ 550 ms)** | No (OS Home key) |
| Navigate Up / Down / Left / Right | `D-Pad` | `Arrow Keys` + Mouse Wheel (`up`/`down`) | Yes (`up`/`down`/`left`/`right`) |
| Confirm / Play / Pause | `A` | `Enter` / `LMB` | Yes (`confirm`) |
| Back / Cancel | `B` (instant) | `Backspace` / `RMB` | Yes, while an app is active (`back`) |
| Function 1 / Function 2 | `X` / `Y` | `R` / `F` | Yes (`fn1` / `fn2`) |
| Left / Right Shoulder (Tabs / GBA L & R) | `LB` / `RB` | `Q` / `E` / `Mouse4` / `Mouse5` | Yes (`lb` / `rb`) |

### Quick Start
### Windows x64 · 1.0.0-rc.1

Local test candidate for LarpCity v1.4-rc.4 (794fb715), NVIDIA and game build 1.0.2.1. In-game acceptance is pending. Keep your existing installation separate. Manager numbers indicate enabled app order. Native icons and widgets determine the final layout. If an app upgrade is interrupted, close the app and retry the installation to recover the previous data. Keep the hidden .upgrade_* folder until recovery finishes.

[Website](https://bramblex.github.io/vice-phone/) · [App catalog Alpha 2](https://github.com/bramblex/vice-phone-apps/releases/tag/v1.0.0-alpha.2)


Back up saves before upgrading. Extract the LarpCity bundle to an empty folder. Run `Launcher.exe`, select your game directory and start with Series S. Install apps in Manager.


- **Build from source** with `larp-patch/`
  ```powershell
  # Build patched LarpCity (larp.exe)
  .\larp-patch\apply-and-build.ps1 -Test
  cargo test --locked --workspace
  cargo build --locked --release --workspace
  .\target\release\Launcher.exe
  ```

---

## 简体中文

**桌面小组件** · 选中末行可打开音乐播放器。应用可在 `app.json` 中加入 `"widget": {"columns": 2}` 或 `"widget": {"columns": 4}`，用 2×1 或 4×1 组件替代原图标。调用 `window.larpPhoneApp.setWidget("已完成 2 / 5 项")` 更新状态行。[组件示例](examples/static-notes/) · [协议说明](docs/widgets.md)

**LarpCity 原生应用** · Vice 桌面会列出游戏手机当前可用的应用。「聊么」直达短信列表。游戏开放原生手机设置后，可从「设置 → 系统 → 原生手机设置」进入。Vice 根据 Larp 提供的游戏提醒条数绘制首页「提醒事项」卡片。条数与应用红点、Vice 通知无关。暂时读不到条数时仍可打开游戏提醒面板。从首排图标按上选中卡片，确认打开游戏提醒面板，按下回到原图标。其他原生入口排在已安装应用和 Vice 设置之后。用 Q/E 或 LB/RB 翻页。原生页面由游戏控制，逐级返回到手机首页后恢复 Vice。可用图标会随角色或场景变化。

面向 **GTA VI (LarpCity)** 的统一 WebView2 游戏内手机系统、零黑框原生启动器（`Launcher.exe`）与 **Vice Phone App**（`.lpa`）应用生态。


- **三端统一 Leonida / GTA VI 视觉**：`Launcher.exe`、手机 OS（4×6 多页桌面，首页首行显示游戏提醒事项，每页末行固定音乐播放器、内置双 Tab 音乐与 `.lrc`/音频内嵌歌词及自适应响度均衡、3 Tab 系统设置）、独立桌面管理窗（`http://manager.larpphone.local/`）与 `larp` 原生单行胶囊 Overlay（歌词 + App 通知，6 锚点 + 像素偏移 + 缩放）。
- **游戏时钟**：游戏版本 1.0.2.1 下，手机桌面、音乐、设置和应用加载页同步游戏内时间。独立运行（`--always-open`）或无法读取游戏时钟时显示 Windows 本地时间。
- **中英双语 i18n（`zh-CN` / `en-US`）**：默认 `auto` 通过 `LPST (+48..64)` 实时同步 `larp` 游戏内 F10 菜单语言（离线自动回退 `settings.ini` 与 Windows 系统语言），亦可在启动器、管理窗与手机设置中手动切换；通过 `i18n_v1`（`Welcome.locale`、`type: "locale"`、`window.larpPhoneApp.locale` / `onLocale`、`LARP_PHONE_LOCALE`）向第三方 App 透传语言参数。
- **Web 优先 `.lpa` 运行时与双命名管道**：固定安全域名 `http://<app_id>.larpphone.local/`、嵌套 Windows Job Object 托管本地后端、三槽无锁三缓冲 `LPS1` 共享内存与双 Named Pipe（`\\.\pipe\LarpPhoneCtrl` NDJSON + `\\.\pipe\LarpPhoneFrame` `LPH1`/`LPF1`，零 WebSocket）。

### 程序与子命令

| 程序 / 调用方式 | 作用 |
|---|---|
| `Launcher.exe` | **原生 WebView2 零黑框启动器**：选择游戏目录（`game_scarlett_master.exe`）、Xbox Series S / X 预设、跳过开场与自动启动 Vice Phone 开关、点击按钮启动游戏、一键创建桌面图标、打开管理窗及中英双语切换。 |
| `larp-phone.exe [--config <path>] [--watch-pid <pid>] [--always-open]` | **手机 OS 宿主**：通过隐藏系统 WebView2 渲染桌面/音乐/设置/Toast，管理 `LPS1`/`LPHD` 共享内存，监听 `LPST`（滚轮、输入设备与游戏语言），负责手柄与 PC 键鼠路由及双 Named Pipe 服务。 |
| `larp-phone.exe manager [--config <path>]` | **内置桌面管理窗**：原生 WebView2 窗口（不拉起外部 Chrome/Edge），支持商店一键安装、拖拽排序、自定义应用安装位置（`apps_dir`）与音乐目录、Overlay 实时调节与 App 独立登录窗。 |
| `larp-phone.exe test-app <id> [--config <path>]` | 游戏手机未运行时，在管理器已安装应用卡片中点击 **独立测试**，或指定已启用应用的 ID 直接打开，如 `gba-emu`。使用当前应用数据，窗口失焦时停止接收操作，关窗结束测试。一次仅运行一个测试窗口。 |
| `larp-phone.exe webapp-host ...` | **隔离 WebApp 宿主**：托管 `http://<app_id>.larpphone.local/` 与可选本地后端，自动注入冻结的 `window.larpPhoneApp` SDK 并通过 `LarpPhoneFrame` 推流。 |
| `larp-phone.exe app <install\|list\|remove\|profile>` | **CLI 工具**：命令行安装、列出、卸载 `.lpa` 或读写 Profile。 |

### 手柄与 PC 键鼠操作对齐

选择 Vice 模式后，Larp 从首帧开始覆盖原生桌面。推流中断时持续显示保留画面，没有可用画面时显示内置 Vice 加载页。原生应用页面照常显示。即使手机进程退出，也能短按 `R3`、`C` 或鼠标中键切回原生。缓存桌面和加载页本身不会触发输入接管。

开启 Vice Phone 后仅接管下表按键，`LT`/`RT`、摇杆、`WASD`、`Space`、`Shift` 与鼠标视角始终留给 GTA VI。在主页按返回键收起手机，下次仍显示 Vice Phone。在应用或子页面按返回键只在当前界面生效。所有 App 统一长按 `R3` / `C` / 鼠标中键 ≥ 550 ms 强退回手机桌面；主机通过 `input_mode_v1` 与 `i18n_v1` 实时推送输入设备与语言变化。

| 操作 | 手柄 | PC 键鼠 | 是否透传给 App |
|---|---|---|---|
| 切换进入 / 退出 Vice Phone（自动记忆状态） | 短按 `R3` | 短按 `C` / 鼠标中键 (`MMB`) | 否（系统开关） |
| **强制退出任意 App 返回手机桌面** | **长按 `R3`（≥ 550 ms）** | **长按 `C` / 鼠标中键（≥ 550 ms）** | 否（系统 Home 键） |
| 上下左右导航 | 十字键 `D-Pad` | 方向键 `↑↓←→` + 鼠标滚轮（上下） | 是（`up`/`down`/`left`/`right`） |
| 确认 / 播放 / 暂停 | `A` | `Enter` / 鼠标左键 (`LMB`) | 是（`confirm`） |
| 返回 / 取消 | `B`（即时触发） | `Backspace` / 鼠标右键 (`RMB`) | 应用在前台时透传（`back`） |
| 功能键 1 / 功能键 2 | `X` / `Y` | `R` / `F` | 是（`fn1` / `fn2`） |
| 左 / 右肩键（切页 / GBA L & R） | `LB` / `RB` | `Q` / `E` / `Mouse4` / `Mouse5` | 是（`lb` / `rb`） |

### 快速上手
### Windows x64 · 1.0.0-rc.1

本地测试候选版适用于 LarpCity v1.4-rc.4（794fb715）、NVIDIA 显卡及游戏 1.0.2.1，尚待实机验收。请与原安装目录分开。管理器编号表示已启用应用的相对顺序，实际位置还取决于原生图标和组件。若升级中断，请先关闭应用，再重新安装该应用以恢复原数据。恢复前请保留隐藏的 .upgrade_* 目录。

[官网](https://bramblex.github.io/vice-phone/) · [应用商店 Alpha 2](https://github.com/bramblex/vice-phone-apps/releases/tag/v1.0.0-alpha.2)


升级前请备份存档，将 LarpCity 整合包解压到空目录。双击 `Launcher.exe`，选择自备的游戏目录，建议先用 Series S。应用可在管理窗口安装。


- **源码编译**（使用 `larp-patch/`）
  ```powershell
  # 按需编译补丁版 LarpCity (larp.exe)
  .\larp-patch\apply-and-build.ps1 -Test
  cargo test --locked --workspace
  cargo build --locked --release --workspace
  .\target\release\Launcher.exe
  ```

---

## License

GPL-3.0-only (matching `larp` and the Vice Phone App ecosystem).
