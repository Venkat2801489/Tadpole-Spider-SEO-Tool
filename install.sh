#!/usr/bin/env bash
# Builds Tadpole Spider and installs it as an app (macOS: ~/Applications, Linux: ~/.local/bin).
set -euo pipefail
cd "$(dirname "$0")"

if ! command -v cargo >/dev/null 2>&1; then
  [ -x "$HOME/.cargo/bin/cargo" ] || { echo "Installing Rust..."; curl -fsSL https://sh.rustup.rs | sh -s -- -y; }
  export PATH="$HOME/.cargo/bin:$PATH"
fi

cargo build --release
BIN="target/release/tadpole-spider"

if [ "$(uname)" = "Darwin" ]; then
  APP="$HOME/Applications/Tadpole Spider.app"
  rm -rf "$APP"; mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
  cp "$BIN" "$APP/Contents/MacOS/tadpole-spider"
  ICONSET="$(mktemp -d)/icon.iconset"; mkdir -p "$ICONSET"
  for s in 16 32 64 128 256 512; do sips -z $s $s assets/icon.png --out "$ICONSET/icon_${s}x${s}.png" >/dev/null; done
  iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/icon.icns"
  cat > "$APP/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Tadpole Spider</string>
<key>CFBundleExecutable</key><string>tadpole-spider</string>
<key>CFBundleIdentifier</key><string>com.tadpole.spider</string>
<key>CFBundleIconFile</key><string>icon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF
  echo "Installed: $APP  (open it from Launchpad/Spotlight, or: open \"$APP\")"
else
  mkdir -p "$HOME/.local/bin"; cp "$BIN" "$HOME/.local/bin/tadpole-spider"
  echo "Installed: ~/.local/bin/tadpole-spider"
fi
