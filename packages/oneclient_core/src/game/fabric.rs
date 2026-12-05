use std::path::Path;

use crate::clusters::Cluster;
use oneclient_common::domain::GameLoader;
use oneclient_content::packages::local_manifest::read_jar_mod_id;
use oneclient_db::models::ClusterKind;

const MODS_FOLDER_PROPERTY: &str = "fabric.modsFolder";
const ADD_MODS_PROPERTY: &str = "fabric.addMods";
const LOCAL_COSMETICS_ID: &str = "onefoss_local_cosmetics";
const LOCAL_COSMETICS_JAR: &str = "local-cosmetics/OneFOSSLocalCosmetics.jar";
const SUPPORTED_POLYPLUS_VERSIONS: &[&str] = &["2.5.4", "2.6.0", "2.6.1"];

// version 0.15.0 is required for fabric.modsFolder to work
const MIN_LOADER_VERSION: Version = Version(0, 15, 0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version(u32, u32, u32);

fn parse_version(raw: &str) -> Option<Version> {
    let core = raw.trim().split(['+', '-']).next()?;
    let mut parts = core.split('.');

    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);

    Some(Version(major, minor, patch))
}

#[must_use]
pub fn uses_cluster_mods_folder(
    loader: GameLoader,
    loader_version: Option<&str>,
    custom_args: &str,
) -> bool {
    if !matches!(loader, GameLoader::Fabric | GameLoader::Ornithe) {
        return false;
    }

    if custom_args.contains(MODS_FOLDER_PROPERTY) {
        tracing::info!("launch args already set {MODS_FOLDER_PROPERTY}; leaving the layout alone");
        return false;
    }

    parse_version(loader_version.unwrap_or_default()).is_some_and(|v| v >= MIN_LOADER_VERSION)
}

#[must_use]
pub fn mods_folder_argument(
    loader: GameLoader,
    loader_version: Option<&str>,
    custom_args: &str,
    mods_dir: &Path,
) -> Option<String> {
    if !uses_cluster_mods_folder(loader, loader_version, custom_args) {
        return None;
    }

    Some(format!("-D{MODS_FOLDER_PROPERTY}={}", mods_dir.display()))
}

fn supports_local_cosmetics(loader: GameLoader, minecraft: &str, fabric: &str) -> bool {
    matches!(
        (loader, minecraft),
        (GameLoader::Ornithe, "1.8.9")
            | (
                GameLoader::Fabric,
                "1.21.1" | "1.21.10" | "1.21.11" | "26.1.2" | "26.2" | "26.3"
            )
    ) && parse_version(fabric).is_some_and(|version| {
        let minimum = Version(0, 16, 0);
        version > minimum
            || (version == minimum && !fabric.split('+').next().unwrap_or("").contains('-'))
    })
}

fn system_property<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter().rev().find_map(|arg| {
        let property = arg.strip_prefix("-D")?;
        let (key, value) = property.split_once('=').unwrap_or((property, ""));
        (key == name).then_some(value)
    })
}

pub(super) async fn local_cosmetics_argument(
    cluster: &Cluster,
    minecraft: &str,
    loader_version: Option<&str>,
    game_dir: &Path,
    jvm_args: &[String],
    game_args: &[String],
) -> Option<String> {
    if cluster.kind != ClusterKind::OneClient
        || !supports_local_cosmetics(cluster.mc_loader, minecraft, loader_version?)
    {
        return None;
    }

    // Hand-written mod lists can include a different PolyPlus or add-on.
    if system_property(jvm_args, ADD_MODS_PROPERTY).is_some()
        || game_args.iter().any(|arg| arg == "--fabric.addMods")
        || system_property(jvm_args, "fabric.debug.disableModIds").is_some_and(|ids| {
            ids.split(',')
                .any(|id| matches!(id.trim(), "polyplus" | LOCAL_COSMETICS_ID))
        })
    {
        return None;
    }

    let executable = std::env::current_exe().ok()?;
    let addon = executable.parent()?.join(LOCAL_COSMETICS_JAR);
    let addon_path = addon.to_str()?;
    let path_separator = if cfg!(windows) { ';' } else { ':' };
    if addon_path.contains(path_separator) || !tokio::fs::metadata(&addon).await.ok()?.is_file() {
        return None;
    }

    let mods_dir = if let Some(folder) = system_property(jvm_args, MODS_FOLDER_PROPERTY) {
        game_dir.join(folder)
    } else {
        let game_folder = game_args
            .windows(2)
            .rev()
            .find_map(|pair| (pair[0] == "--gameDir").then_some(pair[1].as_str()));
        game_dir.join(game_folder.unwrap_or(".")).join("mods")
    };
    if !can_add_local_cosmetics(&mods_dir).await {
        return None;
    }

    Some(format!("-D{ADD_MODS_PROPERTY}={addon_path}"))
}

