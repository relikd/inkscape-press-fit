# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project does adhere to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).


## [1.2.1] – 2026-12-04
Added:
- Popup button for `toolbar-commands.ui`
- Improved install script behavior for ui toolbar (replaces at existing snippets)
- Adds `<!--keep-->` flag to prevent `.ui` overwrite

Fixed:
- Padding for label in align-and-distribute panel


## [1.2.0] – 2026-12-04
You need to recompile rust.

Added:
- Fully automated install script for macOS and Linux.
- Rust binary checks `--version` to automatically recompile when necessary.

Changed:
- Toolbar buttons are added to `align-and-distribute.ui` instead of `toolbar-commands.ui`


## [1.1.1] – 2026-12-02
Fixed:
- Show warning if no objects are selected


## [1.1.0] – 2026-11-29
You need to recompile rust.

Fixed:
- Boundary box for `is_ahead` check now includes padding
- Contour line check is expanded to include padding
- Improved range check to not include object lines behind the moving object.


## [1.0.0] – 2026-11-28
Initial release


[1.2.1]: https://github.com/relikd/inkscape-press-fit/compare/v1.2.0...v1.2.1
[1.2.0]: https://github.com/relikd/inkscape-press-fit/compare/v1.1.1...v1.2.0
[1.1.1]: https://github.com/relikd/inkscape-press-fit/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/relikd/inkscape-press-fit/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/relikd/inkscape-press-fit/tree/v1.0.0
