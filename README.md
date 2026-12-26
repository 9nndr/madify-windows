# Madify for Windows — private build

This is a private Windows build of Madify, the browser that also ships as an Android app
(`9nndr/madify`). It is built from the MIT-licensed Madify source
(`madriztra/Madify-Source`), with these changes for this copy:

- Arabic is the default interface language on a fresh install (all six languages stay available).
- The in-app update check reads releases from this repository, not the original one.
- The executable's publisher name is ANIR.

Everything else is the original app: the Living Crater home page, 12 themes, 6 wallpapers,
Ember tabs, the Fire Meter, DNS settings, ad blocking, downloads, media downloads, page
translation, extensions, profiles, tab groups, and Arabic right-to-left layout.

## Build

Windows, Rust stable, WebView2 Runtime:

```powershell
.\build.ps1 -Test
```

Files land in `dist\`: `Madify.exe`, `Madify-Setup.exe` (the installer), `Madify-Portable.zip`.
GitHub Actions builds the same three files on every push to `main`.

## Install

Run `Madify-Setup.exe`. It installs for the current user into
`%LOCALAPPDATA%\Programs\Madify` and needs no administrator rights.
Windows 10 or 11, 64-bit, with the Microsoft Edge WebView2 Runtime (Windows 11 includes it).

## Licence

MIT, © 2026 madriztra. The original licence text is in `LICENSE` and must stay with the
source and with any copy of the program.
