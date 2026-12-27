use std::{fs, path::PathBuf, sync::OnceLock};

use crate::app_discovery::{AppShortcut, button_label, discover_start_menu_apps};
use butter_core::{DockLayout, DockMetrics, DockPreferences, Rect};
use windows::{
    Win32::{
        Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Gdi::{
            CreateRoundRectRgn, CreateSolidBrush, DeleteObject, GetMonitorInfoW,
            MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow, SetWindowRgn,
        },
        Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES,
        System::{
            Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
            LibraryLoader::GetModuleHandleW,
        },
        UI::{
            Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW, ShellExecuteW},
            WindowsAndMessaging::{
                BM_SETIMAGE, BS_ICON, CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW,
                DestroyIcon, DispatchMessageW, GetForegroundWindow, GetMessageW, HICON, HMENU,
                IMAGE_ICON, MSG, PostQuitMessage, RegisterClassW, SW_SHOWNOACTIVATE, SW_SHOWNORMAL,
                SendMessageW, ShowWindow, TranslateMessage, MB_ICONERROR, MB_OK, MessageBoxW,
                WINDOW_EX_STYLE, WINDOW_STYLE, WM_COMMAND, WM_DESTROY, WNDCLASSW, WS_CHILD,
                WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_TABSTOP, WS_VISIBLE,
            },
        },
    },
    core::{PCWSTR, w},
};

const WINDOW_CLASS: windows::core::PCWSTR = w!("ButterDockWindow");
const WINDOW_TITLE: windows::core::PCWSTR = w!("Butter");
const BUTTON_ID_START: u16 = 1;
const BUTTON_SIZE: i32 = 64;
const BUTTON_GAP: i32 = 12;
const DOCK_WIDTH: i32 = 560;
const DOCK_CORNER_RADIUS: i32 = 24;

static APP_SHORTCUTS: OnceLock<Vec<AppShortcut>> = OnceLock::new();

pub fn run() -> windows::core::Result<()> {
    let mut apps = discover_start_menu_apps();
    if apps.is_empty() {
        apps = fallback_apps();
    }

    let mut preferences = load_preferences();
    if preferences.app_order.is_empty() {
        preferences.app_order = apps.iter().map(|app| app.name.clone()).collect();
    }
    let discovered_names: Vec<String> = apps.iter().map(|app| app.name.clone()).collect();
    let ordered_names: Vec<String> = preferences
        .ordered_apps(&discovered_names)
        .into_iter()
        .map(str::to_owned)
        .collect();
    apps.sort_by_key(|app| {
        ordered_names
            .iter()
            .position(|name| name.eq_ignore_ascii_case(&app.name))
            .unwrap_or(usize::MAX)
    });
    save_preferences(&preferences);
    let _ = APP_SHORTCUTS.set(apps);

    // The background brush and registered window class are process-lifetime resources.
    // The brush is released after the message loop exits.
    unsafe {
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        let background = CreateSolidBrush(windows::Win32::Foundation::COLORREF(0x00221f2d));
        let class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hbrBackground: background,
            lpszClassName: WINDOW_CLASS,
            ..Default::default()
        };

        if RegisterClassW(&class) == 0 {
            let _ = DeleteObject(background.into());
            return Err(windows::core::Error::from_win32());
        }

        // Place Butter on the monitor containing the foreground window at startup.
        let foreground = GetForegroundWindow();
        let monitor = MonitorFromWindow(foreground, MONITOR_DEFAULTTONEAREST);
        let work_area = monitor_work_area(monitor)?;
        let layout = DockLayout {
            position: preferences.position,
            metrics: DockMetrics {
                width: DOCK_WIDTH as f32,
                edge_inset: preferences.edge_inset,
                ..DockMetrics::default()
            },
        };
        let dock = layout
            .calculate(Rect {
                x: work_area.left as f32,
                y: work_area.top as f32,
                width: (work_area.right - work_area.left) as f32,
                height: (work_area.bottom - work_area.top) as f32,
            })
            .ok_or_else(windows::core::Error::from_win32)?;

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(WS_EX_TOOLWINDOW.0 | WS_EX_TOPMOST.0),
            WINDOW_CLASS,
            WINDOW_TITLE,
            WS_POPUP,
            dock.x.round() as i32,
            dock.y.round() as i32,
            DOCK_WIDTH,
            dock.height.round() as i32,
            None,
            None,
            Some(instance),
            None,
        )?;

        // SetWindowRgn takes ownership of the region after a successful call.
        let region = CreateRoundRectRgn(
            0,
            0,
            DOCK_WIDTH,
            dock.height.round() as i32,
            DOCK_CORNER_RADIUS * 2,
            DOCK_CORNER_RADIUS * 2,
        );
        if region.is_invalid() || SetWindowRgn(hwnd, Some(region), true) == 0 {
            let _ = DeleteObject(region.into());
            return Err(windows::core::Error::from_win32());
        }

        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let icons = create_app_buttons(hwnd, instance)?;
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }

        for icon in icons {
            let _ = DestroyIcon(icon);
        }
        CoUninitialize();
        let _ = DeleteObject(background.into());
    }

    Ok(())
}

fn preferences_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .map(|path| path.join("Butter").join("preferences.json"))
}

