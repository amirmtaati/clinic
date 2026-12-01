# Dental Clinic Management Suite

Clinic is a Persian-first desktop application for dental clinics in Iran. The
workspace uses right-to-left navigation, Persian numerals, a Saturday-first
Jalali calendar, and locally bundled Vazirmatn fonts.

The current development build includes the clinic workspace and the installer
welcome guide. Try the dashboard, keyboard section search, and the Visits and
Settings screens. Theme, dashboard layout, and calendar display preferences
are saved on the current device. Patient records, appointment scheduling, and
installer activation are planned integrations. See the [product specification](SPEC.md)
and [milestone status](PROGRESS.md).

## Download and run

Sign in to GitHub and open a run of the [CI workflow](https://github.com/amirmtaati/clinic/actions/workflows/ci.yml)
with an artifact for your operating system. Each unsigned development archive
contains `clinic-app` and `clinic-installer` under `bin/`.

| Platform | Artifact | Runtime |
| --- | --- | --- |
| Debian 12 x86-64 | `clinic-desktop-Debian12-X64` | WebKitGTK 4.1. CI tests both executables on Debian 12 before uploading. |
| Ubuntu-compatible Linux x86-64 | `clinic-desktop-Linux-X64` | WebKitGTK 4.1 and libraries compatible with the Ubuntu CI runner. |
| Windows x86-64 | `clinic-desktop-Windows-X64` | Microsoft Edge WebView2. Open the corresponding `.exe` in `bin/`. |
| macOS | `clinic-desktop-macOS-*` | WKWebView. Choose the CPU architecture shown in the artifact name. |

On Debian, install these runtime packages. Then extract the archive and run the
following commands from its root in a graphical session. The prebuilt binaries
run without a Rust toolchain.

```sh
sudo apt install libwebkit2gtk-4.1-0 libayatana-appindicator3-1 libxdo3
cd bin
chmod +x clinic-app clinic-installer
./clinic-app
```

Run `./clinic-installer` from the same directory to see the Persian setup guide.
On other Linux distributions or macOS, use the same `chmod +x` and launch
commands from the extracted `bin/` directory.

Use **Ctrl+K** or **Cmd+K** to jump to a section. In **Visits**, select any
date in the week or month view to open that day. In **Settings**, choose the
theme, change the working days shown on both calendars, or show a Gregorian
date alongside the Jalali date.

## Develop locally

Install Node.js 22.22.2 or later and pnpm 10. Run commands from the repository root.

```sh
pnpm install --frozen-lockfile
pnpm run preview:clinic
```

Open [the clinic preview](http://127.0.0.1:3000). Run
`pnpm run preview:installer` for [the installer preview](http://127.0.0.1:3001).
Both browser previews work without Rust.

For native development, install [rustup](https://rustup.rs/) and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your
platform. The desktop scripts use the compiler pinned in
[`rust-toolchain.toml`](rust-toolchain.toml), even when the OS supplies an
older Rust compiler. Rustup installs the pinned toolchain if needed.

| Command | Result |
| --- | --- |
| `pnpm run start:clinic` | Build the frontend and launch the native Clinic app |
| `pnpm run start:installer` | Build the frontend and launch the native installer |
| `pnpm run build:desktop` | Export both static frontends for Tauri |
| `pnpm run build:bin` | Build both native executables and stage them in `bin/` |

## Verify changes

```sh
pnpm run typecheck
pnpm run lint
pnpm run format:check
pnpm run lint:i18n
pnpm run test
```

For the native smoke test on Linux, install the `webkit2gtk-driver`,
`xvfb`, `xauth`, and `dbus-x11` packages. Run the following commands with
Rustup's `cargo` and its installed binaries on your `PATH`.

```sh
pnpm run build:bin
cargo install --locked tauri-driver
dbus-run-session -- xvfb-run -a pnpm run test:e2e bin/clinic-app bin/clinic-installer
```

CI also runs the Rust workspace checks, coverage gates, and dependency audits.
See [CI](.github/workflows/ci.yml) for the full build matrix and commands.

## Repository layout

| Path | Contents |
| --- | --- |
| [`apps/clinic-app`](apps/clinic-app) | Tauri desktop workspace and static Next.js frontend |
| [`apps/clinic-installer`](apps/clinic-installer) | Tauri installer and Persian welcome screen |
| [`packages/ui`](packages/ui) | Shared RTL components, Persian catalog, fonts, and themes |
| [`crates`](crates) | Rust workspace for domain logic, storage, localization, and licensing |
| [`docs`](docs) | Architecture, decisions, and Persian terminology |
