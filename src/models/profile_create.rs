use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use sysinfo::System;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContainerRuntime {
    Docker,
    Containerd,
}

impl ContainerRuntime {
    pub const ALL: [ContainerRuntime; 2] = [Self::Docker, Self::Containerd];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Docker => "docker",
            Self::Containerd => "containerd",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VMType {
    Vz,
    Qemu,
}

impl VMType {
    pub const ALL: [VMType; 2] = [Self::Vz, Self::Qemu];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Vz => "vz",
            Self::Qemu => "qemu",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Vz => "Apple VZ",
            Self::Qemu => "QEMU",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VMArchitecture {
    Aarch64,
    X86_64,
}

impl VMArchitecture {
    pub const ALL: [VMArchitecture; 2] = [Self::Aarch64, Self::X86_64];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Aarch64 => "aarch64",
            Self::X86_64 => "x86_64",
        }
    }
}

/// Host hardware limits used to validate new Colima profile creation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostCapabilities {
    pub cpu_count: usize,
    pub memory_gb: usize,
    pub is_apple_silicon: bool,
}

impl HostCapabilities {
    pub fn current() -> Self {
        let (cpus, gb) = match System::new() {
            Ok(mut sys) => {
                sys.refresh_cpu_all();
                sys.refresh_memory();
                let cpus = sys.cpus().len().max(1);
                let bytes = sys.total_memory();
                let gb = ((bytes / (1024 * 1024 * 1024)) as usize).max(2);
                (cpus, gb)
            }
            Err(_) => (
                std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(4),
                8,
            ),
        };
        let is_apple_silicon = cfg!(target_arch = "aarch64");
        Self {
            cpu_count: cpus,
            memory_gb: gb,
            is_apple_silicon,
        }
    }

    /// Most vCPUs a new profile may take.
    pub fn max_cpu(self) -> usize {
        self.cpu_count.max(1)
    }

    /// Most memory a new profile may take, leaving 2 GB for macOS.
    pub fn max_memory_gb(self) -> usize {
        self.memory_gb.saturating_sub(2).max(1)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProfileValidationError {
    #[error("Profile name cannot be empty.")]
    EmptyName,
    #[error(
        "Profile name must start with a lowercase letter or digit and contain only lowercase letters, digits, or hyphens."
    )]
    InvalidNameFormat,
    #[error("A profile named '{0}' already exists.")]
    DuplicateName(String),
    #[error("CPU count must be between {min} and {max}.")]
    InvalidCPU { min: usize, max: usize },
    #[error("Memory must be between {min} GB and {max} GB.")]
    InvalidMemory { min: usize, max: usize },
    #[error("Disk size must be at least {min} GB.")]
    InvalidDisk { min: usize },
    #[error("Rosetta requires the macOS Virtualization (vz) VM type.")]
    RosettaRequiresVZ,
    #[error("Rosetta is only supported on Apple Silicon Macs.")]
    RosettaRequiresAppleSilicon,
}

static PROFILE_NAME_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9][a-z0-9-]*$").expect("valid profile name regex"));

/// Configuration for creating and starting a new Colima profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileCreateConfig {
    pub name: String,
    pub runtime: ContainerRuntime,
    pub vm_type: VMType,
    pub arch: VMArchitecture,
    pub cpu: usize,
    pub memory_gb: usize,
    pub disk_gb: usize,
    pub kubernetes: bool,
    pub rosetta: bool,
    pub network_address: bool,
}

impl Default for ProfileCreateConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            runtime: ContainerRuntime::Docker,
            vm_type: VMType::Vz,
            arch: if cfg!(target_arch = "aarch64") {
                VMArchitecture::Aarch64
            } else {
                VMArchitecture::X86_64
            },
            cpu: 2,
            memory_gb: 4,
            disk_gb: 60,
            kubernetes: false,
            rosetta: false,
            network_address: false,
        }
    }
}

impl ProfileCreateConfig {
    pub const MINIMUM_DISK_GB: usize = 10;

    pub fn validate(
        &self,
        existing_names: &HashSet<String>,
        host: HostCapabilities,
    ) -> Vec<ProfileValidationError> {
        let mut errors = Vec::new();

        if self.name.is_empty() {
            errors.push(ProfileValidationError::EmptyName);
        } else if !PROFILE_NAME_PATTERN.is_match(&self.name) {
            errors.push(ProfileValidationError::InvalidNameFormat);
        } else if existing_names.contains(&self.name) {
            errors.push(ProfileValidationError::DuplicateName(self.name.clone()));
        }

        let max_cpu = host.max_cpu();
        if self.cpu < 1 || self.cpu > max_cpu {
            errors.push(ProfileValidationError::InvalidCPU {
                min: 1,
                max: max_cpu,
            });
        }

        let max_memory = host.max_memory_gb();
        if self.memory_gb < 1 || self.memory_gb > max_memory {
            errors.push(ProfileValidationError::InvalidMemory {
                min: 1,
                max: max_memory,
            });
        }

        if self.disk_gb < Self::MINIMUM_DISK_GB {
            errors.push(ProfileValidationError::InvalidDisk {
                min: Self::MINIMUM_DISK_GB,
            });
        }

        if self.rosetta {
            if !host.is_apple_silicon {
                errors.push(ProfileValidationError::RosettaRequiresAppleSilicon);
            }
            if self.vm_type != VMType::Vz {
                errors.push(ProfileValidationError::RosettaRequiresVZ);
            }
        }

        errors
    }

    pub fn build_arguments(&self) -> Vec<String> {
        let mut args = vec![
            "start".to_string(),
            self.name.clone(),
            "--runtime".to_string(),
            self.runtime.as_str().to_string(),
            "--vm-type".to_string(),
            self.vm_type.as_str().to_string(),
            "--arch".to_string(),
            self.arch.as_str().to_string(),
            "--cpu".to_string(),
            self.cpu.to_string(),
            "--memory".to_string(),
            self.memory_gb.to_string(),
            "--disk".to_string(),
            self.disk_gb.to_string(),
        ];
        if self.kubernetes {
            args.push("--kubernetes".to_string());
        }
        if self.rosetta {
            args.push("--vz-rosetta".to_string());
        }
        if self.network_address {
            args.push("--network-address".to_string());
        }
        args
    }

    pub fn command_preview(&self, executable_name: &str) -> String {
        let mut tokens = Vec::with_capacity(16);
        tokens.push(executable_name.to_string());
        tokens.extend(self.build_arguments());
        tokens.join(" ")
    }
}
