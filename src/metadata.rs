use anyhow::{Context, Result};
use serde_json::Value;

use crate::model::{BootVersion, Dependency};

const METADATA_URL: &str = "https://start.spring.io/metadata/client";

pub fn fetch_metadata() -> Result<InitializrMetadata> {
    let response = reqwest::blocking::get(METADATA_URL).context("failed to fetch metadata")?;
    if !response.status().is_success() {
        anyhow::bail!("metadata endpoint returned {}", response.status());
    }

    let body = response.text().context("failed to read metadata response")?;
    let value: Value = serde_json::from_str(&body).context("failed to parse metadata response")?;
    Ok(InitializrMetadata {
        dependencies: parse_dependencies(&value)?,
        boot_versions: parse_boot_versions(&value)?,
    })
}

pub struct InitializrMetadata {
    pub dependencies: Vec<Dependency>,
    pub boot_versions: Vec<BootVersion>,
}

fn parse_dependencies(value: &Value) -> Result<Vec<Dependency>> {
    let groups = value
        .get("dependencies")
        .and_then(|dependencies| dependencies.get("values"))
        .and_then(Value::as_array)
        .context("metadata response does not contain dependencies.values")?;

    let mut dependencies = Vec::new();
    for group in groups {
        let category = group
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("Dependencies");
        let Some(values) = group.get("values").and_then(Value::as_array) else {
            continue;
        };

        for dependency in values {
            let Some(id) = dependency.get("id").and_then(Value::as_str) else {
                continue;
            };
            let label = dependency
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or(id);
            dependencies.push(Dependency::new(id, label, category));
        }
    }

    dependencies.sort_by(|left, right| {
        left.category
            .cmp(&right.category)
            .then_with(|| left.label.cmp(&right.label))
    });
    Ok(dependencies)
}

fn parse_boot_versions(value: &Value) -> Result<Vec<BootVersion>> {
    let values = value
        .get("bootVersion")
        .and_then(|boot_version| boot_version.get("values"))
        .and_then(Value::as_array)
        .context("metadata response does not contain bootVersion.values")?;

    let mut versions = Vec::new();
    for version in values {
        let Some(id) = version.get("id").and_then(Value::as_str) else {
            continue;
        };
        let label = version
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or(id);
        versions.push(BootVersion::new(id, label));
    }

    Ok(versions)
}
