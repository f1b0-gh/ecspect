use super::{files, invalid};
use crate::{
    Error,
    catalogue::Kind,
    dataset::{Release, release_version},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plan {
    pub format_version: u32,
    pub base_release: String,
    pub base_catalogue_version: String,
    pub base_sha256: String,
    pub catalogue_version: String,
    pub packages: Vec<Selected>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Selected {
    pub manifest: String,
    pub sha256: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Manifest {
    pub format_version: u32,
    pub id: String,
    pub version: String,
    pub maintainer: String,
    pub compatibility: Compatibility,
    pub dependencies: Vec<Dependency>,
    pub files: BTreeMap<String, File>,
    pub ownership: Ownership,
    #[serde(default)]
    pub deprecations: Vec<Deprecation>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Compatibility {
    pub catalogue_version: String,
    pub ecs_version: String,
    pub ocsf_version: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Dependency {
    pub id: String,
    pub version: String,
    pub manifest_sha256: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct File {
    pub sha256: String,
    #[serde(default, deserialize_with = "present")]
    pub entry: Option<Entry>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Entry {
    pub id: String,
    pub kind: Kind,
}
fn present<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Entry>, D::Error> {
    Entry::deserialize(d).map(Some)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Ownership {
    pub objects: Vec<String>,
    pub profiles: Vec<String>,
    pub fields: Vec<String>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Deprecation {
    pub field: String,
    pub replacement: String,
    pub since: String,
    pub reason: String,
    pub migration: Migration,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Migration {
    pub kind: MigrationKind,
    pub detail: String,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case", try_from = "String")]
pub enum MigrationKind {
    Identity,
    Manual,
}
impl TryFrom<String> for MigrationKind {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "identity" => Ok(Self::Identity),
            "manual" => Ok(Self::Manual),
            _ => Err("migration kind must be identity or manual".into()),
        }
    }
}
pub(super) fn sha(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn snake(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
pub(super) fn package_id(value: &str) -> bool {
    value.len() <= 128 && value.split('.').all(snake)
}
fn version(value: &str) -> bool {
    let parts: Vec<_> = value.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| {
            !p.is_empty()
                && p.len() <= 16
                && p.bytes().all(|b| b.is_ascii_digit())
                && (p.len() == 1 || !p.starts_with('0'))
        })
}
fn field(value: &str) -> bool {
    value.len() <= 512
        && value.split('.').all(|s| {
            !s.is_empty()
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'@'))
        })
}
fn unique(values: &[String], valid: impl Fn(&str) -> bool) -> bool {
    let mut seen = BTreeSet::new();
    values.iter().all(|v| valid(v) && seen.insert(v))
}
impl Plan {
    pub fn check(&self) -> Result<(), Error> {
        let mut names = BTreeSet::new();
        if self.format_version != 1
            || !sha(&self.base_sha256)
            || self.base_release.is_empty()
            || self.base_release.len() > 512
            || self.base_catalogue_version.len() > 128
            || !release_version(&self.base_catalogue_version)
            || self.catalogue_version.len() > 128
            || !release_version(&self.catalogue_version)
            || self.catalogue_version == self.base_catalogue_version
            || self.packages.is_empty()
            || self.packages.len() > 64
            || self.packages.iter().any(|s| {
                !files::relative(&s.manifest)
                    || !s.manifest.ends_with(".ncl")
                    || !sha(&s.sha256)
                    || !names.insert(&s.manifest)
            })
        {
            return Err(invalid(
                "invalid package plan, exact base/candidate versions, unique manifests or pins",
            ));
        }
        Ok(())
    }
}
impl Manifest {
    pub fn check(&self, base: &Release, manifest_name: &str) -> Result<(), Error> {
        let mut entries = BTreeSet::new();
        if self.format_version != 1
            || !package_id(&self.id)
            || !version(&self.version)
            || self.maintainer.trim().is_empty()
            || self.maintainer.len() > 4096
            || self.compatibility.catalogue_version != base.version()
            || self.compatibility.ecs_version != base.ecs_version()
            || self.compatibility.ocsf_version != base.ocsf_version()
            || self.files.is_empty()
            || self.files.len() > 8192
            || self.dependencies.len() > 64
            || !unique(&self.ownership.objects, snake)
            || !unique(&self.ownership.profiles, snake)
            || !unique(&self.ownership.fields, field)
            || (self.ownership.objects.is_empty() && self.ownership.profiles.is_empty())
        {
            return Err(invalid(
                "invalid package identity, compatibility, inventory or ownership declarations",
            ));
        }
        let mut dependencies = BTreeSet::new();
        for d in &self.dependencies {
            if !package_id(&d.id)
                || !version(&d.version)
                || !sha(&d.manifest_sha256)
                || !dependencies.insert(&d.id)
            {
                return Err(invalid("unique exact package dependencies required"));
            }
        }
        for (path, file) in &self.files {
            if !files::relative(path) || path == manifest_name || !sha(&file.sha256) {
                return Err(invalid(
                    "safe payload path distinct from manifest and exact hash required",
                ));
            }
            if let Some(entry) = &file.entry {
                let prefix = match entry.kind {
                    Kind::ExtensionObject => "objects/extensions/",
                    Kind::Profile => "profiles/",
                    _ => {
                        return Err(invalid(
                            "only additive objects and profiles can be installed",
                        ));
                    }
                };
                if !path.ends_with(".ncl")
                    || !entry.id.starts_with(prefix)
                    || !files::relative(&entry.id)
                    || entry.id.len() > 512
                    || !entries.insert(&entry.id)
                {
                    return Err(invalid("unique additive Nickel entry required"));
                }
            }
        }
        let mut deprecated = BTreeSet::new();
        for d in &self.deprecations {
            if !self.ownership.fields.contains(&d.field)
                || !deprecated.insert(&d.field)
                || !field(&d.replacement)
                || d.field == d.replacement
                || d.since.len() > 128
                || !release_version(&d.since)
                || d.reason.trim().is_empty()
                || d.reason.len() > 4096
                || d.migration.detail.trim().is_empty()
                || d.migration.detail.len() > 4096
            {
                return Err(invalid("invalid, duplicate or unowned field deprecation"));
            }
        }
        Ok(())
    }
}
