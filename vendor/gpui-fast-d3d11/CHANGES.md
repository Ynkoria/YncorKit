# Changes

This is a copy of `gpui-fast-d3d11` 0.1.24 with these changes made for YncorKit.

`src/directx_devices.rs`: `get_adapter` tries the Windows software adapter (WARP)
first and the graphics card second. Creating a hardware device takes about a
quarter of a second, which was most of the startup time.

`src/upgrade.rs`, used by `device_monitor` in `src/gpui_renderer_d3d11.rs`: after
the first frame a second thread opens the graphics card, and the windows move to it
the same way they recover from a lost device, without waiting for another frame.
The last picture stays on screen until the card has drawn a new one
(`replaced_composition` in `src/directx_renderer.rs`), and frames keep coming during
the move. Without a working card they stay on WARP. A card that keeps failing is tried three times.
`stay_on_software` holds the move back, which YncorKit uses in its safe mode.

`src/fast/atlas_pool.rs`: the idle flush also calls `IDXGIDevice3::Trim`, so the
driver gives back its unused memory while the app waits in the tray.

Places in the shared picture (`src/directx_atlas.rs`) are given out by `Shelves` from
`crates/base`. Locks, errors and log lines come from there too. Tests were removed.
