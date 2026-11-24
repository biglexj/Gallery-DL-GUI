//! Icono residente en la bandeja del sistema de Windows (`SystemTray`).
//!
//! Ejecuta un bucle de mensajes Win32 en un hilo de fondo dedicado con:
//! - Icono en el área de notificación con tooltip "Gallery-DL GUI".
//! - Clic izquierdo: restaura y enfoca la ventana principal.
//! - Clic derecho: menú contextual ("Abrir Gallery-DL GUI", "Ver descargas", separador, "Salir").
//! - Retirada limpia del icono con `NIM_DELETE` al salir.

use std::sync::mpsc::Sender;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayEvent {
    OpenApp,
    OpenDownloads,
    QuitApp,
}

#[cfg(windows)]
mod win_tray {
    use super::TrayEvent;
    use std::sync::mpsc::Sender;
    use std::sync::{Arc, Mutex};
    use windows::core::{PCWSTR, w};
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::{
        NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
        DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, LoadIconW,
        MF_SEPARATOR, MF_STRING, MSG, PostMessageW, PostQuitMessage, RegisterClassExW,
        SW_RESTORE, SetForegroundWindow, ShowWindow, TPM_BOTTOMALIGN, TPM_RIGHTBUTTON,
        TrackPopupMenu, TranslateMessage, WINDOW_EX_STYLE, WM_APP, WM_COMMAND,
        WM_DESTROY, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP, WM_USER, WNDCLASSEXW,
        WS_OVERLAPPED,
    };

    const WM_TRAYICON: u32 = WM_USER + 100;
    const WM_TRAY_QUIT: u32 = WM_APP + 101;
    const IDM_OPEN: usize = 1001;
    const IDM_DOWNLOADS: usize = 1002;
    const IDM_QUIT: usize = 1003;
    const TRAY_UID: u32 = 1;

    static EVENT_SENDER: Mutex<Option<Sender<TrayEvent>>> = Mutex::new(None);

