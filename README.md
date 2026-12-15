# Komtr for Windows — Rust

This is the Rust implementation of the Windows monitor. The existing KomtrWindows
WPF project is kept intact while this port is developed.

## Source layout

The groups mirror Komtr/Sources/Komtr on macOS:

| Rust source group | Purpose |
| --- | --- |
| Sources/Komtr/App | App shell, navigation, refresh worker, native window setup |
| Sources/Komtr/Design | Colors, cards, shared controls, history charts |
| Sources/Komtr/Features | Installed apps, cleanup, folder-size scanning |
| Sources/Komtr/Model | Monitor snapshots and page/settings models |
| Sources/Komtr/System | Windows CPU, memory, process, disk, network, power and hardware readers |
| Sources/Komtr/Views | Overview and individual monitor pages |

The Rust groups use lowercase module names internally, as is conventional in Rust,
while retaining the same group boundaries as the Mac Sources tree.

## Build

This project uses Rust with the Windows MSVC target. Install Rust, then install the
Visual Studio Desktop development with C++ workload so the Windows linker and
SDK libraries are available. From this directory, run cargo build --release.

The executable will be in target/release/KomtrWindows.exe. The app uses the
normal Windows title bar, so the Windows minimize, maximize/restore and close
buttons remain visible.

## Windows installer

Run `./installer/build-installer.ps1` in PowerShell to build the Rust app and
create `dist/KomtrSetup.exe`. The setup embeds the Rust app, installs it for the
current Windows account, and adds Start menu and desktop shortcuts. It also
generates the Komtr icon used in the app sidebar, app window, executable,
installer and shortcuts. The installer bootstrapper is a small C# WinForms
program compiled with the .NET Framework compiler. The monitored application
itself remains Rust.

## Current port

The Rust app includes the Windows-style window controls, a Mac-inspired Komtr
layout, live CPU/memory/process/disk/network readings, installed-app listing,
power and machine information, temporary-folder cleanup with confirmation, and
folder-size scanning. The header includes a Light/Dark appearance switch.
GPU utilization and disk throughput are shown as unavailable when Windows does
not provide them through the current data readers.
