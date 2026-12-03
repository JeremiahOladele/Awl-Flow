//! In-panel playback of a recording (AWL_CAPTURE_ATTACHED.md): Media
//! Foundation's Media Engine on its own D3D11 device writes frames into a
//! small composition surface laid over the review page's preview, inside
//! the monitor's overlay. It exists only while a recording's review is open.
use super::*;
use std::sync::Arc;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};

/// The player's state for the review page.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VideoState {
    /// The file's length is known (metadata loaded).
    pub ready: bool,
    pub playing: bool,
    pub ended: bool,
    pub error: bool,
    /// Seconds.
    pub position: f64,
    pub duration: f64,
}

struct Shared {
    ready: AtomicBool,
    ended: AtomicBool,
    error: AtomicBool,
    wake: Box<dyn Fn() + Send + Sync>,
}

/// The Media Engine's event callback: a minimal COM object written out by
/// hand (IUnknown + IMFMediaEngineNotify), so no extra crate is needed.
#[repr(C)]
struct Notify {
    vtable: *const IMFMediaEngineNotify_Vtbl,
    refs: AtomicU32,
    shared: Arc<Shared>,
}
static NOTIFY_VTABLE: IMFMediaEngineNotify_Vtbl = IMFMediaEngineNotify_Vtbl {
    base__: IUnknown_Vtbl {
        QueryInterface: notify_query,
        AddRef: notify_add_ref,
        Release: notify_release,
    },
    EventNotify: notify_event,
};
unsafe extern "system" fn notify_query(
    this: *mut core::ffi::c_void,
    iid: *const GUID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    unsafe {
        if out.is_null() || iid.is_null() {
            return E_POINTER;
        }
        if *iid == IUnknown::IID || *iid == IMFMediaEngineNotify::IID {
            notify_add_ref(this);
            *out = this;
            S_OK
        } else {
            *out = std::ptr::null_mut();
            E_NOINTERFACE
        }
    }
}
unsafe extern "system" fn notify_add_ref(this: *mut core::ffi::c_void) -> u32 {
    unsafe {
        (*(this as *const Notify))
            .refs
            .fetch_add(1, Ordering::SeqCst)
            + 1
    }
}
unsafe extern "system" fn notify_release(this: *mut core::ffi::c_void) -> u32 {
    unsafe {
        let left = (*(this as *const Notify))
            .refs
            .fetch_sub(1, Ordering::SeqCst)
            - 1;
        if left == 0 {
            drop(Box::from_raw(this as *mut Notify));
        }
        left
    }
}
unsafe extern "system" fn notify_event(
    this: *mut core::ffi::c_void,
    event: u32,
    _param1: usize,
    _param2: u32,
) -> HRESULT {
    let s = unsafe { &(*(this as *const Notify)).shared };
    let event = MF_MEDIA_ENGINE_EVENT(event as i32);
    if event == MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA {
        s.ready.store(true, Ordering::SeqCst);
    } else if event == MF_MEDIA_ENGINE_EVENT_ENDED {
        s.ended.store(true, Ordering::SeqCst);
    } else if event == MF_MEDIA_ENGINE_EVENT_ERROR {
        s.error.store(true, Ordering::SeqCst);
    } else {
        return S_OK;
    }
    (s.wake)();
    S_OK
}
fn notify(shared: Arc<Shared>) -> IMFMediaEngineNotify {
    let raw = Box::into_raw(Box::new(Notify {
        vtable: &NOTIFY_VTABLE,
        refs: AtomicU32::new(1),
        shared,
    }));
    // SAFETY: `raw` is a live COM object with one reference, handed over.
    unsafe { IMFMediaEngineNotify::from_raw(raw.cast()) }
}

