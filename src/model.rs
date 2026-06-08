#[derive(Clone, Copy)]
pub struct BuildTool {
    pub label: &'static str,
    pub id: &'static str,
}

impl BuildTool {
    pub const fn new(label: &'static str, id: &'static str) -> Self {
        Self { label, id }
    }
}

#[derive(Clone)]
pub struct Dependency {
    pub id: String,
    pub label: String,
    pub category: String,
}

impl Dependency {
    pub fn new(id: impl Into<String>, label: impl Into<String>, category: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            category: category.into(),
        }
    }
}

#[derive(Clone)]
pub struct BootVersion {
    pub id: String,
    pub label: String,
}

impl BootVersion {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct ConfigurationFormat {
    pub label: &'static str,
    pub file_name: &'static str,
}

impl ConfigurationFormat {
    pub const fn new(label: &'static str, file_name: &'static str) -> Self {
        Self { label, file_name }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Language,
    Build,
    Java,
    Packaging,
    Metadata,
    Dependencies,
}

impl Step {
    pub fn next(self) -> Self {
        match self {
            Step::Language => Step::Build,
            Step::Build => Step::Java,
            Step::Java => Step::Packaging,
            Step::Packaging => Step::Metadata,
            Step::Metadata => Step::Dependencies,
            Step::Dependencies => Step::Dependencies,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            Step::Language => Step::Language,
            Step::Build => Step::Language,
            Step::Java => Step::Build,
            Step::Packaging => Step::Java,
            Step::Metadata => Step::Packaging,
            Step::Dependencies => Step::Metadata,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Build,
    Language,
    Java,
    Packaging,
    BootVersion,
    Configuration,
    Group,
    Artifact,
    Name,
    PackageName,
}

impl Field {
    pub fn label(self) -> &'static str {
        match self {
            Field::Build => "Build tool",
            Field::Language => "Language",
            Field::Java => "Java",
            Field::Packaging => "Packaging",
            Field::BootVersion => "Boot",
            Field::Configuration => "Config",
            Field::Group => "Group",
            Field::Artifact => "Artifact",
            Field::Name => "Name",
            Field::PackageName => "Package",
        }
    }
}

pub const BUILD_TOOLS: &[BuildTool] = &[
    BuildTool::new("Maven", "maven-project"),
    BuildTool::new("Gradle Groovy", "gradle-project"),
    BuildTool::new("Gradle Kotlin", "gradle-project-kotlin"),
];

pub const LANGUAGES: &[&str] = &["java", "kotlin", "groovy"];
pub const JAVA_VERSIONS: &[&str] = &["21", "17", "25"];
pub const PACKAGINGS: &[&str] = &["jar", "war"];
pub const CONFIGURATION_FORMATS: &[ConfigurationFormat] = &[
    ConfigurationFormat::new("properties", "application.properties"),
    ConfigurationFormat::new("yaml", "application.yml"),
];

pub fn fallback_boot_versions() -> Vec<BootVersion> {
    vec![
        BootVersion::new("4.1.0.BUILD-SNAPSHOT", "4.1.0 (SNAPSHOT)"),
        BootVersion::new("4.1.0.RC1", "4.1.0 (RC1)"),
        BootVersion::new("4.0.7.BUILD-SNAPSHOT", "4.0.7 (SNAPSHOT)"),
        BootVersion::new("4.0.6.RELEASE", "4.0.6"),
        BootVersion::new("3.5.15.BUILD-SNAPSHOT", "3.5.15 (SNAPSHOT)"),
        BootVersion::new("3.5.14.RELEASE", "3.5.14"),
    ]
}

pub fn fallback_dependencies() -> Vec<Dependency> {
    vec![
        Dependency::new("web", "Spring Web", "Web"),
        Dependency::new("data-jpa", "Spring Data JPA", "SQL"),
        Dependency::new("security", "Spring Security", "Security"),
        Dependency::new("actuator", "Spring Boot Actuator", "Ops"),
        Dependency::new("devtools", "Spring Boot DevTools", "Developer Tools"),
        Dependency::new("lombok", "Lombok", "Developer Tools"),
        Dependency::new("validation", "Validation", "Web"),
        Dependency::new("thymeleaf", "Thymeleaf", "Template Engines"),
        Dependency::new("data-mongodb", "Spring Data MongoDB", "NoSQL"),
        Dependency::new("data-redis", "Spring Data Redis", "NoSQL"),
        Dependency::new("postgresql", "PostgreSQL Driver", "SQL"),
        Dependency::new("mysql", "MySQL Driver", "SQL"),
        Dependency::new("h2", "H2 Database", "SQL"),
        Dependency::new("flyway", "Flyway Migration", "SQL"),
    ]
}

pub const METADATA_FIELDS: &[Field] = &[
    Field::BootVersion,
    Field::Configuration,
    Field::Group,
    Field::Artifact,
    Field::Name,
    Field::PackageName,
];
