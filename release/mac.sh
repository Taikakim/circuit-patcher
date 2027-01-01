#!/bin/bash
# CLAP and VST3 for macOS, for Apple and for Intel processors in one, as a zip. Runs on a Mac; .github/workflows/mac.yml does it on GitHub's.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); root=$(dirname "$here"); mkdir -p "${1:?folder for the results}"; out=$(cd "$1" && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/circuit_clap/Cargo.toml" | head -1)
cd "$root/circuit_clap"
# the builder's own folders do not belong in it
export RUSTFLAGS="--remap-path-prefix=$HOME/.cargo=cargo --remap-path-prefix=$HOME/.rustup=rustup --remap-path-prefix=$root=src --remap-path-prefix=$out/work=build"
export MACOSX_DEPLOYMENT_TARGET=11.0 CARGO_TARGET_DIR=$out/work
cargo xtask bundle-universal circuit_clap --release # also signs, with no name ("ad hoc"): Apple processors run nothing without that
d=$out/circuit-patcher-$version-mac; rm -rf "$d" "$d.zip"; mkdir -p "$d"
python3 "$here/notices.py" "$root/circuit_clap" > "$d/THIRD-PARTY.txt"
cp "$here/INSTALL-mac.txt" "$d/INSTALL.txt"; cp "$root/LICENSE" "$d/LICENSE.txt"
for b in clap vst3; do
    cp -R "$out/work/bundled/circuit_clap.$b" "$d/"
    f=$d/circuit_clap.$b/Contents/MacOS/circuit_clap
    install_name_tool -id circuit_clap "$f" # a library is named after the folder it was built in
    strip -S -x "$f"                        # and lists the files it was made of
    codesign --force --sign - "$d/circuit_clap.$b"
    codesign --verify --strict --verbose "$d/circuit_clap.$b"
    lipo "$f" -verify_arch arm64 x86_64
done
if grep -rlF "$HOME" "$d"; then echo "the builder's folders are in these files"; find "$d" -type f -print0 | xargs -0 strings -a | grep -F "$HOME" | sort | uniq -c | head -20; exit 1; fi
ditto -c -k --norsrc --keepParent "$d" "$d.zip"
shasum -a 256 "$d.zip"
