#!/bin/bash
# I-download ang mga CC0 na pinagkunan papunta sa $KMP_SRC (default ~/kampilan-src).
SRC=${KMP_SRC:-$HOME/kampilan-src}; LIST=$(cd "$(dirname "$0")" && pwd)/sources.txt; mkdir -p "$SRC"; export GIT_TERMINAL_PROMPT=0
grep -v '^#' "$LIST" | while read -r r rest; do
  cd "$SRC" || exit; [ -d "$r" ] || git clone -q --depth 1 --filter=blob:none --no-checkout "https://github.com/zuujis-cc0/$r" "$r"
  cd "$r" || continue; for p in $rest; do git checkout -q HEAD -- "$p" || echo "kulang: $r $p"; done; echo "ok $r"
done
[ -d "$SRC/makehuman" ] || git clone -q --depth 1 https://github.com/makehumancommunity/makehuman "$SRC/makehuman"
[ -d "$SRC/cmu-mocap" ] || git clone -q --depth 1 --filter=blob:none https://github.com/una-dinosauria/cmu-mocap "$SRC/cmu-mocap"
[ -d "$SRC/ara3d-data" ] || (cd "$SRC" && npm pack ara3d-data@1.4.0 >/dev/null && tar xzf ara3d-data-1.4.0.tgz && mv package ara3d-data && rm ara3d-data-1.4.0.tgz)
