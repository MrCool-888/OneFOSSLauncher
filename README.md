# OneFOSSLauncher

An open-source Minecraft launcher with an upsell-free Wardrobe. OneFOSSLauncher is an independent fork of Polyfrost’s [OneLauncher](https://github.com/Polyfrost/OneLauncher).

## Download for Windows

Download and run the Windows x64 Setup EXE from [GitHub Releases](https://github.com/MrCool-888/OneFOSSLauncher/releases/latest).

The release build uses `%APPDATA%\Polyfrost\OneClientClean` for launcher settings by default. Minecraft data can be stored in a folder you choose during setup.

## Wardrobe

- **Cosmetics** lets you equip items from your Minecraft and Poly+ inventories and manage your skins and outfits.
- **Catalog** lets you preview public Poly+ cosmetics. The launcher removes prices, featured bundles, the cart, checkout, and the automatic search popover.
- Polyfrost’s service handles account ownership for Poly+ cosmetics. Catalog previews are local to the launcher.

You can also manage Minecraft instances, import modpacks, and browse mods, resource packs, and shaders.

## Local cosmetics in Minecraft

Windows Setup includes the OneFOSS Local Cosmetics add-on. It loads automatically on the seven bundled profiles with a supported PolyPlus version enabled. In a Minecraft world, run `/polyplus local bundles` to find the folder for your cosmetic ZIPs. Your equipped bundles appear on your own Minecraft client. [Supported profiles and commands](local-cosmetics/README.md)

## Updates

OneFOSSLauncher checks this repository’s latest stable GitHub release at startup. A newer version brings up a notification with a link to the release page. Run the new Setup EXE to update. The launcher’s changelog also reads from this repository’s releases.

## Build from source

Use Rust 1.97 or later. On Windows, install the MSVC C++ build tools and a Windows SDK.

```sh
git clone https://github.com/MrCool-888/OneFOSSLauncher.git
cd OneFOSSLauncher
cargo run --locked -p oneclient_app
```

To build an optimized executable:

```sh
cargo build --locked --release -p oneclient_app
```

On Windows, Cargo writes the executable to `target/release/oneclient_app.exe`. Development builds use the separate `OneClientClean-dev` settings directory.

### Build a Windows Setup EXE

After building the release executable, run these commands on Windows with PowerShell 7, Python, JDK 25, and the Visual C++ build tools installed. Set `JAVA_HOME` to the JDK 25 directory or pass its path via `-JdkHome`.

```powershell
cargo install cargo-packager --version 0.11.8 --locked
pwsh -File distribution/windows/build-setup.ps1
```

The versioned Setup EXE is written to `target/windows-setup/`. It installs for the current Windows user and includes the Visual C++ runtime and the local cosmetics add-on. Pushing a version tag builds the same installer and attaches it to a GitHub release draft.

## Contributing

Open pull requests against the fork. For bug fixes, include the launcher version, operating system, and steps to reproduce the issue. [Development guidelines](CONTRIBUTING.md)

## License and credits

The launcher source is licensed under [GPL-3.0-only](LICENSE). Polyfrost and its contributors created the upstream launcher. See [ATTRIBUTION.md](ATTRIBUTION.md) for third-party notices.
