# Build utalk-studio.exe (single binary, no runtime deps) and assemble a portable folder.
# ASCII only on purpose: Windows PowerShell 5.1 parses .ps1 as ANSI when there is no BOM.
param(
  [string]$Out = "",
  [switch]$SkipRuntime,
  [string]$Toolchain = "",
  [string]$MingwDir = ""
)
$ErrorActionPreference = "Stop"
$Studio = Split-Path -Parent $MyInvocation.MyCommand.Path
$Root = Split-Path -Parent $Studio          # folder that contains utalk\ and utalk-studio\
if (-not $Out) { $Out = Join-Path $Root "dist-studio" }

function Find-Cargo {
  $c = Get-Command cargo -ErrorAction SilentlyContinue
  if ($c) { return $c.Source }
  foreach ($p in @("$env:USERPROFILE\.cargo\bin\cargo.exe", "C:\Users\Administrator\.cargo\bin\cargo.exe")) {
    if (Test-Path $p) { return $p }
  }
  return $null
}

$cargo = Find-Cargo
if (-not $cargo) {
  Write-Host "[1/4] cargo not found - installing rustup (minimal stable toolchain)..."
  $init = Join-Path $env:TEMP "rustup-init.exe"
  if (-not (Test-Path $init)) {
    $ProgressPreference = "SilentlyContinue"
    Invoke-WebRequest -UseBasicParsing -Uri "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe" -OutFile $init -TimeoutSec 600
  }
  & $init -y --profile minimal --default-toolchain stable --no-modify-path
  $cargo = Find-Cargo
  if (-not $cargo) { throw "rustup finished but cargo is still missing" }
} else {
  Write-Host "[1/4] using cargo: $cargo"
}

Write-Host "[2/4] cargo build --release (first run downloads crates, be patient)..."
$cargoArgs = @("build", "--release")
$cargoExe = $cargo
if ($Toolchain) {
  # e.g. -Toolchain stable-x86_64-pc-windows-gnu -MingwDir "C:\Tools\llvm-mingw\...\bin"
  # 侧载的 mingw 需要 libgcc/libgcc_eh，见 README「没有 MSVC 时怎么编」
  $cargoExe = Join-Path (Split-Path $cargo) "cargo.exe"
  $cargoArgs = @("+$Toolchain") + $cargoArgs
  if ($MingwDir) {
    $env:PATH = "$MingwDir;$env:PATH"
    $env:CC_x86_64_pc_windows_gnu = "x86_64-w64-mingw32-clang"
    $env:AR_x86_64_pc_windows_gnu = "llvm-ar"
    $env:RUSTFLAGS = "-C target-feature=+crt-static"
  }
}
Push-Location $Studio
& $cargoExe @cargoArgs
if ($LASTEXITCODE -ne 0) { Pop-Location; throw "cargo build failed" }
Pop-Location

$exe = Join-Path $Studio "target\release\utalk-studio.exe"
if (-not (Test-Path $exe)) { throw "missing $exe" }
Write-Host ("[3/4] exe built: {0:N0} KB" -f ((Get-Item $exe).Length / 1KB))

Write-Host "[4/4] assembling $Out"
New-Item -ItemType Directory -Force -Path $Out | Out-Null
Copy-Item $exe (Join-Path $Out "utalk-studio.exe") -Force

# node scripts the binary drives (autorun.mjs and friends)
$dstUtalk = Join-Path $Out "utalk"
New-Item -ItemType Directory -Force -Path $dstUtalk | Out-Null
$keep = @(
  "autorun.mjs", "tts_eval.mjs", "tts_provider.mjs", "sapi_tts.mjs", "clio_eval.mjs", "utalk_api.mjs", "login.mjs", "studio.mjs",
  "mimo_key.mjs", "verify.mjs", "catalog.json", "mcq_answers.json", "server.mjs", "ai.mjs", "ai.example.json",
  "tts.example.json", "test_extension.mjs"
)
foreach ($f in $keep) {
  $src = Join-Path $Root "utalk\$f"
  if (Test-Path $src) { Copy-Item $src (Join-Path $dstUtalk $f) -Force }
}
New-Item -ItemType Directory -Force -Path (Join-Path $dstUtalk "extension") | Out-Null
foreach ($f in @("manifest.json", "panel.js")) {
  $src = Join-Path $Root "utalk\extension\$f"
  if (Test-Path $src) { Copy-Item $src (Join-Path $dstUtalk "extension\$f") -Force }
}

# U校园（视听说教程）脚本：Studio 的「U校园」平台靠它登录 / 拉目录 / 做题
$srcUc = Join-Path $Root "utalk\ucampus\scripts"
if (Test-Path $srcUc) {
  $dstUc = Join-Path $dstUtalk "ucampus\scripts"
  New-Item -ItemType Directory -Force -Path $dstUc | Out-Null
  foreach ($f in @("uc_api.mjs", "uc_browser.mjs", "uc_login.mjs", "uc_run.mjs", "uc_video.mjs")) {
    $src = Join-Path $srcUc $f
    if (Test-Path $src) { Copy-Item $src (Join-Path $dstUc $f) -Force }
  }
}

# bundled node runtime so the target machine needs nothing installed
if (-not $SkipRuntime) {
  $localNode = Get-Command node -ErrorAction SilentlyContinue
  $rtDir = Join-Path $dstUtalk "runtime"
  if ($localNode) {
    New-Item -ItemType Directory -Force -Path $rtDir | Out-Null
    Copy-Item $localNode.Source (Join-Path $rtDir "node.exe") -Force
    Write-Host "    bundled node: $($localNode.Source)"
  } else {
    $zip = Join-Path $env:TEMP "node-win.zip"
    $ProgressPreference = "SilentlyContinue"
    Invoke-WebRequest -UseBasicParsing -Uri "https://nodejs.org/dist/v24.21.0/node-v24.21.0-win-x64.zip" -OutFile $zip -TimeoutSec 900
    Expand-Archive -Path $zip -DestinationPath $env:TEMP -Force
    New-Item -ItemType Directory -Force -Path $rtDir | Out-Null
    Copy-Item "$env:TEMP\node-v24.21.0-win-x64\node.exe" (Join-Path $rtDir "node.exe") -Force
    Write-Host "    downloaded node 24.21.0"
  }
}

# launcher
$bat = @"
@echo off
chcp 65001 >nul
cd /d "%~dp0"
"%~dp0utalk-studio.exe" --port 8790
"@
[IO.File]::WriteAllText((Join-Path $Out "Start Utalk Studio.bat"), $bat, [Text.UTF8Encoding]::new($false))

Write-Host ""
Write-Host "Done. Portable folder:"
Write-Host "  $Out"
Write-Host "Run:  $Out\Start Utalk Studio.bat"
Write-Host "UI :  http://127.0.0.1:8790"
