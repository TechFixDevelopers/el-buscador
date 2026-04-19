# Bundled Everything Installer

File: `Everything-Setup.exe`

This is the official Everything (voidtools) silent installer. It is NOT tracked in git
(see the project root `.gitignore`). To prepare for an `npm run tauri build`, download
the current 64-bit installer from:

https://www.voidtools.com/downloads/

Save as `src-tauri/installers/Everything-Setup.exe`. The NSIS pre-install hook will
chain-install it silently if the user does not already have Everything.

Why redistribute? voidtools' Everything is freeware and the redistribution terms permit
bundling a silent installer for chained installation. A credit line in elBuscador's
README and the COMO-INSTALAR.md documentation satisfies that.
