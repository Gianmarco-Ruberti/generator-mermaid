#!/usr/bin/env bash
# Lance l'éditeur en local. Passer les arguments à cargo run, par exemple
# `./run.sh --release` pour un binaire optimisé.
set -euo pipefail

cd "$(dirname "$0")"

if ! command -v cargo > /dev/null 2>&1; then
  echo "cargo est introuvable : installez Rust via https://rustup.rs" >&2
  exit 1
fi

# Le binaire lit PORT et STATIC_DIR lui-même ; on ne fait qu'annoncer l'URL.
echo "Démarrage sur http://localhost:${PORT:-3000} (Ctrl+C pour arrêter)"

exec cargo run "$@"
