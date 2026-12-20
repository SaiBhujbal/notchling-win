# Windows spike (Phase 0)

This is the first step of the Windows port. It answers three questions before anything else gets built:

1. Can Bob live in the empty strip of a centre-aligned taskbar, left of the icons, and stay there?
2. Can holding Ctrl+Win work like holding fn on the Mac, without opening the Start menu?
3. Can Bob paste into the app you're in and then give your clipboard back?

The spike is done when the island holds its place for a day of normal use and Ctrl+Win pastes a fixed sentence.

Speech, the cleanup model and Bob's computer use are not part of this spike. On Windows his hands answer `not on Windows yet` for everything except the ops listed below.

## What's in it

| Piece | Where | What it does |
| --- | --- | --- |
| Helper | `native/win` (Rust) | Same stdio protocol as `native/hands.swift`. Measures the taskbar, watches Ctrl+Win and Esc twice, pastes, keeps the island on top. |
| Zone math | `native/win/src/zone.rs` | Works out the strip between Widgets and Start, and whether the island fits (standard, compact) or floats. |
| Hold key | `native/win/src/hold.rs` | Ctrl+Win down and up, and a cancel when another key joins in (Ctrl+Win+D is still a Windows shortcut). |
| Server | `server/hands.ts`, `server/index.ts` | Starts the helper at launch on Windows, `GET /taskbar`, `POST /pin`, and `BOB_SPIKE_TEXT`. |
| Shell | `electron/main.mjs` | Places the window in the strip, pins it, hides it behind full-screen apps, uses Bob's face as the tray icon. |
| Page | `web/main.ts`, `index.html` | The island anchored to the bottom-left, opening upwards. Hints show Windows keys. |

Helper ops on Windows: `info`, `permissions`, `target`, `key`, `paste`, `taskbar` (add `"dump": true` to list what UI Automation sees), `pin`, `raise`. Events: `fn`, `stop`, `taskbar`.

## Build and run

You need Node 24, Git, and Rust from [rustup.rs](https://rustup.rs). The default Rust toolchain on Windows needs the Visual Studio Build Tools with "Desktop development with C++"; rustup offers to install them.

```powershell
git clone https://github.com/SaiBhujbal/notchling-win.git
cd notchling-win
git checkout claude/bold-pasteur-cy8f3x
npm ci
npm run build:win-helper
```

Run it with the fixed sentence, so the test doesn't depend on the microphone or a speech model:

```powershell
$env:BOB_SPIKE_TEXT = "Bob pasted this on Windows."
npm run dev
```

Hold Ctrl+Win for half a second in Notepad and let go. The sentence should appear where the caret is. A tap shorter than 0.3 s does nothing on purpose.

To see what the helper thinks the taskbar looks like:

```powershell
'{"id":1,"op":"taskbar","dump":true}' | native\.build\bob-hands.exe
```

The reply lists every element UI Automation finds in the taskbar. The zone math looks for the AutomationIds `StartButton` and `WidgetsButton`. Those are the ids the Windows 11 taskbar is believed to use, but nobody has checked them on your build yet. If the island floats with the reason `start button not found`, this dump shows the real ids.

## Checklist

Tick each one on a real Windows 11 machine. Note the Windows build (`winver`) at the top of any report.

Placement

- [ ] At 100% scaling the island sits in the strip left of the centred icons, inside the taskbar, not over it.
- [ ] Same at 125%, 150% and 175% (Settings › System › Display › Scale).
- [ ] With Widgets off (Settings › Personalization › Taskbar), the strip starts at the taskbar's left edge.
- [ ] Pin enough apps that the icons crowd left: the island shrinks to just Bob's face, then floats above the taskbar when there's no room.
- [ ] Taskbar alignment set to Left: the island floats above the taskbar at the left.
- [ ] Auto-hide on: the island floats and doesn't cover the hidden taskbar's edge.
- [ ] Restart Explorer (Task Manager › Windows Explorer › Restart): within a few seconds the island finds its place again.
- [ ] Change scaling while Bob runs: he moves to the new strip.

Staying on top

- [ ] Click an empty part of the taskbar, then a pinned icon: the island stays visible above the taskbar.
- [ ] Open the Start menu and the notification centre: they may cover the island while open; it's back when they close.
- [ ] Play a video full screen and open a PowerPoint slideshow: the island hides, and comes back when you leave full screen.
- [ ] Leave it running for a working day: it never ends up behind the taskbar.

Hold key and paste

- [ ] Ctrl+Win held, then released, pastes the sentence into Notepad, a browser text box, Word and VS Code.
- [ ] The Start menu doesn't open after letting go of Ctrl+Win.
- [ ] Ctrl+Win+D and Ctrl+Win+Left/Right still switch virtual desktops, and Bob pastes nothing.
- [ ] Copy some text first, dictate, then paste with Ctrl+V: your copied text comes back, not Bob's sentence.
- [ ] Copy an image first: it's still on the clipboard afterwards.
- [ ] Win+V (clipboard history) doesn't list Bob's sentence.
- [ ] Copy something yourself within half a second of Bob pasting: your copy wins, Bob doesn't overwrite it.
- [ ] Esc twice anywhere stops Bob (same as the Mac).
- [ ] Into an app running as administrator, note what happens. Windows blocks synthetic keys into elevated apps, and SendInput doesn't report it, so expect nothing to be pasted and no error.

## What's known not to work yet

- Hold-to-talk records nothing without `BOB_SPIKE_TEXT`: speech on Windows comes in Phase 1.
- The microphone mute in the tray (Alt+Shift+M) says it can't mute this mic. Windows needs the Core Audio API for that.
- Pasting into an app running as administrator silently does nothing.
- Only the primary monitor's taskbar is used.
- Holding both Ctrl keys and letting go of one ends the hold early.
- Menu labels still mention the Mac in a few places ("Keep Mac awake", "Use your Mac").
- The installer and code signing are later phases; for now it runs from the repository.