async fn can_add_local_cosmetics(mods_dir: &Path) -> bool {
    let Ok(mut jars) = polyio::read_dir(mods_dir).await else {
        return false;
    };
    let mut found_polyplus = false;
    loop {
        let entry = match jars.next_entry().await {
            Ok(Some(entry)) => entry,
            Ok(None) => return found_polyplus,
            Err(_) => return false,
        };
        let file_name = entry.file_name();
        let file_name = file_name.to_string_lossy();
        let disabled = file_name.ends_with(".jar.disabled");
        if file_name.starts_with('.') || !(file_name.ends_with(".jar") || disabled) {
            continue;
        }
        let path = entry.path();
        let Ok(metadata) = tokio::fs::metadata(&path).await else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt as _;
            const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
            if metadata.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0 {
                continue;
            }
        }
        let Some(candidate) = read_jar_mod_id(&path).await else {
            continue;
        };
        match candidate.id.as_str() {
            LOCAL_COSMETICS_ID => return false,
            "polyplus" if !disabled => {
                if !SUPPORTED_POLYPLUS_VERSIONS
                    .contains(&candidate.version.as_deref().unwrap_or(""))
                {
                    return false;
                }
                found_polyplus = true;
            }
            _ => {}
        }
    }
}

pub async fn drop_stale_remapped_jars<'a>(
    game_dir: &Path,
    mc_version: &str,
    libraries: impl IntoIterator<Item = &'a str>,
) {
    let mappings = libraries
        .into_iter()
        .filter(|name| name.contains("intermediary"))
        .collect::<Vec<_>>()
        .join("\n");
    if mappings.is_empty() {
        return;
    }

    let dir = game_dir.join(".fabric").join("remappedJars");
    let safe_version: String = mc_version
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "-. ".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    let marker = dir.join(format!("oneclient-{safe_version}.mappings"));
    if polyio::read_to_string(&marker).await.ok().as_deref() == Some(mappings.as_str()) {
        return;
    }

    let prefix = format!("minecraft-{safe_version}-");
    if let Ok(mut entries) = polyio::read_dir(&dir).await {
        while let Ok(Some(entry)) = entries.next_entry().await {
            if !entry.file_name().to_string_lossy().starts_with(&prefix) {
                continue;
            }
            if let Err(err) = polyio::remove_dir_all(entry.path()).await {
                tracing::warn!(error = %err, "failed to drop a stale remapped game jar");
                return;
            }
        }
    }

    if polyio::create_dir_all(&dir).await.is_ok()
        && let Err(err) = polyio::write(&marker, mappings).await
    {
        tracing::warn!(error = %err, "failed to record the remapped jar mappings");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_changed_intermediary_drops_the_remapped_game_jar() {
        let root = polyio::testing::ScratchDir::new("remapped_jars");
        let jars = root.path().join(".fabric/remappedJars");
        let cached = jars.join("minecraft-1.8.9-0.20.1/client-intermediary.jar");
        let other = jars.join("minecraft-1.21.11-0.20.1/client-intermediary.jar");
        for jar in [&cached, &other] {
            polyio::create_dir_all(jar.parent().unwrap()).await.unwrap();
            polyio::write(jar, b"jar".as_slice()).await.unwrap();
        }

        let legacy = ["net.legacyfabric:intermediary:1.8.9"];
        drop_stale_remapped_jars(root.path(), "1.8.9", legacy).await;
        assert!(!cached.exists(), "no record yet, the cache is untrusted");

        polyio::create_dir_all(cached.parent().unwrap())
            .await
            .unwrap();
        polyio::write(&cached, b"jar".as_slice()).await.unwrap();
        drop_stale_remapped_jars(root.path(), "1.8.9", legacy).await;
        assert!(cached.exists(), "same intermediary keeps the cache");

        let gen2 = ["net.ornithemc:calamus-intermediary-gen2:1.8.9"];
        drop_stale_remapped_jars(root.path(), "1.8.9", gen2).await;
        assert!(!cached.exists());
        assert!(other.exists(), "other versions are left alone");
    }

    #[test]
    fn versions_compare_by_component_not_by_string() {
        assert!(parse_version("0.9.0") < parse_version("0.15.0"));
        assert!(parse_version("0.16.5") > parse_version("0.15.0"));
        assert_eq!(parse_version("0.15"), Some(Version(0, 15, 0)));
    }

    #[test]
    fn build_metadata_is_ignored() {
        assert_eq!(parse_version("0.16.0+build.1"), Some(Version(0, 16, 0)));
        assert_eq!(parse_version("0.16.0-rc.1"), Some(Version(0, 16, 0)));
    }

    #[test]
    fn only_fabric_and_only_new_enough() {
        assert!(uses_cluster_mods_folder(
            GameLoader::Fabric,
            Some("0.16.5"),
            ""
        ));
        assert!(uses_cluster_mods_folder(
            GameLoader::Ornithe,
            Some("0.16.5"),
            ""
        ));
        assert!(!uses_cluster_mods_folder(
            GameLoader::Fabric,
            Some("0.11.0"),
            ""
        ));

        assert!(!uses_cluster_mods_folder(GameLoader::Fabric, None, ""));

        for loader in [
            GameLoader::Vanilla,
            GameLoader::Forge,
            GameLoader::NeoForge,
            GameLoader::Quilt,
        ] {
            assert!(!uses_cluster_mods_folder(loader, Some("0.16.5"), ""));
        }
    }

    #[test]
    fn local_cosmetics_match_the_add_on_manifest() {
        let manifest: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../local-cosmetics/src/main/resources/fabric.mod.json"
        ))
        .unwrap();
        assert_eq!(manifest["id"], LOCAL_COSMETICS_ID);
        assert_eq!(
            manifest["depends"]["polyplus"],
            serde_json::json!(SUPPORTED_POLYPLUS_VERSIONS)
        );
        let minimum = manifest["depends"]["fabricloader"]
            .as_str()
            .unwrap()
            .strip_prefix(">=")
            .unwrap();
        let versions = manifest["depends"]["minecraft"].as_array().unwrap();
        assert_eq!(versions.len(), 7);
        for minecraft in versions {
            let minecraft = minecraft.as_str().unwrap();
            let loader = if minecraft == "1.8.9" {
                GameLoader::Ornithe
            } else {
                GameLoader::Fabric
            };
            assert!(supports_local_cosmetics(loader, minecraft, minimum));
            assert!(!supports_local_cosmetics(loader, minecraft, "0.15.0"));
        }
        assert!(!supports_local_cosmetics(
            GameLoader::Fabric,
            "1.8.9",
            minimum
        ));
        assert!(!supports_local_cosmetics(
            GameLoader::Fabric,
            "1.21.4",
            minimum
        ));
    }

    #[tokio::test]
    async fn bundled_cosmetics_need_compatible_polyplus_and_no_manual_copy() {
        let mods = polyio::testing::ScratchDir::new("local_cosmetics_mods");
        let polyplus = mods.join("polyplus.jar");
        let manual = mods.join("manually-installed.jar");

        assert!(!can_add_local_cosmetics(mods.path()).await);
        write_mod(&polyplus, "polyplus", "0.0.1").await;
        assert!(!can_add_local_cosmetics(mods.path()).await);
        for version in SUPPORTED_POLYPLUS_VERSIONS {
            write_mod(&polyplus, "polyplus", version).await;
            assert!(can_add_local_cosmetics(mods.path()).await);
        }
        write_mod(&manual, LOCAL_COSMETICS_ID, "0.1.0").await;
        assert!(!can_add_local_cosmetics(mods.path()).await);
        let disabled = manual.with_extension("jar.disabled");
        tokio::fs::rename(&manual, &disabled).await.unwrap();
        assert!(!can_add_local_cosmetics(mods.path()).await);
        tokio::fs::remove_file(&disabled).await.unwrap();
        assert!(can_add_local_cosmetics(mods.path()).await);
        tokio::fs::rename(&polyplus, polyplus.with_extension("jar.disabled"))
            .await
            .unwrap();
        assert!(!can_add_local_cosmetics(mods.path()).await);
    }

    async fn write_mod(path: &Path, id: &str, version: &str) {
        let manifest =
            serde_json::to_vec(&serde_json::json!({ "id": id, "version": version })).unwrap();
        let file = tokio::fs::File::create(path).await.unwrap();
        let mut zip = async_zip::tokio::write::ZipFileWriter::with_tokio(file);
        let entry = async_zip::ZipEntryBuilder::new(
            "fabric.mod.json".into(),
            async_zip::Compression::Stored,
        );
        zip.write_entry_whole(entry, &manifest).await.unwrap();
        zip.close().await.unwrap();
    }

    #[test]
    fn a_user_set_property_takes_the_whole_layout_with_it() {
        let dir = Path::new("/clusters/one/mods");
        let mine = "-Dfabric.modsFolder=/elsewhere";

        assert!(mods_folder_argument(GameLoader::Fabric, Some("0.16.5"), "-Xmx4G", dir).is_some());

        assert!(!uses_cluster_mods_folder(
            GameLoader::Fabric,
            Some("0.16.5"),
            mine
        ));
        assert!(mods_folder_argument(GameLoader::Fabric, Some("0.16.5"), mine, dir).is_none());
    }
}
