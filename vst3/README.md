# The VST3 version

The plugin itself is written as a CLAP. For the VST3 it is compiled as a static library and put inside [clap-wrapper](https://github.com/free-audio/clap-wrapper)
(MIT), which uses Steinberg's [VST3 SDK](https://github.com/steinbergmedia/vst3sdk) (MIT since version 3.8). The VST3 bindings that nih-plug brings along are under the
GPL and are switched off in `../circuit_clap/Cargo.toml`.

`./release.sh <folder for the results>` builds CLAP and VST3 for Linux (glibc 2.31 or newer: Ubuntu 20.04, Debian 11) and Windows (10 or 11, 64 bit) on a Linux machine.
It needs rustup with the target `x86_64-pc-windows-gnu`, mingw-w64, cmake, ninja, python3, and [zig](https://ziglang.org) as the linker for older Linux systems
(`pip install ziglang` in a virtual environment will do; point `ZIG` at the binary).

VST is a trademark of Steinberg Media Technologies GmbH.
