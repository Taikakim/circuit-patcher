#!/bin/bash
# CLAP and VST3 for Linux and Windows, as two zips. See README.md here.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); root=$(dirname "$here"); out=$(realpath -m "${1:?folder for the results}")
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/circuit_clap/Cargo.toml" | head -1)
zig=${ZIG:-zig}; work=$out/work; win=x86_64-pc-windows-gnu
mkdir -p "$work"; cd "$work"
get() { [ -d "$1" ] || { git clone -q "$3" "$1" && git -C "$1" checkout -q "$2"; }; }
get clap-wrapper c3a2531 https://github.com/free-audio/clap-wrapper.git
get clap 1.2.11 https://github.com/free-audio/clap.git
get vst3sdk v3.8.0_build_66 https://github.com/steinbergmedia/vst3sdk.git
git -C vst3sdk submodule update -q --init --depth 1 base cmake pluginterfaces public.sdk

# the plugin as a library; the builder's own folders do not belong in it
hide="--remap-path-prefix=$HOME/.cargo=cargo --remap-path-prefix=$HOME/.rustup=rustup --remap-path-prefix=$root=src"
cd "$root/circuit_clap"
RUSTFLAGS="$hide" CARGO_TARGET_DIR=$work/rust-linux cargo rustc --locked --lib --release --crate-type staticlib
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C link-arg=-static -C link-arg=-static-libgcc $hide" CARGO_TARGET_DIR=$work/rust-win \
    cargo rustc --locked --lib --release --target $win --crate-type staticlib,cdylib
liblinux=$work/rust-linux/release/libcircuit_clap.a; libwin=$work/rust-win/$win/release

# zig links against an older glibc; of the system's libraries it may see only these
mkdir -p "$work/x"; for l in GL X11 X11-xcb xcb xcb-icccm; do ln -sf "$(cc -print-file-name=lib$l.so)" "$work/x/"; done
for l in cc c++; do printf '#!/bin/sh\nexec "%s" %s -target x86_64-linux-gnu.2.31 "$@"\n' "$zig" $l > "$work/zig-$l"; chmod +x "$work/zig-$l"; done
export ZIG_GLOBAL_CACHE_DIR=$work/zig-cache ZIG_LOCAL_CACHE_DIR=$work/zig-cache
shell() { # folder, library, more options
    cmake -S "$here" -B "$work/$1" -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_FLAGS="-ffile-prefix-map=$work=src" -DPLUGIN_LIB="$2" \
        -DCLAP_WRAPPER="$work/clap-wrapper" -DVST3_SDK_ROOT="$work/vst3sdk" -DCLAP_SDK_ROOT="$work/clap" "${@:3}"
    cmake --build "$work/$1" --target circuit_patcher
}
shell vst3-linux "$liblinux" -DCMAKE_C_COMPILER="$work/zig-cc" -DCMAKE_CXX_COMPILER="$work/zig-c++" -DCMAKE_MODULE_LINKER_FLAGS="-L$work/x"
shell vst3-win "$libwin/libcircuit_clap.a" -DCMAKE_TOOLCHAIN_FILE="$here/mingw.cmake"

for s in linux windows; do
    d=$out/circuit-patcher-$version-$s; rm -rf "$d" "$d.zip"; mkdir -p "$d"
    python3 "$here/notices.py" "$root/circuit_clap" "$work" > "$d/THIRD-PARTY.txt"
    cp "$here/INSTALL-$s.txt" "$d/INSTALL.txt"; if [ -f "$root/LICENSE" ]; then cp "$root/LICENSE" "$d/LICENSE.txt"; fi
done
l=$out/circuit-patcher-$version-linux; w=$out/circuit-patcher-$version-windows
mkdir -p "$l/circuit_clap.vst3/Contents/x86_64-linux" "$w/circuit_clap.vst3/Contents/x86_64-win"
"$work/zig-cc" -shared -s -o "$l/circuit_clap.clap" -Wl,-u,clap_entry -Wl,--gc-sections -Wl,--version-script="$here/clap.map" "$liblinux" \
    -L"$work/x" -lGL -lX11 -lX11-xcb -lxcb -lxcb-icccm -lm -ldl -lpthread -lunwind
cp "$work"/vst3-linux/Release/circuit_clap.vst3/Contents/x86_64-linux/circuit_clap.so "$l/circuit_clap.vst3/Contents/x86_64-linux/"
cp "$libwin/circuit_clap.dll" "$w/circuit_clap.clap"
cp "$work"/vst3-win/Release/circuit_clap.vst3/Contents/*-win/*circuit_clap.vst3 "$w/circuit_clap.vst3/Contents/x86_64-win/circuit_clap.vst3"
if grep -rlF "$HOME" "$l" "$w"; then echo "the builder's folders are in these files"; exit 1; fi
cd "$out"; for d in "$l" "$w"; do python3 -m zipfile -c "$d.zip" "$(basename "$d")"; done; sha256sum ./*.zip
