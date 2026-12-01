# Dental Clinic Management Suite

Persian-only desktop software for Iranian dental clinics. See [SPEC.md](SPEC.md)
for product scope and [PROGRESS.md](PROGRESS.md) for the current milestone.

## Test in a browser

With Node.js 22.22.2 or later and pnpm 10, run from the repository root:

```sh
pnpm install --frozen-lockfile
pnpm run preview:clinic
```

Open http://127.0.0.1:3000 to try the clinic screen. Run
`pnpm run preview:installer` and open http://127.0.0.1:3001 for the installer
screen. The previews support Persian RTL and theme switching in the browser.

## Try the prebuilt desktop shells

Sign in to GitHub, open a successful run of the
[CI workflow](https://github.com/amirmtaati/clinic/actions/workflows/ci.yml),
and download its `clinic-desktop` artifact for your operating system and CPU
architecture. These are unsigned development builds. You need the OS WebView
runtime (WebView2, WebKitGTK 4.1, or WKWebView) and a graphical session.
Use `clinic-desktop-Debian12-X64` on Debian 12 (Bookworm) x86-64. This is the
same pair of executables tested by the Debian WebDriver job. Install their
runtime libraries with:

```sh
sudo apt install libwebkit2gtk-4.1-0 libayatana-appindicator3-1 libxdo3
```

The generic Linux artifact targets a distribution with glibc and GTK libraries
compatible with the Ubuntu GitHub Actions runner.
Extract the archive and open its `bin/` directory. On Linux or macOS, run
`chmod +x clinic-app clinic-installer` before launching `./clinic-app` or
`./clinic-installer`. On Windows, open the corresponding `.exe`.

Inside the clinic shell, use the dashboard layout screen to choose and reorder
the cards. The selection is saved on the current device. The installer welcome
screen includes an expandable guide to the setup steps.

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
the web assets in the executables. Run `pnpm run build:bin` to build both
executables and place them in the repository’s `bin/` folder.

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
