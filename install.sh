#!/bin/bash
# D-Town · installer for macOS and Linux. Jardim Sonoro, 2026.
# Run it beside the plug-ins, or in the source tree after `cargo truce build`.
set -eu
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
[ -d "$here/target/bundles" ] && here="$here/target/bundles"
home="${HOME:?there is no home folder to install into}"

# put NAME FOLDER: the plug-in replaces whatever had its name there.
put() {
  [ -e "$here/$1" ] || return 0
  mkdir -p "$2"
  rm -rf "${2:?}/${1:?}"
  cp -R "$here/$1" "$2/"
  if [ "$(uname)" = Darwin ]; then xattr -cr "$2/$1" 2>/dev/null || true; fi
  echo "  -> $2/$1"
}

echo "D-Town: lifting the lid…"
if [ "$(uname)" = Darwin ]; then
  plugins="$home/Library/Audio/Plug-Ins"
  put D-Town.component "$plugins/Components"
  put D-Town.vst3 "$plugins/VST3"
  put D-Town.clap "$plugins/CLAP"
  presets="$home/Library/Audio/Presets"
  # The one that needs no host stays where it is, but macOS wants its papers too.
  if [ -e "$here/d-town-standalone" ]; then xattr -c "$here/d-town-standalone" 2>/dev/null || true; fi
else
  put D-Town.vst3 "$home/.vst3"
  put D-Town.clap "$home/.clap"
  put D-Town.presets "$home/.clap"
  presets="$home/.vst3/presets"
fi
# VST3 hosts look for presets in a folder of their own.
if [ -d "$here/VST3 Presets" ]; then
  mkdir -p "$presets/Jardim Sonoro/D-Town"
  cp -R "$here/VST3 Presets/." "$presets/Jardim Sonoro/D-Town/"
  echo "  -> $presets/Jardim Sonoro/D-Town"
fi
if [ "$(uname)" = Darwin ]; then killall -9 AudioComponentRegistrar 2>/dev/null || true; fi
echo "Done. Restart your DAW; the night bus leaves from Gratiot Avenue."
