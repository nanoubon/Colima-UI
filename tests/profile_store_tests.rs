mod common;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use colima_ui::core::command_runner::CommandStream;
use colima_ui::core::error::CommandError;
use colima_ui::models::profile::{ColimaProfile, ColimaStatus, DockerContext, ProfileStatus};
use colima_ui::models::profile_create::ProfileCreateConfig;
use colima_ui::services::colima_service::ColimaServicing;
use colima_ui::stores::profile_store::ProfileStore;
use common::{MockBinaryLocator, MockRunner};

#[derive(Default)]
struct StubColimaService {
    profiles: Mutex<Vec<ColimaProfile>>,
    contexts: Mutex<Vec<DockerContext>>,
    list_error: Mutex<Option<CommandError>>,
    stop_delay: Mutex<Option<Duration>>,
    stop_call_count: Mutex<usize>,
}

impl StubColimaService {
    fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }
}

#[async_trait]
impl ColimaServicing for StubColimaService {
    async fn list_profiles(&self) -> Result<Vec<ColimaProfile>, CommandError> {
        if let Some(err) = self.list_error.lock().unwrap().clone() {
            return Err(err);
        }
        Ok(self.profiles.lock().unwrap().clone())
    }

    async fn status(&self, profile: &str) -> Result<ColimaStatus, CommandError> {
        Ok(ColimaStatus {
            display_name: Some(profile.to_string()),
            ..Default::default()
        })
    }

    fn start(&self, profile: &str) -> CommandStream {
        CommandStream::from_results(vec![Ok(format!("started {profile}"))])
    }

    fn create_and_start(&self, config: &ProfileCreateConfig) -> CommandStream {
        CommandStream::from_results(vec![Ok(format!("created {}", config.name))])
    }

    async fn stop(&self, _profile: &str) -> Result<(), CommandError> {
        *self.stop_call_count.lock().unwrap() += 1;
        let delay = *self.stop_delay.lock().unwrap();
        if let Some(d) = delay {
            tokio::time::sleep(d).await;
        }
        Ok(())
    }

    fn restart(&self, _profile: &str) -> CommandStream {
        CommandStream::from_results(Vec::new())
    }

    async fn delete(&self, _profile: &str) -> Result<(), CommandError> {
        Ok(())
    }

    async fn list_docker_contexts(&self) -> Result<Vec<DockerContext>, CommandError> {
        Ok(self.contexts.lock().unwrap().clone())
    }

    async fn use_docker_context(&self, _name: &str) -> Result<(), CommandError> {
        Ok(())
    }

    fn config_file_path(&self, profile: &str) -> PathBuf {
        PathBuf::from(format!("/tmp/{profile}/colima.yaml"))
    }

    async fn read_config(&self, _profile: &str) -> Result<String, String> {
        Ok(String::new())
    }

    async fn write_config(&self, _contents: &str, _profile: &str) -> Result<(), String> {
        Ok(())
    }
}

#[tokio::test]
async fn refreshes_profiles_and_docker_contexts_when_binaries_available() {
    let stub = StubColimaService::new();
    *stub.profiles.lock().unwrap() = vec![
        ColimaProfile::new("default", ProfileStatus::Running),
        ColimaProfile::new("work", ProfileStatus::Stopped),
    ];
    *stub.contexts.lock().unwrap() = vec![DockerContext {
        name: "colima".to_string(),
        description: None,
        docker_endpoint: None,
        current: true,
        error: None,
    }];

    let store = ProfileStore::new(stub, MockBinaryLocator::default_live(), MockRunner::new());
    store.refresh(false).await;

    let st = store.state();
    assert!(!st.is_colima_missing());
    assert_eq!(st.profiles.len(), 2);
    assert_eq!(st.running_count(), 1);
    assert_eq!(st.docker_contexts.len(), 1);
    assert!(st.last_error.is_none());
}

#[tokio::test]
async fn enters_onboarding_state_when_colima_binary_is_missing_or_disappears() {
    let stub = StubColimaService::new();
    *stub.profiles.lock().unwrap() = vec![ColimaProfile::new("default", ProfileStatus::Running)];
    let locator = MockBinaryLocator::default_live();
    let store = ProfileStore::new(stub, locator.clone(), MockRunner::new());

    store.refresh(false).await;
    {
        let st = store.state();
        assert_eq!(st.profiles.len(), 1);
        assert!(!st.is_colima_missing());
    }

    locator.set_colima_path(None);
    store.refresh(false).await;
    {
        let st = store.state();
        assert!(st.is_colima_missing());
        assert!(st.profiles.is_empty());
        assert!(st.docker_contexts.is_empty());
    }
}

#[tokio::test]
async fn prevents_concurrent_duplicate_actions_on_same_profile() {
    let stub = StubColimaService::new();
    *stub.stop_delay.lock().unwrap() = Some(Duration::from_millis(150));
    let store = ProfileStore::new(
        stub.clone(),
        MockBinaryLocator::default_live(),
        MockRunner::new(),
    );

    let store_clone = store.clone();
    let first_stop = tokio::spawn(async move {
        store_clone.stop("default").await;
    });
    tokio::time::sleep(Duration::from_millis(30)).await;
    assert!(store.state().is_in_flight("default"));

    store.stop("default").await;
    first_stop.await.expect("first stop");

    assert!(!store.state().is_in_flight("default"));
    assert_eq!(*stub.stop_call_count.lock().unwrap(), 1);
}

#[tokio::test]
async fn captures_errors_into_last_error_and_releases_lock() {
    let stub = StubColimaService::new();
    *stub.list_error.lock().unwrap() = Some(CommandError::Failed {
        command: "colima list".to_string(),
        exit_code: 1,
        stderr: "daemon error".to_string(),
    });
    let store = ProfileStore::new(stub, MockBinaryLocator::default_live(), MockRunner::new());

    store.refresh(false).await;
    assert!(
        store
            .state()
            .last_error
            .as_deref()
            .is_some_and(|m| m.contains("daemon error"))
    );
    store.dismiss_error();
    assert!(store.state().last_error.is_none());
}

#[tokio::test]
async fn created_profile_is_listed_once_when_colima_reports_it() {
    let stub = StubColimaService::new();
    let store = ProfileStore::new(stub.clone(), MockBinaryLocator::default_live(), MockRunner::new());
    *stub.profiles.lock().unwrap() = vec![ColimaProfile::new("new-vm", ProfileStatus::Running)];
    let config = ProfileCreateConfig { name: "new-vm".to_string(), ..Default::default() };

    store.create_and_start(config).await;

    let st = store.state();
    let listed: Vec<_> = st.profiles.iter().filter(|p| p.name == "new-vm").collect();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].status, ProfileStatus::Running, "colima's entry wins over the placeholder");
    assert!(st.creating_profiles.is_empty());
}

#[tokio::test]
async fn placeholder_disappears_when_create_ends_without_colima_listing_it() {
    let stub = StubColimaService::new();
    let store = ProfileStore::new(stub, MockBinaryLocator::default_live(), MockRunner::new());
    let config = ProfileCreateConfig { name: "new-vm".to_string(), ..Default::default() };

    store.begin_create(&config);
    store.refresh(true).await;
    assert!(store.state().profiles.iter().any(|p| p.name == "new-vm"), "kept while creating");

    store.create_and_start(config).await;
    let st = store.state();
    assert!(!st.profiles.iter().any(|p| p.name == "new-vm"));
    assert!(st.creating_profiles.is_empty());
}