pub struct VideoLayer {
    engine: IMFMediaEngine,
    _manager: IMFDXGIDeviceManager,
    device: ID3D11Device,
    factory: IDXGIFactory2,
    chain: Option<IDXGISwapChain1>,
    size: [u32; 2],
    visual: IDCompositionVisual,
    clip: IDCompositionRectangleClip,
    root: Option<IDCompositionVisual>,
    shared: Arc<Shared>,
    /// The last frame's presentation time (a new one means a new frame).
    last: Option<i64>,
    /// A frame is on the surface (the visual shows it).
    shown: bool,
    bounds: [f32; 4],
    /// Frames presented (tests).
    pub frames: u64,
}

impl Renderer {
    /// Open `path` for playback; `keep_video` puts it in an overlay's scene.
    /// `wake` is called from Media Foundation's threads when the file is
    /// loaded, ends or fails. Nothing shows until the first frame.
    pub fn open_video(
        &self,
        path: &std::path::Path,
        muted: bool,
        wake: Box<dyn Fn() + Send + Sync>,
    ) -> Result<VideoLayer> {
        unsafe {
            MFStartup(MF_VERSION, MFSTARTUP_FULL)?;
            let layer = (|| -> Result<VideoLayer> {
                let mut device = None;
                let mut context = None;
                D3D11CreateDevice(
                    None,
                    D3D_DRIVER_TYPE_HARDWARE,
                    HMODULE::default(),
                    D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
                    None,
                    D3D11_SDK_VERSION,
                    Some(&mut device),
                    None,
                    Some(&mut context),
                )?;
                let device = device.ok_or_else(|| Error::new(E_FAIL, "video device absent"))?;
                let context = context.ok_or_else(|| Error::new(E_FAIL, "video context absent"))?;
                // Media Foundation's threads share this device.
                let multithread: ID3D11Multithread = context.cast()?;
                let _ = multithread.SetMultithreadProtected(true);
                let mut token = 0u32;
                let mut manager = None;
                MFCreateDXGIDeviceManager(&mut token, &mut manager)?;
                let manager =
                    manager.ok_or_else(|| Error::new(E_FAIL, "video device manager absent"))?;
                manager.ResetDevice(&device, token)?;
                let shared = Arc::new(Shared {
                    ready: AtomicBool::new(false),
                    ended: AtomicBool::new(false),
                    error: AtomicBool::new(false),
                    wake,
                });
                let notify = notify(shared.clone());
                let mut attributes = None;
                MFCreateAttributes(&mut attributes, 3)?;
                let attributes =
                    attributes.ok_or_else(|| Error::new(E_FAIL, "video attributes absent"))?;
                attributes.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &notify)?;
                attributes.SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, &manager)?;
                attributes.SetUINT32(
                    &MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT,
                    DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32,
                )?;
                let factory: IMFMediaEngineClassFactory =
                    CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
                let engine = factory.CreateInstance(0, &attributes)?;
                engine.SetMuted(muted)?;
                engine.SetSource(&BSTR::from(path.to_string_lossy().as_ref()))?;
                let dxgi: IDXGIDevice = device.cast()?;
                let dxgi_factory: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
                let visual = self.composition.CreateVisual()?;
                let clip = self.composition.CreateRectangleClip()?;
                visual.SetClip(&clip)?;
                let layer = VideoLayer {
                    engine,
                    _manager: manager,
                    device,
                    factory: dxgi_factory,
                    chain: None,
                    size: [0, 0],
                    visual,
                    clip,
                    root: None,
                    shared,
                    last: None,
                    shown: false,
                    bounds: [0.; 4],
                    frames: 0,
                };
                Ok(layer)
            })();
            if layer.is_err() {
                let _ = MFShutdown();
            }
            layer
        }
    }
    /// Keep the video above a rebuilt scene's strips.
    pub fn keep_video(&self, scene: &FrameScene, layer: &mut VideoLayer) -> Result<()> {
        if layer.root.as_ref().map(|r| r.as_raw()) == Some(scene._root.as_raw()) {
            return Ok(());
        }
        unsafe {
            if let Some(old) = layer.root.take() {
                let _ = old.RemoveVisual(&layer.visual);
            }
            // Above every strip (the review panel): with no reference visual,
            // insertAbove = FALSE means "below no sibling", the top.
            scene._root.AddVisual(&layer.visual, false, None)?;
            self.composition.Commit()?;
        }
        layer.root = Some(scene._root.clone());
        Ok(())
    }
    /// Place the video over the preview `bounds` (monitor pixels) with
    /// rounded corners of `radius`; a size change redraws the frame.
    pub fn place_video(&self, layer: &mut VideoLayer, bounds: [f32; 4], radius: f32) -> Result<()> {
        let b = [
            bounds[0].round(),
            bounds[1].round(),
            bounds[2].round(),
            bounds[3].round(),
        ];
        if b == layer.bounds {
            return Ok(());
        }
        layer.bounds = b;
        let size = [(b[2] - b[0]).max(2.) as u32, (b[3] - b[1]).max(2.) as u32];
        unsafe {
            layer.visual.SetOffsetX2(b[0])?;
            layer.visual.SetOffsetY2(b[1])?;
            let c = &layer.clip;
            c.SetLeft2(0.)?;
            c.SetTop2(0.)?;
            c.SetRight2(size[0] as f32)?;
            c.SetBottom2(size[1] as f32)?;
            for set in [
                IDCompositionRectangleClip::SetTopLeftRadiusX2,
                IDCompositionRectangleClip::SetTopLeftRadiusY2,
                IDCompositionRectangleClip::SetTopRightRadiusX2,
                IDCompositionRectangleClip::SetTopRightRadiusY2,
                IDCompositionRectangleClip::SetBottomLeftRadiusX2,
                IDCompositionRectangleClip::SetBottomLeftRadiusY2,
                IDCompositionRectangleClip::SetBottomRightRadiusX2,
                IDCompositionRectangleClip::SetBottomRightRadiusY2,
            ] {
                set(c, radius)?;
            }
            if size != layer.size {
                layer.size = size;
                match &layer.chain {
                    Some(chain) => chain.ResizeBuffers(
                        0,
                        size[0],
                        size[1],
                        DXGI_FORMAT_UNKNOWN,
                        DXGI_SWAP_CHAIN_FLAG(0),
                    )?,
                    None => {
                        let desc = DXGI_SWAP_CHAIN_DESC1 {
                            Width: size[0],
                            Height: size[1],
                            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                            SampleDesc: DXGI_SAMPLE_DESC {
                                Count: 1,
                                Quality: 0,
                            },
                            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                            BufferCount: 2,
                            Scaling: DXGI_SCALING_STRETCH,
                            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                            AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                            ..Default::default()
                        };
                        layer.chain = Some(layer.factory.CreateSwapChainForComposition(
                            &layer.device,
                            &desc,
                            None,
                        )?);
                    }
                }
                if layer.shown {
                    // Paused at a frame: draw it again at the new size.
                    layer.transfer()?;
                }
            }
            self.composition.Commit()?;
        }
        Ok(())
    }
    /// Remove the video and stop the player.
    pub fn close_video(&self, layer: VideoLayer) {
        unsafe {
            if let Some(root) = &layer.root {
                let _ = root.RemoveVisual(&layer.visual);
            }
            let _ = self.composition.Commit();
        }
        drop(layer);
    }
    /// Show a new frame if the player has one; true when it showed one.
    pub fn video_tick(&self, layer: &mut VideoLayer) -> Result<bool> {
        if layer.chain.is_none() {
            return Ok(false);
        }
        // S_FALSE (no frame yet) also maps to Ok in the wrapper: read the
        // HRESULT itself so only a real frame is transferred.
        let mut pts = 0i64;
        let hr = unsafe {
            (Interface::vtable(&layer.engine).OnVideoStreamTick)(
                Interface::as_raw(&layer.engine),
                &mut pts,
            )
        };
        if hr != S_OK || layer.last == Some(pts) {
            return Ok(false);
        }
        layer.last = Some(pts);
        layer.transfer()?;
        if !layer.shown {
            layer.shown = true;
            unsafe {
                if let Some(chain) = &layer.chain {
                    layer.visual.SetContent(chain)?;
                }
                self.composition.Commit()?;
            }
        }
        Ok(true)
    }
}

