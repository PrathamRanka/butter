use butter_core::{DockLayout, Rect};
use windows::{
    core::w,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Gdi::{
            CreateSolidBrush, DeleteObject, GetMonitorInfoW, MonitorFromPoint, MONITORINFO,
            MONITOR_DEFAULTTONEAREST,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, PostQuitMessage,
            RegisterClassW, ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW, MSG,
            SW_SHOWNOACTIVATE, WINDOW_EX_STYLE, WM_DESTROY, WNDCLASSW, WS_EX_LAYERED,
            WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
        },
    },
};

const WINDOW_CLASS: windows::core::PCWSTR = w!("ButterDockWindow");
const WINDOW_TITLE: windows::core::PCWSTR = w!("Butter");

pub fn run() -> windows::core::Result<()> {
    // The brush and registered class live for the process lifetime. The brush is released
    // after the window message loop exits.
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let background = CreateSolidBrush(windows::Win32::Foundation::COLORREF(0x001d1d1d));
        let class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            hbrBackground: background,
            lpszClassName: WINDOW_CLASS,
            ..Default::default()
        };

        if RegisterClassW(&class) == 0 {
            let _ = DeleteObject(background.into());
            return Err(windows::core::Error::from_win32());
        }

        let monitor = MonitorFromPoint(
            windows::Win32::Foundation::POINT { x: 0, y: 0 },
            MONITOR_DEFAULTTONEAREST,
        );
        let work_area = monitor_work_area(monitor)?;
        let dock = DockLayout::default()
            .calculate(Rect {
                x: work_area.left as f32,
                y: work_area.top as f32,
                width: (work_area.right - work_area.left) as f32,
                height: (work_area.bottom - work_area.top) as f32,
            })
            .ok_or_else(windows::core::Error::from_win32)?;

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(WS_EX_TOOLWINDOW.0 | WS_EX_TOPMOST.0 | WS_EX_LAYERED.0),
            WINDOW_CLASS,
            WINDOW_TITLE,
            WS_POPUP,
            dock.x.round() as i32,
            dock.y.round() as i32,
            dock.width.round() as i32,
            dock.height.round() as i32,
            HWND::default(),
            None,
            instance,
            None,
        )?;
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);

        let mut message = MSG::default();
        while GetMessageW(&mut message, HWND::default(), 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        let _ = DeleteObject(background.into());
    }

    Ok(())
}

fn monitor_work_area(
    monitor: windows::Win32::Graphics::Gdi::HMONITOR,
) -> windows::core::Result<windows::Win32::Foundation::RECT> {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };

    // `monitor` is a valid handle returned by MonitorFromPoint above.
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
        WM_DESTROY => {
            // Posting WM_QUIT terminates this thread's message loop.
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => {
            // Delegate unhandled messages to the system default procedure.
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
    }
}
