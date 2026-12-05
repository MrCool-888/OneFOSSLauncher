# OneFOSS Local Cosmetics

This client-side Minecraft add-on equips local cosmetic bundles for your own character. Use bundles you created or have permission to reuse. The selected look is rendered on your screen using PolyPlus’s local renderer.

## Install

OneFOSSLauncher’s Windows Setup includes the add-on and loads it automatically on the seven bundled profiles with PolyPlus 2.5.4, 2.6.0, or 2.6.1 enabled.

| Minecraft | Loader |
| --- | --- |
| 1.8.9 | Ornithe |
| 1.21.1, 1.21.10, 1.21.11, 26.1.2, 26.2, 26.3 | Fabric |

For a manual installation, build the JAR below and copy `OneFOSSLocalCosmetics-0.1.1.jar` into the profile’s `mods` folder alongside PolyPlus and its dependencies. If you previously installed a copy, the launcher respects its enabled or disabled setting. Remove the old JAR from the profile’s `mods` folder if you want Setup to manage the add-on.

## Equip a local bundle

1. Run `/polyplus local bundles` in a world. This creates and shows the `onefoss-local-cosmetics` folder in that profile’s game directory.
2. Put your cosmetic bundle ZIPs in that folder. For a simple cape, make a ZIP named `my-cape.zip` containing your own cape texture as `cape.png`.
3. Run `/polyplus local load my-cape cape`. For bundles with a manifest, `/polyplus local load <bundle>` uses the slot declared by the bundle when possible. Use the command suggestions for slot names.
4. Use `/polyplus local play <bundle>` for a loaded local emote and `/polyplus local clear` to remove your local look. Load the bundles again in a new game session.

The add-on supports up to 16 MiB per ZIP and up to 64 MiB expanded per bundle.

## Build

Run `python local-cosmetics/build.py --jdk-home <path-to-jdk-25>` from the repo root. The build checks the dependency hashes and runs the local bundle tests. The JAR is written to `target/local-cosmetics/`.
