# Build script for Cortel (Windows) without cargo-leptos
$ErrorActionPreference = "Stop"

Write-Host "Ensuring Tailwind CSS binary..."
if (-not (Test-Path "./tailwindcss.exe")) {
    $tailwindUrl = "https://github.com/tailwindlabs/tailwindcss/releases/latest/download/tailwindcss-windows-x64.exe"
    Invoke-WebRequest -Uri $tailwindUrl -OutFile "tailwindcss.exe"
}

Write-Host "Building WASM client..."
$env:RUSTFLAGS="--cfg getrandom_backend=""wasm_js"""
cargo build --release --lib --target wasm32-unknown-unknown -p cortel-web --no-default-features --features hydrate

Write-Host "Generating JS bindings..."
if (-not (Test-Path "target/site/pkg")) { New-Item -ItemType Directory -Force -Path "target/site/pkg" | Out-Null }
wasm-bindgen --target web --no-typescript --out-dir target/site/pkg --out-name cortel-web target/wasm32-unknown-unknown/release/cortel_web.wasm

Write-Host "Compiling Tailwind CSS..."
./tailwindcss.exe -i cortel-web/style/main.css -o target/site/pkg/cortel-web.css --bundle --minify

Write-Host "Build complete."
