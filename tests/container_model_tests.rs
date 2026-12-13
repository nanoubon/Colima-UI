use std::collections::HashMap;
use std::path::PathBuf;

use colima_ui::models::container::{
    Container, ContainerEnvVar, ContainerInspectInfo, ContainerState, ContainerStats,
    EnvVarEntry, PortMappingEntry, RestartPolicy, RunContainerConfig, VolumeMountEntry,
};
use colima_ui::models::image::{
    DockerImage, ImageHistoryLayer, ImageInspectInfo, ImageTagValidator, PullProgress,
    SystemDiskUsage,
};
use colima_ui::models::json_lines::decode_json_lines;

fn load_fixture(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {path:?}: {e}"))
}

#[test]
fn decodes_docker_ps_fixture_with_labels_and_ports() {
    let raw = load_fixture("docker-ps.jsonl");
    let containers: Vec<Container> = decode_json_lines(&raw);

    assert_eq!(containers.len(), 4);

    let web = &containers[0];
    assert_eq!(web.id, "a1b2c3d4e5f6");
    assert_eq!(web.display_name(), "web");
    assert_eq!(web.state, ContainerState::Running);
    assert!(web.is_running());
    assert!(!web.is_paused());
    assert_eq!(web.compose_project(), Some("webapp"));
    assert_eq!(
        web.labels.get("com.docker.compose.service").map(String::as_str),
        Some("web")
    );
    assert_eq!(web.published_ports.len(), 2);
    assert_eq!(web.published_ports[0].host_ip.as_deref(), Some("0.0.0.0"));
    assert_eq!(web.published_ports[0].host_port, 8080);
    assert_eq!(web.published_ports[0].container_port, 80);
    assert_eq!(web.published_ports[0].proto, "tcp");
    assert_eq!(
        web.published_ports[0].browser_url().as_deref(),
        Some("http://localhost:8080")
    );
    assert_eq!(web.published_ports[0].label(), "8080:80");

    let db = &containers[1];
    assert_eq!(db.display_name(), "db");
    assert_eq!(db.state, ContainerState::Paused);
    assert!(db.is_paused());
    assert_eq!(db.published_ports.len(), 1);
    assert_eq!(db.published_ports[0].host_ip.as_deref(), Some("127.0.0.1"));
    assert_eq!(db.published_ports[0].host_port, 5432);

    let redis = &containers[2];
    assert_eq!(redis.state, ContainerState::Exited);
    assert_eq!(redis.compose_project(), None);
    assert!(redis.published_ports.is_empty());

    let worker = &containers[3];
    assert_eq!(worker.state, ContainerState::Running);
    assert_eq!(worker.compose_project(), Some("jobs"));
    assert_eq!(worker.labels.get("env").map(String::as_str), Some("staging"));
}

