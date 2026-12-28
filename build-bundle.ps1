# PowerShell 7. Build a local candidate only. No upload or tag creation.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$OfficialZip,
    [Parameter(Mandatory)][string]$LarpDir,
    [Parameter(Mandatory)][string]$DxcPath,
    [Parameter(Mandatory)][string]$OutDir
)
$ErrorActionPreference = "Stop"
$originalPath = $env:PATH
$originalDxc = $env:DXC
$PSNativeCommandUseErrorActionPreference = $true
$PhoneSrcDir = $PSScriptRoot
$UpstreamSrcDir = (Resolve-Path -LiteralPath $LarpDir).Path
$OfficialZip = (Resolve-Path -LiteralPath $OfficialZip).Path
$DxcPath = (Resolve-Path -LiteralPath $DxcPath).Path
$patch = Join-Path $PhoneSrcDir "larp-patch"
$meta = Get-Content "$patch/upstream.json" -Raw | ConvertFrom-Json
$exactTag = $meta.ref
$baseFull = $meta.commit
$baseShort = $baseFull.Substring(0,8)
$BackendId = "larp"
$BackendName = "LarpCity"
$BackendExeName = "larp.exe"
$PatchFolderName = "larp-patch"
if ((Get-FileHash -LiteralPath $OfficialZip).Hash -ne $meta.windows_full_sha256) { throw "Official archive mismatch / 官方包校验失败" }
if (git -C $PhoneSrcDir status --porcelain --untracked-files=normal) { throw "Dirty source / 需要干净的宿主源码" }
$phoneCommit = git -C $PhoneSrcDir rev-parse HEAD
if ((git -C $LarpDir rev-parse HEAD) -ne $baseFull -or (git -C $LarpDir rev-parse "refs/tags/$exactTag^{commit}") -ne $baseFull) { throw "Wrong Larp tag / 上游版本不符" }
$packages = (cargo metadata --manifest-path "$PhoneSrcDir/Cargo.toml" --locked --no-deps --format-version 1 | ConvertFrom-Json).packages
$versions = @($packages.version | Sort-Object -Unique)
if ($versions.Count -ne 1) { throw "Workspace versions differ / 子项目版本不一致" }
$Version = "larp-$exactTag-v$($versions[0])"
$RegistryUrl = [regex]::Match((Get-Content "$PhoneSrcDir/src/config.rs" -Raw),'https://raw\.githubusercontent\.com/bramblex/vice-phone-apps/[a-f0-9]{40}/registry\.json').Value
if (!$RegistryUrl) { throw "Pin the catalog / 请锁定商店目录" }
$BundleName = "vice-phone-bundle-$Version"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$OutDir = (Resolve-Path $OutDir).Path
if ((Test-Path "$OutDir/$BundleName.zip") -or (Test-Path "$OutDir/$BundleName.sha256.txt")) { throw "Candidate exists / 请另选输出目录，禁止覆盖候选包" }
$StageRoot = Join-Path $env:TEMP ("vice-stage-" + [guid]::NewGuid().ToString("N"))
$RuntimeDir = Join-Path $StageRoot "official/Larp"
$RuntimeBinDir = Join-Path $RuntimeDir "bin"
$HostExe = Join-Path $UpstreamSrcDir "target/release/larp.exe"
$LarpPhoneExe = Join-Path $PhoneSrcDir "target/release/larp-phone.exe"
$LauncherExe = Join-Path $PhoneSrcDir "target/release/Launcher.exe"
$StageDir = Join-Path $StageRoot $BundleName
$StageBinDir = Join-Path $StageDir "bin"
$StagePhoneDir = Join-Path $StageDir "larp-phone"

$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$utf8Bom = New-Object System.Text.UTF8Encoding($true)

