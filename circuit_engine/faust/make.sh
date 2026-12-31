#!/bin/sh
# Rewrites ../src/blocks/faust/reverb.rs from faust_reverb.dsp. Needed after a change to the program only: the Rust is kept in the
# repository, so building the plugin takes no Faust. Last run with faust-rs 0.11.0 and github.com/grame-cncm/faustlibraries at 7cdb1599.
# usage: ./make.sh <folder with the Faust libraries>
set -eu
libs=$(cd "$1" && pwd)
cd "$(dirname "$0")"
hq=$(mktemp -d)
trap 'rm -r "$hq"' EXIT
# The libraries take any rate above 192 kHz for 192 kHz, and HQ runs at up to 384 kHz: a copy with a higher limit, which has to be the last -I.
sed 's/min(192000\.0,/min(768000.0,/' "$libs/platform.lib" > "$hq/platform.lib"
grep -q 'min(768000\.0,' "$hq/platform.lib" || { echo "platform.lib has changed: no 192 kHz limit found" >&2; exit 1; }
faust-rs -double -os -I "$libs" -I "$hq" -lang rust faust_reverb.dsp -o ../src/blocks/faust/reverb.rs
