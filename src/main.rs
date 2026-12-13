use std::sync::{Arc, Mutex};

use colima_ui::core::binary_locator::{BinaryKind, BinaryLocating, BinaryLocator};
use colima_ui::core::command_runner::{CommandRunner, ProcessRunner};
use colima_ui::core::settings::AppSettings;
use colima_ui::services::colima_service::{ColimaService, ColimaServicing};
use colima_ui::ui::app::ColimaUiApp;

const APP_ICON_PNG: &[u8] = include_bytes!("../assets/app_icon.png");

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    if std::env::args().any(|arg| arg == "--self-check") {
        let code = run_self_check();
        std::process::exit(code);
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1369.0, 1095.0]) // the design mockup's window
        .with_min_inner_size([1280.0, 720.0]) // narrowest width the three-card overview rows fit
        .with_title("Colima UI")
        // The sidebar runs under the traffic lights, as in the design mockup.
        .with_fullsize_content_view(true)
        .with_titlebar_shown(false)
        .with_title_shown(false);

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    if let Err(err) = eframe::run_native(
        "Colima UI",
        native_options,
        Box::new(|cc| Ok(Box::new(ColimaUiApp::live(&cc.egui_ctx)))),
    ) {
        eprintln!("Failed to launch Colima UI: {err}");
        std::process::exit(1);
    }
}

fn load_app_icon() -> Option<egui::IconData> {
    let decoded = image::load_from_memory(APP_ICON_PNG).ok()?.to_rgba8();
    let (width, height) = (decoded.width(), decoded.height());
    Some(egui::IconData {
        rgba: decoded.into_raw(),
        width,
        height,
    })
}

fn run_self_check() -> i32 {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio self-check runtime");

    rt.block_on(async {
        let settings = Arc::new(Mutex::new(AppSettings::live()));
        let locator: Arc<dyn BinaryLocating> = Arc::new(BinaryLocator::live(settings));
        let resolution = locator.locate_all();
        println!(
            "colima={} docker={}",
            resolution
                .colima
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "missing".to_string()),
            resolution
                .docker
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "missing".to_string()),
        );

        if locator.locate(BinaryKind::Colima).is_some() {
            let runner: Arc<dyn CommandRunner> = Arc::new(ProcessRunner::default());
            let service = ColimaService::live(runner, locator);
            match service.list_profiles().await {
                Ok(profiles) => {
                    println!("profiles={}", profiles.len());
                }
                Err(err) => {
                    println!("list_profiles_error={err}");
                }
            }
        }
        0
    })
}
