use std::{
    fs::{self, File},
    io::{Cursor, Write},
    path::PathBuf,
};

use anyhow::{Context, Result, bail};
use zip::{ZipArchive, ZipWriter};

use crate::app::App;
use crate::model::CONFIGURATION_FORMATS;

pub fn generate_project(app: &App) -> Result<PathBuf> {
    let output_path = app.output_path();
    if output_path.exists() {
        bail!("{} already exists", output_path.display());
    }

    let response = reqwest::blocking::get(app.starter_url()).context("failed to call Initializr")?;
    if !response.status().is_success() {
        bail!("Initializr returned {}", response.status());
    }

    let bytes = response.bytes().context("failed to read starter zip")?;
    let bytes = configured_zip_bytes(app, bytes.as_ref())?;

    if let Some(parent) = output_path.parent().filter(|path| !path.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }

    let mut outfile = File::create(&output_path)
        .with_context(|| format!("failed to create {}", output_path.display()))?;
    outfile
        .write_all(bytes.as_ref())
        .with_context(|| format!("failed to write {}", output_path.display()))?;

    Ok(output_path)
}

fn configured_zip_bytes(app: &App, bytes: &[u8]) -> Result<Vec<u8>> {
    let config_file = CONFIGURATION_FORMATS[app.configuration].file_name;
    if config_file == "application.properties" {
        return Ok(bytes.to_vec());
    }

    let mut archive =
        ZipArchive::new(Cursor::new(bytes)).context("downloaded file is not a valid zip")?;
    let mut output = Cursor::new(Vec::new());
    let mut writer = ZipWriter::new(&mut output);

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).context("failed to read zip entry")?;
        let Some(enclosed_name) = entry.enclosed_name() else {
            continue;
        };

        let mut name = enclosed_name.to_string_lossy().replace('\\', "/");
        if name == "src/main/resources/application.properties" {
            name = format!("src/main/resources/{config_file}");
        }

        let options = entry.options();
        if entry.is_dir() {
            if !name.ends_with('/') {
                name.push('/');
            }
            writer
                .add_directory(name, options)
                .context("failed to write zip directory")?;
            continue;
        }

        writer
            .start_file(name, options)
            .context("failed to write zip entry")?;
        std::io::copy(&mut entry, &mut writer).context("failed to copy zip entry")?;
    }

    writer.finish().context("failed to finish zip")?;
    Ok(output.into_inner())
}