fn load_preferences() -> DockPreferences {
    let Some(path) = preferences_path() else {
        return DockPreferences::default();
    };
    let Ok(contents) = fs::read_to_string(path) else {
        return DockPreferences::default();
    };
    match serde_json::from_str::<DockPreferences>(&contents) {
        Ok(preferences) if preferences.is_valid() => preferences,
        Ok(_) => {
            eprintln!("Butter preferences contain invalid values. Using defaults.");
            DockPreferences::default()
        }
        Err(error) => {
            eprintln!("Could not parse Butter preferences: {error}. Using defaults.");
            DockPreferences::default()
        }
    }
}

fn save_preferences(preferences: &DockPreferences) {
    let Some(path) = preferences_path() else {
        return;
    };
    let Some(directory) = path.parent() else {
        return;
    };
    if let Err(error) = fs::create_dir_all(directory) {
        eprintln!("Could not create the Butter settings directory: {error}");
        return;
    }
    match serde_json::to_string_pretty(preferences) {
        Ok(contents) => {
            if let Err(error) = fs::write(path, contents) {
                eprintln!("Could not save Butter preferences: {error}");
            }
        }
        Err(error) => eprintln!("Could not serialize Butter preferences: {error}"),
    }
}

fn fallback_apps() -> Vec<AppShortcut> {
    vec![
        AppShortcut {
            name: "Explorer".to_owned(),
            path: "explorer.exe".into(),
        },
        AppShortcut {
            name: "Notepad".to_owned(),
            path: "notepad.exe".into(),
        },
        AppShortcut {
            name: "Terminal".to_owned(),
            path: "wt.exe".into(),
        },
    ]
}

unsafe fn create_app_buttons(
    parent: HWND,
    instance: HINSTANCE,
) -> windows::core::Result<Vec<HICON>> {
    let apps = APP_SHORTCUTS.get().map_or(&[][..], Vec::as_slice);
    let count = apps.len() as i32;
    let total_width = count * BUTTON_SIZE + count.saturating_sub(1) * BUTTON_GAP;
    let start_x = (DOCK_WIDTH - total_width) / 2;
    let mut icons = Vec::with_capacity(apps.len());

    for (index, app) in apps.iter().enumerate() {
        let id = BUTTON_ID_START + index as u16;
        let label = button_label(&app.name);
        let label_wide = to_wide(&label);
        let icon_path = to_wide(&app.path.to_string_lossy());
        let mut file_info = SHFILEINFOW::default();
        let icon = unsafe {
            if SHGetFileInfoW(
                PCWSTR(icon_path.as_ptr()),
                FILE_FLAGS_AND_ATTRIBUTES(0),
                Some(&mut file_info),
                std::mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_LARGEICON,
            ) != 0
                && !file_info.hIcon.is_invalid()
            {
                Some(file_info.hIcon)
            } else {
                None
            }
        };
        let style = WS_CHILD
            | WS_VISIBLE
            | WS_TABSTOP
            | if icon.is_some() {
                WINDOW_STYLE(BS_ICON as u32)
            } else {
                WINDOW_STYLE(0)
            };
        let button = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("BUTTON"),
                if icon.is_some() {
                    PCWSTR::null()
                } else {
                    PCWSTR(label_wide.as_ptr())
                },
                style,
                start_x + index as i32 * (BUTTON_SIZE + BUTTON_GAP),
                6,
                BUTTON_SIZE,
                BUTTON_SIZE,
                Some(parent),
                Some(HMENU(id as usize as *mut std::ffi::c_void)),
                Some(instance),
                None,
            )?
        };
        if let Some(icon) = icon {
            unsafe {
                SendMessageW(
                    button,
                    BM_SETIMAGE,
                    Some(WPARAM(IMAGE_ICON.0 as usize)),
                    Some(LPARAM(icon.0 as isize)),
                );
            }
            icons.push(icon);
        }
    }
    Ok(icons)
}

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn monitor_work_area(
    monitor: windows::Win32::Graphics::Gdi::HMONITOR,
) -> windows::core::Result<windows::Win32::Foundation::RECT> {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };

    // monitor is a valid handle returned by MonitorFromWindow above.
    unsafe {
        GetMonitorInfoW(monitor, &mut info).ok()?;
    }

    Ok(info.rcWork)
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_COMMAND => {
            let control_id = (wparam.0 & 0xffff) as u16;
            let index = control_id.saturating_sub(BUTTON_ID_START) as usize;
            if let Some(app) = APP_SHORTCUTS.get().and_then(|apps| apps.get(index)) {
                let path = to_wide(&app.path.to_string_lossy());
                // ShellExecuteW opens the Start Menu shortcut using the registered handler.
                unsafe {
                    let result = ShellExecuteW(
                        Some(hwnd),
                        w!("open"),
                        PCWSTR(path.as_ptr()),
                        PCWSTR::null(),
                        PCWSTR::null(),
                        SW_SHOWNORMAL,
                    );
                    // ShellExecuteW reports launch failures using values at or below 32.
                    // Keep the failure visible instead of silently swallowing a broken shortcut.
                    if (result.0 as isize) <= 32 {
                        let message = format!(
                            "Windows could not open {} (ShellExecute error {}).",
                            app.name, result.0 as usize
                        );
                        let message_wide = to_wide(&message);
                        let title_wide = to_wide("Butter");
                        let _ = MessageBoxW(
                            Some(hwnd),
                            PCWSTR(message_wide.as_ptr()),
                            PCWSTR(title_wide.as_ptr()),
                            MB_OK | MB_ICONERROR,
                        );
                    }
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}
