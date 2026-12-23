# Xemode Themes

24 animated text scenes for Windows Terminal. Work in a normal shell with a moving background. The live Rust player is a separate, optional full-screen preview.

![Four live previews captured in Windows Terminal](preview.png)

## Install and start working

1. On x64 Windows 10 (2004 or newer) or Windows 11, install [Windows Terminal](https://learn.microsoft.com/windows/terminal/install) 1.24 or newer. Open the stable edition once. Enable GPU rendering and Windows transparency effects.
2. Run `Xemode-Setup-1.6.0-x64.exe`. The unsigned installer is for your account only. It needs no admin rights, Rust, Python, or network connection. Leave the PATH option checked to run the commands from any shell.
3. Reopen Windows Terminal. Select **Xemode Themes** from the arrow next to **+** or launch **Xemode Themes** from Start. You get a real Windows PowerShell prompt over the original aquarium at 85% opacity. You can type immediately. Your default shell does not change.

## Change the background

Run `xemode-menu` and type a scene number or ID. The picker closes automatically. Or run these commands in the Xemode Themes, Command Prompt or Windows PowerShell tab:

```powershell
xemode --list
xemode --theme 6       # Cherry Blossom
dir
xemode --n             # Next background: Hearth
xemode --theme reef    # Same as --theme 1
```

`--theme` and `--preview` accept either a number from `xemode-menu` / `xemode --list` or a scene ID. `--n` advances from the current background, wrapping from 24 to 1. If the background is off, it starts at 1. A preview never changes the next background.

`dir` runs in the same shell, with the new background. The choice persists across all three profiles. You do not need to leave a player open. In the menu, **O** turns off the art, **R** restores earlier settings, **I** describes a scene, and **Q** cancels.

For scripts, use `xemode-menu -Action Set -Theme sky`, `xemode-menu -Action Off` or `xemode-menu -Action Restore`.

## On a slower PC

Run `xemode --eco` once, or choose **E** in `xemode-menu`. Your backgrounds stay animated. Eco draws fewer cells, skips frame interpolation and starts full-screen previews at 15 FPS. Small details look softer. Reef keeps the original artwork at half the width and height. Use `xemode --quality` or **H** for the default detail and 30 FPS previews.

The choice persists across themes and restarts. It does not turn an off background back on. Each mode caches its own images on first use. The `--fps` flag overrides the preview rate only. Windows Terminal still runs the shader when displaying the background. To stop it altogether, choose **O** in the menu. Restore (**R**) also resets the preview rate to Quality.

## Full-screen previews only

**Upgrading from 1.1?** `--theme` now sets a background and returns. Use `--preview` for the old full-screen player. A preview deliberately covers the shell and its transparent background. Press **Ctrl+C** to leave it.

```powershell
xemode --preview 1 --fps 45
xemode --cycle 60
```

**P** in the picker previews one scene. **C** cycles previews. `--cycle` takes seconds and fades briefly through black. Preview playback clamps `--fps` to 15–60. For the live 25-minute focus and 5-minute break cycle, run `xemode --preview cosmic_hourglass`. The background loop is not a timer. Use a monospace font with Braille and block glyphs and a pane at least 40 columns by 15 rows for detail.

## What changes

- Files go to `%LOCALAPPDATA%\Programs\Xemode`. A [Terminal fragment](https://learn.microsoft.com/windows/terminal/json-fragment-extensions) adds the Xemode Themes profile. If a custom tab menu hides remaining profiles, use Start.
- A background selection sets the shader and texture and hides any previous image in the three supported profiles. It keeps existing translucency and uses 85% opacity for an opaque profile. `restore.json` records the earlier values, not your entire Terminal configuration. Restore leaves later manual changes alone.
- Coral Reef uses its original layered artwork. For other scenes the first selection builds a texture under `cache`. Terminal plays it with its experimental pixel shader. Opaque applications may hide the art. If the old scene remains, open a new tab.
- If PATH has not refreshed, open a shell from Start or run `& "$env:LOCALAPPDATA\Programs\Xemode\xemode-menu.cmd"` in PowerShell. `where.exe xemode` lists any older executables earlier in PATH.

## Update or remove

Close any preview or picker before updating. If moving from version 1.5 or earlier, note your scene number and performance mode, then uninstall the old package before installing Xemode. The setup folder and Terminal profile source changed in 1.6. Reopen Windows Terminal and select your scene again.

To remove Xemode, use **Settings > Apps > Installed apps > Xemode Themes > Uninstall**. Uninstall restores managed settings and removes generated textures, the Xemode profile fragment and the PATH entry added by setup. It does not delete older CMD Themes artwork. If Terminal settings cannot be parsed, fix the file and choose Restore before removing the app.

## Build from source

Use stable Rust (MSVC, edition 2024), Visual Studio C++ build tools and [Inno Setup 6](https://jrsoftware.org/isinfo.php). From the project root in PowerShell:

```powershell
cargo test --locked --release
cargo run --locked --release --example audit
.\installer\build.ps1 -Compiler 'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
```

The build writes one installer to `dist` and prints its SHA-256. Install it to use the shell backgrounds. The audit records 180 frames per scene at 40×15, 80×24 and 160×45. It saves frames 1, 90 and 180 as text and ANSI plus a CSV in the printed temporary folder. Timings cover simulation, drawing and ANSI diff generation, not console I/O or display refresh.

See [Theme design](THEMES.md) for the rendering model and each scene. The installer includes third-party notices in `ThirdParty.txt`.
