# Changes

This is a copy of `gpui-fast-d3d11` 0.1.24 with two changes made for YncorKit.

`src/directx_devices.rs`: `get_adapter` tries the Windows software adapter (WARP)
first and the graphics card second. Creating a hardware device takes about a
quarter of a second, which was most of the startup time.

`src/fast/atlas_pool.rs`: the idle flush also calls `IDXGIDevice3::Trim`, so the
driver gives back its unused memory while the app waits in the tray.
