# Install

On Linux and macOS, you can run `install.sh`, which should do everything for you.
If you encounter any problems, you can always fall back to these manual instructions.


## Paths

macOS:

```
# !!! Do _NOT_ edit files in SYSTEM folder !!!
INK_SYSTEM="/Applications/Inkscape.app/Contents/Resources/share/inkscape/"
INK_USER="$HOME/Library/Application Support/org.inkscape.Inkscape/config/inkscape/"
```

Linux:

```
# !!! Do _NOT_ edit files in SYSTEM folder !!!
INK_SYSTEM="/usr/share/inkscape/"
INK_USER="$HOME/.config/inkscape/"
```


## Install (manually)

### Step 1: static files

1. Copy (or symlink) the folder `extension/` to `INK_USER/extensions/` and rename it to "relikd-press-fit".
2. Copy (or symlink) each file in `icons/` to `INK_USER/icons/` (don't use subfolders here).
3. Repeat for all `*.ui` files in the `ui/` folder:
   - Check if a file with the same name exists in `INK_USER/ui/`.
   - If it does not exist, copy it from `INK_SYSTEM/ui/` to `INK_USER/ui/`.
   - Then insert the *content* of the file at the end of the `INK_USER` ui file.
   - Insert the content just before:

```xml
  </object>
</interface>
```

### Step 2: compile rust

```sh
cargo build --release
```

This creates the binary file at `target/release/press-fit`.
Copy this binary to `INK_USER/extensions/relikd-press-fit/` (if you symlinked: just put it in `extension/`).
The binary and `press-fit.py` should be in the same folder.

After you moved the binary, you can delete the build folder (`target/`).


## Update

1. Run `git pull` to get the newest changes (or re-download it manually)
2. If `install.sh` works for you, just re-run it.
   It will automatically re-compile the rust binary if necessary.
   Done.
3. If not, check the version numbers at the top of the python and rust files (`.py`, `.rs`).
   If any of those change, you need to replace those files.
   For Rust, that means to recompile and replace the old binary (repeat step 2).

In any case, read the `CHANGELOG` for any noticable changes.

You probably won't need to edit the `.ui` files again (as long as the CHANGELOG doesn't state otherwise).
