# Xemode Themes

Xemode adds [24 animated ASCII and Unicode backgrounds](THEMES.md) to Windows Terminal.

**[Download Xemode v1.6.1 for Windows x64 (.exe)](https://github.com/BaryuH/xe_mo_de/releases/download/v1.6.1/Xemode-Setup-1.6.1-x64.exe)** · [Latest release](https://github.com/BaryuH/xe_mo_de/releases/latest)

![Sunset, northern lights, coffee and jellyfish in Windows Terminal](preview.png)

## Install

1. On x64 Windows 10 (2004+) or Windows 11, open [Windows Terminal](https://learn.microsoft.com/windows/terminal/install) 1.24+ (stable) once. Enable GPU rendering and Windows transparency effects.
2. Use the download link above and run `Xemode-Setup-1.6.1-x64.exe`. Keep **Add xemode and xemode-menu to my user PATH** checked. You don't need the source code or admin rights.
3. Restart Windows Terminal. Open the menu beside **+** and select **Xemode Themes**. You can start typing over the aquarium.

<details>
<summary>Only have the source code?</summary>

With Rust (MSVC), Visual Studio C++ Build Tools and [Inno Setup 6](https://jrsoftware.org/isinfo.php) installed, run this from the project root in PowerShell. The installer and its SHA-256 checksum appear in `dist`.

```powershell
.\installer\build.ps1 -Compiler 'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
```

[GitHub Actions](https://github.com/BaryuH/xe_mo_de/actions/workflows/ci.yml) tests and packages pull requests and pushes to `main`. For a release, update the version in `Cargo.toml` and `Cargo.lock`, then push the matching `vX.Y.Z` tag. After the checks pass, Actions publishes the Windows installer and checksum.

</details>

## Choose a mode

| Your PC | Run once | Background | Full-screen preview |
| --- | --- | --- | --- |
| Slower PC | `xemode --eco` | Less detail, lower memory use | 15 FPS |
| Faster PC | `xemode --quality` (default) | Full detail, smoother motion | 30 FPS |

Both modes keep the background animated. Your choice survives theme changes and restarts.

## Switch themes

Run `xemode-menu` and enter a number, or use the commands below. Your choice applies to **Xemode Themes**, **Command Prompt** and **Windows PowerShell**.

```powershell
xemode --list          # Show theme numbers, IDs and names
xemode --theme 6       # Cherry Blossom
xemode --theme reef    # Coral Reef, also theme 1
xemode --n             # Next theme
xemode --help          # Show all commands
```

**Preview without changing your background:** run `xemode --preview 6` or `xemode --cycle 30` to switch every 30 seconds. Add `--fps 60` for smoother playback (15–60 FPS, previews only). Press **Ctrl+C** to return to your shell.

In `xemode-menu`, choose **O** to turn off animation or **R** to restore your previous settings.

## License

[MIT](LICENSE) © 2026 BaryuH. The installer includes third-party notices in `ThirdParty.txt`.