#[test]
fn container_state_decodes_case_insensitively_and_unknown() {
    let inputs = [
        (r#""Running""#, ContainerState::Running),
        (r#""EXITED""#, ContainerState::Exited),
        (r#""Paused""#, ContainerState::Paused),
        (r#""created""#, ContainerState::Created),
        (r#""restarting""#, ContainerState::Restarting),
        (r#""removing""#, ContainerState::Removing),
        (r#""dead""#, ContainerState::Dead),
        (r#""weird-state""#, ContainerState::Unknown),
    ];
    for (json, expected) in inputs {
        let decoded: ContainerState = serde_json::from_str(json).expect("decode state");
        assert_eq!(decoded, expected);
    }
}

#[test]
fn defensive_ndjson_skips_malformed_container_lines() {
    let input = r#"not json at all
{"ID":"","Names":"empty-id"}
{"ID":"abc123","Names":"/partial"}"#;
    let containers: Vec<Container> = decode_json_lines(input);
    assert_eq!(containers.len(), 1);
    assert_eq!(containers[0].id, "abc123");
    assert_eq!(containers[0].display_name(), "partial");
    assert_eq!(containers[0].state, ContainerState::Unknown);
    assert!(containers[0].labels.is_empty());
}

#[test]
fn decodes_docker_stats_fixture_with_fallback_keys() {
    let raw = load_fixture("docker-stats.jsonl");
    let stats: Vec<ContainerStats> = decode_json_lines(&raw);

    assert_eq!(stats.len(), 2);
    assert_eq!(stats[0].container_id, "a1b2c3d4e5f6");
    assert_eq!(stats[0].name, "web");
    assert_eq!(stats[0].cpu_percent, 1.25);
    assert_eq!(stats[0].mem_percent, 0.62);
    assert_eq!(
        stats[0].mem_usage_bytes,
        (24.5_f64 * 1024.0 * 1024.0).round() as i64
    );
    assert_eq!(
        stats[0].mem_limit_bytes,
        (3.84_f64 * 1024.0 * 1024.0 * 1024.0).round() as i64
    );
    assert_eq!(stats[0].net_io, "12.4kB / 4.2kB");
    assert_eq!(stats[0].pids, "4");

    assert_eq!(stats[1].container_id, "f6e5d4c3b2a1");
    assert_eq!(stats[1].cpu_percent, 0.15);
}

#[test]
fn parses_docker_inspect_fixture_and_flags_secret_env_vars() {
    let raw = load_fixture("docker-inspect.json");
    let info = ContainerInspectInfo::parse(&raw).expect("valid inspect json");

    assert!(info.id.starts_with("a1b2c3d4e5f6"));
    assert_eq!(info.name, "web");
    assert_eq!(info.image, "nginx:1.25-alpine");
    assert_eq!(
        info.labels.get("com.docker.compose.project").map(String::as_str),
        Some("webapp")
    );

    let env_by_key: HashMap<&str, &ContainerEnvVar> =
        info.env.iter().map(|e| (e.key.as_str(), e)).collect();
    assert!(!env_by_key["PATH"].is_secret());
    assert!(!env_by_key["APP_ENV"].is_secret());
    assert!(env_by_key["DB_PASSWORD"].is_secret());
    assert!(env_by_key["API_TOKEN"].is_secret());
    assert!(env_by_key["WEBHOOK_SECRET"].is_secret());
    assert!(env_by_key["SIGNING_KEY"].is_secret());

    for key in ["DB_PASS", "MYSQL_PWD", "AWS_CREDENTIALS", "BASIC_AUTH", "PGPASSFILE"] {
        assert!(ContainerEnvVar::new(key, "x").is_secret(), "{key}");
    }
    assert!(!ContainerEnvVar::new("PWD", "/app").is_secret());
    assert!(ContainerEnvVar::new("DATABASE_URL", "postgres://app:s3cr3t@db:5432/app").is_secret());
    assert!(!ContainerEnvVar::new("HOMEPAGE", "https://example.com/a:b@c").is_secret());
    assert!(!ContainerEnvVar::new("UPSTREAM", "https://example.com/path").is_secret());

    assert_eq!(info.mounts.len(), 2);
    assert!(info.mounts[0].read_only);
    assert!(!info.mounts[1].read_only);

    assert_eq!(info.ports, vec!["443/tcp", "0.0.0.0:8080->80/tcp"]);
    assert_eq!(info.networks.len(), 1);
    assert_eq!(info.networks[0].name, "webapp_default");
    assert_eq!(info.networks[0].ip_address, "172.18.0.3");
}

#[test]
fn container_inspect_parse_errors_on_empty_array_or_empty_input() {
    assert!(ContainerInspectInfo::parse("[]").is_err());
    assert!(ContainerInspectInfo::parse("").is_err());
}

#[test]
fn run_container_config_validates_and_builds_args() {
    let invalid = RunContainerConfig {
        image: "   ".to_string(),
        name: "bad name!".to_string(),
        port_mappings: vec![PortMappingEntry::new("99999", "80")],
        env_vars: vec![EnvVarEntry::new("BAD=KEY", "1")],
        volume_mounts: vec![VolumeMountEntry::new("/tmp", "", false)],
        restart_policy: RestartPolicy::Always,
        auto_remove: true,
        detached: true,
    };
    assert_eq!(invalid.validate().len(), 6);

    let valid = RunContainerConfig {
        image: "nginx:1.25-alpine".to_string(),
        name: "my-web".to_string(),
        port_mappings: vec![PortMappingEntry::new("8080", "80")],
        env_vars: vec![EnvVarEntry::new("ENV", "prod")],
        volume_mounts: vec![VolumeMountEntry::new("/tmp/html", "/usr/share/nginx/html", true)],
        restart_policy: RestartPolicy::UnlessStopped,
        auto_remove: false,
        detached: true,
    };
    assert!(valid.validate().is_empty());
    assert_eq!(
        valid.build_run_arguments(),
        vec![
            "run",
            "-d",
            "--name",
            "my-web",
            "-p",
            "8080:80",
            "-e",
            "ENV=prod",
            "-v",
            "/tmp/html:/usr/share/nginx/html:ro",
            "--restart",
            "unless-stopped",
            "nginx:1.25-alpine",
        ]
    );
    assert_eq!(
        valid.command_preview(Some("colima")),
        "docker --context colima run -d --name my-web -p 8080:80 -e ENV=prod -v /tmp/html:/usr/share/nginx/html:ro --restart unless-stopped nginx:1.25-alpine"
    );
}

#[test]
fn decodes_image_history_and_system_df_fixtures() {
    let images_raw = load_fixture("docker-images.jsonl");
    let images: Vec<DockerImage> = decode_json_lines(&images_raw);
    assert_eq!(images.len(), 3);
    assert_eq!(images[0].short_id(), "aaa111222333");
    assert_eq!(images[0].display_reference(), "nginx:1.25-alpine");
    assert!(!images[0].is_dangling());
    assert!(!images[0].in_use);
    assert!(images[2].is_dangling());
    assert_eq!(images[2].display_reference(), "ccc111222333");

    let history_raw = load_fixture("docker-history.jsonl");
    let history: Vec<ImageHistoryLayer> = decode_json_lines(&history_raw);
    assert_eq!(history.len(), 3);
    assert_eq!(history[1].id, "<missing>");
    assert_eq!(history[2].size, "42.6MB");

    let df_raw = load_fixture("docker-system-df.jsonl");
    let df_rows: Vec<SystemDiskUsage> = decode_json_lines(&df_raw);
    assert_eq!(df_rows.len(), 4);
    assert_eq!(df_rows[0].usage_type, "Images");
    assert_eq!(df_rows[0].size, "294.8MB");
}

#[test]
fn removal_reference_never_targets_bare_repo_or_multi_tag_id() {
    let tagged = DockerImage::new("sha256:aaa", "postgres", "16", "", "");
    let digest_only = DockerImage::new("sha256:bbb", "foo", "<none>", "", "");
    let dangling = DockerImage::new("sha256:ccc", "<none>", "<none>", "", "");
    assert_eq!(tagged.removal_reference(), "postgres:16");
    assert_eq!(digest_only.removal_reference(), "sha256:bbb");
    assert_eq!(dangling.removal_reference(), "sha256:ccc");
}

#[test]
fn image_inspect_parses_array_json_and_null_fields() {
    let json = r#"[
      {
        "Id": "sha256:123456",
        "Architecture": "arm64",
        "Os": "linux",
        "Created": "2026-12-01T00:00:00Z",
        "Config": {
          "Env": ["PATH=/bin"],
          "Entrypoint": null,
          "Cmd": ["nginx", "-g", "daemon off;"],
          "ExposedPorts": { "80/tcp": {}, "443/tcp": {} }
        }
      }
    ]"#;
    let info = ImageInspectInfo::parse(json).expect("valid image inspect");
    assert_eq!(info.id, "sha256:123456");
    assert_eq!(info.architecture, "arm64");
    assert_eq!(info.os, "linux");
    assert!(info.entrypoint.is_empty());
    assert_eq!(info.cmd, vec!["nginx", "-g", "daemon off;"]);
    assert_eq!(info.exposed_ports, vec!["443/tcp", "80/tcp"]);
}

#[test]
fn pull_progress_parses_docker_pull_fixture() {
    let raw = load_fixture("docker-pull.txt");
    let mut progress = PullProgress::default();
    assert!(progress.overall_fraction().is_none());

    let mut saw_mid_fraction = false;
    for line in raw.lines() {
        progress.ingest(line);
        if let Some(fraction) = progress.overall_fraction()
            && fraction > 0.0
            && fraction < 1.0
        {
            saw_mid_fraction = true;
        }
    }

    assert!(saw_mid_fraction);
    assert_eq!(progress.layers.len(), 3);
    assert!(progress.layers["a2abf6c4d29d"].is_complete);
    assert!(progress.layers["1c4c57921f99"].is_complete);
    assert!(progress.layers["8b9b701d9e0a"].is_complete);
    assert_eq!(progress.overall_fraction(), Some(1.0));
    assert_eq!(
        progress.last_line,
        "Status: Downloaded newer image for nginx:1.25-alpine"
    );
}

#[test]
fn image_tag_validator_validates_repo_tag_references() {
    assert!(ImageTagValidator::is_valid("nginx"));
    assert!(ImageTagValidator::is_valid("nginx:latest"));
    assert!(ImageTagValidator::is_valid("library/nginx:1.25-alpine"));
    assert!(ImageTagValidator::is_valid("ghcr.io/owner/app_web:v1.0.0"));
    assert!(ImageTagValidator::is_valid("localhost:5000/my-image:dev"));
    assert!(ImageTagValidator::is_valid("localhost:5000/my-image"));

    assert!(!ImageTagValidator::is_valid(""));
    assert!(!ImageTagValidator::is_valid("   "));
    assert!(!ImageTagValidator::is_valid("nginx:"));
    assert!(!ImageTagValidator::is_valid(":latest"));
    assert!(!ImageTagValidator::is_valid("Nginx:latest"));
    assert!(!ImageTagValidator::is_valid("my image:latest"));
    assert!(!ImageTagValidator::is_valid("nginx:latest:extra"));
    assert!(!ImageTagValidator::is_valid("nginx:.badtag"));
}
