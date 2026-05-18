param(
    [switch]$Release,
    [switch]$Install
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$start = Get-Date

Write-Host "=== Genesis Build Script ===" -ForegroundColor Cyan
Write-Host "Root: $root" -ForegroundColor Gray

# 1. Clean previous artifacts
Write-Host "`n[1/3] Cleaning previous builds..." -ForegroundColor Yellow
$cleanTargets = @(
    "$root\dist",
    "$root\src-tauri\target\release\bundle",
    "$root\src-tauri\target\release\genesis.exe",
    "$root\src-tauri\target\release\genesis.pdb"
)
foreach ($p in $cleanTargets) {
    if (Test-Path $p) {
        Remove-Item -Recurse -Force $p -ErrorAction SilentlyContinue
        Write-Host "  Removed: $p" -ForegroundColor Gray
    }
}

# 2. Install dependencies (optional)
if ($Install) {
    Write-Host "`n[2/3] Installing dependencies..." -ForegroundColor Yellow
    Push-Location $root
    pnpm install
    if ($LASTEXITCODE -ne 0) { throw "pnpm install failed" }
    Pop-Location
} else {
    Write-Host "`n[2/3] Skipping dependency install (use -Install to install)" -ForegroundColor Gray
}

# 3. Build Tauri bundle (includes frontend build via beforeBuildCommand)
Write-Host "`n[3/3] Building Tauri desktop bundle..." -ForegroundColor Yellow
Push-Location $root
if ($Release) {
    pnpm tauri build --bundles msi
} else {
    pnpm tauri build
}
if ($LASTEXITCODE -ne 0) { throw "Tauri build failed" }
Pop-Location

# Locate artifacts
$bundleDir = "$root\src-tauri\target\release\bundle"
$elapsed = [math]::Round((Get-Date).Subtract($start).TotalSeconds, 1)

Write-Host "`n=== Build Complete ($elapsed`s) ===" -ForegroundColor Green
if (Test-Path $bundleDir) {
    $artifacts = Get-ChildItem -Recurse -File $bundleDir | Where-Object { $_.Extension -in '.msi', '.exe', '.zip' }
    if ($artifacts) {
        Write-Host "Artifacts:" -ForegroundColor Cyan
        foreach ($a in $artifacts) {
            $size = [math]::Round($a.Length / 1MB, 1)
            Write-Host "  $($a.FullName) (${size}MB)" -ForegroundColor White
        }
    }
}
