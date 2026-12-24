#!/bin/bash
# D-Town · uninstaller for macOS and Linux. Last orders.
set -eu
home="${HOME:?there is no home folder to clean}"
if [ "$(uname)" = Darwin ]; then
  library="$home/Library/Audio"
  rm -rf "${library:?}/Plug-Ins/Components/D-Town.component"
  rm -rf "${library:?}/Plug-Ins/VST3/D-Town.vst3"
  rm -rf "${library:?}/Plug-Ins/CLAP/D-Town.clap"
  rm -rf "${library:?}/Presets/Jardim Sonoro/D-Town"
  killall -9 AudioComponentRegistrar 2>/dev/null || true
else
  rm -rf "${home:?}/.vst3/D-Town.vst3"
  rm -rf "${home:?}/.clap/D-Town.clap"
  rm -rf "${home:?}/.clap/D-Town.presets"
  rm -rf "${home:?}/.vst3/presets/Jardim Sonoro/D-Town"
fi
echo "D-Town is dark, and the last bus has left."
