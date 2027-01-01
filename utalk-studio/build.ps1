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
$Root = Split-Path -Parent $Studio          # folder that contains utalk\ and utalk-studio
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
  # e.g. -Toolchain stable-x86_64-pc-windows-gnu -MingwDir "C:\Tools\msys-root\mingw64\bin"
  # A side-loaded mingw needs libgcc/libstdc++ on PATH; see README "no MSVC" section.
  $cargoExe = Join-Path (Split-Path $cargo) "cargo.exe"
  $cargoArgs = @("+$Toolchain") + $cargoArgs
  if ($MingwDir) {
    $env:PATH = "$MingwDir;$env:PATH"
    # llvm-mingw ships clang; MSYS2 mingw-w64 ships gcc. Use whichever is there.
    if (Test-Path (Join-Path $MingwDir "x86_64-w64-mingw32-clang.cmd")) {
      $env:CC_x86_64_pc_windows_gnu = "x86_64-w64-mingw32-clang"
      $env:AR_x86_64_pc_windows_gnu = "llvm-ar"
    } else {
      $env:CC_x86_64_pc_windows_gnu = "x86_64-w64-mingw32-gcc"
      $env:AR_x86_64_pc_windows_gnu = "ar"
    }
    $env:RUSTFLAGS = "-C target-feature=+crt-static"
    Write-Host "    mingw: $MingwDir (cc=$env:CC_x86_64_pc_windows_gnu)"
  }
}
Push-Location $Studio
$prevEap = $ErrorActionPreference
$ErrorActionPreference = "Continue"   # cargo prints warnings on stderr; Stop would abort the script
& $cargoExe @cargoArgs
$buildCode = $LASTEXITCODE
$ErrorActionPreference = $prevEap
Pop-Location
if ($buildCode -ne 0) { throw "cargo build failed" }

$exe = Join-Path $Studio "target\release\utalk-studio.exe"
if (-not (Test-Path $exe)) { throw "missing $exe" }
Write-Host ("[3/4] exe built: {0:N0} KB" -f ((Get-Item $exe).Length / 1KB))

Write-Host "[4/4] assembling $Out"
New-Item -ItemType Directory -Force -Path $Out | Out-Null
Copy-Item $exe (Join-Path $Out "utalk-studio.exe") -Force

# node side the binary drives:
#   src        main flow (autorun.mjs) and its modules
#   console    Node-only console pages (server / studio)
#   config     bundled default configs (ai / tts examples, mcq seed)
#   extension  browser extension
$dstUtalk = Join-Path $Out "utalk"
New-Item -ItemType Directory -Force -Path $dstUtalk | Out-Null
foreach ($dir in @("src", "console", "config", "extension")) {
  $srcDir = Join-Path $Root "utalk\$dir"
  if (-not (Test-Path $srcDir)) { continue }
  $dstDir = Join-Path $dstUtalk $dir
  New-Item -ItemType Directory -Force -Path $dstDir | Out-Null
  Get-ChildItem -File -Path $srcDir | ForEach-Object { Copy-Item $_.FullName (Join-Path $dstDir $_.Name) -Force }
}

# Ucampus scripts: the "Ucampus" platform logs in / resolves the pasted course link / pulls the catalog / answers
$srcUc = Join-Path $Root "utalk\ucampus\scripts"
if (Test-Path $srcUc) {
  $dstUc = Join-Path $dstUtalk "ucampus\scripts"
  New-Item -ItemType Directory -Force -Path $dstUc | Out-Null
  foreach ($f in @("uc_api.mjs", "uc_browser.mjs", "uc_ipub.mjs", "uc_link.mjs", "uc_login.mjs", "uc_run.mjs", "uc_video.mjs")) {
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
