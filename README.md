# Ambient Themes

24 animated text scenes for Windows Terminal. **Play** runs a live Rust simulation in one tab. **Set** puts a quieter loop behind your commands in Command Prompt and Windows PowerShell.

![Four scenes captured in Windows Terminal](preview.png)

## Install

1. On x64 Windows 10 (2004 or newer) or Windows 11, install or update [Windows Terminal](https://learn.microsoft.com/windows/terminal/install). Open the stable edition once. Use the latest version for shaders.
2. Run `Ambient-Setup-1.1.0-x64.exe`. This is an unsigned, per-user installer. It needs no admin rights, package manager, Rust, Python, or network connection. Leave the PATH option checked for shell commands.
3. Close and reopen Windows Terminal. From the arrow next to **+**, select **Ambient Themes**. You can also use the Start menu or type `ambient-menu` in a new CMD or PowerShell window.

## Pick a scene

Enter **1** to play or **2** to set a background. Choose a number or an ID, such as `reef`. Option **3** cycles through all scenes. **4** turns the artwork off. **5** restores the backgrounds from before the first change. **6** explains a scene. **Q** leaves the menu.

For live playback, press **Ctrl+C** to return to the previous screen. There are no other controls or overlays. A monospace font with Braille and block glyphs works best. Use a pane at least 40 columns by 15 rows for detail.

```powershell
ambient --list
ambient --theme reef --fps 45
ambient --cycle 60
ambient-menu -Action Set -Theme blossom
ambient-menu -Action Off
ambient-menu -Action Restore
```

Use one player mode at a time. Playback defaults to 30 FPS and clamps `--fps` to 15–60. `--cycle` takes seconds and fades briefly through black. Run `ambient --theme cosmic_hourglass` for the live 25-minute focus and 5-minute break cycle. The background loop is not a timer.

## What changes

- Files go to `%LOCALAPPDATA%\Programs\Ambient`. A [Terminal fragment](https://learn.microsoft.com/windows/terminal/json-fragment-extensions) adds the menu without replacing the default profile. If a custom tab menu hides remaining profiles, use Start or `ambient-menu`.
- **Set** and **Off** edit only artwork fields in standard CMD and Windows PowerShell profiles in stable Terminal. The first **Set** makes an opaque background 85% opaque (15% transparent). Existing translucency is kept. `restore.json` records the prior values, not the entire settings file. Restore leaves later manual changes alone.
- The first background selection builds a small texture under `cache`. Terminal plays it using its experimental pixel shader. This needs GPU rendering and Windows transparency effects. The live player does not require shaders. Reopen a tab if the old background remains. A Terminal profile with an opaque application background can intentionally hide the artwork.
- If PATH has not refreshed, open a shell from Start or run `& "$env:LOCALAPPDATA\Programs\Ambient\ambient-menu.cmd"` in PowerShell. An older executable earlier in PATH takes priority; `where.exe ambient` lists all copies.

## Update or remove

Close the player and menu, then run the new installer to update. To remove, use **Settings > Apps > Installed apps > Ambient Themes > Uninstall**. Uninstall restores managed settings, removes generated textures, the menu profile, and the PATH entry added by setup. It does not delete older CMD Themes artwork. If Terminal settings cannot be parsed, fix the file and choose Restore before removing the app.

## Build from source

Use stable Rust (MSVC, edition 2024), Visual Studio C++ build tools and [Inno Setup 6](https://jrsoftware.org/isinfo.php). From the project root in PowerShell:

```powershell
cargo test --locked --release
cargo run --locked --release --example audit
.\installer\build.ps1 -Compiler 'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
```

The build writes one installer to `dist` and prints its SHA-256. The audit records 180 frames per scene at 40×15, 80×24 and 160×45. It saves frame 1, 90 and 180 as text and ANSI plus a CSV in the printed temporary folder. Timings include simulation, drawing and ANSI diff generation, not console I/O or display refresh.

See [Theme design](THEMES.md) for the rendering model and the individual scenes. The installer includes third-party notices in `ThirdParty.txt`.
