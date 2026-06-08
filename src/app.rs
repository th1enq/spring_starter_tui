use std::path::PathBuf;

use urlencoding::encode;

use crate::model::{
    BUILD_TOOLS, BootVersion, CONFIGURATION_FORMATS, Dependency, Field, JAVA_VERSIONS, LANGUAGES,
    METADATA_FIELDS, PACKAGINGS, Step, fallback_boot_versions, fallback_dependencies,
};
use crate::metadata::fetch_metadata;

pub struct App {
    pub step: Step,
    pub cursor: usize,
    pub dependency_cursor: usize,
    pub filter_active: bool,
    pub dependency_filter: String,
    pub build: usize,
    pub language: usize,
    pub java: usize,
    pub packaging: usize,
    pub boot_version: usize,
    pub configuration: usize,
    pub group: String,
    pub artifact: String,
    pub name: String,
    pub package_name: String,
    pub dependencies: Vec<Dependency>,
    pub boot_versions: Vec<BootVersion>,
    pub selected_dependencies: Vec<bool>,
    pub editing: Option<Field>,
    pub input: String,
    pub status: String,
    pub confirming: bool,
    pub should_quit: bool,
}

impl Default for App {
    fn default() -> Self {
        Self::with_metadata(fallback_dependencies(), fallback_boot_versions())
    }
}

impl App {
    pub fn new() -> Self {
        match fetch_metadata() {
            Ok(metadata) => Self::with_metadata(metadata.dependencies, metadata.boot_versions),
            Err(_) => Self::default(),
        }
    }

    fn with_metadata(dependencies: Vec<Dependency>, boot_versions: Vec<BootVersion>) -> Self {
        let mut selected_dependencies = vec![false; dependencies.len()];
        if let Some(selected) = selected_dependencies.get_mut(0) {
            *selected = true;
        }
        let boot_versions = if boot_versions.is_empty() {
            fallback_boot_versions()
        } else {
            boot_versions
        };

        Self {
            step: Step::Language,
            cursor: 0,
            dependency_cursor: 0,
            filter_active: false,
            dependency_filter: String::new(),
            build: 0,
            language: 0,
            java: 0,
            packaging: 0,
            boot_version: boot_versions
                .iter()
                .position(|version| version.id.ends_with(".RELEASE"))
                .unwrap_or(0),
            configuration: 0,
            group: "com.example".to_string(),
            artifact: "demo".to_string(),
            name: "demo".to_string(),
            package_name: "com.example.demo".to_string(),
            dependencies,
            boot_versions,
            selected_dependencies,
            editing: None,
            input: String::new(),
            status: String::new(),
            confirming: false,
            should_quit: false,
        }
    }

    pub fn move_up(&mut self) {
        match self.step {
            Step::Dependencies => self.dependency_cursor = self.dependency_cursor.saturating_sub(1),
            _ => {
                self.cursor = self.cursor.saturating_sub(1);
                self.sync_core_selection();
            }
        }
    }

    pub fn move_down(&mut self) {
        match self.step {
            Step::Language => {
                if self.cursor + 1 < LANGUAGES.len() {
                    self.cursor += 1;
                    self.sync_core_selection();
                }
            }
            Step::Build => {
                if self.cursor + 1 < BUILD_TOOLS.len() {
                    self.cursor += 1;
                    self.sync_core_selection();
                }
            }
            Step::Java => {
                if self.cursor + 1 < JAVA_VERSIONS.len() {
                    self.cursor += 1;
                    self.sync_core_selection();
                }
            }
            Step::Packaging => {
                if self.cursor + 1 < PACKAGINGS.len() {
                    self.cursor += 1;
                    self.sync_core_selection();
                }
            }
            Step::Metadata => {
                if self.cursor + 1 < METADATA_FIELDS.len() {
                    self.cursor += 1;
                }
            }
            Step::Dependencies => {
                let count = self.filtered_dependency_indices().len();
                if self.dependency_cursor + 1 < count {
                    self.dependency_cursor += 1;
                }
            }
        }
    }

    pub fn next_step(&mut self) {
        self.step = self.step.next();
        self.cursor = 0;
        self.filter_active = false;
        self.clamp_dependency_cursor();
        self.status.clear();
    }

