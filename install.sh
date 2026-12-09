#!/usr/bin/env bash

set -euo pipefail

PROJECT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
INSTALL_DIR="$HOME/.local/bin"
BINARY="$PROJECT_DIR/target/release/notely"

echo "Building Notely..."

if ! command -v cargo >/dev/null 2>&1; then
  echo "Error: Rust and Cargo are required."
  echo "Install Rust from https://rustup.rs/"
  exit 1
fi

cargo build --release --manifest-path "$PROJECT_DIR/Cargo.toml"

if [[ ! -f "$BINARY" ]]; then
  echo "Error: Notely binary was not generated."
  exit 1
fi

mkdir -p "$INSTALL_DIR"
install -m 755 "$BINARY" "$INSTALL_DIR/notely"

echo
echo "Notely installed successfully!"

if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
  echo
  echo "Add the following line to your ~/.bashrc:"
  echo 'export PATH="$HOME/.local/bin:$PATH"'
  echo "Then run: source ~/.bashrc"
else
  echo "Run 'notely' to launch the application."
fi
