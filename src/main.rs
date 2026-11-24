#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod features;
mod platform;
mod ui;

use features::{
    interception::server::start_interception_server,
    synapse::protocol::{SynapseAction, SynapseUriParser, register_protocol_if_windows},
};
use gpui::{
    App, AppContext, Application, Bounds, KeyBinding, SharedString, TitlebarOptions, WindowBounds,
    WindowOptions, actions, px, size,
};
use platform::{
    settings::AppSettings,
    single_instance::{acquire_or_transfer, is_dev_mode, listen_for_requests},
    tray::TrayManager,
};
use std::sync::mpsc;
use ui::{app::GalleryDlApp, icons::GalleryAssets};

actions!(
    gallery_dl_gui,
    [
        PasteUrl,
        StartOrStopDownload,
        CancelOrDismiss,
        CycleMode,
        ToggleTheme,
        OpenSettings,
        OpenAbout,
    ]
);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let Some(lock_listener) = acquire_or_transfer(&args) else {
        return;
    };

    register_protocol_if_windows();

    let initial_synapse = args.iter().find_map(|a| SynapseUriParser::parse(Some(a)));
    let initial_url = match initial_synapse {
        Some(SynapseAction::Download { url, .. }) | Some(SynapseAction::Enqueue { url, .. }) => {
            Some(url)
        }
        _ => args
            .iter()
            .find(|a| {
                let l = a.to_ascii_lowercase();
                l.starts_with("http://") || l.starts_with("https://")
            })
            .cloned(),
    };

    let (synapse_tx, synapse_rx) = mpsc::channel();
    listen_for_requests(lock_listener, synapse_tx);

    let settings = AppSettings::load();
    let (interception_tx, interception_rx) = mpsc::channel();
    start_interception_server(interception_tx, settings.last_destination.clone());

    let (tray_tx, tray_rx) = mpsc::channel();
    let _tray = TrayManager::start(tray_tx);

    let title = if is_dev_mode() {
        "Gallery-DL GUI [Dev]"
    } else {
        "Gallery-DL GUI"
    };

    Application::new()
        .with_assets(GalleryAssets)
        .run(move |cx: &mut App| {
            cx.bind_keys([
                KeyBinding::new("ctrl-v", PasteUrl, Some("GalleryDlGui")),
                KeyBinding::new("escape", CancelOrDismiss, Some("GalleryDlGui")),
                KeyBinding::new("ctrl-t", CycleMode, Some("GalleryDlGui")),
                KeyBinding::new("ctrl-shift-t", ToggleTheme, Some("GalleryDlGui")),
                KeyBinding::new("ctrl-,", OpenSettings, Some("GalleryDlGui")),
                KeyBinding::new("f1", OpenAbout, Some("GalleryDlGui")),
            ]);
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            let bounds = Bounds::centered(
                None,
                size(
                    px(settings.window_width.clamp(800, 3840) as f32),
                    px(settings.window_height.clamp(600, 2160) as f32),
                ),
                cx,
            );

            if let Err(err) = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(520.), px(560.))),
                    titlebar: Some(TitlebarOptions {
                        title: Some(SharedString::from(title)),
                        ..Default::default()
                    }),
                    app_id: Some("com.biglexj.gallerydl.gpui".into()),
                    ..Default::default()
                },
                |window, cx| {
                    cx.new(|cx| {
                        GalleryDlApp::new(
                            window,
                            cx,
                            initial_url,
                            interception_rx,
                            synapse_rx,
                            tray_rx,
                        )
                    })
                },
            ) {
                eprintln!("No se pudo abrir Gallery-DL GUI GPUI: {err:#}");
                cx.quit();
            }
            cx.activate(true);
        });
}
