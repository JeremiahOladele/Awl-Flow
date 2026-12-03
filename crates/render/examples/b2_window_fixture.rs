//! Dedicated real Win32/DXGI test application. Never linked into Awl-Rust-Dev.
#![windows_subsystem = "windows"]
use std::{fs::File, io::Write};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct3D::*,
            Direct3D11::*,
            Dxgi::{Common::*, *},
            Gdi::*,
        },
        System::{Com::*, LibraryLoader::*},
        UI::WindowsAndMessaging::*,
    },
    core::*,
};

const CLASS: PCWSTR = w!("Awl.B2.NativeFullscreenFixture");
unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == WM_DESTROY {
        unsafe {
            PostQuitMessage(0);
        }
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(hwnd, msg, w, l) }
}
fn run() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "--quit") {
        let hwnd = unsafe { FindWindowW(CLASS, None)? };
        unsafe {
            PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0))?;
        }
        return Ok(());
    }
    let mut log = File::create(
        args.get(1)
            .map(String::as_str)
            .unwrap_or("target/b2-window-fixture.log"),
    )?;
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let instance = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: instance.into(),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: HBRUSH(GetStockObject(DKGRAY_BRUSH).0),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(Error::from_thread().into());
        }
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            CLASS,
            w!("Awl B2 Native Fixture - F10 DXGI exclusive, F11 borderless, Escape exit"),
            WS_OVERLAPPEDWINDOW,
            180,
            140,
            800,
            500,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        let edit = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("EDIT"),
            w!(
                "Dedicated real native window. No personal content.\r\nF10: request and verify DXGI exclusive fullscreen.\r\nF11: toggle borderless fullscreen.\r\nEscape: exit and restore the display.\r\nNo timer, synthetic window bounds or fabricated fullscreen result."
            ),
            WS_CHILD | WS_VISIBLE | WS_VSCROLL | WINDOW_STYLE(0x0004 | 0x0040 | 0x0100),
            12,
            12,
            750,
            400,
            Some(hwnd),
            Some(HMENU(100usize as *mut _)),
            Some(instance.into()),
            None,
        )?;
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(monitor, &mut mi).as_bool() {
            return Err(Error::from_thread().into());
        }
        let screen = mi.rcMonitor;
        let mut device = None;
        let mut context = None;
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )?;
        let device = device.ok_or("no D3D device")?;
        let context = context.ok_or("no D3D context")?;
        let dxgi: IDXGIDevice = device.cast()?;
        let factory: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: (screen.right - screen.left) as u32,
            Height: (screen.bottom - screen.top) as u32,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_IGNORE,
            Flags: DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH.0 as u32,
            ..Default::default()
        };
        let fullscreen = DXGI_SWAP_CHAIN_FULLSCREEN_DESC {
            Windowed: BOOL(1),
            ..Default::default()
        };
        let chain =
            factory.CreateSwapChainForHwnd(&device, hwnd, &desc, Some(&fullscreen), None)?;
        factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER)?;
        let _ = ShowWindow(hwnd, SW_SHOW);
        writeln!(
            log,
            "fixture_pid={} hwnd={:x} desktop={}x{} dedicated_content=true",
            std::process::id(),
            hwnd.0 as usize,
            desc.Width,
            desc.Height
        )?;
        log.flush()?;
        let mut borderless = false;
        let mut exclusive = false;
        let mut home = RECT::default();
        GetWindowRect(hwnd, &mut home)?;
        let mut msg = MSG::default();
        loop {
            let status = GetMessageW(&mut msg, None, 0, 0).0;
            if status == -1 {
                return Err(Error::from_thread().into());
            }
            if status == 0 {
                break;
            }
            if msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN {
                if msg.wParam.0 == 0x1b {
                    let _ = DestroyWindow(hwnd);
                    continue;
                }
                if msg.wParam.0 == 0x79 || msg.wParam.0 == 0x7a {
                    if exclusive || borderless {
                        chain.SetFullscreenState(false, None)?;
                        exclusive = false;
                        borderless = false;
                        SetWindowLongPtrW(
                            hwnd,
                            GWL_STYLE,
                            (WS_OVERLAPPEDWINDOW | WS_VISIBLE).0 as isize,
                        );
                        SetWindowPos(
                            hwnd,
                            None,
                            home.left,
                            home.top,
                            home.right - home.left,
                            home.bottom - home.top,
                            SWP_FRAMECHANGED | SWP_NOACTIVATE,
                        )?;
                        let _ = ShowWindow(edit, SW_SHOWNOACTIVATE);
                        let _ = InvalidateRect(Some(hwnd), None, true);
                        let _ = InvalidateRect(Some(edit), None, true);
                        writeln!(log, "fullscreen_exit=true")?;
                    } else {
                        GetWindowRect(hwnd, &mut home)?;
                        let _ = ShowWindow(edit, SW_HIDE);
                        if msg.wParam.0 == 0x79 {
                            // Actual native DXGI request: failures are evidence, never converted to PASS.
                            match chain.SetFullscreenState(true, None) {
                                Ok(()) => {
                                    let mut state = BOOL(0);
                                    chain.GetFullscreenState(Some(&mut state), None)?;
                                    exclusive = state.as_bool();
                                    writeln!(
                                        log,
                                        "dxgi_fullscreen_state={} request_succeeded=true",
                                        exclusive
                                    )?;
                                    log.flush()?;
                                    // Flip-model chains must resize after changing fullscreen state.
                                    chain.ResizeBuffers(
                                        0,
                                        0,
                                        0,
                                        DXGI_FORMAT_UNKNOWN,
                                        DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH,
                                    )?;
                                }
                                Err(e) => {
                                    writeln!(
                                        log,
                                        "dxgi_fullscreen_request_failed={:x}",
                                        e.code().0
                                    )?;
                                    let _ = ShowWindow(edit, SW_SHOWNOACTIVATE);
                                }
                            }
                        } else {
                            SetWindowLongPtrW(hwnd, GWL_STYLE, (WS_POPUP | WS_VISIBLE).0 as isize);
                            SetWindowPos(
                                hwnd,
                                None,
                                screen.left,
                                screen.top,
                                screen.right - screen.left,
                                screen.bottom - screen.top,
                                SWP_FRAMECHANGED | SWP_NOACTIVATE,
                            )?;
                            borderless = true;
                        }
                        if exclusive || borderless {
                            let texture: ID3D11Texture2D = chain.GetBuffer(0)?;
                            let mut view = None;
                            device.CreateRenderTargetView(&texture, None, Some(&mut view))?;
                            context.ClearRenderTargetView(
                                &view.ok_or("no render target")?,
                                &[0.08, 0.14, 0.2, 1.],
                            );
                            chain.Present(1, DXGI_PRESENT(0)).ok()?;
                        }
                    }
                    let mut raw = RECT::default();
                    GetWindowRect(hwnd, &mut raw)?;
                    writeln!(
                        log,
                        "state exclusive={exclusive} borderless={borderless} rect={raw:?} foreground={:x} notification_state={:?}",
                        GetForegroundWindow().0 as usize,
                        windows::Win32::UI::Shell::SHQueryUserNotificationState()
                    )?;
                    log.flush()?;
                    continue;
                }
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        chain.SetFullscreenState(false, None)?;
        writeln!(log, "cleanup_fullscreen_false=true")?;
        CoUninitialize();
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        let _ = std::fs::write("target/b2-window-fixture-error.txt", e.to_string());
    }
}
