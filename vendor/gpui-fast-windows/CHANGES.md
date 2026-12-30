# Changes

This is a copy of `gpui-fast-windows` 0.1.24, changed for YncorKit.

Tests, code for other systems and parts YncorKit does not use were removed. Locks, channels,
errors and log lines come from `crates/base`. A copied picture is put on the clipboard in the
bitmap forms only, without an extra PNG copy. Display ids are made with our own hash.
Restarting the program through this library does nothing.
The Windows manifest is now in the app (`assets/icons/app.manifest`).
