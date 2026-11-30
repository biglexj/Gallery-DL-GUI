//! Estado raíz de la aplicación, ciclo de eventos y renderizado principal (`Render`).

use crate::{
    CancelOrDismiss, CycleMode, OpenAbout, OpenSettings, PasteUrl, StartOrStopDownload,
    ToggleTheme,
    features::{
        downloads::{
            downloader::{DownloadCancelToken, Downloader, spawn_download},
            models::{
                APP_VERSION, DirectoryStructure, DownloadEvent, DownloadHistoryItem,
                current_time_millis,
            },
        },
        interception::server::InterceptionEvent,
        synapse::protocol::SynapseAction,
        updates::{
            app_updater,
            engine_updater::{EngineUpdateCheckResult, check_update, download_and_update},
        },
    },
    platform::{
        modal_backdrop,
        settings::{
            AppSettings, choose_cookie_file, choose_directory, detect_cookie_status, load_history,
            open_folder_in_explorer, replace_cookie_from_file, save_history,
        },
        tray::{TrayEvent, TrayManager},
    },
    ui::{
        components::controls::render_update_toast,
        modals::DialogTab,
        theme::{self, ThemeMode, ThemeName},
    },
};
use gpui::{
    Context, FocusHandle, KeyDownEvent, MouseButton, Subscription, Timer, Window, WindowAppearance,
    div, prelude::*, px, rgb,
};
use std::{
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    time::Duration,
};

