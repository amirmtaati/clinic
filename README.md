# Dental Clinic Management Suite

Persian-only desktop software for Iranian dental clinics. See [SPEC.md](SPEC.md)
for product scope and [PROGRESS.md](PROGRESS.md) for the current milestone.

## Run the desktop shells

Install stable Rust with the components in `rust-toolchain.toml`, Node.js
22.22.2 or later, and pnpm 10. Install the platform's
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) before building.
The shells use WebView2 on Windows, WebKitGTK on Linux, and WKWebView on macOS.

From the repository root:

```sh
pnpm install --frozen-lockfile
pnpm run build:desktop
cargo run --locked --bin clinic-app
```

Run `cargo run --locked --bin clinic-installer` to open the installer shell.
Rebuild the frontend exports after frontend changes. Cargo embeds those exports
in the executables. A Node development server is unnecessary at runtime.

## Run the Linux desktop smoke test

Install `tauri-driver` with `cargo install --locked tauri-driver`. Install
WebKitWebDriver through your distribution's WebKitGTK WebDriver package. The
headless command also needs Xvfb, Xauth, and D-Bus.

```sh
pnpm run build:desktop
cargo build --locked --bin clinic-app --bin clinic-installer
dbus-run-session -- xvfb-run -a pnpm run test:e2e target/debug/clinic-app target/debug/clinic-installer
```