    unsafe extern "system" fn tray_window_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        unsafe {
            match msg {
                WM_TRAYICON => {
                    let event = (lparam.0 & 0xffff) as u32;
                    match event {
                        WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                            if let Ok(guard) = EVENT_SENDER.lock() {
                                if let Some(ref tx) = *guard {
                                    let _ = tx.send(TrayEvent::OpenApp);
                                }
                            }
                        }
                        WM_RBUTTONUP => {
                            let mut pt = POINT::default();
                            let _ = GetCursorPos(&mut pt);
                            let menu = CreatePopupMenu();
                            if let Ok(hmenu) = menu {
                                let _ = AppendMenuW(hmenu, MF_STRING, IDM_OPEN, w!("Abrir Gallery-DL GUI"));
                                let _ = AppendMenuW(hmenu, MF_STRING, IDM_DOWNLOADS, w!("Ver descargas"));
                                let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
                                let _ = AppendMenuW(hmenu, MF_STRING, IDM_QUIT, w!("Salir"));

                                let _ = SetForegroundWindow(hwnd);
                                let _ = TrackPopupMenu(
                                    hmenu,
                                    TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
                                    pt.x,
                                    pt.y,
                                    None,
                                    hwnd,
                                    None,
                                );
                                let _ = DestroyMenu(hmenu);
                            }
                        }
                        _ => {}
                    }
                    LRESULT(0)
                }
                WM_COMMAND => {
                    let cmd = wparam.0 as usize;
                    match cmd {
                        IDM_OPEN => {
                            if let Ok(guard) = EVENT_SENDER.lock() {
                                if let Some(ref tx) = *guard {
                                    let _ = tx.send(TrayEvent::OpenApp);
                                }
                            }
                        }
                        IDM_DOWNLOADS => {
                            if let Ok(guard) = EVENT_SENDER.lock() {
                                if let Some(ref tx) = *guard {
                                    let _ = tx.send(TrayEvent::OpenDownloads);
                                }
                            }
                        }
                        IDM_QUIT => {
                            if let Ok(guard) = EVENT_SENDER.lock() {
                                if let Some(ref tx) = *guard {
                                    let _ = tx.send(TrayEvent::QuitApp);
                                }
                            }
                        }
                        _ => {}
                    }
                    LRESULT(0)
                }
                WM_TRAY_QUIT => {
                    let _ = DestroyWindow(hwnd);
                    LRESULT(0)
                }
                WM_DESTROY => {
                    PostQuitMessage(0);
                    LRESULT(0)
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
    }

    pub struct WinTrayHandle {
        hwnd: HWND,
    }

    unsafe impl Send for WinTrayHandle {}
    unsafe impl Sync for WinTrayHandle {}

    impl WinTrayHandle {
        pub fn stop(&self) {
            unsafe {
                let _ = PostMessageW(Some(self.hwnd), WM_TRAY_QUIT, WPARAM(0), LPARAM(0));
            }
        }
    }

    pub fn start_tray(tx: Sender<TrayEvent>) -> Option<Arc<WinTrayHandle>> {
        {
            let mut guard = EVENT_SENDER.lock().ok()?;
            *guard = Some(tx);
        }

        let (ready_tx, ready_rx) = std::sync::mpsc::channel();

        std::thread::spawn(move || unsafe {
            let hinstance = GetModuleHandleW(None).unwrap_or_default();
            let class_name = w!("GalleryDLGuiTrayClass");

            let wnd_class = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(tray_window_proc),
                hInstance: hinstance.into(),
                lpszClassName: class_name,
                ..Default::default()
            };

            let _ = RegisterClassExW(&wnd_class);

            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class_name,
                w!("GalleryDLGuiTrayWindow"),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(HINSTANCE(hinstance.0)),
                None,
            );

            let Ok(hwnd) = hwnd else {
                let _ = ready_tx.send(None);
                return;
            };

            // Cargar icono: recurso 1 (app.rc) o icono de la aplicación por defecto
            let hicon = LoadIconW(Some(HINSTANCE(hinstance.0)), PCWSTR(1 as *const u16))
                .unwrap_or_else(|_| LoadIconW(None, windows::Win32::UI::WindowsAndMessaging::IDI_APPLICATION).unwrap_or_default());

            let mut nid = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: TRAY_UID,
                uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                uCallbackMessage: WM_TRAYICON,
                hIcon: hicon,
                ..Default::default()
            };

            let tip = "Gallery-DL GUI\0".encode_utf16().collect::<Vec<u16>>();
            let len = tip.len().min(nid.szTip.len());
            nid.szTip[..len].copy_from_slice(&tip[..len]);

            let _ = Shell_NotifyIconW(NIM_ADD, &nid);

            let handle = Arc::new(WinTrayHandle { hwnd });
            let _ = ready_tx.send(Some(handle));

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            // Al salir del bucle, limpiar icono de la bandeja
            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        });

        ready_rx.recv().ok().flatten()
    }

    pub fn restore_and_focus_window() {
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
            let names = [w!("Gallery-DL GUI"), w!("Gallery-DL GUI [Dev]")];
            for name in names {
                if let Ok(hwnd) = FindWindowW(None, name) {
                    if !hwnd.is_invalid() && hwnd.0 != std::ptr::null_mut() {
                        let _ = ShowWindow(hwnd, SW_RESTORE);
                        let _ = SetForegroundWindow(hwnd);
                        return;
                    }
                }
            }
        }
    }
}

pub struct TrayManager {
    #[cfg(windows)]
    handle: Option<std::sync::Arc<win_tray::WinTrayHandle>>,
}

impl TrayManager {
    pub fn start(tx: Sender<TrayEvent>) -> Self {
        #[cfg(windows)]
        {
            let handle = win_tray::start_tray(tx);
            Self { handle }
        }
        #[cfg(not(windows))]
        {
            let _ = tx;
            Self {}
        }
    }

    pub fn restore_window() {
        #[cfg(windows)]
        win_tray::restore_and_focus_window();
    }
}

impl Drop for TrayManager {
    fn drop(&mut self) {
        #[cfg(windows)]
        if let Some(ref handle) = self.handle {
            handle.stop();
        }
    }
}
