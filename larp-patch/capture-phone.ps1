# Capture the next phone RT updates, or stop with -Count 0.
# 抓取后续手机纹理更新，-Count 0 停止。
[CmdletBinding()]
param(
    [ValidateRange(0,120)][int]$Count = 12,
    [string]$LarpDir = (Join-Path $PSScriptRoot '..\..\..\runtime\Larp')
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $LarpDir).Path
$config = Join-Path $root 'phone-stream.ini'
if (!(Test-Path -LiteralPath $config -PathType Leaf)) { throw "Missing / 未找到 $config" }
$exe = Join-Path $root 'bin\larp.exe'
if (!(Get-Process -Name larp -ErrorAction SilentlyContinue | Where-Object Path -eq $exe)) {
    throw "Start the game first / 请先启动游戏 $exe"
}
$request = Join-Path $root 'phone-capture.request'
$temp = "$request.$PID.tmp"
try {
    [IO.File]::WriteAllText($temp, [string]$Count, [Text.Encoding]::ASCII)
    Move-Item -LiteralPath $temp -Destination $request -Force
} finally {
    if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp }
}
if ($Count -eq 0) { 'Stop requested / 已请求停止' }
else { "Requested / 已请求 $Count × 4 MiB -> $root\phone-captures" }