fn is_dark_appearance(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

pub enum PickerResult {
    Directory(Option<std::path::PathBuf>),
    CookieFile(Option<std::path::PathBuf>),
}

pub struct GalleryDlApp {
    pub logo: Arc<gpui::Image>,
    pub root_focus: FocusHandle,
    pub url_focus: FocusHandle,
    pub url_focused: bool,
    pub settings: AppSettings,
    pub system_dark: bool,
    pub url: String,
    pub destination: String,
    pub selected_structure: DirectoryStructure,
    pub structure_dropdown_open: bool,
    pub logs: Vec<String>,
    pub is_downloading: bool,
    pub status_text: String,
    pub cancel_token: Option<DownloadCancelToken>,
    pub history: Vec<DownloadHistoryItem>,
    pub show_settings_dialog: bool,
    pub modal_backdrop: Option<Arc<gpui::RenderImage>>,
    pub dialog_tab: DialogTab,
    pub licenses_expanded: bool,
    pub extension_enabled: bool,
    pub engine_version: Option<String>,
    pub is_updating_engine: bool,
    pub engine_status_message: Option<String>,
    pub cookie_status: Option<String>,
    pub app_update_state: app_updater::State,
    pub app_update_manual: bool,
    pub update_toast: Option<String>,
    update_toast_ticks: u16,
    app_update_tx: Sender<Result<app_updater::Outcome, String>>,
    app_update_rx: Receiver<Result<app_updater::Outcome, String>>,
    picker_open: bool,
    picker_tx: Sender<PickerResult>,
    picker_rx: Receiver<PickerResult>,
    download_tx: Sender<DownloadEvent>,
    download_rx: Receiver<DownloadEvent>,
    engine_update_tx: Sender<(Option<String>, String, bool)>,
    engine_update_rx: Receiver<(Option<String>, String, bool)>,
    interception_rx: Receiver<InterceptionEvent>,
    synapse_rx: Receiver<SynapseAction>,
    tray_rx: Receiver<TrayEvent>,
    _appearance_observer: Subscription,
}

impl GalleryDlApp {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        initial_url: Option<String>,
        interception_rx: Receiver<InterceptionEvent>,
        synapse_rx: Receiver<SynapseAction>,
        tray_rx: Receiver<TrayEvent>,
    ) -> Self {
        let root_focus = cx.focus_handle();
        let url_focus = cx.focus_handle().tab_stop(true);
        url_focus.focus(window);

        let settings = AppSettings::load();
        if settings.auto_start {
            settings.apply_auto_start(true);
        }
        let history = load_history();
        let system_dark = is_dark_appearance(window.appearance());

        window.on_window_should_close(cx, |window, _cx| {
            let mut latest = AppSettings::load();
            let maximized = window.is_maximized();
            latest.window_is_maximized = maximized;
            if !maximized {
                let bounds = window.bounds();
                latest.window_width = (f32::from(bounds.size.width).round() as i32).max(480) as u32;
                latest.window_height = (f32::from(bounds.size.height).round() as i32).max(520) as u32;
                latest.window_position_x = Some(f32::from(bounds.origin.x).round() as i32);
                latest.window_position_y = Some(f32::from(bounds.origin.y).round() as i32);
            }
            let _ = latest.save();
            true
        });

        let appearance_observer = cx.observe_window_appearance(window, |view, window, cx| {
            let dark = is_dark_appearance(window.appearance());
            if view.system_dark != dark {
                view.system_dark = dark;
                cx.notify();
            }
        });

        let (picker_tx, picker_rx) = mpsc::channel();
        let (download_tx, download_rx) = mpsc::channel();
        let (engine_update_tx, engine_update_rx) = mpsc::channel();
        let (app_update_tx, app_update_rx) = mpsc::channel();
        let startup_update_tx = app_update_tx.clone();
        std::thread::spawn(move || {
            let _ = startup_update_tx.send(app_updater::check(APP_VERSION));
        });

        // Consultar versión activa del motor en hilo de fondo para no bloquear el arranque
        let tx_ver = engine_update_tx.clone();
        std::thread::spawn(move || {
            if let Some(ver) = Downloader::get_active_engine_version() {
                let _ = tx_ver.send((Some(ver), String::new(), false));
            }
        });

        cx.spawn(async move |view, cx| {
            loop {
                Timer::after(Duration::from_millis(60)).await;
                if view.update(cx, |view, cx| view.poll_events(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();

        let cookie_status = detect_cookie_status(settings.default_browser_cookies.as_deref());
        let destination = settings.last_destination.clone();
        let selected_structure = settings.default_directory_structure;

        Self {
            logo: Arc::new(gpui::Image::from_bytes(
                gpui::ImageFormat::Png,
                include_bytes!("../../assets/branding/icons/icon-transparent.png").to_vec(),
            )),
            root_focus,
            url_focus,
            url_focused: true,
            settings,
            system_dark,
            url: initial_url.unwrap_or_default(),
            destination,
            selected_structure,
            structure_dropdown_open: false,
            logs: Vec::new(),
            is_downloading: false,
            status_text: "Listo".into(),
            cancel_token: None,
            history,
            show_settings_dialog: false,
            modal_backdrop: None,
            dialog_tab: DialogTab::Settings,
            licenses_expanded: false,
            extension_enabled: true,
            engine_version: None,
            is_updating_engine: false,
            engine_status_message: None,
            cookie_status,
            app_update_state: app_updater::State::Checking,
            app_update_manual: false,
            update_toast: None,
            update_toast_ticks: 0,
            app_update_tx,
            app_update_rx,
            picker_open: false,
            picker_tx,
            picker_rx,
            download_tx,
            download_rx,
            engine_update_tx,
            engine_update_rx,
            interception_rx,
            synapse_rx,
            tray_rx,
            _appearance_observer: appearance_observer,
        }
    }

    fn poll_events(&mut self, cx: &mut Context<Self>) {
        let mut changed = false;
        while let Ok(result) = self.app_update_rx.try_recv() {
            let manual = self.app_update_manual;
            self.app_update_manual = false;
            let show_toast = manual
                && matches!(
                    &result,
                    Ok(app_updater::Outcome::Current(_))
                        | Ok(app_updater::Outcome::Ahead(_)) if !cfg!(debug_assertions)
                )
                || (manual && matches!(&result, Ok(app_updater::Outcome::Current(_))));
            self.app_update_state = match result {
                Ok(outcome) => app_updater::State::Done(outcome),
                Err(message) => app_updater::State::Failed(message),
            };
            if show_toast {
                self.update_toast = Some("No se han encontrado actualizaciones".into());
                self.update_toast_ticks = 67;
            }
            changed = true;
        }
        if self.update_toast_ticks > 0 {
            self.update_toast_ticks -= 1;
            if self.update_toast_ticks == 0 {
                self.update_toast = None;
                changed = true;
            }
        }

        while let Ok(res) = self.picker_rx.try_recv() {
            self.picker_open = false;
            match res {
                PickerResult::Directory(Some(folder)) => {
                    let path_str = folder.to_string_lossy().to_string();
                    self.destination = path_str.clone();
                    self.settings.last_destination = path_str;
                    let _ = self.settings.save();
                    changed = true;
                }
                PickerResult::CookieFile(Some(cookie_file)) => {
                    if let Some(msg) = replace_cookie_from_file(&cookie_file, &mut self.settings) {
                        self.cookie_status = Some(msg);
                        changed = true;
                    }
                }
                PickerResult::Directory(None) | PickerResult::CookieFile(None) => {}
            }
        }

        while let Ok(ev) = self.download_rx.try_recv() {
            changed = true;
            match ev {
                DownloadEvent::Preparing => {
                    self.status_text = "Iniciando motor...".into();
                }
                DownloadEvent::Log(line) => {
                    self.logs.push(line);
                }
                DownloadEvent::Success {
                    message,
                    downloaded_files,
                    output_directory,
                    collection_title,
                } => {
                    self.status_text = message;
                    self.is_downloading = false;
                    self.cancel_token = None;
                    let item = DownloadHistoryItem {
                        id: format!("hist_{}", current_time_millis()),
                        url: self.url.trim().to_string(),
                        destination: self.destination.trim().to_string(),
                        timestamp: current_time_millis(),
                        status: "Exitoso".into(),
                        directory_structure: self.selected_structure.name().to_string(),
                        downloaded_files,
                        output_directory,
                        collection_title,
                    };
                    self.history.insert(0, item);
                    let _ = save_history(&self.history);
                }
                DownloadEvent::Failure {
                    error,
                    downloaded_files,
                    output_directory,
                    collection_title,
                } => {
                    self.status_text = error;
                    self.is_downloading = false;
                    self.cancel_token = None;
                    let item = DownloadHistoryItem {
                        id: format!("hist_{}", current_time_millis()),
                        url: self.url.trim().to_string(),
                        destination: self.destination.trim().to_string(),
                        timestamp: current_time_millis(),
                        status: "Fallido".into(),
                        directory_structure: self.selected_structure.name().to_string(),
                        downloaded_files,
                        output_directory,
                        collection_title,
                    };
                    self.history.insert(0, item);
                    let _ = save_history(&self.history);
                }
            }
        }

        while let Ok((new_ver, status_msg, finished)) = self.engine_update_rx.try_recv() {
            changed = true;
            if let Some(v) = new_ver {
                self.engine_version = Some(v);
            }
            if !status_msg.is_empty() {
                self.engine_status_message = Some(status_msg);
            }
            if finished {
                self.is_updating_engine = false;
            }
        }

        while let Ok(ev) = self.interception_rx.try_recv() {
            changed = true;
            match ev {
                InterceptionEvent::UrlReceived(u) => {
                    if !u.trim().is_empty() {
                        self.url = u;
                    }
                }
                InterceptionEvent::CookiesSynced(path) => {
                    self.settings.default_browser_cookies = Some(path.clone());
                    let _ = self.settings.save();
                    self.cookie_status = detect_cookie_status(Some(&path))
                        .map(|s| s.replace("Cargada", "✅ Sincronizada"));
                    self.logs
                        .push("[System] Cookies de sesión sincronizadas desde el navegador.".into());
                }
                InterceptionEvent::HistoryAdded(item) => {
                    if !self.history.iter().any(|h| h.id == item.id) {
                        let count = item.downloaded_files.len();
                        let out = item
                            .output_directory
                            .clone()
                            .unwrap_or_else(|| item.destination.clone());
                        self.history.insert(0, item);
                        let _ = save_history(&self.history);
                        self.logs.push(format!(
                            "[System] ✅ Descarga directa completada: {count} imágenes guardadas en {out}"
                        ));
                    }
                }
                InterceptionEvent::FocusRequested => {
                    TrayManager::restore_window();
                    cx.activate(true);
                }
            }
        }

        while let Ok(action) = self.synapse_rx.try_recv() {
            changed = true;
            match action {
                SynapseAction::Download {
                    url, destination, ..
                } => {
                    self.url = url;
                    if let Some(dest) = destination {
                        if !dest.trim().is_empty() {
                            self.destination = dest;
                        }
                    }
                    TrayManager::restore_window();
                    cx.activate(true);
                }
                SynapseAction::Enqueue { url, .. } => {
                    self.url = url;
                    TrayManager::restore_window();
                    cx.activate(true);
                }
                SynapseAction::OpenFolder { path } => {
                    let target = path.unwrap_or_else(|| self.destination.clone());
                    open_folder_in_explorer(&target);
                }
                SynapseAction::Focus => {
                    TrayManager::restore_window();
                    cx.activate(true);
                }
            }
        }

        while let Ok(tray_ev) = self.tray_rx.try_recv() {
            changed = true;
            match tray_ev {
                TrayEvent::OpenApp => {
                    TrayManager::restore_window();
                    cx.activate(true);
                }
                TrayEvent::OpenDownloads => {
                    open_folder_in_explorer(&self.destination);
                }
                TrayEvent::QuitApp => {
                    cx.quit();
                }
            }
        }

        if changed {
            cx.notify();
        }
    }

    pub fn set_theme(&mut self, theme: ThemeName, cx: &mut Context<Self>) {
        self.settings.appearance.theme = theme;
        let _ = self.settings.save();
        cx.notify();
    }

    pub fn set_mode(&mut self, mode: ThemeMode, cx: &mut Context<Self>) {
        self.settings.appearance.mode = mode;
        let _ = self.settings.save();
        cx.notify();
    }

    pub fn cycle_mode(&mut self, cx: &mut Context<Self>) {
        let next = self.settings.appearance.mode.next();
        self.set_mode(next, cx);
    }

    pub fn toggle_auto_start(&mut self, cx: &mut Context<Self>) {
        self.settings.auto_start = !self.settings.auto_start;
        self.settings.apply_auto_start(self.settings.auto_start);
        let _ = self.settings.save();
        cx.notify();
    }

    pub fn toggle_minimize_to_tray(&mut self, cx: &mut Context<Self>) {
        self.settings.minimize_to_tray = !self.settings.minimize_to_tray;
        let _ = self.settings.save();
        cx.notify();
    }

    pub fn select_directory_structure(
        &mut self,
        structure: DirectoryStructure,
        cx: &mut Context<Self>,
    ) {
        self.selected_structure = structure;
        self.structure_dropdown_open = false;
        self.settings.default_directory_structure = structure;
        let _ = self.settings.save();
        cx.notify();
    }

    pub fn choose_destination_interactive(&mut self, _cx: &mut Context<Self>) {
        if self.picker_open {
            return;
        }
        self.picker_open = true;
        let tx = self.picker_tx.clone();
        std::thread::spawn(move || {
            let folder = choose_directory("Seleccionar carpeta de guardado");
            let _ = tx.send(PickerResult::Directory(folder));
        });
    }

    pub fn replace_cookie_interactive(&mut self, _cx: &mut Context<Self>) {
        if self.picker_open {
            return;
        }
        self.picker_open = true;
        let tx = self.picker_tx.clone();
        std::thread::spawn(move || {
            let cookie_file = choose_cookie_file();
            let _ = tx.send(PickerResult::CookieFile(cookie_file));
        });
    }

    pub fn trigger_app_update_check(&mut self, cx: &mut Context<Self>) {
        if matches!(self.app_update_state, app_updater::State::Checking) {
            return;
        }
        self.app_update_manual = true;
        self.update_toast = None;
        self.app_update_state = app_updater::State::Checking;
        cx.notify();
        let tx = self.app_update_tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(app_updater::check(APP_VERSION));
        });
    }

    pub fn trigger_engine_update(&mut self, cx: &mut Context<Self>) {
        if self.is_updating_engine {
            return;
        }
        self.is_updating_engine = true;
        self.engine_status_message = Some("🔍 Comprobando última versión en Codeberg...".into());
        cx.notify();

        let tx = self.engine_update_tx.clone();
        std::thread::spawn(move || match check_update() {
            EngineUpdateCheckResult::UpToDate { current_version } => {
                let _ = tx.send((
                    Some(current_version.clone()),
                    format!("✅ El motor ya está al día (v{current_version})"),
                    true,
                ));
            }
            EngineUpdateCheckResult::Error { message } => {
                let _ = tx.send((None, format!("⚠️ {message}"), true));
            }
            EngineUpdateCheckResult::UpdateAvailable {
                latest_version,
                download_url,
                ..
            } => {
                let _ = tx.send((
                    None,
                    format!("⬇️ Descargando v{latest_version}..."),
                    false,
                ));
                match download_and_update(&download_url, &latest_version) {
                    Ok(new_ver) => {
                        let _ = tx.send((
                            Some(new_ver.clone()),
                            format!("✅ Motor actualizado exitosamente a v{new_ver}"),
                            true,
                        ));
                    }
                    Err(err) => {
                        let _ = tx.send((
                            None,
                            format!("⚠️ Error al instalar actualización: {err}"),
                            true,
                        ));
                    }
                }
            }
        });
    }

    pub fn start_or_stop_download(&mut self, cx: &mut Context<Self>) {
        if self.is_downloading {
            if let Some(token) = self.cancel_token.take() {
                token.cancel();
            }
            self.is_downloading = false;
            self.status_text = "Descarga cancelada por el usuario".into();
            self.logs.push("[System] Descarga cancelada.".into());
            cx.notify();
            return;
        }

        if self.url.trim().is_empty() {
            self.status_text = "El enlace no puede estar vacío".into();
            cx.notify();
            return;
        }

        self.logs.clear();
        self.is_downloading = true;
        self.structure_dropdown_open = false;
        self.status_text = "Iniciando descarga...".into();
        let token = spawn_download(
            self.url.trim().to_string(),
            self.destination.trim().to_string(),
            self.selected_structure,
            self.download_tx.clone(),
        );
        self.cancel_token = Some(token);
        cx.notify();
    }

    pub fn clear_history(&mut self, cx: &mut Context<Self>) {
        self.history.clear();
        let _ = save_history(&self.history);
        cx.notify();
    }

    pub fn remove_history_item(&mut self, id: &str, cx: &mut Context<Self>) {
        self.history.retain(|item| item.id != id);
        let _ = save_history(&self.history);
        cx.notify();
    }

    pub fn paste_url_from_clipboard(&mut self, cx: &mut Context<Self>) {
        if self.is_downloading {
            return;
        }
        if let Some(item) = cx.read_from_clipboard() {
            if let Some(text) = item.text() {
                let clean = text.trim();
                if !clean.is_empty() {
                    self.url = clean.lines().next().unwrap_or(clean).trim().to_string();
                    cx.notify();
                }
            }
        }
    }

    pub fn open_dialog(&mut self, tab: DialogTab, window: &mut Window, cx: &mut Context<Self>) {
        let opening = !self.show_settings_dialog;
        self.structure_dropdown_open = false;
        if opening {
            if let Some(old) = self.modal_backdrop.take() {
                cx.drop_image(old, Some(window));
            }
            self.modal_backdrop = modal_backdrop::capture(window);
        }
        self.dialog_tab = tab;
        self.show_settings_dialog = true;
        cx.notify();
    }

    pub fn close_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_settings_dialog = false;
        if let Some(backdrop) = self.modal_backdrop.take() {
            cx.drop_image(backdrop, Some(window));
        }
        cx.notify();
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.show_settings_dialog || self.is_downloading || !self.url_focused {
            return;
        }
        let key = event.keystroke.key.as_str();
        let modifiers = &event.keystroke.modifiers;

        if modifiers.control || modifiers.platform {
            if key.eq_ignore_ascii_case("v") {
                self.paste_url_from_clipboard(cx);
                return;
            }
            if key.eq_ignore_ascii_case("u") {
                self.url.clear();
                cx.notify();
                return;
            }
            return;
        }

        match key {
            "backspace" => {
                self.url.pop();
                cx.notify();
            }
            "delete" => {
                self.url.clear();
                cx.notify();
            }
            "enter" => {
                self.start_or_stop_download(cx);
            }
            "space" => {
                self.url.push(' ');
                cx.notify();
            }
            _ => {
                if let Some(ch) = &event.keystroke.key_char {
                    for c in ch.chars() {
                        if !c.is_control() {
                            self.url.push(c);
                        }
                    }
                    cx.notify();
                } else if key.len() == 1 {
                    if let Some(mut c) = key.chars().next() {
                        if modifiers.shift {
                            c = c.to_ascii_uppercase();
                        }
                        if !c.is_control() {
                            self.url.push(c);
                            cx.notify();
                        }
                    }
                }
            }
        }
    }
}

impl Render for GalleryDlApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let use_stacked_scroll = viewport.width < px(640.) || viewport.height < px(560.);
        let is_mobile_dialog = viewport.width < px(560.);
        let dark = self.settings.appearance.resolved_dark(self.system_dark);
        let aurora = self.settings.appearance.theme == ThemeName::Aurora;
        let palette = theme::palette(self.settings.appearance.theme, dark);

        let body = if use_stacked_scroll {
            div()
                .id("narrow-body-scroll")
                .w_full()
                .min_w(px(0.))
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .w_full()
                        .flex_shrink_0()
                        .child(self.render_download_card(aurora, &palette, cx)),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(220.))
                        .flex_shrink_0()
                        .child(self.render_logs_card(dark, &palette)),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(320.))
                        .flex_shrink_0()
                        .child(self.render_history_card(aurora, &palette, cx)),
                )
                .into_any_element()
        } else {
            div()
                .w_full()
                .min_w(px(0.))
                .flex_1()
                .min_h(px(0.))
                .overflow_hidden()
                .flex()
                .flex_row()
                .gap_4()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .h_full()
                        .min_h(px(0.))
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .gap(px(14.))
                        .child(
                            div()
                                .w_full()
                                .flex_shrink_0()
                                .child(self.render_download_card(aurora, &palette, cx)),
                        )
                        .child(self.render_logs_card(dark, &palette)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .h_full()
                        .min_h(px(0.))
                        .overflow_hidden()
                        .child(self.render_history_card(aurora, &palette, cx)),
                )
                .into_any_element()
        };

        let mut root = div()
            .id("root")
            .relative()
            .size_full()
            .overflow_hidden()
            .font_family("Segoe UI")
            .text_base()
            .bg(rgb(palette.background))
            .text_color(rgb(palette.foreground))
            .p_4()
            .flex()
            .flex_col()
            .gap_4()
            .track_focus(&self.root_focus)
            .key_context("GalleryDlGui")
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, _, _, cx| {
                    if view.structure_dropdown_open {
                        view.structure_dropdown_open = false;
                        cx.notify();
                    }
                }),
            )
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_action(cx.listener(|view, _: &PasteUrl, _, cx| {
                view.paste_url_from_clipboard(cx);
            }))
            .on_action(cx.listener(|view, _: &StartOrStopDownload, _, cx| {
                view.start_or_stop_download(cx);
            }))
            .on_action(cx.listener(|view, _: &CancelOrDismiss, window, cx| {
                if view.show_settings_dialog {
                    view.close_dialog(window, cx);
                } else if view.structure_dropdown_open {
                    view.structure_dropdown_open = false;
                    cx.notify();
                } else if view.is_downloading {
                    view.start_or_stop_download(cx);
                }
            }))
            .on_action(cx.listener(|view, _: &CycleMode, _, cx| {
                view.cycle_mode(cx);
            }))
            .on_action(cx.listener(|view, _: &ToggleTheme, _, cx| {
                let next = match view.settings.appearance.theme {
                    ThemeName::Aurora => ThemeName::Classic,
                    ThemeName::Classic => ThemeName::Aurora,
                };
                view.set_theme(next, cx);
            }))
            .on_action(cx.listener(|view, _: &OpenSettings, window, cx| {
                view.open_dialog(DialogTab::Settings, window, cx);
            }))
            .on_action(cx.listener(|view, _: &OpenAbout, window, cx| {
                view.open_dialog(DialogTab::About, window, cx);
            }))
            .child(self.render_header(&palette, cx))
            .child(body);

        if self.show_settings_dialog {
            root = root.child(self.render_settings_dialog(
                is_mobile_dialog,
                window.viewport_size(),
                aurora,
                &palette,
                cx,
            ));
        }

        if let Some(msg) = &self.update_toast {
            root = root.child(render_update_toast(msg, &palette));
        }

        root
    }
}
