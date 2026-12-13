#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use colima_ui::core::binary_locator::{BinaryKind, BinaryLocating, BinaryResolution};
use colima_ui::core::command_runner::{CommandRunner, CommandStream};
use colima_ui::core::error::CommandError;

pub fn load_fixture(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {path:?}: {e}"))
}

#[derive(Debug, Clone)]
pub struct Invocation {
    pub executable: PathBuf,
    pub arguments: Vec<String>,
    pub timeout: Option<Duration>,
}

type RunHandler = Arc<dyn Fn(&Invocation) -> Result<String, CommandError> + Send + Sync>;
type StreamHandler = Arc<dyn Fn(&Path, &[String]) -> CommandStream + Send + Sync>;

#[derive(Default)]
pub struct MockRunner {
    invocations: Mutex<Vec<Invocation>>,
    run_handler: Mutex<Option<RunHandler>>,
    stream_handler: Mutex<Option<StreamHandler>>,
}

impl MockRunner {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn set_run_handler<F>(&self, handler: F)
    where
        F: Fn(&Invocation) -> Result<String, CommandError> + Send + Sync + 'static,
    {
        *self.run_handler.lock().unwrap() = Some(Arc::new(handler));
    }

    pub fn set_stream_handler<F>(&self, handler: F)
    where
        F: Fn(&Path, &[String]) -> CommandStream + Send + Sync + 'static,
    {
        *self.stream_handler.lock().unwrap() = Some(Arc::new(handler));
    }

    pub fn invocations(&self) -> Vec<Invocation> {
        self.invocations.lock().unwrap().clone()
    }
}

#[async_trait]
impl CommandRunner for MockRunner {
    async fn run(
        &self,
        executable: &Path,
        arguments: &[String],
        timeout: Option<Duration>,
    ) -> Result<String, CommandError> {
        let inv = Invocation {
            executable: executable.to_path_buf(),
            arguments: arguments.to_vec(),
            timeout,
        };
        self.invocations.lock().unwrap().push(inv.clone());
        let handler = self.run_handler.lock().unwrap().clone();
        match handler {
            Some(f) => f(&inv),
            None => Ok(String::new()),
        }
    }

    fn stream(&self, executable: &Path, arguments: &[String]) -> CommandStream {
        let inv = Invocation {
            executable: executable.to_path_buf(),
            arguments: arguments.to_vec(),
            timeout: None,
        };
        self.invocations.lock().unwrap().push(inv);
        let handler = self.stream_handler.lock().unwrap().clone();
        match handler {
            Some(f) => f(executable, arguments),
            None => CommandStream::from_results(Vec::new()),
        }
    }
}

pub struct MockBinaryLocator {
    colima: Mutex<Option<PathBuf>>,
    docker: Mutex<Option<PathBuf>>,
}

impl MockBinaryLocator {
    pub fn default_live() -> Arc<Self> {
        Arc::new(Self {
            colima: Mutex::new(Some(PathBuf::from("/opt/homebrew/bin/colima"))),
            docker: Mutex::new(Some(PathBuf::from("/opt/homebrew/bin/docker"))),
        })
    }

    pub fn with_paths(colima: Option<&str>, docker: Option<&str>) -> Arc<Self> {
        Arc::new(Self {
            colima: Mutex::new(colima.map(PathBuf::from)),
            docker: Mutex::new(docker.map(PathBuf::from)),
        })
    }

    pub fn set_colima_path(&self, path: Option<PathBuf>) {
        *self.colima.lock().unwrap() = path;
    }

    pub fn set_docker_path(&self, path: Option<PathBuf>) {
        *self.docker.lock().unwrap() = path;
    }
}

impl BinaryLocating for MockBinaryLocator {
    fn locate(&self, binary: BinaryKind) -> Option<PathBuf> {
        match binary {
            BinaryKind::Colima => self.colima.lock().unwrap().clone(),
            BinaryKind::Docker => self.docker.lock().unwrap().clone(),
        }
    }

    fn locate_all(&self) -> BinaryResolution {
        BinaryResolution {
            colima: self.colima.lock().unwrap().clone(),
            docker: self.docker.lock().unwrap().clone(),
        }
    }
}

/// Full app wired to fixture-backed mocks (shared by smoke tests and the render harness).
pub fn make_test_app(missing_colima: bool) -> (colima_ui::ui::app::ColimaUiApp, tempfile::TempDir) {
    let dir = tempfile::tempdir().expect("tempdir");
    let settings = Arc::new(Mutex::new(colima_ui::core::settings::AppSettings::from_paths(
        dir.path().join("settings.json"),
        colima_ui::core::launch_at_login::LaunchAtLoginManager::new(
            dir.path().join("test.plist"),
            Some(PathBuf::from("/tmp/colima-ui")),
        ),
    )));

    let ps_raw = load_fixture("docker-ps.jsonl");
    let stats_raw = load_fixture("docker-stats.jsonl");
    let inspect_raw = load_fixture("docker-inspect.json");
    let images_raw = load_fixture("docker-images.jsonl");
    let history_raw = load_fixture("docker-history.jsonl");
    let df_raw = load_fixture("docker-system-df.jsonl");
    let list_raw = load_fixture("colima-list.jsonl");
    let status_raw = load_fixture("colima-status.json");
    let ctx_raw = load_fixture("docker-context-ls.jsonl");

    let runner = MockRunner::new();
    runner.set_run_handler(move |inv| {
        if inv.arguments.first().map(String::as_str) == Some("list") {
            return Ok(list_raw.clone());
        }
        if inv.arguments.first().map(String::as_str) == Some("status") {
            return Ok(status_raw.clone());
        }
        if inv.arguments.starts_with(&["context".to_string(), "ls".to_string()]) {
            return Ok(ctx_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "ps") {
            return Ok(ps_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "stats") {
            return Ok(stats_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "inspect") {
            return Ok(inspect_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "images") {
            return Ok(images_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "history") {
            return Ok(history_raw.clone());
        }
        if inv.arguments.iter().any(|a| a == "df") {
            return Ok(df_raw.clone());
        }
        Ok(String::new())
    });

    let locator = if missing_colima {
        MockBinaryLocator::with_paths(None, None)
    } else {
        MockBinaryLocator::default_live()
    };

    let service = Arc::new(colima_ui::services::colima_service::ColimaService::new(
        runner.clone(),
        locator.clone(),
        dir.path().to_path_buf(),
    ));
    let profile_store = colima_ui::stores::profile_store::ProfileStore::new(service, locator, runner);
    let container_store = colima_ui::stores::container_store::ContainerStore::new(Duration::from_secs(60), None);
    let image_store = colima_ui::stores::image_store::ImageStore::new(Duration::from_secs(60), None);

    let app = colima_ui::ui::app::ColimaUiApp::with_stores(
        profile_store,
        container_store,
        image_store,
        settings,
        false,
    );
    (app, dir)
}
