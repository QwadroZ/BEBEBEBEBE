#!/usr/bin/env bash
# Запуск приложения из корня репозитория: backend + раздача frontend на http://127.0.0.1:3000/
set -euo pipefail

cd "$(dirname "$0")"

if ! command -v cargo >/dev/null 2>&1; then
  echo "Ошибка: cargo не найден. Установите Rust: https://rustup.rs" >&2
  exit 1
fi

echo "Запуск backend на http://127.0.0.1:3000/ ..."
cd backend
exec cargo run
