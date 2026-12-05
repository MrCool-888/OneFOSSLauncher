use std::time::Duration;

use oneclient_events::{Choice, EventBus, Prompt};
use semver::Version;
use serde::Deserialize;
use uuid::Uuid;

use crate::constants::{RELEASES_API, RELEASES_URL};
use crate::i18n::{t, tf};

pub const UPDATE_CHOICE_INSTALL: &str = "update.install";

enum UpdateAnswer {
    Install,
}

fn update_prompt(version: &str) -> Prompt<UpdateAnswer> {
    Prompt::new(
        t("oneclient.updater.available.title"),
        tf("oneclient.updater.prompt.body", &[&version]),
    )
    .option(
        Choice::primary(UPDATE_CHOICE_INSTALL, t("oneclient.updater.prompt.install")),
        UpdateAnswer::Install,
    )
    .dismiss(t("oneclient.updater.prompt.not_now"))
}

const PROGRESS_STEP: u64 = 256 * 1024;

pub fn spawn_update_check(events: EventBus) {
    tokio::spawn(async move {
        if let Err(err) = run_check(events).await {
            tracing::warn!("update check failed: {err:#}");
        }
    });
}

/// Debug-only drives the full auto-update UX
pub fn spawn_simulated_update() {
    tokio::spawn(async move {
        if let Err(err) = run_simulated_update().await {
            tracing::warn!("simulated update failed: {err:#}");
        }
    });
}

async fn run_simulated_update() -> anyhow::Result<()> {
    const FAKE_VERSION: &str = "9999.9999.9999";
    const FAKE_TOTAL: u64 = 48 * 1024 * 1024;

    let events = crate::launcher::state()?.services.events.clone();

    if events.ask(update_prompt(FAKE_VERSION)).await?.is_none() {
        tracing::info!("user declined simulated update");
        return Ok(());
    }

    let progress_id = Uuid::new_v4();
    let label = tf("oneclient.updater.downloading", &[&FAKE_VERSION]);

    let mut downloaded = 0u64;
    events.progress(progress_id, &label, downloaded, FAKE_TOTAL);
    while downloaded < FAKE_TOTAL {
        downloaded = (downloaded + PROGRESS_STEP * 8).min(FAKE_TOTAL);
        events.progress(progress_id, &label, downloaded, FAKE_TOTAL);
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }

    events.finish_progress(
        progress_id,
        t("oneclient.updater.finished.title"),
        tf("oneclient.updater.finished.body", &[&FAKE_VERSION]),
    );

    Ok(())
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
}

async fn run_check(events: EventBus) -> anyhow::Result<()> {
    let response = reqwest::Client::builder()
        .user_agent(concat!("OneFOSSLauncher/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(10))
        .build()?
        .get(RELEASES_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?;

    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(());
    }

    let release: GitHubRelease = response.error_for_status()?.json().await?;
    let current = Version::parse(env!("CARGO_PKG_VERSION"))?;
    if let Some(version) = newer_version(&current, &release.tag_name)? {
        notify_manual_update(&events, &version.to_string());
    }
    Ok(())
}

fn newer_version(current: &Version, tag: &str) -> Result<Option<Version>, semver::Error> {
    let candidate = Version::parse(tag.strip_prefix('v').unwrap_or(tag))?;
    Ok(candidate
        .cmp_precedence(current)
        .is_gt()
        .then_some(candidate))
}

fn notify_manual_update(events: &EventBus, version: &str) {
    events
        .notify(t("oneclient.updater.available.title"))
        .body(tf(
            "oneclient.updater.manual.body",
            &[&version, &RELEASES_URL],
        ))
        .link(RELEASES_URL)
        .send();
}

/// Debug-only shows the GitHub release notification
pub fn simulate_manual_update_toast() {
    match crate::launcher::state() {
        Ok(state) => notify_manual_update(&state.services.events, "9999.9999.9999"),
        Err(err) => tracing::warn!("simulated update toast failed: {err:#}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_tags_only_offer_newer_versions() {
        let current = Version::new(2, 14, 2);
        assert_eq!(
            newer_version(&current, "v2.14.3").unwrap(),
            Some(Version::new(2, 14, 3))
        );
        assert_eq!(newer_version(&current, "2.14.2").unwrap(), None);
        assert_eq!(newer_version(&current, "v2.14.2+rebuild").unwrap(), None);
        assert_eq!(newer_version(&current, "v2.14.1").unwrap(), None);
        assert!(newer_version(&current, "nightly").is_err());
    }
}
