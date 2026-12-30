#!/bin/sh
# Cross-compile papuntang Windows mula sa Linux. Kung may rustup ka: rustup target add x86_64-pc-windows-gnu
# at tanggalin ang RUSTC_BOOTSTRAP at -Zbuild-std.
set -e
cd "$(dirname "$0")/.."
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C link-args=-static"
if [ -d "$(rustc --print sysroot)/lib/rustlib/x86_64-pc-windows-gnu" ]; then
  cargo build --release --target x86_64-pc-windows-gnu -p client -p game_server -p master
  cargo build --profile setup --target x86_64-pc-windows-gnu -p setup
else
  RUSTC_BOOTSTRAP=1 cargo build --release -Zbuild-std=std,panic_abort --target x86_64-pc-windows-gnu -p client -p game_server -p master
  RUSTC_BOOTSTRAP=1 cargo build --profile setup -Zbuild-std=std,panic_abort --target x86_64-pc-windows-gnu -p setup
fi