impl VideoLayer {
    fn transfer(&mut self) -> Result<()> {
        let Some(chain) = &self.chain else {
            return Ok(());
        };
        unsafe {
            let target: ID3D11Texture2D = chain.GetBuffer(0)?;
            let dst = RECT {
                left: 0,
                top: 0,
                right: self.size[0] as i32,
                bottom: self.size[1] as i32,
            };
            let black = MFARGB {
                rgbBlue: 0,
                rgbGreen: 0,
                rgbRed: 0,
                rgbAlpha: 255,
            };
            self.engine
                .TransferVideoFrame(&target, None, &dst, Some(&black))?;
            drop(target);
            chain.Present(0, DXGI_PRESENT(0)).ok()?;
        }
        self.frames += 1;
        Ok(())
    }
    pub fn state(&self) -> VideoState {
        unsafe {
            let duration = self.engine.GetDuration();
            let ended = self.shared.ended.load(Ordering::SeqCst) || self.engine.IsEnded().as_bool();
            VideoState {
                ready: self.shared.ready.load(Ordering::SeqCst) && duration.is_finite(),
                playing: !self.engine.IsPaused().as_bool() && !ended,
                ended,
                error: self.shared.error.load(Ordering::SeqCst),
                position: self.engine.GetCurrentTime().max(0.),
                duration: if duration.is_finite() { duration } else { 0. },
            }
        }
    }
    pub fn play(&mut self) -> Result<()> {
        self.shared.ended.store(false, Ordering::SeqCst);
        unsafe { self.engine.Play() }
    }
    pub fn pause(&mut self) -> Result<()> {
        unsafe { self.engine.Pause() }
    }
    /// Seek to `seconds` (clamped to the file).
    pub fn seek(&mut self, seconds: f64) -> Result<()> {
        self.shared.ended.store(false, Ordering::SeqCst);
        unsafe { self.engine.SetCurrentTime(seconds.max(0.)) }
    }
    /// Diagnostic (tests): the current frame at `size`, as BGRA rows.
    pub fn read_frame(&self, size: [u32; 2]) -> Result<Vec<u8>> {
        unsafe {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: size[0],
                Height: size[1],
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
                ..Default::default()
            };
            let mut target = None;
            self.device
                .CreateTexture2D(&desc, None, Some(&mut target))?;
            let target = target.ok_or_else(|| Error::new(E_FAIL, "frame target absent"))?;
            let dst = RECT {
                left: 0,
                top: 0,
                right: size[0] as i32,
                bottom: size[1] as i32,
            };
            self.engine.TransferVideoFrame(&target, None, &dst, None)?;
            let mut staging_desc = desc;
            staging_desc.Usage = D3D11_USAGE_STAGING;
            staging_desc.BindFlags = 0;
            staging_desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            let mut staging = None;
            self.device
                .CreateTexture2D(&staging_desc, None, Some(&mut staging))?;
            let staging = staging.ok_or_else(|| Error::new(E_FAIL, "frame staging absent"))?;
            let context = self.device.GetImmediateContext()?;
            let multithread: ID3D11Multithread = context.cast()?;
            multithread.Enter();
            context.CopyResource(&staging, &target);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            let map = context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped));
            let mut out = Vec::with_capacity((size[0] * size[1] * 4) as usize);
            if map.is_ok() {
                for y in 0..size[1] as usize {
                    out.extend_from_slice(std::slice::from_raw_parts(
                        (mapped.pData as *const u8).add(y * mapped.RowPitch as usize),
                        size[0] as usize * 4,
                    ));
                }
                context.Unmap(&staging, 0);
            }
            multithread.Leave();
            map?;
            Ok(out)
        }
    }
    /// A frame has been shown on the surface.
    pub fn shown(&self) -> bool {
        self.shown
    }
}

impl Drop for VideoLayer {
    fn drop(&mut self) {
        unsafe {
            let _ = self.engine.Shutdown();
            let _ = MFShutdown();
        }
    }
}
