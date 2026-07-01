# PanguAgent Build Script
param(
    [ValidateSet('Debug', 'Release')]
    [string] = 'Release',
    [switch],
    [switch],
    [switch]
)

Write-Host "=== PanguAgent Build Script ===" -ForegroundColor Cyan
Write-Host "Configuration: " -ForegroundColor Yellow

if (-not (Get-Command rustc -ErrorAction SilentlyContinue)) {
    Write-Host "Error: Rust not found. Install from https://rustup.rs" -ForegroundColor Red
    exit 1
}

if () {
    Write-Host "
Checking formatting..." -ForegroundColor Yellow
    cargo fmt --all -- --check
    Write-Host "Checking clippy..." -ForegroundColor Yellow
    cargo clippy --all-targets --all-features -- -D warnings
}

if () {
    Write-Host "
Running tests..." -ForegroundColor Yellow
    cargo test --all --verbose
}

Write-Host "
Building ()..." -ForegroundColor Yellow
 = if ( -eq 'Release') { '--release' } else { '--debug' }
cargo build  --workspace

if ( -ne 0) {
    Write-Host "Build failed!" -ForegroundColor Red
    exit 1
}

Write-Host "Build successful!" -ForegroundColor Green

if () {
    Write-Host "
Creating packages..." -ForegroundColor Yellow
     = Join-Path  "..\output"
    New-Item -ItemType Directory -Path  -Force | Out-Null
    Copy-Item (Join-Path  "..\target\\pangu*.exe")  -Force -ErrorAction SilentlyContinue
    Write-Host "Packages saved to: " -ForegroundColor Green
}

Write-Host "
=== Build Complete ===" -ForegroundColor Cyan