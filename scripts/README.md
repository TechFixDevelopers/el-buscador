# Install wrapper scripts

Temporary pre-install wrapper that works around a Windows Defender false
positive (`Trojan:Win32/Vigorf.A`) affecting unsigned Rust/Tauri binaries.

## Usage (end user)

1. Download the distribution ZIP — it contains three files:
   - `Instalar-elBuscador.cmd`
   - `installer-wrapper.ps1`
   - `elbuscador_<version>_x64-setup.exe`
2. Extract the ZIP to any folder. Keep the three files **together**.
3. Double-click `Instalar-elBuscador.cmd`.
4. Accept the UAC prompt (needed to edit Defender settings).
5. Accept any SmartScreen warning ("More info" → "Run anyway").
6. Follow the NSIS installer UI in Spanish.

## What it does

- Adds `%LocalAppData%\elbuscador` as a Defender **folder** exclusion.
- Adds `elbuscador.exe` (installed target) as a Defender **process** exclusion.
- Adds the NSIS installer itself as a **process** exclusion for its lifetime.
- Launches the NSIS installer.
- Reports whether `elbuscador.exe` ended up installed.

## Why

Unsigned Rust Windows binaries that:

- register global hotkeys (`RegisterHotKey`),
- call `ShellExecuteW` on arbitrary paths, and
- are distributed as unsigned PE files

frequently trigger Defender's generic `Trojan:Win32/Vigorf.A` heuristic. The
binary is quarantined during install before the user ever sees it running.
Local folder/process exclusions bypass the heuristic safely for the specific
app without disabling Defender globally.

## When this goes away

We are applying to [SignPath Foundation](https://signpath.org/foundation) for
free OSS code signing. Once approved, our GitHub Actions release pipeline
produces signed installers that do not trip the false positive. This wrapper
script becomes obsolete and will be removed from the release bundle.
