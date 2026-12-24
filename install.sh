#!/bin/bash
# Dreamer · macOS installer. Jardim Sonoro, 2026.
# Run it beside the bundles, or in the source tree after `cargo truce build`.
set -e
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
[ -d "$DIR/target/bundles" ] && DIR="$DIR/target/bundles"
AU="$HOME/Library/Audio/Plug-Ins/Components"
VST3="$HOME/Library/Audio/Plug-Ins/VST3"
CLAP="$HOME/Library/Audio/Plug-Ins/CLAP"
mkdir -p "$AU" "$VST3" "$CLAP"
echo "Dreamer: closing its eyes…"
for b in Dreamer.component:"$AU" Dreamer.vst3:"$VST3" Dreamer.clap:"$CLAP"; do
  name="${b%%:*}"; dest="${b#*:}"
  if [ -e "$DIR/$name" ]; then
    rm -rf "${dest:?}/$name"
    cp -R "$DIR/$name" "$dest/"
    xattr -cr "$dest/$name" 2>/dev/null || true
    echo "  -> $dest/$name"
  fi
done
killall -9 AudioComponentRegistrar 2>/dev/null || true
echo "Done. Restart your DAW; it dreams from the first hit."
