use std::collections::HashSet;
use std::path::PathBuf;

use colima_ui::models::json_lines::decode_json_lines;
use colima_ui::models::profile::{ColimaProfile, ColimaStatus, DockerContext, ProfileStatus};
use colima_ui::models::profile_create::{
    ContainerRuntime, HostCapabilities, ProfileCreateConfig, ProfileValidationError,
    VMArchitecture, VMType,
};

fn load_fixture(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {path:?}: {e}"))
}

#[test]
fn decodes_colima_list_fixture_accurately() {
    let raw = load_fixture("colima-list.jsonl");
    let profiles: Vec<ColimaProfile> = decode_json_lines(&raw);

    assert_eq!(profiles.len(), 3);
    assert_eq!(profiles[0].name, "default");
    assert_eq!(profiles[0].status, ProfileStatus::Running);
    assert_eq!(profiles[0].cpus, Some(2));
    assert_eq!(profiles[0].memory, Some(2_147_483_648));
    assert_eq!(profiles[0].disk, Some(107_374_182_400));
    assert_eq!(profiles[0].runtime.as_deref(), Some("docker"));
    assert_eq!(profiles[0].docker_context_name(), "colima");

    assert_eq!(profiles[1].name, "work");
    assert_eq!(profiles[1].status, ProfileStatus::Stopped);
    assert_eq!(profiles[1].runtime.as_deref(), Some("containerd"));
    assert_eq!(profiles[1].address.as_deref(), Some("192.168.106.5"));
    assert_eq!(profiles[1].kubernetes, Some(true));
    assert_eq!(profiles[1].docker_context_name(), "colima-work");

    assert_eq!(profiles[2].name, "legacy");
    assert_eq!(profiles[2].status, ProfileStatus::Broken);
}

#[test]
fn skips_malformed_lines_and_missing_required_fields() {
    let raw = load_fixture("colima-list-malformed.jsonl");
    let profiles: Vec<ColimaProfile> = decode_json_lines(&raw);

    assert_eq!(profiles.len(), 3);
    assert_eq!(profiles[0].name, "default");
    assert_eq!(profiles[1].name, "partial");
    assert_eq!(profiles[1].status, ProfileStatus::Unknown);
    assert_eq!(profiles[1].cpus, Some(4));
    assert_eq!(profiles[2].name, "k8s");
    assert_eq!(profiles[2].kubernetes, Some(true));
}

#[test]
fn decodes_colima_status_fixture() {
    let raw = load_fixture("colima-status.json");
    let status: ColimaStatus = serde_json::from_str(&raw).expect("valid colima status json");

    assert_eq!(status.display_name.as_deref(), Some("colima"));
    assert_eq!(
        status.driver.as_deref(),
        Some("macOS Virtualization.Framework")
    );
    assert_eq!(status.arch.as_deref(), Some("aarch64"));
    assert_eq!(status.runtime.as_deref(), Some("docker"));
    assert_eq!(status.mount_type.as_deref(), Some("virtiofs"));
    assert_eq!(
        status.docker_socket.as_deref(),
        Some("unix:///Users/nanodev/.colima/default/docker.sock")
    );
    assert_eq!(status.kubernetes, Some(false));
    assert_eq!(status.cpu, Some(2));
}

#[test]
fn decodes_docker_contexts_fixture() {
    let raw = load_fixture("docker-context-ls.jsonl");
    let contexts: Vec<DockerContext> = decode_json_lines(&raw);

    assert_eq!(contexts.len(), 3);
    assert_eq!(contexts[0].name, "colima");
    assert!(contexts[0].current);
    assert_eq!(contexts[1].name, "default");
    assert!(!contexts[1].current);
    assert_eq!(contexts[2].name, "desktop-linux");
}

#[test]
fn profile_create_config_validates_name_bounds_and_rosetta() {
    let host = HostCapabilities {
        cpu_count: 8,
        memory_gb: 16,
        is_apple_silicon: true,
    };
    let existing: HashSet<String> = ["default".to_string(), "work".to_string()]
        .into_iter()
        .collect();

    let valid = ProfileCreateConfig {
        name: "dev-01".to_string(),
        runtime: ContainerRuntime::Docker,
        vm_type: VMType::Vz,
        arch: VMArchitecture::Aarch64,
        cpu: 4,
        memory_gb: 8,
        disk_gb: 40,
        kubernetes: true,
        rosetta: true,
        network_address: true,
    };
    assert!(valid.validate(&existing, host).is_empty());

    let invalid_format = ProfileCreateConfig {
        name: "Bad_Name".to_string(),
        cpu: 0,
        memory_gb: 15,
        disk_gb: 5,
        ..Default::default()
    };
    let errors1 = invalid_format.validate(&existing, host);
    assert!(errors1.contains(&ProfileValidationError::InvalidNameFormat));
    assert!(errors1.contains(&ProfileValidationError::InvalidCPU { min: 1, max: 8 }));
    assert!(errors1.contains(&ProfileValidationError::InvalidMemory { min: 1, max: 14 }));
    assert!(errors1.contains(&ProfileValidationError::InvalidDisk { min: 10 }));

    let duplicate = ProfileCreateConfig {
        name: "work".to_string(),
        vm_type: VMType::Qemu,
        rosetta: true,
        ..Default::default()
    };
    let errors2 = duplicate.validate(&existing, host);
    assert!(errors2.contains(&ProfileValidationError::DuplicateName("work".to_string())));
    assert!(errors2.contains(&ProfileValidationError::RosettaRequiresVZ));

    let intel_host = HostCapabilities {
        cpu_count: 8,
        memory_gb: 16,
        is_apple_silicon: false,
    };
    let rosetta_on_intel = ProfileCreateConfig {
        name: "x86-test".to_string(),
        vm_type: VMType::Vz,
        rosetta: true,
        ..Default::default()
    };
    assert!(
        rosetta_on_intel
            .validate(&HashSet::new(), intel_host)
            .contains(&ProfileValidationError::RosettaRequiresAppleSilicon)
    );
}

#[test]
fn profile_create_config_builds_expected_arguments_and_preview() {
    let config = ProfileCreateConfig {
        name: "ml-dev".to_string(),
        runtime: ContainerRuntime::Containerd,
        vm_type: VMType::Vz,
        arch: VMArchitecture::Aarch64,
        cpu: 4,
        memory_gb: 8,
        disk_gb: 80,
        kubernetes: true,
        rosetta: true,
        network_address: false,
    };

    assert_eq!(
        config.build_arguments(),
        vec![
            "start",
            "ml-dev",
            "--runtime",
            "containerd",
            "--vm-type",
            "vz",
            "--arch",
            "aarch64",
            "--cpu",
            "4",
            "--memory",
            "8",
            "--disk",
            "80",
            "--kubernetes",
            "--vz-rosetta",
        ]
    );
    assert!(
        config
            .command_preview("colima")
            .starts_with("colima start ml-dev --runtime containerd")
    );
}