    pub fn previous_step(&mut self) {
        self.step = self.step.previous();
        self.cursor = 0;
        self.filter_active = false;
        self.status.clear();
    }

    pub fn current_field(&self) -> Option<Field> {
        match self.step {
            Step::Language => Some(Field::Language),
            Step::Build => Some(Field::Build),
            Step::Java => Some(Field::Java),
            Step::Packaging => Some(Field::Packaging),
            Step::Metadata => METADATA_FIELDS.get(self.cursor).copied(),
            Step::Dependencies => None,
        }
    }

    pub fn previous_option(&mut self) {
        match self.step {
            Step::Build => self.cursor = previous_index(self.cursor, BUILD_TOOLS.len()),
            Step::Language => self.cursor = previous_index(self.cursor, LANGUAGES.len()),
            Step::Java => self.cursor = previous_index(self.cursor, JAVA_VERSIONS.len()),
            Step::Packaging => self.cursor = previous_index(self.cursor, PACKAGINGS.len()),
            Step::Metadata => match self.current_field() {
                Some(Field::BootVersion) => {
                    self.boot_version = previous_index(self.boot_version, self.boot_versions.len());
                }
                Some(Field::Configuration) => {
                    self.configuration =
                        previous_index(self.configuration, CONFIGURATION_FORMATS.len());
                }
                _ => {}
            },
            _ => {}
        }
        self.sync_core_selection();
    }

    pub fn next_option(&mut self) {
        match self.step {
            Step::Build => self.cursor = next_index(self.cursor, BUILD_TOOLS.len()),
            Step::Language => self.cursor = next_index(self.cursor, LANGUAGES.len()),
            Step::Java => self.cursor = next_index(self.cursor, JAVA_VERSIONS.len()),
            Step::Packaging => self.cursor = next_index(self.cursor, PACKAGINGS.len()),
            Step::Metadata => match self.current_field() {
                Some(Field::BootVersion) => {
                    self.boot_version = next_index(self.boot_version, self.boot_versions.len());
                }
                Some(Field::Configuration) => {
                    self.configuration = next_index(self.configuration, CONFIGURATION_FORMATS.len());
                }
                _ => {}
            },
            _ => {}
        }
        self.sync_core_selection();
    }

    pub fn select_current(&mut self) {
        match self.step {
            Step::Language | Step::Build | Step::Java | Step::Packaging => {
                self.sync_core_selection();
                self.next_step();
            }
            Step::Metadata => match self.current_field() {
                Some(Field::BootVersion | Field::Configuration) => self.next_option(),
                _ => self.begin_edit(),
            },
            Step::Dependencies => self.toggle_dependency(),
        }
    }

    pub fn sync_core_selection(&mut self) {
        match self.step {
            Step::Language => self.language = self.cursor,
            Step::Build => self.build = self.cursor,
            Step::Java => self.java = self.cursor,
            Step::Packaging => self.packaging = self.cursor,
            Step::Metadata | Step::Dependencies => {}
        }
    }

    pub fn begin_edit(&mut self) {
        let Some(field) = self.current_field() else {
            return;
        };

        self.input = match field {
            Field::Group => self.group.clone(),
            Field::Artifact => self.artifact.clone(),
            Field::Name => self.name.clone(),
            Field::PackageName => self.package_name.clone(),
            Field::Build
            | Field::Language
            | Field::Java
            | Field::Packaging
            | Field::BootVersion
            | Field::Configuration => return,
        };
        self.editing = Some(field);
    }

    pub fn commit_edit(&mut self) {
        let Some(field) = self.editing.take() else {
            return;
        };

        let value = self.input.trim().to_string();
        if value.is_empty() {
            self.status = format!("{} cannot be empty.", field.label());
            return;
        }

        match field {
            Field::Group => self.group = value,
            Field::Artifact => {
                self.artifact = value.clone();
                if self.name == "demo" {
                    self.name = value.clone();
                }
                if self.package_name == "com.example.demo" {
                    self.package_name = format!("{}.{}", self.group, value.replace('-', ""));
                }
            }
            Field::Name => self.name = value,
            Field::PackageName => self.package_name = value,
            Field::Build
            | Field::Language
            | Field::Java
            | Field::Packaging
            | Field::BootVersion
            | Field::Configuration => {}
        }
        self.input.clear();
        self.status = "Updated.".to_string();
    }

