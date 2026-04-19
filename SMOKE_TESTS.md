# elBuscador — MVP smoke tests

Run before tagging an MVP release. All items must pass manually.

## Setup
- [ ] Everything (voidtools) is installed and the service is running
- [ ] `Everything64.dll` is present at `src-tauri/native/Everything64.dll`
- [ ] `npm run tauri dev` starts without errors

## Hotkey + window
- [ ] App starts with no visible window, only tray icon
- [ ] Pressing `Alt+Space` opens the overlay centered horizontally
- [ ] Window appears at ~30% from top of focused monitor
- [ ] Pressing `Alt+Space` again hides the window
- [ ] Pressing `Esc` while open hides the window

## Search
- [ ] Typing "notepad" returns results within ~50ms
- [ ] Typing "año" or "café" (unicode) returns results without crash
- [ ] Empty query shows no results (not an error)
- [ ] Query with no matches shows "No encontré nada para ..."
- [ ] Typing fast (~10 chars/sec) does not show stale results from earlier keystrokes

## Launch
- [ ] Up/Down arrows navigate results
- [ ] Selected row is visually highlighted
- [ ] Enter opens the selected file with its default app
- [ ] After launch, the launcher hides
- [ ] Reopening the launcher shows an empty input

## Tray
- [ ] Tray icon visible in notification area
- [ ] Right-click -> "Salir" exits the app cleanly

---

## Plan 2 additions

### Apps provider
- [ ] Typing the name of a Start Menu shortcut (e.g. "notepad", "calculator", "paint") returns it with an "App" badge
- [ ] Typing "calc" returns the UWP Calculator and launches it with Enter
- [ ] Mixed results: typing a common term (e.g. "word") returns both apps and files

### Frequency
- [ ] Launching the same app 3 times in a row, then typing 1 letter of its name, puts it at the top
- [ ] Opening the launcher with NO query shows the most-used items (after some launches have happened)
- [ ] `%LocalAppData%\elBuscador\frequency.json` exists and contains non-zero counts after a few launches

### Theme
- [ ] With Windows in dark mode, the launcher is dark (near-black acrylic)
- [ ] Toggling Windows to light mode live (Settings → Personalization → Colors) updates the launcher without restart
- [ ] Text is legible in both modes

### Acrylic blur
- [ ] The launcher background is translucent — you can faintly see the desktop through it
- [ ] On older hardware or Windows builds without acrylic support, it falls back to opaque without crashing

### Multi-monitor
- [ ] With two monitors connected, moving the mouse to the second monitor and pressing the hotkey opens the overlay on that monitor
- [ ] Dock / undock a laptop — the overlay repositions correctly on subsequent opens

### Regressions
- [ ] All Plan 1 smoke tests still pass
