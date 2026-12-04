use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::cloud::{CloudAuthConfig, RemoteFormatHint};
use crate::config::{
    legacy_native_config_path, migrate_file_if_needed, native_config_path, AppConfig,
};
use crate::sftp::SftpAuthConfig;

const KEYCHAIN_SERVICE: &str = "SimpleSeismicViewer";
const LEGACY_KEYCHAIN_SERVICE: &str = "ViscopuppyViewer";

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum ProfileKind {
    S3,
    Gcs,
    Http,
    Sftp,
}

impl ProfileKind {
    pub fn label(self) -> &'static str {
        match self {
            ProfileKind::S3 => "S3",
            ProfileKind::Gcs => "GCS",
            ProfileKind::Http => "HTTP(S)",
            ProfileKind::Sftp => "SSH / SFTP",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionProfile {
    pub id: String,
    pub name: String,
    pub kind: ProfileKind,
    #[serde(default)]
    pub uri: String,
    #[serde(default)]
    pub endpoint: String,
    #[serde(default)]
    pub region: String,
    #[serde(default)]
    pub access_key_id: String,
    #[serde(default)]
    pub service_account_path: String,
    #[serde(default)]
    pub allow_http: bool,
    #[serde(default)]
    pub skip_signature: bool,
    #[serde(default)]
    pub virtual_hosted_style: bool,
    #[serde(default)]
    pub sftp_host: String,
    #[serde(default)]
    pub sftp_user: String,
    #[serde(default)]
    pub sftp_port: Option<u16>,
    #[serde(default)]
    pub sftp_identity_file: String,
    #[serde(default)]
    pub sftp_proxy_jump: String,
    #[serde(default)]
    pub sftp_ssh_config_path: String,
    #[serde(default)]
    pub sftp_remote_path: String,
    #[serde(default)]
    pub has_keychain_secret: bool,
}

impl ConnectionProfile {
    pub fn from_cloud_auth(id: String, name: String, kind: ProfileKind, cfg: &CloudAuthConfig) -> Self {
        Self {
            id,
            name,
            kind,
            uri: cfg.uri.trim().to_string(),
            endpoint: cfg.endpoint.trim().to_string(),
            region: cfg.region.trim().to_string(),
            access_key_id: cfg.access_key_id.trim().to_string(),
            service_account_path: cfg.service_account_path.trim().to_string(),
            allow_http: cfg.allow_http,
            skip_signature: cfg.skip_signature,
            virtual_hosted_style: cfg.virtual_hosted_style,
            sftp_host: String::new(),
            sftp_user: String::new(),
            sftp_port: None,
            sftp_identity_file: String::new(),
            sftp_proxy_jump: String::new(),
            sftp_ssh_config_path: String::new(),
            sftp_remote_path: String::new(),
            has_keychain_secret: !cfg.secret_access_key.trim().is_empty(),
        }
    }

    pub fn from_sftp_auth(id: String, name: String, cfg: &SftpAuthConfig) -> Self {
        Self {
            id,
            name,
            kind: ProfileKind::Sftp,
            uri: cfg.folder_uri(),
            endpoint: String::new(),
            region: String::new(),
            access_key_id: String::new(),
            service_account_path: String::new(),
            allow_http: false,
            skip_signature: false,
            virtual_hosted_style: false,
            sftp_host: cfg.host.trim().to_string(),
            sftp_user: cfg.user.trim().to_string(),
            sftp_port: cfg.port,
            sftp_identity_file: cfg.identity_file.trim().to_string(),
            sftp_proxy_jump: cfg.proxy_jump.trim().to_string(),
            sftp_ssh_config_path: cfg.ssh_config_path.trim().to_string(),
            sftp_remote_path: cfg.normalized_remote_path(),
            has_keychain_secret: false,
        }
    }

    pub fn to_cloud_auth(&self, secret_from_keychain: Option<String>) -> CloudAuthConfig {
        CloudAuthConfig {
            uri: self.uri.clone(),
            format: RemoteFormatHint::Auto,
            endpoint: self.endpoint.clone(),
            region: self.region.clone(),
            access_key_id: self.access_key_id.clone(),
            secret_access_key: secret_from_keychain.unwrap_or_default(),
            service_account_path: self.service_account_path.clone(),
            allow_http: self.allow_http,
            skip_signature: self.skip_signature,
            virtual_hosted_style: self.virtual_hosted_style,
        }
    }

    pub fn to_sftp_auth(&self) -> SftpAuthConfig {
        SftpAuthConfig {
            host: self.sftp_host.clone(),
            user: self.sftp_user.clone(),
            port: self.sftp_port,
            identity_file: self.sftp_identity_file.clone(),
            proxy_jump: self.sftp_proxy_jump.clone(),
            ssh_config_path: self.sftp_ssh_config_path.clone(),
            remote_path: self.sftp_remote_path.clone(),
        }
    }

    pub fn folder_uri(&self) -> String {
        if self.kind == ProfileKind::Sftp {
            self.to_sftp_auth().folder_uri()
        } else {
            AppConfig::folder_key_from_uri(&self.uri)
        }
    }

    pub fn auth_summary(&self) -> &'static str {
        match self.kind {
            ProfileKind::S3 => {
                if self.has_keychain_secret {
                    "Keychain secret"
                } else if !self.access_key_id.is_empty() {
                    "Access key (no secret saved)"
                } else if self.skip_signature {
                    "Anonymous"
                } else {
                    "~/.aws/credentials or env"
                }
            }
            ProfileKind::Gcs => {
                if !self.service_account_path.is_empty() {
                    "Service Account JSON"
                } else if self.skip_signature {
                    "Anonymous / Emulator"
                } else {
                    "GCP ADC"
                }
            }
            ProfileKind::Http => "Direct HTTP(S)",
            ProfileKind::Sftp => {
                if !self.sftp_ssh_config_path.is_empty() {
                    "Custom SSH config"
                } else {
                    "~/.ssh/config / ssh-agent"
                }
            }
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ProfileStore {
    pub profiles: Vec<ConnectionProfile>,
}

impl ProfileStore {
    pub fn native_profiles_path() -> Option<PathBuf> {
        native_config_path().map(|p| p.with_file_name("profiles.json"))
    }

    pub fn load_from_path(path: &Path) -> Self {
        let Ok(text) = fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str(&text).unwrap_or_default()
    }

    pub fn load() -> Self {
        let Some(path) = Self::native_profiles_path() else {
            return Self::default();
        };
        if let Some(legacy) = legacy_native_config_path().map(|p| p.with_file_name("profiles.json"))
        {
            migrate_file_if_needed(&legacy, &path);
        }
        Self::load_from_path(&path)
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create config dir: {e}"))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize profiles: {e}"))?;
        fs::write(path, json).map_err(|e| format!("Failed to write {}: {e}", path.display()))
    }

    pub fn save(&self) -> Result<(), String> {
        let Some(path) = Self::native_profiles_path() else {
            return Err("Could not determine profile storage directory".to_string());
        };
        self.save_to_path(&path)
    }

    pub fn upsert(&mut self, profile: ConnectionProfile) {
        if let Some(existing) = self.profiles.iter_mut().find(|p| p.id == profile.id) {
            *existing = profile;
        } else if let Some(existing) = self
            .profiles
            .iter_mut()
            .find(|p| p.kind == profile.kind && p.name.eq_ignore_ascii_case(&profile.name))
        {
            *existing = profile;
        } else {
            self.profiles.push(profile);
        }
    }

    pub fn remove(&mut self, id: &str) {
        self.profiles.retain(|p| p.id != id);
    }

    pub fn find_by_folder_uri(&self, uri: &str) -> Option<&ConnectionProfile> {
        let target = AppConfig::folder_key_from_uri(uri);
        self.profiles
            .iter()
            .find(|p| AppConfig::folder_key_from_uri(&p.folder_uri()) == target)
    }

    pub fn make_profile_id(kind: ProfileKind, name: &str) -> String {
        let slug: String = name
            .trim()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
            .collect();
        format!("{}_{}", kind.label().to_ascii_lowercase().replace(['/', ' ', '(', ')'], "_"), slug)
    }
}

fn keychain_account(profile_id: &str) -> String {
    format!("profile:{profile_id}:s3_secret")
}

pub fn store_profile_secret(profile_id: &str, secret: &str) -> Result<(), String> {
    let trimmed = secret.trim();
    if trimmed.is_empty() {
        delete_profile_secret(profile_id);
        return Ok(());
    }
    let entry = keyring::Entry::new(KEYCHAIN_SERVICE, &keychain_account(profile_id))
        .map_err(|e| format!("OS Keychain init failed: {e}"))?;
    entry
        .set_password(trimmed)
        .map_err(|e| format!("OS Keychain save failed: {e}"))
}

pub fn load_profile_secret(profile_id: &str) -> Option<String> {
    let account = keychain_account(profile_id);
    if let Ok(entry) = keyring::Entry::new(KEYCHAIN_SERVICE, &account) {
        if let Ok(secret) = entry.get_password() {
            if !secret.is_empty() {
                return Some(secret);
            }
        }
    }
    let legacy_entry = keyring::Entry::new(LEGACY_KEYCHAIN_SERVICE, &account).ok()?;
    let secret = legacy_entry.get_password().ok().filter(|s| !s.is_empty())?;
    // One-time migration from legacy Keychain service name.
    if let Ok(new_entry) = keyring::Entry::new(KEYCHAIN_SERVICE, &account) {
        let _ = new_entry.set_password(&secret);
    }
    Some(secret)
}

pub fn delete_profile_secret(profile_id: &str) {
    let account = keychain_account(profile_id);
    for service in [KEYCHAIN_SERVICE, LEGACY_KEYCHAIN_SERVICE] {
        if let Ok(entry) = keyring::Entry::new(service, &account) {
            let _ = entry.delete_credential();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_json_round_trip_never_writes_secrets() {
        let secret = "SUPER_SECRET_KEY_VALUE_12345";
        let s3_cfg = CloudAuthConfig {
            uri: "s3://seismic-bucket/sub/".to_string(),
            endpoint: "https://storage.yandexcloud.net".to_string(),
            region: "ru-central1".to_string(),
            access_key_id: "YCAJE_PUBLIC_ID".to_string(),
            secret_access_key: secret.to_string(),
            ..Default::default()
        };
        let p_s3 = ConnectionProfile::from_cloud_auth(
            "s3_yc".to_string(),
            "Yandex Prod".to_string(),
            ProfileKind::S3,
            &s3_cfg,
        );
        assert!(p_s3.has_keychain_secret);

        let sftp_cfg = SftpAuthConfig {
            host: "viscopuppy-hpc".to_string(),
            ssh_config_path: "test-infra/ssh/config".to_string(),
            remote_path: "/lustre/seismic/s3".to_string(),
            ..Default::default()
        };
        let p_sftp = ConnectionProfile::from_sftp_auth(
            "sftp_hpc".to_string(),
            "HPC ProxyJump".to_string(),
            &sftp_cfg,
        );

        let store = ProfileStore {
            profiles: vec![p_s3, p_sftp],
        };
        let json = serde_json::to_string_pretty(&store).unwrap();
        assert!(!json.contains(secret), "secret leaked into JSON:\n{json}");
        assert!(json.contains("YCAJE_PUBLIC_ID"));
        assert!(json.contains("viscopuppy-hpc"));

        let back: ProfileStore = serde_json::from_str(&json).unwrap();
        assert_eq!(back.profiles.len(), 2);
        assert_eq!(back.profiles[0].folder_uri(), "s3://seismic-bucket/sub/");
        assert_eq!(back.profiles[1].folder_uri(), "sftp://viscopuppy-hpc/lustre/seismic/s3/");
        assert!(store.find_by_folder_uri("s3://seismic-bucket/sub").is_some());
    }
}
