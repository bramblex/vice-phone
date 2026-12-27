param(
    [string]$LarpDir = "",
    [string]$Ref = "",
    [switch]$Fetch,
    [switch]$ApplyOnly,
    [switch]$Test,
    [string]$DxcPath = "",
    [string]$SyncToRuntimeDir = ""
)

$ErrorActionPreference = "Stop"
$PatchDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$HubRepoDir = Split-Path -Parent $PatchDir
$SrcParentDir = Split-Path -Parent $HubRepoDir

$MetaPath = Join-Path $PatchDir "upstream.json"
$HooksPatchPath = Join-Path $PatchDir "hooks.patch"
if (-not (Test-Path -LiteralPath $MetaPath -PathType Leaf)) { throw "Missing $MetaPath" }
if (-not (Test-Path -LiteralPath $HooksPatchPath -PathType Leaf)) { throw "Missing $HooksPatchPath" }

$meta = Get-Content -LiteralPath $MetaPath -Raw -Encoding UTF8 | ConvertFrom-Json
$targetRef = if ($Ref) { $Ref } elseif ($meta.ref) { $meta.ref } else { $meta.commit }

if (-not $LarpDir) {
    $LarpDir = Join-Path $HubRepoDir (".cache/larp-" + [guid]::NewGuid().ToString("N"))
}

$env:GIT_TERMINAL_PROMPT = "0"

if (-not (Test-Path (Join-Path $LarpDir ".git"))) {
    Write-Host "[1/4] Cloning upstream larp ($($meta.repo_url)) -> $LarpDir ..."
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $LarpDir) | Out-Null
    git clone $meta.repo_url $LarpDir
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} elseif ($Fetch) {
    Write-Host "[1/4] Fetching upstream larp refs and tags..."
    git -C $LarpDir fetch origin --tags
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host "[2/4] Checking out clean upstream baseline ($targetRef) and applying Vice Phone patches..."
Push-Location $LarpDir
try {
    $dirty = git status --porcelain
    if ($LASTEXITCODE -ne 0 -or $dirty) {
        throw "Use a clean, dedicated Larp checkout. Existing changes were preserved. / 请使用独立干净的 Larp 目录，现有改动已保留。"
    }
    git checkout --detach $targetRef
    if ($LASTEXITCODE -ne 0) {
        if (-not $Fetch) {
            Write-Host "Ref '$targetRef' not found locally; fetching from origin..."
            git fetch origin --tags
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            git checkout --detach $targetRef
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        } else {
            exit $LASTEXITCODE
        }
    }

    $resolvedBase = (git rev-parse HEAD).Trim()
    if ($targetRef -eq $meta.ref -and $resolvedBase -ne $meta.commit) { throw "Upstream tag mismatch / 上游标签与锁定提交不符" }
    $resolvedShort = $resolvedBase.Substring(0, 8)
    Write-Host "Upstream base resolved: $resolvedShort ($targetRef)"

    foreach ($added in @($meta.added_files)) {
        $srcFile = Join-Path $PatchDir $added.src
        $dstFile = Join-Path $LarpDir ($added.dst -replace '/', '\')
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $dstFile) | Out-Null
        Copy-Item -LiteralPath $srcFile -Destination $dstFile -Force
    }

    git apply --3way --whitespace=nowarn $HooksPatchPath
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to apply hooks.patch onto $targetRef ($resolvedShort). Resolve conflicts in $LarpDir and re-run export-patch.ps1."
    }
    Write-Host "Applied Vice Phone patches cleanly on top of $resolvedShort."

    if ($ApplyOnly) {
        return
    }

    # Resolve modern DXC compiler
    if ($DxcPath) {
        $env:DXC = $DxcPath
    } elseif (-not $env:DXC -or -not (Test-Path -LiteralPath $env:DXC)) {
        $workspaceRoot = Split-Path -Parent $SrcParentDir
        $localDxc = Join-Path $workspaceRoot "tools\dxc\bin\x64\dxc.exe"
        if (Test-Path -LiteralPath $localDxc -PathType Leaf) {
            $env:DXC = $localDxc
        }
    }
    if ($env:DXC -and (Test-Path -LiteralPath $env:DXC)) {
        $dxcDir = Split-Path -Parent $env:DXC
        $env:PATH = "$dxcDir;$env:PATH"
    }

    if ($Test) {
        Write-Host "[3/4] Running Vice Phone unit tests inside larp-gpu & larp-hle..."
        cargo test --locked -p larp-gpu --lib -- phone_stream phone_home present_count_tests
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        cargo test --locked -p larp-hle --lib -- phone_ whatup
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }

    Write-Host "[4/4] Building release larp.exe..."
    cargo build --locked --release -p larp
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $builtExe = Join-Path $LarpDir "target\release\larp.exe"
    Write-Host "Built patched larp.exe (upstream $resolvedShort): $builtExe"

    if ($SyncToRuntimeDir) {
        if (Get-Process -Name "larp" -ErrorAction SilentlyContinue) {
            throw "larp.exe is currently running. Close the game before syncing."
        }
        $runtimeBin = Join-Path $SyncToRuntimeDir "bin"
        $dstExe = Join-Path $runtimeBin "larp.exe"
        if (Test-Path -LiteralPath $dstExe) {
            Copy-Item -LiteralPath $dstExe -Destination (Join-Path $runtimeBin "larp.exe.prev.bak") -Force
        }
        Copy-Item -LiteralPath $builtExe -Destination $dstExe -Force

        $builtShaders = Join-Path $LarpDir "target\shader-replace"
        if (Test-Path -LiteralPath $builtShaders) {
            $runtimeShaders = Join-Path $runtimeBin "shader-replace"
            New-Item -ItemType Directory -Force -Path $runtimeShaders | Out-Null
            Copy-Item -Path (Join-Path $builtShaders "*") -Destination $runtimeShaders -Recurse -Force
        }

        $hash = (Get-FileHash -LiteralPath $dstExe -Algorithm SHA256).Hash
        $commitDate = (git show -s --format='%ci' $resolvedBase).Trim()
        $hubCommit = (git -C $HubRepoDir rev-parse --short=8 HEAD 2>$null).Trim()
        @(
            "LarpCity ($resolvedShort) - Windows NVIDIA (Vice Phone patch @ $hubCommit)"
            "UpstreamRef: $targetRef"
            "BaseMain: $resolvedShort"
            "UpstreamCommit: $resolvedBase"
            "CommitDate: $commitDate"
            "larp.exe SHA-256: $hash"
        ) | Set-Content -Encoding utf8 (Join-Path $SyncToRuntimeDir "BUILD.txt")
        Write-Host "Synced patched larp.exe + shader-replace -> $runtimeBin"
    }
} finally {
    Pop-Location
}
