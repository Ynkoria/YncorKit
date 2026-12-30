# Changes

This is a copy of `gpui-fast` 0.1.24, changed for YncorKit.

Tests, code for other systems and parts YncorKit does not use were removed. The rest
now uses YncorKit's own code where the original used other libraries:

- icons and shapes: `crates/shapes` (`svg_renderer.rs`, `path_builder.rs`, `fast/path_cache.rs`);
  an icon is drawn as a mask of one color.
- pictures: `crates/picture`, which opens them with Windows (`platform.rs`, `elements/img.rs`);
  only the first frame of a moving picture is shown.
- places for letters and words: `crates/breaks` (`text_system.rs`, `text_system/line_wrapper.rs`).
- font tables: read directly in `text_system/font_face_info.rs`; only glyphs made of solid
  color layers count as color glyphs.
- locks, channels, errors, short texts, random numbers and log lines: `crates/base`.

Actions can no longer be made from their names, and there are no key files.
