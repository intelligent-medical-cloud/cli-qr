# cli-qr

[![Crates.io](https://img.shields.io/crates/v/cli-qr.svg)](https://crates.io/crates/cli-qr) [![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE-APACHE)

**Free, local, TUI for generating stylish QR codes!**
No accounts, No tracking, No subscriptions.

<p align="center">
  <img src="imgs/tui_preview.png" alt="TUI preview" width="100%">
</p>

<p align="center">
  <img src="imgs/tui_styles.png" alt="TUI styles" width="100%">
</p>


---

Many online QR generators have moved to paid plans or route scans through their servers for analytics you may not need. Free alternatives often produce plain, square-only codes. Getting “nice” QRs usually means paying or building your own style pipeline.

**cli-qr** is a terminal UI that generates **stylish, customizable QR codes** entirely on your machine: no cloud, no sign-up, no redirects. Fast and private.

---

## Features

- **TUI** — Input text/URL, live preview, adjust options, export. No persistence; each run is a fresh session.
- **Styles** — Square, Rounded, Dots, Smooth (pill-style).
- **Colors** — Separate colors for data modules, finder patterns and background with optional transparency.
- **Export** — SVG, PNG, WebP

## Install

```bash
cargo install cli-qr
```

Or clone and run:

```bash
git clone https://github.com/intelligent-medical-cloud/cli-qr
cd cli-qr && cargo build --release && ./target/release/cli-qr
```

## Usage

1. Run `cli-qr` from your shell.
2. Enter a URL or any text and press **Enter**.
3. Use **Tab** to switch between input and settings.
4. **↑/↓** move in settings; **←/→** change value (style, format, transparent on/off).
5. On a color row, press **Enter** and type 6 hex digits to set the color.
6. **e** — Export.
7. **q** or **Esc** — Quit.

## Roadmap

- Batch creation (multiple QRs from a list).
- Image/logo overlay in the center of the QR.
- Further style and export options.

## Contributing

Contributions are welcome: issues, docs, code, ideas. Open an issue or a PR on [GitHub](https://github.com/intelligent-medical-cloud/cli-qr).

## License

Apache-2.0. See [LICENSE-APACHE](LICENSE-APACHE).
