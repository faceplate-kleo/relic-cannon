use crate::data_dragon::bundle::Bundle;
use crate::data_dragon::client::Client;
use crate::data_dragon::error::DataDragonError;
use crate::data_dragon::json_helpers::*;
use log::{debug, info};
use serde::Deserialize;

pub enum Version {
    Latest,
    Fixed(String),
}

impl Version {
    fn to_string(&self) -> String {
        match self {
            Version::Latest => "latest".to_string(),
            Version::Fixed(s) => s.clone(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(transparent)]
struct VersionManifest {
    versions: Vec<String>,
}

impl Default for Version {
    fn default() -> Self {
        Self::Latest
    }
}

pub struct Updater {
    version: Version,
    client: Client,
    last_manifest: Option<VersionManifest>,
}

impl Updater {
    pub fn new() -> Self {
        Self {
            version: Version::default(),
            client: Client::new(),
            last_manifest: None,
        }
    }

    pub async fn new_fixed(fixed_version: Version) -> Result<Self, DataDragonError> {
        let mut new = Self {
            version: fixed_version,
            client: Client::new(),
            last_manifest: None,
        };
        new.verify_version().await?;
        Ok(new)
    }

    pub async fn verify_version(&mut self) -> Result<(), DataDragonError> {
        debug!(
            "Verifying configured Data Dragon bundle version \"{}\"",
            self.version.to_string()
        );
        if matches!(self.version, Version::Latest) {
            return Ok(());
        }
        let versions_raw = self.get_version_manifest().await?;

        if !(versions_raw.versions.contains(&self.version.to_string())) {
            return Err(DataDragonError::VersionNotFound(self.version.to_string()));
        }
        Ok(())
    }

    pub async fn get_latest_version(&mut self) -> Result<Version, DataDragonError> {
        debug!("Fetching tag of latest Data Dragon version");
        let versions_raw = self.get_version_manifest().await?;
        match versions_raw.versions.first() {
            Some(ver) => {
                debug!("Found version {}", ver);
                Ok(Version::Fixed(ver.clone()))
            }
            None => Err(DataDragonError::VersionNotFound("latest".to_string())),
        }
    }

    async fn canonicalize_version(&mut self) -> Result<String, DataDragonError> {
        Ok(match &self.version {
            Version::Latest => self.get_latest_version().await?.to_string(),
            Version::Fixed(s) => s.clone(),
        })
    }

    async fn get_version_manifest(&mut self) -> Result<VersionManifest, DataDragonError> {
        // TODO invalidate this at some point
        if self.last_manifest.is_some() {
            return Ok(self.last_manifest.clone().unwrap());
        }

        info!("No version manifest loaded. Downloading versions...");
        let versions_raw: VersionManifest =
            serde_json::from_value(self.client.api("versions.json").await?)?;

        self.last_manifest = Some(versions_raw.clone());
        Ok(versions_raw)
    }

    async fn download_assets(&mut self) -> Result<Bundle, DataDragonError> {
        let canonical_version = self.canonicalize_version().await?;
        let url = self
            .client
            .endpoint(&format!("cdn/dragontail-{}.tgz", canonical_version));
        let archive = arkiv::Archive::download(url)?;
        archive.try_into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn verify_current_latest_version() {
        let tgt_ver = Version::Fixed("16.4.1".to_string());
        let _ = Updater::new_fixed(tgt_ver).await.unwrap();
    }
}
