use crate::config::{Config, IVerge};
use anyhow::Result;
use clash_verge_draft::SharedDraft;
use serde_yaml_ng::Mapping;
use tokio::sync::MutexGuard;

pub async fn patch_clash(patch: &Mapping) -> Result<()> {
    let config_write = Config::try_lock_config_write()?;
    let mut effects = super::effects::clash_effects(patch);
    if let Some(level) = patch.get("log-level").and_then(serde_yaml_ng::Value::as_str) {
        let memory_only = Config::clash().await.data_arc().core_log_memory_only();
        if memory_only != (level == "info-memory") {
            effects.before_commit.clear();
            effects.before_commit.insert(super::effects::Effect::RestartCore);
        }
    }
    super::executor::apply(
        &config_write,
        super::executor::Patch::Clash(patch),
        effects,
    )
    .await
}

/// TUN patches do not always produce a Run State transition, so reconciliation is explicit.
pub async fn patch_verge(patch: &IVerge, not_save_file: bool) -> Result<()> {
    if crate::utils::dirs::is_portable() {
        anyhow::ensure!(patch.enable_auto_launch != Some(true), "Portable mode does not register autostart");
        anyhow::ensure!(patch.auto_check_update != Some(true), "Portable mode uses manual ZIP replacement for updates");
        anyhow::ensure!(
            patch.enable_tun_mode != Some(true) || crate::core::runstate::RUN_STATE.state().is_admin,
            "Portable mode requires administrator privileges to use TUN; it does not install the Service"
        );
    }
    apply_verge_patch(patch, not_save_file).await?;
    if patch.enable_tun_mode.is_some() {
        super::reconcile_tun_availability().await;
    }
    Ok(())
}

pub(super) async fn apply_verge_patch(patch: &IVerge, not_save_file: bool) -> Result<()> {
    let config_write = Config::lock_config_write().await;
    apply_verge_patch_locked(&config_write, patch, not_save_file).await
}

/// Apply a patch with the shared configuration write lock already held.
/// Callers must pass the guard returned by [`Config::lock_config_write`].
pub(super) async fn apply_verge_patch_locked(
    _config_write: &MutexGuard<'_, ()>,
    patch: &IVerge,
    not_save_file: bool,
) -> Result<()> {
    super::executor::apply(
        _config_write,
        super::executor::Patch::Verge {
            patch,
            persist: !not_save_file,
        },
        super::effects::verge_effects(patch),
    )
    .await
}

pub async fn fetch_verge_config() -> Result<SharedDraft<IVerge>> {
    let draft = Config::verge().await;
    let data = draft.data_arc();
    Ok(data)
}

pub(crate) fn tailscale_route_conflicts(settings: &crate::config::tailscale::TailscaleSettings) -> Result<Vec<String>> {
    use network_interface::{NetworkInterface, NetworkInterfaceConfig as _};

    let routes = settings.networks()?;
    let mut conflicts = std::collections::BTreeSet::new();
    for interface in NetworkInterface::show()? {
        for addr in interface.addr {
            let local = addr
                .netmask()
                .and_then(|mask| ipnet::IpNet::with_netmask(addr.ip(), mask).ok())
                .unwrap_or_else(|| addr.ip().into())
                .trunc();
            for route in &routes {
                if route.contains(&local) || local.contains(route) {
                    conflicts.insert(format!("{route} · {} ({local})", interface.name));
                }
            }
        }
    }
    Ok(conflicts.into_iter().collect())
}
