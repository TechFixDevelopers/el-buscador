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
