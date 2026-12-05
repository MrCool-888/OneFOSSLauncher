use crate::{LauncherError, LauncherResult};
use oneclient_common::paths;
use oneclient_net::RequestClient;
use oneclient_net::{EtagPolicy, fetch_cached};

const CHANGELOG_URL: &str =
    "https://api.github.com/repos/MrCool-888/OneFOSSLauncher/releases?per_page=50";

#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct ChangelogEntry {
    pub version: String,
    pub body: String,
}

#[derive(serde::Deserialize)]
struct GitHubRelease {
    tag_name: String,
    body: Option<String>,
    draft: bool,
    prerelease: bool,
}

#[tracing::instrument(level = "debug", skip(net))]
pub async fn fetch_changelog(net: &RequestClient) -> LauncherResult<Vec<ChangelogEntry>> {
    let cache_path = paths::caches_dir()?.join("onefoss-releases.json");

    let fetched = fetch_cached(net, CHANGELOG_URL, &cache_path, EtagPolicy::CommitNow)
        .await?
        .ok_or_else(|| LauncherError::InvalidSettingsProfile {
            reason: "changelog is unavailable and not cached".to_string(),
        })?;

    let releases: Vec<GitHubRelease> = fetched.json()?;
    Ok(releases
        .into_iter()
        .filter(|release| !release.draft && !release.prerelease)
        .map(|release| ChangelogEntry {
            version: release
                .tag_name
                .strip_prefix('v')
                .unwrap_or(&release.tag_name)
                .to_string(),
            body: release.body.unwrap_or_default(),
        })
        .collect())
}
