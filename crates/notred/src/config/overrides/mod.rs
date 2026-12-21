//! Behavior override fragments (`paths.overrides` — poshanka-parity layout).

use std::path::Path;

use notred_core::wire::Urgency;
use notred_core::{EventsPolicy, LoadedEventOverride, OverrideKind};
use serde::Deserialize;

use super::events::EventsConfig;
use crate::error::NotredBinError;

#[derive(Debug, Clone, Deserialize)]
pub struct FragmentConfig {
    #[serde(rename = "override")]
    pub override_meta: OverrideMeta,
    #[serde(default)]
    pub paths: Option<FragmentPaths>,
    #[serde(default)]
    pub events: EventsConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OverrideMeta {
    #[serde(rename = "type")]
    pub kind: OverrideType,
    pub name: Option<String>,
    pub level: Option<UrgencyLevel>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum OverrideType {
    App,
    Urgency,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum UrgencyLevel {
    Low,
    Normal,
    Critical,
}

impl From<UrgencyLevel> for Urgency {
    fn from(level: UrgencyLevel) -> Self {
        match level {
            UrgencyLevel::Low => Urgency::Low,
            UrgencyLevel::Normal => Urgency::Normal,
            UrgencyLevel::Critical => Urgency::Critical,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct FragmentPaths {
    #[serde(default)]
    pub overrides: Vec<String>,
}

impl FragmentConfig {
    /// Load a fragment; unused keys are added to `unknown` as messages.
    pub fn load(path: &Path, unknown: &mut Vec<String>) -> Result<Self, NotredBinError> {
        super::read_toml(path, unknown)
    }
}

/// Build runtime [`EventsPolicy`] from root config + override fragments on disk.
///
/// Keys the fragments don't use are added to `unknown` as messages.
pub fn load_events_policy(
    base_events: &EventsConfig,
    override_paths: &[String],
    config_dir: &Path,
    unknown: &mut Vec<String>,
) -> Result<EventsPolicy, NotredBinError> {
    let overrides = override_paths
        .iter()
        .map(|rel| load_single_override(&config_dir.join(rel), unknown, &mut Vec::new()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(EventsPolicy {
        base: base_events.to_hooks(),
        overrides,
    })
}

/// `chain` holds the fragments that include this one, to stop include cycles
/// (which would otherwise recurse until the stack overflows).
fn load_single_override(
    fragment_path: &Path,
    unknown: &mut Vec<String>,
    chain: &mut Vec<std::path::PathBuf>,
) -> Result<LoadedEventOverride, NotredBinError> {
    let id = std::fs::canonicalize(fragment_path).unwrap_or_else(|_| fragment_path.to_path_buf());
    if chain.contains(&id) {
        return Err(NotredBinError::Config(format!(
            "{}: includes itself (via [paths].overrides)",
            fragment_path.display()
        )));
    }
    let config = FragmentConfig::load(fragment_path, unknown)?;
    let dir = fragment_path.parent().unwrap_or(Path::new(""));

    let kind = match config.override_meta.kind {
        OverrideType::App => {
            let name = config.override_meta.name.ok_or_else(|| {
                NotredBinError::Config(format!(
                    "{}: app override requires `name`",
                    fragment_path.display()
                ))
            })?;
            OverrideKind::App { name }
        }
        OverrideType::Urgency => {
            let level = config.override_meta.level.ok_or_else(|| {
                NotredBinError::Config(format!(
                    "{}: urgency override requires `level`",
                    fragment_path.display()
                ))
            })?;
            OverrideKind::Urgency {
                level: level.into(),
            }
        }
    };

    let nested = config
        .paths
        .as_ref()
        .map(|p| p.overrides.as_slice())
        .unwrap_or(&[])
        .iter()
        .map(|rel| {
            chain.push(id.clone());
            let nested = load_single_override(&dir.join(rel), unknown, chain);
            chain.pop();
            nested
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(LoadedEventOverride {
        kind,
        hooks: config.events.to_hooks(),
        nested,
    })
}

#[cfg(test)]
mod tests;
