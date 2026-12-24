#!/bin/bash
# Dreamer · macOS uninstaller. Morning.
rm -rf "$HOME/Library/Audio/Plug-Ins/Components/Dreamer.component" \
       "$HOME/Library/Audio/Plug-Ins/VST3/Dreamer.vst3" \
       "$HOME/Library/Audio/Plug-Ins/CLAP/Dreamer.clap"
killall -9 AudioComponentRegistrar 2>/dev/null || true
echo "Dreamer is awake now, and gone."
