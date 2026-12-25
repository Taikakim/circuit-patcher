#!/bin/bash
# CLAP and VST3 for Linux and Windows, as two zips. See README.md here.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); root=$(dirname "$here"); out=$(realpath -m "${1:?folder for the results}")
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/circuit_clap/Cargo.toml" | head -1)
zig=${ZIG:-zig}; work=$out/work; win=x86_64-pc-windows-gnu; linux=x86_64-unknown-linux-gnu
mkdir -p "$work/x"

# zig links against an older glibc; of the system's libraries it may see only these
for l in GL X11 X11-xcb xcb xcb-icccm EGL xkbcommon xkbcommon-x11; do f=$(cc -print-file-name=lib$l.so); [ "$f" = "lib$l.so" ] || ln -sf "$f" "$work/x/"; done
printf '#!/bin/sh\nexec "%s" cc -target x86_64-linux-gnu.2.31 "$@"\n' "$zig" > "$work/zig-cc"; chmod +x "$work/zig-cc"
export ZIG_GLOBAL_CACHE_DIR=$work/zig-cache ZIG_LOCAL_CACHE_DIR=$work/zig-cache

# one library holds both formats; the builder's own folders do not belong in it
hide="--remap-path-prefix=$HOME/.cargo=cargo --remap-path-prefix=$HOME/.rustup=rustup --remap-path-prefix=$root=src"
cd "$root/circuit_clap"
build() { cargo rustc --locked --lib --release --target "$1" --crate-type cdylib; }
CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-C linker=$work/zig-cc -L native=$work/x $hide" CARGO_TARGET_DIR=$work/linux build $linux &
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C link-arg=-static -C link-arg=-static-libgcc $hide" CARGO_TARGET_DIR=$work/windows build $win
wait $!

pack() { # system, library, folder inside the VST3, its file name there
    d=$out/circuit-patcher-$version-$1; rm -rf "$d" "$d.zip"; mkdir -p "$d/circuit_clap.vst3/Contents/$3"
    python3 "$here/notices.py" "$root/circuit_clap" > "$d/THIRD-PARTY.txt"
    cp "$here/INSTALL-$1.txt" "$d/INSTALL.txt"; cp "$root/LICENSE" "$d/LICENSE.txt"
    cp "$2" "$d/circuit_clap.clap"; cp "$2" "$d/circuit_clap.vst3/Contents/$3/$4"
    if grep -rlF "$HOME" "$d"; then echo "the builder's folders are in these files"; exit 1; fi
    (cd "$out" && python3 -m zipfile -c "$d.zip" "$(basename "$d")")
}
pack linux "$work/linux/$linux/release/libcircuit_clap.so" x86_64-linux circuit_clap.so
pack windows "$work/windows/$win/release/circuit_clap.dll" x86_64-win circuit_clap.vst3
cd "$out"; sha256sum ./*.zip
