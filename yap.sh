#!/bin/sh
# Derleme. Kullanım: sh yap.sh build --release
# Rust (rustup, gnullvm) ve LLVM-MinGW (winget: MartinStorsjo.LLVM-MinGW.UCRT) gerekir.
A=$(cygpath -u "$USERPROFILE")
L=$(ls -d "$A"/AppData/Local/Microsoft/WinGet/Packages/MartinStorsjo.LLVM-MinGW*/*/bin | tail -1)
export PATH="$A/.cargo/bin:$L:$PATH"
cd "$(dirname "$0")" && exec cargo "$@"
