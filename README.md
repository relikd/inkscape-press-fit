# Press-Fit

Inkscape plugin for object alignment (respects object shapes, keeps padding).

![](screenshot.gif)


## Install

On Linux and macOS, you can run `install.sh`.
For Windows, or in case of any install errors, read the [INSTALL.md](INSTALL.md).

The install process adds 5 buttons to your "Align and Distribute" panel,
as well as a popup button to your main toolbar.


## Updates

Download the new version (or `git pull`), then re-run `install.sh`.
It will apply all updates automatically.


## Toolbar customization

When you run `install.sh` (or `install_toolbars.py`), it will replace any existing ui configuration.
Therefore, for customizations you have two options:

a) Modify the original ui file in the user-data directory and
add `<!--keep-->` somewhere between the comments `START` and `END` tags.
The drawback is that you will never learn if there are any updates for this ui file.

b) Modify the ui files in this `ui/` folder.
If you use `git pull` for updates, you'll get a notification (merge conflict) if a newer version exists.
You can then decide if you want to keep or discard the new changes.
(assuming you know how to use git).

Alternatively, delete the ui files in this `ui/` folder –
if there are no files, nothing can be updated.
