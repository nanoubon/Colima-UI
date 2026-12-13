use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::core::settings::AppSettings;

/// External CLI binaries required or optionally used by Colima UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinaryKind {
    Colima,
    Docker,
}

impl BinaryKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Colima => "colima",
            Self::Docker => "docker",
        }
    }
}

/// Snapshot of resolved binary paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinaryResolution {
    pub colima: Option<PathBuf>,
    pub docker: Option<PathBuf>,
}

impl BinaryResolution {
    pub fn is_colima_available(&self) -> bool {
        self.colima.is_some()
    }

    pub fn is_docker_available(&self) -> bool {
        self.docker.is_some()
    }
}

/// Resolves executable paths for external CLIs.
pub trait BinaryLocating: Send + Sync {
    fn locate(&self, binary: BinaryKind) -> Option<PathBuf>;
    fn locate_all(&self) -> BinaryResolution;
}

pub type OverrideProvider = Arc<dyn Fn(BinaryKind) -> Option<String> + Send + Sync>;
pub type ExecutableCheck = Arc<dyn Fn(&str) -> bool + Send + Sync>;

/// Locates `colima` and `docker` binaries via user overrides and standard Homebrew/system paths.
#[derive(Clone)]
pub struct BinaryLocator {
    override_provider: OverrideProvider,
    search_directories: Vec<String>,
    is_executable: ExecutableCheck,
}

impl BinaryLocator {
    pub const DEFAULT_SEARCH_DIRECTORIES: &'static [&'static str] = &[
        "/opt/homebrew/bin",
        "/usr/local/bin",
    ];

    pub fn new(
        override_provider: OverrideProvider,
        search_directories: Vec<String>,
        is_executable: ExecutableCheck,
    ) -> Self {
        Self {
            override_provider,
            search_directories,
            is_executable,
        }
    }

    pub fn live(settings: Arc<Mutex<AppSettings>>) -> Self {
        Self {
            override_provider: Arc::new(move |kind| {
                let guard = settings.lock().ok()?;
                match kind {
                    BinaryKind::Colima => Some(guard.data.colima_path_override.clone()),
                    BinaryKind::Docker => Some(guard.data.docker_path_override.clone()),
                }
            }),
            search_directories: Self::DEFAULT_SEARCH_DIRECTORIES
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            is_executable: Arc::new(Self::default_is_executable),
        }
    }

    pub fn default_is_executable(path: &str) -> bool {
        let p = std::path::Path::new(path);
        let Ok(meta) = std::fs::metadata(p) else {
            return false;
        };
        if !meta.is_file() {
            return false;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            (meta.permissions().mode() & 0o111) != 0
        }
        #[cfg(not(unix))]
        {
            true
        }
    }

    fn expand_tilde(path: &str) -> String {
        if let Some(stripped) = path.strip_prefix("~/")
            && let Some(home) = dirs::home_dir()
        {
            return home.join(stripped).to_string_lossy().into_owned();
        }
        if path == "~"
            && let Some(home) = dirs::home_dir()
        {
            return home.to_string_lossy().into_owned();
        }
        path.to_string()
    }
}

impl Default for BinaryLocator {
    fn default() -> Self {
        Self {
            override_provider: Arc::new(|_| None),
            search_directories: Self::DEFAULT_SEARCH_DIRECTORIES
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            is_executable: Arc::new(Self::default_is_executable),
        }
    }
}

impl BinaryLocating for BinaryLocator {
    fn locate(&self, binary: BinaryKind) -> Option<PathBuf> {
        if let Some(raw_override) = (self.override_provider)(binary) {
            let trimmed = raw_override.trim();
            if !trimmed.is_empty() {
                let expanded = Self::expand_tilde(trimmed);
                if (self.is_executable)(&expanded) {
                    return Some(PathBuf::from(expanded));
                }
            }
        }

        for directory in &self.search_directories {
            let candidate = PathBuf::from(directory).join(binary.as_str());
            let candidate_str = candidate.to_string_lossy();
            if (self.is_executable)(&candidate_str) {
                return Some(candidate);
            }
        }

        None
    }

    fn locate_all(&self) -> BinaryResolution {
        BinaryResolution {
            colima: self.locate(BinaryKind::Colima),
            docker: self.locate(BinaryKind::Docker),
        }
    }
}
