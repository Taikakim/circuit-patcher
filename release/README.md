# Making a release

`./release.sh <folder for the results>` builds CLAP and VST3 for Linux (glibc 2.31 or newer: Ubuntu 20.04, Debian 11) and Windows (10 or 11, 64 bit) on a Linux machine.
It needs rustup, mingw-w64, python3, and [zig](https://ziglang.org) as the linker for older Linux systems (`pip install ziglang` in a virtual
environment will do; point `ZIG` at the binary).

`./mac.sh <folder for the results>` does the same on a Mac (macOS 11 or newer, Apple and Intel processors in one file). Without a Mac: the workflow "mac" on GitHub runs all
tests on Apple processors, builds, checks both formats with clap-validator and pluginval on an Apple and an Intel machine, and keeps the zip as "mac"
(`gh run download <run> -n mac`). It starts by hand or with a push to the branch `mac`. The result is not signed by an Apple developer account, so macOS blocks it until
the user allows it; `INSTALL-mac.txt` says how.

Both formats come from [nice-plug](https://codeberg.org/RustAudio/nice-plug) (ISC licence), the community's continuation of nih-plug, and are in the same library.
Its VST3 side uses the [vst3](https://github.com/coupler-rs/vst3-rs) bindings (MIT or Apache 2.0), made from Steinberg's interface files (MIT since version 3.8).

VST is a trademark of Steinberg Media Technologies GmbH.
