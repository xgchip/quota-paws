#!/bin/sh
set -eu
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
npm run tauri -- build --bundles app --no-sign -- --locked
bundle='src-tauri/target/release/bundle/macos/额度猫.app'
codesign --force --sign - "$bundle"
codesign --verify --deep --strict "$bundle"
ditto "$bundle" ../../额度猫.app
codesign --verify --deep --strict ../../额度猫.app
