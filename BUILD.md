# Build MiScenes 0.9 Beta 2

Use a clean checkout on Windows x64. Run the following commands from the repository root in PowerShell 7 with a Windows x64 developer environment.

- Install Rust stable with Cargo, the Windows SDK with rc.exe, .NET Framework 4.8 and Zig 0.13.0. Put cargo, rc.exe, zig.exe and tar.exe on PATH.
- Run **.\Build.ps1**. It restores NAudio 1.10.0 from NuGet, checks the DLL digest, runs the Rust tests and builds the application, voice bridge, decoder, helper and binder. First build requires internet access for Cargo and NuGet. The bundled BlueZ archive is verified by Source/build-sbc.ps1.
- Run **.\BindRemote.exe** after pairing, then **.\App\MiScenes.exe**. Review compatibility in README.md before installing drivers.
- For distribution use a fresh checkout with untouched App/scenes.json. After building, run **.\Distribution\BuildDistribution.ps1 -Compiler "C:\path\to\ISCC.exe"** with Inno Setup 6.4.3. Do not ship personal settings or device bindings. The single-file self-check runs in a temporary directory. The installer uses the supplied Simplified Chinese translation.
- Optional tests are in Tools. The bridge diagnostic temporarily changes default input. Close audio apps first. Only the developer comparison script requires FFmpeg and NumPy.

## Third-party works

- Original Quarbor driver package v1.10.21 and documentation in Drivers. [Free Use / No Resale License](Drivers/Quarbor/License). The package is redistributed without modification or fees.
- [NAudio 1.10.0](https://www.nuget.org/packages/NAudio/1.10.0) under the [MIT license](Source/NAudio-LICENSE.txt).
- [BlueZ libsbc 2.2](https://www.kernel.org/pub/linux/bluetooth/sbc-2.2.tar.xz) under [LGPL](App/libsbc-LICENSE.txt). Corresponding source in Source/vendor, Windows adjustments in Source/build-sbc.ps1 and ABI wrapper in Source/src/msbc.c. Replace the dynamically loaded App/MiSbc.dll with an ABI-compatible build after closing the app. See [notice](App/libsbc-NOTICE.txt).
- Rust dependencies and versions are listed in Source/Cargo.lock. See upstream licenses for serde, serde_json, windows-sys and transitive dependencies.
- [ChineseSimplified.isl](https://github.com/jrsoftware/issrc/blob/is-6_4_3/Files/Languages/Unofficial/ChineseSimplified.isl) retains the translator credits. [Inno Setup](https://jrsoftware.org/isinfo.php) is a separate build tool.
- VB-CABLE and Codex audio files are not bundled. Obtain VB-CABLE directly from [VB-Audio](https://vb-audio.com/Cable/).
