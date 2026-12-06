# RemontyashConnect

**English** · [Русский](README-RU.md)

An open-source Windows VPN, proxy, routing, and DPI-bypass (**Zapret 2.0 Flowseal**) client built with **Rust + egui**, featuring a **Liquid Acrylic** frosted-glass interface and an adaptive **GLSL Noise Gradient** background.

> **Attribution & License**: RemontyashConnect is a fork/derivative work based on [krambovic/Lumen](https://github.com/krambovic/Lumen), distributed under the **GNU General Public License v3.0** ([LICENSE](LICENSE), [NOTICE.md](NOTICE.md)).

## Key Features

- **Core engines**: `sing-box` + `Xray-core` (TUN, System proxy, Local proxy) and integrated **Zapret 2.0 Flowseal** with automatic bypass checks.
- **Liquid Acrylic UI**: Frosted-glass cards, 120 FPS+ GLSL concentric wave + 1:1 film-grain background, 7 selectable gradient presets, and adaptive Light/Dark themes.
- **Live Telemetry**: Real-time Download/Upload speeds, Session totals, Delay equalizer, and per-app traffic breakdown.
- **Offline & Sandbox Ready**: Bundled app-local VC++ runtime and automatic Mesa3D (`llvmpipe`) fallback for environments without GPU drivers.

## Build from Source (Windows x64)

```powershell
cd windows
python build.py --no-zip
```

The compiled installer is output to `rust/dist/RemontyashConnect-Setup-windows-x64.exe`.
