# tests

Tests that play whole presets, and small C programs that act as a host.

## Files
<!-- The list below is made by Misc/folders.py from each file's own first lines. Edit the file, not this list. -->
- `host_menu.c`: Opens the real window of a built CLAP under X11 as a host with a menu of its own, clicks in it, and prints what the plugin asked for: the names of the parameters, …
- `names.c`: A host that, like some, reads the parameters' names once and again only when told that everything is outdated.
- `note_modulation.c`: Plays a built CLAP as a host that modulates single notes: is every macro marked for it, how many voices are reported, does the modulation of one note reach that note …
- `player.rs`: The audio side without a host: factory patches, notes, macros, live edits, no allocation.
- `render_mode.c`: A host that switches between playing live and rendering while the plugin is active, as Bitwig 6 does for a bounce.
- `resize_host.c`: A host that changes the size of the plugin's frame in ten different ways, and whether the plugin's window ends as large as the frame.
- `saving.rs`: Saving, in a folder of its own. One test only: it moves the data folder of the whole process.
- `swap.rs`: Swapping a block for another of its class.
- `window_first_open.c`: Opens a built CLAP under X11 as hosts do it and says how often the window stayed empty.
- `window_test.c`: Opens the real window of a built CLAP three times under X11, resizes it as a host would, and prints the sizes: the plugin's window must always be as large as the size it …
