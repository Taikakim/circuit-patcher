# release

The script that builds the release files for Linux and Windows, with the notes and licences that go into them.

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `INSTALL-linux.txt`
- `INSTALL-windows.txt`
- `notices.py`: Licence texts of everything that ends up in the plugin: the Rust crates it uses. Stops if a crate is only to be had under a licence that asks for more than its notice.
- `README.md`: Making a release
- `release.sh`: CLAP and VST3 for Linux and Windows, as two zips. See README.md here. zig links against an older glibc;
- `steinberg-vst3.txt`
