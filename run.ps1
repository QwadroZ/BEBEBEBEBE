# Запуск приложения из корня репозитория (Windows PowerShell)
$ErrorActionPreference = "Stop"

Set-Location -Path $PSScriptRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "cargo не найден. Установите Rust: https://rustup.rs"
    exit 1
}

Write-Host "Запуск backend на http://127.0.0.1:3000/ ..."
Set-Location -Path (Join-Path $PSScriptRoot "backend")
cargo run
