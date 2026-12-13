use std::path::PathBuf;

/// Manages macOS LaunchAgent plist registration for Launch at Login.
#[derive(Debug, Clone)]
pub struct LaunchAtLoginManager {
    plist_path: PathBuf,
    executable_path: Option<PathBuf>,
}

impl LaunchAtLoginManager {
    const LABEL: &'static str = "com.colimaui.app";

    pub fn new(plist_path: PathBuf, executable_path: Option<PathBuf>) -> Self {
        Self {
            plist_path,
            executable_path,
        }
    }

    pub fn live() -> Self {
        let plist_path = dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("Library/LaunchAgents")
            .join(format!("{}.plist", Self::LABEL));
        let executable_path = std::env::current_exe().ok();
        Self {
            plist_path,
            executable_path,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.plist_path.exists()
    }

    pub fn set_enabled(&self, enabled: bool) -> Result<(), String> {
        if enabled {
            let exe = self
                .executable_path
                .as_ref()
                .ok_or_else(|| "Unable to determine current executable path.".to_string())?;
            if let Some(parent) = self.plist_path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create LaunchAgents directory: {e}"))?;
            }
            let plist = Self::build_plist(&exe.to_string_lossy());
            std::fs::write(&self.plist_path, plist)
                .map_err(|e| format!("Failed to write LaunchAgent plist: {e}"))?;
        } else if self.plist_path.exists() {
            std::fs::remove_file(&self.plist_path)
                .map_err(|e| format!("Failed to remove LaunchAgent plist: {e}"))?;
        }
        Ok(())
    }

    fn build_plist(executable: &str) -> String {
        let escaped = executable
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{label}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{exe}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
</dict>
</plist>
"#,
            label = Self::LABEL,
            exe = escaped
        )
    }
}