    pub fn cancel_edit(&mut self) {
        self.editing = None;
        self.input.clear();
        self.status = "Edit cancelled.".to_string();
    }

    pub fn toggle_dependency(&mut self) {
        let filtered = self.filtered_dependency_indices();
        let Some(index) = filtered.get(self.dependency_cursor).copied() else {
            self.status = "No dependency matches the filter.".to_string();
            return;
        };

        if let Some(selected) = self.selected_dependencies.get_mut(index) {
            *selected = !*selected;
        }
    }

    pub fn update_filter(&mut self, ch: char) {
        self.dependency_filter.push(ch);
        self.dependency_cursor = 0;
    }

    pub fn backspace_filter(&mut self) {
        self.dependency_filter.pop();
        self.dependency_cursor = 0;
    }

    pub fn clear_filter(&mut self) {
        self.dependency_filter.clear();
        self.dependency_cursor = 0;
        self.filter_active = false;
    }

    pub fn filtered_dependency_indices(&self) -> Vec<usize> {
        let filter = self.dependency_filter.trim().to_lowercase();
        let mut indices = self
            .dependencies
            .iter()
            .enumerate()
            .filter_map(|(index, dependency)| {
                let label = dependency.label.to_lowercase();
                let category = dependency.category.to_lowercase();
                let matches = filter.is_empty()
                    || dependency.id.contains(filter.as_str())
                    || label.contains(filter.as_str())
                    || category.contains(filter.as_str());
                matches.then_some(index)
            })
            .collect::<Vec<_>>();

        if filter.is_empty() {
            indices.sort_by_key(|index| !self.selected_dependencies[*index]);
        }

        indices
    }

    pub fn clamp_dependency_cursor(&mut self) {
        let count = self.filtered_dependency_indices().len();
        if count == 0 {
            self.dependency_cursor = 0;
        } else if self.dependency_cursor >= count {
            self.dependency_cursor = count - 1;
        }
    }

    pub fn selected_dependency_ids(&self) -> Vec<String> {
        self.dependencies
            .iter()
            .zip(self.selected_dependencies.iter())
            .filter_map(|(dependency, selected)| selected.then_some(dependency.id.clone()))
            .collect()
    }

    pub fn starter_url(&self) -> String {
        let dependencies = self.selected_dependency_ids().join(",");
        let params = [
            ("type", BUILD_TOOLS[self.build].id),
            ("language", LANGUAGES[self.language]),
            ("packaging", PACKAGINGS[self.packaging]),
            ("javaVersion", JAVA_VERSIONS[self.java]),
            ("bootVersion", self.boot_versions[self.boot_version].id.as_str()),
            ("groupId", self.group.as_str()),
            ("artifactId", self.artifact.as_str()),
            ("name", self.name.as_str()),
            ("packageName", self.package_name.as_str()),
            ("dependencies", dependencies.as_str()),
        ];

        let query = params
            .iter()
            .map(|(key, value)| format!("{key}={}", encode(value)))
            .collect::<Vec<_>>()
            .join("&");

        format!("https://start.spring.io/starter.zip?{query}")
    }

    pub fn output_path(&self) -> PathBuf {
        PathBuf::from(format!("{}.zip", self.artifact))
    }

    pub fn field_value(&self, field: Field) -> String {
        match field {
            Field::Build => BUILD_TOOLS[self.build].label.to_string(),
            Field::Language => LANGUAGES[self.language].to_string(),
            Field::Java => JAVA_VERSIONS[self.java].to_string(),
            Field::Packaging => PACKAGINGS[self.packaging].to_string(),
            Field::BootVersion => self.boot_versions[self.boot_version].label.clone(),
            Field::Configuration => CONFIGURATION_FORMATS[self.configuration].label.to_string(),
            Field::Group => self.group.clone(),
            Field::Artifact => self.artifact.clone(),
            Field::Name => self.name.clone(),
            Field::PackageName => self.package_name.clone(),
        }
    }
}

fn previous_index(index: usize, len: usize) -> usize {
    if index == 0 { len - 1 } else { index - 1 }
}

fn next_index(index: usize, len: usize) -> usize {
    (index + 1) % len
}
