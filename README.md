# Dental Clinic Management Suite

Persian-only desktop software for Iranian dental clinics. See [SPEC.md](SPEC.md)
for product scope and [PROGRESS.md](PROGRESS.md) for the current milestone.

## Run the desktop shells

Install [rustup](https://rustup.rs/), Node.js 22.22.2 or later, and pnpm 10.
Install the platform's
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) before building.
The shells use WebView2 on Windows, WebKitGTK on Linux, and WKWebView on macOS.

From the repository root:

```sh
pnpm install --frozen-lockfile
pnpm run start:clinic
```

Run `pnpm run start:installer` to open the installer shell. Both commands rebuild
the frontend export and launch the app with the Rust version pinned in
`rust-toolchain.toml`. Rustup downloads that version if needed. Cargo embeds
the web assets in the executables.

The locked Tauri dependencies require Rust 1.92 or later. If a direct
`cargo run` picks up a system compiler such as Rust 1.85.1, use the pnpm
commands above. To check the pinned compiler explicitly, run
`rustup run --install 1.100.1 rustc --version`.

## Run the Linux desktop smoke test

Install `tauri-driver` with
`rustup run --install 1.100.1 cargo install --locked tauri-driver`. Install
WebKitWebDriver through your distribution's WebKitGTK WebDriver package. The
headless command also needs Xvfb, Xauth, and D-Bus.

```sh
pnpm run build:desktop
rustup run --install 1.100.1 cargo build --locked --bin clinic-app --bin clinic-installer
dbus-run-session -- xvfb-run -a pnpm run test:e2e target/debug/clinic-app target/debug/clinic-installer
```
