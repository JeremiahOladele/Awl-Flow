//! Approved bounded experiment only; never linked into the owner shell.
use super::*;

use windows::{
    Graphics::{IGeometrySource2D, IGeometrySource2D_Impl},
    UI::Composition::{CompositionPath, Compositor},
    Win32::{
        Graphics::{Dwm::*, Gdi::*},
        System::WinRT::{
            Composition::ICompositorDesktopInterop,
            CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
            DispatcherQueueOptions,
            Graphics::Direct2D::{IGeometrySource2DInterop, IGeometrySource2DInterop_Impl},
            RO_INIT_SINGLETHREADED, RoInitialize, RoUninitialize,
        },
        UI::WindowsAndMessaging::*,
    },
};

unsafe extern "system" fn checker_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if msg == WM_PAINT {
            let mut paint = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut paint);
            for row in 0..96 {
                for column in 0..128 {
                    let brush = CreateSolidBrush(COLORREF(if (row + column) % 2 == 0 {
                        0x00eeeeee
                    } else {
                        0x00404040
                    }));
                    FillRect(
                        dc,
                        &RECT {
                            left: column * 5,
                            top: row * 5,
                            right: column * 5 + 5,
                            bottom: row * 5 + 5,
                        },
                        brush,
                    );
                    let _ = DeleteObject(brush.into());
                }
            }
            let _ = EndPaint(hwnd, &paint);
            return LRESULT(0);
        }
        DefWindowProcW(hwnd, msg, w, l)
    }
}

#[implement(IGeometrySource2D, IGeometrySource2DInterop)]
struct GeometrySource(ID2D1Geometry);
impl IGeometrySource2D_Impl for GeometrySource_Impl {}
impl IGeometrySource2DInterop_Impl for GeometrySource_Impl {
    fn GetGeometry(&self) -> Result<ID2D1Geometry> {
        Ok(self.0.clone())
    }
    fn TryGetGeometryUsingFactory(&self, _: Ref<ID2D1Factory>) -> Result<ID2D1Geometry> {
        Ok(self.0.clone())
    }
}

#[test]
#[ignore = "approved masked host-backdrop prototype; dedicated hidden HWND only"]
fn masked_backdrop_targets_and_exact_contour_prototype() {
    unsafe {
        RoInitialize(RO_INIT_SINGLETHREADED).unwrap();
        let queue = CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: std::mem::size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })
        .expect("prototype dispatcher queue");
        let hwnd = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            w!("STATIC"),
            w!("Awl synthetic masked blur prototype"),
            WS_POPUP,
            80,
            80,
            640,
            480,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let none = 1i32;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &none as *const _ as *const _,
            4,
        )
        .unwrap();
        let enabled = BOOL(1);
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_HOSTBACKDROPBRUSH,
            &enabled as *const _ as *const _,
            4,
        )
        .expect("host brush access without full-window material");
        let bounds = Rect {
            x: 0,
            y: 0,
            width: 640,
            height: 480,
        };
        let field =
            awl_core::BorderField::new(640., 480., awl_core::BorderSpec::default()).unwrap();
        let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
        let mut renderer = Renderer::new().unwrap();
        renderer.border_opacity = 0.9;
        let scene = renderer
            .attach_field(
                hwnd,
                &frame,
                &field.shader_snapshot(bounds, 96).unwrap(),
                [0.03, 0.08, 0.06, 1.],
            )
            .expect("existing topmost foreground target");
        let compositor = Compositor::new().expect("prototype compositor");
        let interop: ICompositorDesktopInterop = compositor.cast().unwrap();
        let target = interop
            .CreateDesktopWindowTarget(hwnd, false)
            .expect("lower WUC target must coexist with foreground target");
        let root = compositor.CreateContainerVisual().unwrap();
        let visual = compositor.CreateSpriteVisual().unwrap();
        visual.SetSize(Vector2 { X: 640., Y: 480. }).unwrap();
        let geometry: ID2D1Geometry = renderer.path(&frame).unwrap().cast().unwrap();
        assert!(
            !geometry
                .FillContainsPoint(Vector2 { X: 320., Y: 240. }, None, 0.1)
                .unwrap()
                .as_bool(),
            "center must stay outside blur clip"
        );
        assert!(
            geometry
                .FillContainsPoint(Vector2 { X: 1., Y: 240. }, None, 0.1)
                .unwrap()
                .as_bool(),
            "border must remain inside blur clip"
        );
        let source: IGeometrySource2D = GeometrySource(geometry).into();
        let path = CompositionPath::Create(&source).unwrap();
        let clip = compositor
            .CreateGeometricClipWithGeometry(&compositor.CreatePathGeometryWithPath(&path).unwrap())
            .unwrap();
        visual.SetClip(&clip).unwrap();
        visual
            .SetBrush(&compositor.CreateHostBackdropBrush().unwrap())
            .unwrap();
        root.Children().unwrap().InsertAtTop(&visual).unwrap();
        target.SetRoot(&root).unwrap();
        let mut backdrop = -1i32;
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &mut backdrop as *mut _ as *mut _,
            4,
        )
        .unwrap();
        assert_eq!(backdrop, 1, "full-window backdrop must remain disabled");
        // Optional owner-only visual check. No capture/readback; the content
        // behind this fixture is our generated checker, never personal content.
        if std::env::var_os("AWL_BLUR_PROTOTYPE_VISIBLE").is_some() {
            let class = w!("AwlSyntheticBlurChecker");
            let instance: HINSTANCE = windows::Win32::System::LibraryLoader::GetModuleHandleW(None)
                .unwrap()
                .into();
            let wc = WNDCLASSW {
                hInstance: instance,
                lpfnWndProc: Some(checker_proc),
                lpszClassName: class,
                ..Default::default()
            };
            assert_ne!(RegisterClassW(&wc), 0);
            let checker = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
                class,
                w!("Generated blur checker only"),
                WS_POPUP,
                80,
                80,
                640,
                480,
                None,
                None,
                Some(instance),
                None,
            )
            .unwrap();
            let _ = ShowWindow(checker, SW_SHOWNOACTIVATE);
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            SetWindowPos(hwnd, Some(HWND_TOPMOST), 80, 80, 640, 480, SWP_NOACTIVATE).unwrap();
            let until = std::time::Instant::now() + std::time::Duration::from_secs(12);
            while std::time::Instant::now() < until {
                let mut message = MSG::default();
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
                let _ = MsgWaitForMultipleObjectsEx(None, 50, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            }
            let _ = ShowWindow(hwnd, SW_HIDE);
            DestroyWindow(checker).unwrap();
            let _ = UnregisterClassW(class, Some(instance));
        }
        println!(
            "masked_blur_prototype targets=2 overlay_hwnds=1 exact_center_clip=empty full_window_backdrop=none visible_blur=NOT_TESTED"
        );
        target
            .SetRoot(None::<&windows::UI::Composition::Visual>)
            .unwrap();
        drop(target);
        drop(root);
        drop(visual);
        drop(compositor);
        drop(scene);
        drop(renderer);
        DestroyWindow(hwnd).unwrap();
        // Dedicated process exits after the test. Avoid an unpumped async queue shutdown.
        drop(queue);
        RoUninitialize();
    }
}
