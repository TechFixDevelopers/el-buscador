# elBuscador

> Launcher estilo Spotlight para Windows — UX de PowerToys Run, motor de búsqueda de Everything.

Un launcher global para Windows 10 / 11 que aparece con un atajo de teclado, busca archivos y aplicaciones al instante, y los lanza con Enter. Combina dos piezas: la interfaz liviana de un launcher moderno y el índice de NTFS ultra-rápido de [Everything (voidtools)](https://www.voidtools.com/).

![license](https://img.shields.io/badge/license-Apache--2.0-blue) ![platform](https://img.shields.io/badge/platform-Windows%2010%2F11-lightgrey) ![language](https://img.shields.io/badge/stack-Tauri%202%20%2B%20Svelte%205-orange)

## Características

- **Atajo global**: `Alt+Space` (o `Ctrl+Space` / `Win+Shift+Space` si el primero está ocupado).
- **Búsqueda instantánea** de archivos y carpetas en todo el NTFS via Everything.
- **Apps del Start Menu** (.lnk) y **UWP** (Calculator, Settings, etc.) indexados al arranque.
- **Frecuencia de uso** — los ítems más abiertos suben en el ranking, y la lista vacía al abrir muestra los más frecuentes.
- **Íconos reales** por extensión / por app, cacheados por sesión.
- **Tema auto light/dark** siguiendo la preferencia de Windows.
- **Acrylic blur** nativo en la ventana overlay.
- **Multi-monitor**: abre donde está el cursor, no donde se mostró la última vez.
- **Cancelación de queries previas** — tipear rápido no produce resultados stale.
- **Autostart con Windows** al primer arranque.

## Arquitectura rápida

- **Backend**: Rust + Tauri 2. FFI a `Everything64.dll` via named-pipe IPC.
- **Frontend**: Svelte 5 (runes) + SvelteKit + TypeScript + Vite.
- **Búsqueda**: trait `Provider` implementado por `FileProvider` (Everything) y `AppsProvider` (Start Menu + UWP). `Orchestrator` dispara en paralelo con cancelación. `Ranker` combina relevancia textual + frecuencia.
- **Launcher**: Win32 `ShellExecuteW` — rutea por prefijo de id (`file:`, `app:lnk:`, `app:uwp:`).

## Requisitos

- Windows 10 build 1809+ o Windows 11
- [Everything (voidtools)](https://www.voidtools.com/) — el installer lo instala automáticamente si no lo tenés
- WebView2 Runtime (preinstalado en Windows 11)

## Instalación

Bajá el installer firmado desde [Releases](https://github.com/TechFixDevelopers/el-buscador/releases) y ejecutalo. Ver [COMO-INSTALAR.md](./COMO-INSTALAR.md) para el paso a paso con capturas.

## Build desde source

Prerequisitos:
- Rust stable MSVC (via `rustup`)
- Visual Studio 2022 Build Tools con workload "Desktop development with C++"
- Node.js 20+
- Everything instalado y corriendo
- [Everything SDK](https://www.voidtools.com/support/everything/sdk/) — extraer `Everything64.dll` a `src-tauri/native/`
- Everything installer 1.4 — descargar y guardar como `src-tauri/installers/Everything-Setup.exe`

```bash
git clone https://github.com/TechFixDevelopers/el-buscador.git
cd el-buscador
npm install
# Copiá Everything64.dll a src-tauri/native/ y Everything-Setup.exe a src-tauri/installers/
# Desarrollo:
npm run tauri dev
# Instalador NSIS:
npm run tauri build -- --bundles nsis
```

Salida: `src-tauri/target/release/bundle/nsis/elbuscador_<version>_x64-setup.exe`.

## Testing

```bash
cd src-tauri
cargo test
```

37 tests al momento de esta versión: FFI a Everything, cliente ergonómico, providers, orchestrator + cancelación, ranker, launcher, frequency store, icon cache.

## Estructura

```
el-buscador/
├── src/                       # Frontend SvelteKit (single-page overlay)
│   └── routes/+page.svelte    # La UI del launcher
├── src-tauri/
│   ├── src/
│   │   ├── everything/        # FFI a Everything.dll + cliente ergonómico
│   │   ├── search/            # Provider trait, orchestrator, session, ranker
│   │   ├── providers/         # FileProvider + AppsProvider (Start Menu + UWP)
│   │   ├── launcher/          # Win32 ShellExecuteW wrapper
│   │   ├── hotkey/            # Global hotkey + ventana centrada + cursor monitor
│   │   ├── icons.rs           # SHGetFileInfoW → PNG → base64 cache
│   │   ├── frequency.rs       # JSON persistente de launch counts
│   │   ├── state.rs           # AppState
│   │   └── commands.rs        # Tauri IPC commands
│   ├── installer-hooks.nsh    # NSIS pre/postinstall hooks
│   ├── installers/            # Everything-Setup.exe (gitignored, bajar manual)
│   └── native/                # Everything64.dll (gitignored, bajar manual)
└── docs/superpowers/          # Specs y planes de implementación
```

## Licencia

[Apache License 2.0](./LICENSE) — ver [NOTICE](./NOTICE) para créditos a terceros.

## Créditos

- [voidtools' Everything](https://www.voidtools.com/) — el motor de búsqueda que hace que esto tenga sentido.
- [Tauri](https://tauri.app/) — el framework que permite empaquetar esto en < 5 MB.
- [Svelte](https://svelte.dev/) — por hacer que el frontend sea placentero de escribir.