function Copy-TreeFiltered([string]$Src, [string]$Dst) {
    if (-not (Test-Path -LiteralPath $Src)) { throw "Missing / 缺少 $Src" }
    New-Item -ItemType Directory -Force -Path $Dst | Out-Null
    Copy-Item -Path (Join-Path $Src "*") -Destination $Dst -Recurse -Force
}

try {

    # Verify the staged hooks against a fresh tag, including all added files.
    $reference = Join-Path $StageRoot "reference"
    New-Item -ItemType Directory -Path $StageRoot | Out-Null
    git clone --quiet --shared --branch $exactTag $UpstreamSrcDir $reference
    git -C $reference apply --cached --whitespace=nowarn "$patch/hooks.patch"
    if ((git -C $reference write-tree) -ne (git -C $UpstreamSrcDir write-tree)) { throw "Patch tree mismatch / 补丁与目标源码不符" }
    git -C $UpstreamSrcDir diff --exit-code --quiet
    $untracked = @(git -C $UpstreamSrcDir ls-files --others --exclude-standard)
    if (Compare-Object @($meta.added_files.dst) $untracked) { throw "Unexpected Larp sources / 上游存在未声明文件" }
    foreach ($item in $meta.added_files) {
        if ([IO.File]::ReadAllText("$patch/$($item.src)").Replace([char]13 + "", "") -cne [IO.File]::ReadAllText("$UpstreamSrcDir/$($item.dst)").Replace([char]13 + "", "")) { throw "Patch file mismatch / 补丁文件不符 $($item.src)" }
    }
    $env:DXC = $DxcPath
    $env:PATH = "$(Split-Path $DxcPath);$env:PATH"
    Push-Location $UpstreamSrcDir
    try {
        cargo test --locked -p larp-gpu --lib -- phone_stream phone_home present_count_tests
        cargo test --locked -p larp-hle --lib -- phone_ whatup
        cargo build --locked --release -p larp
    } finally { Pop-Location }
    Push-Location $PhoneSrcDir
    try {
        cargo test --locked --workspace
        cargo build --locked --release --workspace
    } finally { Pop-Location }
    if ((git -C $PhoneSrcDir rev-parse HEAD) -ne $phoneCommit -or (git -C $PhoneSrcDir status --porcelain)) { throw "Source changed / 构建过程中源码有变化" }
    Expand-Archive -LiteralPath $OfficialZip -DestinationPath "$StageRoot/official"
    if (!(Select-String -LiteralPath "$RuntimeDir/BUILD.txt" -SimpleMatch "Commit: $baseFull")) { throw "Official build mismatch / 官方包版本不符" }
    New-Item -ItemType Directory -Force -Path $StageBinDir, $StagePhoneDir | Out-Null

    Write-Host "[1/5] Copying Launcher.exe, $BackendName runtime dependencies, and single-binary larp-phone.exe..."
    Copy-Item -LiteralPath $LauncherExe -Destination (Join-Path $StageDir "Launcher.exe")
    Copy-Item -LiteralPath $HostExe -Destination (Join-Path $StageBinDir $BackendExeName)
    Copy-Item -LiteralPath $LarpPhoneExe -Destination (Join-Path $StageBinDir "larp-phone.exe")

    foreach ($fName in @("msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll", "configure.ps1")) {
        $srcF = Join-Path $RuntimeBinDir $fName
        if (!(Test-Path -LiteralPath $srcF -PathType Leaf)) { throw "Missing / 缺少 $srcF" } else {
            Copy-Item -LiteralPath $srcF -Destination (Join-Path $StageBinDir $fName)
        }
    }
    $subDirs = @("sdl", "D3D12", "dlss", "fsr", "streamline", "shader-replace")
    foreach ($subDir in $subDirs) {
        Copy-TreeFiltered (Join-Path $RuntimeBinDir $subDir) (Join-Path $StageBinDir $subDir)
    }

    Write-Host "[2/5] Copying root wrappers and configs..."
    foreach ($rootFile in @("configure.cmd", "series-s.cmd", "series-x.cmd", "options.ini", "THIRD-PARTY.txt", "LICENSE.txt", "FRAME-GENERATION.md")) {
        $srcF = Join-Path $RuntimeDir $rootFile
        if (-not (Test-Path -LiteralPath $srcF -PathType Leaf)) {
            throw "Required runtime file not found: $srcF"
        }
        Copy-Item -LiteralPath $srcF -Destination (Join-Path $StageDir $rootFile)
    }

    Copy-Item "$patch/phone-stream.ini" $StageDir
    Copy-TreeFiltered "$RuntimeDir/licenses" "$StageDir/licenses"
    $upstreamLicense = Join-Path $UpstreamSrcDir "LICENSE"
    if (Test-Path -LiteralPath $upstreamLicense -PathType Leaf) {
        Copy-Item -LiteralPath $upstreamLicense -Destination (Join-Path $StageDir "LICENSE-$BackendId.txt")
    }
    $phoneLicense = Join-Path $PhoneSrcDir "LICENSE"
    if (Test-Path -LiteralPath $phoneLicense -PathType Leaf) {
        Copy-Item -LiteralPath $phoneLicense -Destination (Join-Path $StageDir "LICENSE-larp-phone.txt")
    }

    Write-Host "[3/5] Generating portable launch.ps1, larp-phone-manager.cmd, and clean larp-phone.example.json..."
    $launchPs1 = @"
# Portable bundle launcher for $BackendName (official release + $PatchFolderName) + Vice Phone (single binary).
# Started by series-x.cmd and series-s.cmd (which passes -SeriesS); both hand on -Intro.
#
# User files preserved across upgrades: game-dir.txt, options.ini, user.env, user.ps1,
# cache\, data\, larp-phone\larp-phone.json, larp-phone\apps\, larp-phone\profiles\.
param([switch]`$Intro, [switch]`$SeriesS)
`$ErrorActionPreference = 'Stop'
`$bin = `$PSScriptRoot
`$here = Split-Path -Parent `$bin

`$gameFile = Join-Path `$here 'game-dir.txt'
if (-not (Test-Path `$gameFile)) { throw 'no game-dir.txt: run configure.cmd first' }
`$gameDir = (Get-Content `$gameFile -TotalCount 1).Trim()
`$title = Join-Path `$gameDir 'game_scarlett_master.exe'
if (-not (Test-Path `$title)) { throw "no game at `${title}: run configure.cmd again" }

`$ini = Join-Path `$here 'options.ini'
`$opt = @{ frame_rate = '60'; stream_budget = 'default' }
if (Test-Path `$ini) {
    foreach (`$line in Get-Content `$ini) {
        `$t = (`$line -replace '[;#].*$', '').Trim()
        if (-not `$t) { continue }
        `$k, `$v = `$t -split '=', 2 | ForEach-Object { `$_.Trim().ToLowerInvariant() }
        if (`$null -eq `$v -or -not `$opt.ContainsKey(`$k)) { Write-Warning "`${ini}: skipped, not an option of this version: `$line"; continue }
        `$opt[`$k] = `$v
    }
}
if (`$opt['frame_rate'] -notin '30', '40', '60') {
    throw "`${ini}: frame_rate is 30, 40 or 60, not `$(`$opt['frame_rate'])"
}
if (`$opt['stream_budget'] -notmatch '^(default|[1-9][0-9]{0,6})$') {
    throw "`${ini}: stream_budget is default or a number of MB (as 2000), not `$(`$opt['stream_budget'])"
}

Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:`$(`$_.Name)" }
`$env:LARP_CACHE_DIR = Join-Path `$here 'cache'
`$env:LARP_DATA_DIR = Join-Path `$here 'data'
`$env:LARP_FRAME_RATE = `$opt['frame_rate']
`$env:LARP_DLSS_PATH = Join-Path `$bin 'dlss'
`$env:LARP_FSR_PATH = Join-Path `$bin 'fsr'
`$env:LARP_DS_TRIGGERS = '1'
`$env:LARP_PROMPTS = 'auto'
`$env:LARP_TRAINER = '1'
`$env:LARP_DISPLAY_MODE = 'borderless'
`$env:LARP_DESCRIPTOR_STRIPES = '1'
`$env:LARP_PHONE = '1'
`$env:LARP_STREAMLINE_DIR = Join-Path `$bin 'streamline'
`$logs = Join-Path `$here 'logs'
New-Item -ItemType Directory -Force `$env:LARP_CACHE_DIR, `$env:LARP_DATA_DIR, `$logs | Out-Null
`$log = Join-Path `$logs 'play.log'
Set-Location `$here

`$userEnv = Join-Path `$here 'user.env'
if (Test-Path -LiteralPath `$userEnv -PathType Leaf) {
    Write-Host "user.env: `$userEnv"
    try {
        foreach (`$userLine in Get-Content -LiteralPath `$userEnv) {
            `$userText = `$userLine.Trim()
            if (-not `$userText -or `$userText -match '^[#;]') { continue }
            if (`$userText -notmatch '^([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(.*)$') {
                Write-Warning "user.env: skipped, not NAME=value: `$userLine"
                continue
            }
            `$userName = `$Matches[1]
            `$userValue = `$Matches[2]
            if (`$userValue -match '^"(.*)"$' -or `$userValue -match "^'(.*)'$") { `$userValue = `$Matches[1] }
            if (`$userValue) { Set-Item -LiteralPath "env:`$userName" -Value `$userValue }
            elseif (Test-Path -LiteralPath "env:`$userName") { Remove-Item -LiteralPath "env:`$userName" }
        }
    } catch {
        Write-Warning "user.env: `$(`$_.Exception.Message) The game starts all the same."
    }
}
`$userPs1 = Join-Path `$here 'user.ps1'
if (Test-Path -LiteralPath `$userPs1 -PathType Leaf) {
    Write-Host "user.ps1: `$userPs1"
    try {
        . `$userPs1
    } catch {
        Write-Warning "user.ps1, line `$(`$_.InvocationInfo.ScriptLineNumber): `$(`$_.Exception.Message) The game starts all the same."
    }
    `$ErrorActionPreference = 'Stop'
    Set-Location -LiteralPath `$here
}

`$args_ = @('run', ('"' + `$title + '"'), '--execute')
if (`$SeriesS) { `$args_ += @('--console', 'series-s') }
if (`$opt['stream_budget'] -ne 'default') { `$args_ += @('--stream-budget', `$opt['stream_budget']) }
`$args_ += '--'
if (-not `$Intro) { `$args_ += '-skipToIIS' }

`$buildFile = Join-Path `$here 'BUILD.txt'
if (Test-Path -LiteralPath `$buildFile) { Write-Host (Get-Content -LiteralPath `$buildFile -TotalCount 1) }
Write-Host "game: `$title, as an Xbox Series `$(if (`$SeriesS) { 'S' } else { 'X' })"
Write-Host "options.ini: `$(`$opt['frame_rate']) frames a second, stream budget `$(`$opt['stream_budget'])"
Write-Host "log:  `$log"

`$larpPhoneExe = Join-Path `$bin 'larp-phone.exe'
`$larpPhoneDir = Join-Path `$here 'larp-phone'
`$larpPhoneCfg = Join-Path `$larpPhoneDir 'larp-phone.json'
# Select the same initial desktop as Launcher.exe before the game's first render.
`$phoneEnabled = `$env:LARP_PHONE -ne '0' -and (Test-Path -LiteralPath `$larpPhoneExe -PathType Leaf)
if (`$phoneEnabled) {
    `$lastUi = [IO.Path]::ChangeExtension(`$larpPhoneCfg, 'last-ui')
    `$env:LARP_PHONE_MODE = if ((Test-Path -LiteralPath `$lastUi -PathType Leaf) -and
        ([IO.File]::ReadAllText(`$lastUi).Trim() -ceq 'native')) { 'native' } else { 'vice' }
} else {
    `$env:LARP_PHONE_MODE = `$null
}

`$p = Start-Process -FilePath (Join-Path `$bin '$BackendExeName') -ArgumentList `$args_ -NoNewWindow -PassThru ``
    -RedirectStandardOutput `$log -RedirectStandardError "`$log.err"

# Auto-launch bundled Vice Phone OS attached to $BackendExeName PID (exits cleanly when game exits).
`$larpPhoneExample = Join-Path `$larpPhoneDir 'larp-phone.example.json'
if (-not (Test-Path -LiteralPath `$larpPhoneCfg -PathType Leaf) -and (Test-Path -LiteralPath `$larpPhoneExample -PathType Leaf)) {
    Copy-Item -LiteralPath `$larpPhoneExample -Destination `$larpPhoneCfg
}
if (`$phoneEnabled) {
    `$existingOs = Get-CimInstance Win32_Process -Filter "Name = 'larp-phone.exe'" -ErrorAction SilentlyContinue |
        Where-Object { `$_.CommandLine -notmatch '\b(manager|webapp-host|app)\b' }
    if (-not `$existingOs) {
        `$phoneArgs = @('--config', ('"' + `$larpPhoneCfg + '"'), '--watch-pid', "`$(`$p.Id)")
        try {
            Start-Process -FilePath `$larpPhoneExe -ArgumentList `$phoneArgs -WorkingDirectory `$larpPhoneDir -WindowStyle Hidden | Out-Null
            Write-Host "larp-phone: started (Manager: larp-phone-manager.cmd)"
        } catch {
            Write-Warning "larp-phone failed to start: `$(`$_.Exception.Message)"
        }
    } else {
        Write-Host "larp-phone: using existing running OS instance"
    }
}

`$null = `$p.Handle
`$p.WaitForExit()
Get-Content "`$log.err" | Add-Content `$log
Remove-Item -LiteralPath "`$log.err"
Write-Host "exit `$(`$p.ExitCode)"
exit `$p.ExitCode
"@
    [void][scriptblock]::Create($launchPs1)
    [System.IO.File]::WriteAllText((Join-Path $StageBinDir "launch.ps1"), "$launchPs1`r`n", $utf8NoBom)

    $managerCmd = @'
@echo off
setlocal
set "HERE=%~dp0"
set "PHONE_EXE=%HERE%bin\larp-phone.exe"
set "PHONE_CFG=%HERE%larp-phone\larp-phone.json"
set "PHONE_EX=%HERE%larp-phone\larp-phone.example.json"
if not exist "%PHONE_CFG%" if exist "%PHONE_EX%" copy /Y "%PHONE_EX%" "%PHONE_CFG%" >NUL
start "" /B "%PHONE_EXE%" manager --config "%PHONE_CFG%"
'@
    [System.IO.File]::WriteAllText((Join-Path $StageDir "larp-phone-manager.cmd"), "$managerCmd`r`n", $utf8NoBom)

    $cleanPhoneConfig = [ordered]@{
        server = [ordered]@{
            port = 0
        }
        theme                = "sunset"
        locale               = "auto"
        music = [ordered]@{
            folder     = ""
            mode       = "shuffle"
            volume     = 35
            last_track = ""
        }
        overlay = [ordered]@{
            enabled                  = $true
            show_lyrics              = $true
            show_notifications       = $true
            anchor                   = "top_center"
            scale_pct                = 100
            offset_x                 = 0
            offset_y                 = 16
            notification_duration_ms = 4000
        }
        active_profile = "default"
        apps_dir       = ""
        profiles_dir   = ""
        registry_url   = $RegistryUrl
    } | ConvertTo-Json -Depth 6
    [System.IO.File]::WriteAllText((Join-Path $StagePhoneDir "larp-phone.example.json"), "$cleanPhoneConfig`n", $utf8NoBom)

    Write-Host "[4/5] Writing BUILD.txt and README.txt..."
    $launcherSha = (Get-FileHash $LauncherExe).Hash
    $phoneShort = if ($phoneCommit) { $phoneCommit.Substring(0, 8) } else { "unknown" }
    $hostSha = (Get-FileHash -LiteralPath $HostExe -Algorithm SHA256).Hash
    $phoneSha = (Get-FileHash -LiteralPath $LarpPhoneExe -Algorithm SHA256).Hash
    $buildDate = Get-Date -Format "yyyy-MM-dd HH:mm:ss zzz"

    $buildTxt = @"
$BackendName + Vice Phone Portable Bundle ($Version) - Windows x64
BuiltAt: $buildDate
UpstreamRef: $exactTag
Official ZIP SHA-256: $($meta.windows_full_sha256)
Catalog: $RegistryUrl
Launcher.exe SHA-256: $launcherSha
$BackendId UpstreamCommit: $baseFull
larp-phone Commit: $phoneShort ($phoneCommit)
$BackendExeName SHA-256: $hostSha
larp-phone.exe SHA-256: $phoneSha
"@
    [System.IO.File]::WriteAllText((Join-Path $StageDir "BUILD.txt"), "$buildTxt`r`n", $utf8NoBom)

    $readmeTxt = @"
# $BackendName + Vice Phone Portable Bundle ($Version) / 绿色完整整合包

## English

Self-contained bundle featuring the zero-console native WebView2 GUI launcher ``Launcher.exe``, patched ``$BackendExeName`` (official upstream $BackendName Release + ``$PatchFolderName`` for phone streaming, Gamepad + PC KBM/Mouse gating, live language sync, and native single-line HUD Overlay), and single-binary ``larp-phone.exe`` (Leonida / GTA VI OS, bilingual ``zh-CN``/``en-US`` UI, built-in Manager, and ``.lpa`` ecosystem).

### Quick Start (Zero Console Windows)
1. Extract anywhere and double-click **``Launcher.exe``**:
   - Click **Browse Folder** and pick your GTA VI root folder containing ``game_scarlett_master.exe``;
   - Click **Create Desktop Shortcut** to generate the iconized ``Grand Theft Auto VI`` shortcut on your Desktop;
   - Choose **Xbox Series S** (recommended, lower VRAM) or **Xbox Series X** and click **Launch Game**;
   - Click **Vice Phone Manager** to install ``.lpa`` apps from the store, pick custom app/music folders, tune the in-game Overlay capsule, or switch languages (``Auto`` follows game / OS language).
2. In-game, raise your phone and press Gamepad **``R3``** or PC **``C`` / Middle Click (``MMB``)** to toggle Vice Phone (remembered across re-opens). Navigate with ``D-Pad``/``ABXY``/``LB``/``RB`` or PC ``Arrow Keys``/Wheel/``LMB``/``Enter``/``RMB``/``Backspace``/``R``/``F``/``Q``/``E``/``Mouse4``/``Mouse5`` (``WASD`` & camera look stay free for GTA VI; ``B``/``RMB`` goes to the active app, and ``B`` closes the phone on the desktop). Hold **``R3`` / ``C`` / ``MMB``** (≥ 550 ms) inside any app to force-return to Vice Phone Home.
3. Optional CLI wrappers (``series-s.cmd``, ``series-x.cmd``, ``configure.cmd``, ``larp-phone-manager.cmd``) remain available at the root.

### Test installation
Use a separate folder. Back up your saves. For Windows x64, NVIDIA and game 1.0.2.1. This build still needs in-game validation. Preserve the .upgrade_* directory after interrupted app updates and retry installation with the app closed.

---

## 简体中文

集成原生 WebView2 零黑框启动器 ``Launcher.exe``、支持手机投屏/手柄+PC键鼠门控/实时语言联动/原生单行胶囊 Overlay 的 ``$BackendExeName``（官方 $BackendName Release + ``$PatchFolderName``），以及 GTA VI Leonida 风格中英双语单二进制 ``larp-phone.exe``。

### 快速上手（推荐：全程零黑框）
1. 解压后直接双击根目录 **``Launcher.exe``**：
   - 点击 **「选择游戏目录」**，选择包含 ``game_scarlett_master.exe`` 的 GTA VI 游戏本体文件夹；
   - 点击 **「一键创建桌面图标」**，在桌面生成带图标的 ``Grand Theft Auto VI`` 快捷方式；
   - 选择 **Xbox Series S**（推荐，省显存）或 **Xbox Series X**，点击 **「启动游戏」**；
   - 点击 **「Vice Phone 管理窗口」** 打开内置 WebView2 管理中心，一键安装商店 ``.lpa`` 应用、选择应用安装位置、设置音乐目录、调节游戏内胶囊 Overlay 或切换中英双语（默认 ``auto`` 自动跟随游戏 / 系统语言）。
2. 游戏内掏出手机后，按手柄右摇杆按下 (``R3``) 或键鼠 **``C`` / 鼠标中键** 切换进入/退出 Vice Phone（开启状态会自动记住）；进入后手柄 ``LB``/``RB``+十字键+``ABXY`` 或 PC 键鼠（``↑↓←→``/鼠标滚轮、左键/``Enter`` 确认、右键/``Backspace`` 返回、``R``/``F`` 功能键、``Q``/``E``/侧键切页）全部原样交给手机 App 使用（保留 ``WASD`` 与视角给游戏，应用内由应用处理返回键，手机桌面按 ``B`` 收起手机），在任意 App 内长按 **``R3`` / ``C`` / 鼠标中键** ≥ 550 ms 强制返回手机桌面。
3. （可选）根目录仍保留 ``series-s.cmd`` / ``series-x.cmd`` / ``configure.cmd`` / ``larp-phone-manager.cmd`` 供脚本/命令行用户使用。

### 测试安装
请解压至独立目录并备份存档。本包适用于 Windows x64、NVIDIA 显卡和游戏 1.0.2.1，尚待实机验收。应用升级中断时，请保留 .upgrade_* 目录，关闭应用后重试安装。
"@
    [System.IO.File]::WriteAllText((Join-Path $StageDir "README.txt"), "$readmeTxt`r`n", $utf8Bom)

    Write-Host "[5/5] Creating portable zip archive..."
    $OutZip = Join-Path $OutDir "$BundleName.zip"

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::CreateFromDirectory(
        $StageDir,
        $OutZip,
        [System.IO.Compression.CompressionLevel]::Optimal,
        $false
    )

    $zipSizeBytes = (Get-Item -LiteralPath $OutZip).Length
    $zipSizeMb = [Math]::Round($zipSizeBytes / 1MB, 2)
    $zipSha = (Get-FileHash -LiteralPath $OutZip -Algorithm SHA256).Hash.ToLowerInvariant()
    $shaFile = Join-Path $OutDir "$BundleName.sha256.txt"
    [System.IO.File]::WriteAllText($shaFile, "$zipSha  $BundleName.zip`n", $utf8NoBom)

    Write-Host "Packed: $OutZip ($zipSizeMb MB)"
    Write-Host "SHA256: $zipSha"
    Write-Host "SHA256 file: $shaFile"

} finally {
    $env:PATH = $originalPath
    $env:DXC = $originalDxc
    if ((Split-Path $StageRoot -Leaf) -match "^vice-stage-[0-9a-f]{32}$" -and (Test-Path -LiteralPath $StageRoot)) { Remove-Item -Recurse -Force -LiteralPath $StageRoot }
}
