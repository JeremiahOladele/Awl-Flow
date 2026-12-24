//! Small strip swap chains, one visual root/target per monitor. UI-thread only.
mod app_search;
mod browse;
mod capture;
mod desktop_lyrics;
mod island;
pub use capture::CaptureLayer;
mod video;
pub use video::{VideoLayer, VideoState};
#[cfg(test)]
mod backdrop_prototype;
mod glass;
mod gpu;
mod home;
mod notification_list;
mod performance;
mod quick_controls;
mod runner;
mod status_window;
mod system_drawer;
mod text_edit;
mod terminal;
mod fonts;
mod extensions;
mod festive;
pub use fonts::PackFonts;
mod wallpaper_picker;
pub use system_drawer::glyph as setting_glyph;
pub mod wallpaper_blur;
mod wipe;
use awl_core::{FrameGeometry, Point, Rect, ShaderField, ShaderLabel};
use gpu::{GpuPipeline, ShaderOutput};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            Direct3D::*,
            Direct3D11::*,
            DirectComposition::*,
            DirectWrite::*,
            Dxgi::{Common::*, *},
        },
    },
    core::*,
};
use windows_numerics::{Matrix3x2, Vector2};
pub use wipe::ThemeWipe;

static INJECTED_LOSS_REMAINING: AtomicU32 = AtomicU32::new(0);
static INJECTED_LOSS_INITIALIZED: AtomicBool = AtomicBool::new(false);

#[derive(Clone)]
pub struct DockIcon {
    pub pixels: std::sync::Arc<[u8]>,
    pub size: u32,
    pub active: bool,
    pub running: bool,
}

pub struct DockLayout {
    horizontal: bool,
    start: f32,
    cross_center: f32,
    pitch: f32,
    icon: f32,
    count: usize,
}

impl DockLayout {
    pub fn new(
        [left, top, right, bottom]: [f32; 4],
        horizontal: bool,
        scale: f32,
        total: usize,
    ) -> Option<Self> {
        let (along_start, cross_start, along, cross) = if horizontal {
            (left, top, right - left, bottom - top)
        } else {
            (top, left, bottom - top, right - left)
        };
        let icon = (32. * scale).min(cross - 12. * scale);
        let pitch = 42. * scale;
        let count = total.min((along / pitch) as usize);
        (icon >= 8. * scale && count > 0).then_some(Self {
            horizontal,
            start: along_start + (along - count as f32 * pitch) / 2.,
            cross_center: cross_start + (cross - 5. * scale) / 2.,
            pitch,
            icon,
            count,
        })
    }

    fn center(&self, index: usize) -> (f32, f32) {
        let along = self.start + (index as f32 + 0.5) * self.pitch;
        if self.horizontal {
            (along, self.cross_center)
        } else {
            (self.cross_center, along)
        }
    }

    pub fn slot_at(&self, x: f32, y: f32) -> Option<usize> {
        let (along, cross) = if self.horizontal { (x, y) } else { (y, x) };
        let index = (along - self.start) / self.pitch;
        (index >= 0.
            && index < self.count as f32
            && (cross - self.cross_center).abs() <= self.pitch / 2.)
            .then_some(index as usize)
    }
}

pub struct Renderer {
    pub detail_close: bool,
    pub detail_usage: Option<awl_core::usage::Reading>,
    /// Usage ring reveal 0..=1 (1 = fully shown, the default).
    pub usage_reveal: f32,
    pub app_search: Option<awl_core::app_search::View>,
    pub app_search_names: std::sync::Arc<Vec<String>>,
    pub app_search_icons: std::sync::Arc<Vec<DockIcon>>,
    pub app_search_descriptions: std::sync::Arc<Vec<Option<String>>>,
    /// Wallpaper picker titles and cover thumbnails (premultiplied BGRA, THUMB_W x THUMB_H).
    pub wallpaper_titles: std::sync::Arc<Vec<String>>,
    pub wallpaper_thumbs: std::sync::Arc<Vec<Option<std::sync::Arc<Vec<u8>>>>>,
    app_search_text_cache: RefCell<std::collections::BTreeMap<(u32, u32, String), String>>,
    /// AWL_149: the fonts and icon pictures (a pack's, or Awl's own).
    fonts: fonts::Fonts,
    wallpaper_cache: Vec<Option<wallpaper_blur::WallpaperImport>>,
    /// A switch target's blurred backdrop per monitor, shown inside the
    /// reveal shape (WALLPAPER_SWITCHING.md, 2026-12-02).
    next_wallpapers: Vec<Option<wallpaper_blur::WallpaperImport>>,
    wallpaper_index: usize,
    pub reveal: f32,
    pub quick_controls: Option<awl_core::quick_controls::View>,
    pub system_drawer: Option<awl_core::system_panel::DrawerView>,
    /// Top-edge Performance panel (PERFORMANCE_PANEL.md).
    pub performance: Option<awl_core::performance::View>,
    /// Awl Capture's border section (AWL_CAPTURE_ATTACHED.md).
    pub capture: Option<awl_core::capture::View>,
    /// Bottom-right status window (AWL_133.md).
    pub status_window: Option<awl_core::status_window::View>,
    /// AWL_138: the island's contents.
    pub island: Option<awl_core::island::View>,
    /// AWL_152: core extensions' border sections, and their pictures by
    /// "<extension id>/<file>".
    pub ext_sections: Vec<awl_core::core_extension::SectionView>,
    pub ext_images: std::collections::HashMap<String, awl_core::extensions::Sprite>,
    /// The review page's preview image and its serial (repaint key).
    capture_image: Option<(u64, ID2D1Bitmap1)>,
    capture_serial: u64,
    pub theme: awl_core::theme::Theme,
    pub theme_wipe: Option<ThemeWipe>,
    paint_theme: std::cell::Cell<Option<awl_core::theme::Theme>>,
    pub logo: Option<DockIcon>,
    /// AWL_160: the Christmas touches, in season and turned on.
    pub festive: Option<awl_core::festive::Festive>,
    pub home_dock: Option<awl_core::home_dock::Layout>,
    dock_revision: u64,
    pub frame_underlay: bool,
    pub border_opacity: f32,
    /// Frosted sections: share of their own colour over the frost (1 = opaque).
    pub section_tint: f32,
    /// Element contrast multiplier (CONFIG_SLIDERS.md); 1 = unchanged.
    pub contrast: f32,
    pub dock_icons: Vec<DockIcon>,
    pub background_icons: Vec<DockIcon>,
    pub scene_rebuilds: u64,
    pub populated_swaps: u64,
    pub empty_content_commits: u64,
    d3d: ID3D11Device,
    d3d_context: ID3D11DeviceContext,
    d2d: ID2D1DeviceContext,
    factory: ID2D1Factory1,
    text_factory: IDWriteFactory,
    dxgi_factory: IDXGIFactory2,
    composition: IDCompositionDevice,
    raster_scratch: RefCell<Option<(u32, u32, ID2D1Bitmap1)>>,
    label_paths: RefCell<Vec<(Vec<Vec<Point>>, ID2D1PathGeometry1)>>,
    text_formats: RefCell<Vec<(u32, IDWriteTextFormat)>>,
    gpu: Option<GpuPipeline>,
    gpu_failure: Option<String>,
    pub presents: u64,
    pub commits: u64,
    /// Strip content (label surface) repaints; tests check what triggers one.
    pub label_redraws: u64,
    pub last_path_ns: u128,
    pub last_draw_ns: u128,
    pub last_present_wait_ns: u128,
    pub last_gpu_ns: Option<u128>,
    pub last_frame_statistics: Vec<Option<DXGI_FRAME_STATISTICS_MEDIA>>,
}

struct LabelSurface {
    _texture: ID3D11Texture2D,
    bitmap: ID2D1Bitmap1,
    view: ID3D11ShaderResourceView,
}
struct StripScene {
    chain: IDXGISwapChain1,
    _visual: IDCompositionVisual,
    band: Rect,
    label: Option<LabelSurface>,
    old_label: RefCell<Option<LabelSurface>>,
    label_revision: RefCell<
        Option<(
            Rect,
            u32,
            Rect,
            Vec<ShaderLabel>,
            Option<awl_core::usage::Reading>,
            u32,
            bool,
            u64,
            Option<awl_core::home_dock::Layout>,
            Option<awl_core::quick_controls::View>,
            Option<awl_core::system_panel::DrawerView>,
            (
                Option<awl_core::performance::View>,
                Option<(awl_core::capture::View, u64)>,
                Option<awl_core::status_window::View>,
                Option<awl_core::island::View>,
                Option<awl_core::festive::Festive>,
                Vec<awl_core::festive::Light>,
            ),
        )>,
    >,
}
pub struct FrameScene {
    _target: IDCompositionTarget,
    _root: IDCompositionVisual,
    _strips: Vec<StripScene>,
    pub pixel_buffer_bytes: u64,
    pub label_texture_bytes: u64,
}
impl FrameScene {
    pub fn surface_ids(&self) -> Vec<usize> {
        self._strips
            .iter()
            .map(|strip| strip.chain.as_raw() as usize)
            .collect()
    }
    pub fn content_surfaces(&self) -> usize {
        self._strips.len()
    }
}

pub struct GpuBenchmark {
    pub samples_ns: Vec<u128>,
    pub target_bytes: u64,
    pub label_bytes: u64,
}
#[derive(Clone, Copy, Debug)]
pub struct VideoMemorySnapshot {
    pub local_usage: u64,
    pub local_budget: u64,
    pub nonlocal_usage: u64,
    pub nonlocal_budget: u64,
}

impl Renderer {
    fn reveal_position(band: Rect, index: usize, reveal: f32) -> (f32, f32) {
        let t = 1. - reveal.clamp(0., 1.);
        let (dx, dy) = match index {
            0 => (0., -band.height as f32 * t),
            1 => (0., band.height as f32 * t),
            2 => (-band.width as f32 * t, 0.),
            3 => (band.width as f32 * t, 0.),
            _ => (0., 0.),
        };
        (band.x as f32 + dx, band.y as f32 + dy)
    }
    pub fn reveal_scene(&mut self, scene: &FrameScene, reveal: f32) -> Result<()> {
        self.reveal = reveal;
        unsafe {
            for (index, strip) in scene._strips.iter().enumerate() {
                let (x, y) = Self::reveal_position(strip.band, index, reveal);
                strip._visual.SetOffsetX2(x)?;
                strip._visual.SetOffsetY2(y)?;
            }
            self.composition.Commit()?;
        }
        self.commits += 1;
        Ok(())
    }
    fn color_output(&self, mut rgba: [f32; 4]) -> ShaderOutput {
        rgba[3] *= self.border_opacity;
        if let Some(wipe) = self.theme_wipe {
            ShaderOutput::Wipe(
                rgba,
                [
                    wipe.from.border[0],
                    wipe.from.border[1],
                    wipe.from.border[2],
                    wipe.from.border[3] * self.border_opacity,
                ],
                wipe.progress,
                self.frame_underlay,
                wipe.shape,
            )
        } else if self.frame_underlay {
            ShaderOutput::ColorUnderlay(rgba)
        } else {
            ShaderOutput::Color(rgba)
        }
    }
    pub fn new() -> Result<Self> {
        Self::new_mode(true)
    }
    pub fn new_cpu() -> Result<Self> {
        Self::new_mode(false)
    }
    fn new_mode(enable_gpu: bool) -> Result<Self> {
        // SAFETY: all graphics calls stay on initialized UI thread, with COM RAII lifetimes.
        unsafe {
            let mut device = None;
            let mut context = None;
            let debug_requested = std::env::var_os("AWL_D3D_DEBUG").is_some();
            let mut created = false;
            if debug_requested {
                created = D3D11CreateDevice(
                    None,
                    D3D_DRIVER_TYPE_HARDWARE,
                    HMODULE::default(),
                    D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_DEBUG,
                    None,
                    D3D11_SDK_VERSION,
                    Some(&mut device),
                    None,
                    Some(&mut context),
                )
                .is_ok();
            }
            if !created {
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
            }
            let d3d = device.ok_or_else(|| Error::new(E_FAIL, "D3D11 device absent"))?;
            let d3d_context =
                context.ok_or_else(|| Error::new(E_FAIL, "D3D11 immediate context absent"))?;
            let dxgi: IDXGIDevice = d3d.cast()?;
            let dxgi_factory: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
            let factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let d2d = factory
                .CreateDevice(&dxgi)?
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let composition = DCompositionCreateDevice(&dxgi)?;
            let forced_unavailable = std::env::var_os("AWL_TEST_SHADER_UNAVAILABLE").is_some();
            let (gpu, gpu_failure) = if enable_gpu && !forced_unavailable {
                match GpuPipeline::new(&d3d, d3d_context.clone()) {
                    Ok(value) => (Some(value), None),
                    Err(error) => (None, Some(error.to_string())),
                }
            } else if forced_unavailable {
                (None, Some("injected unavailable shader feature".into()))
            } else {
                (None, Some("CPU mode explicitly selected".into()))
            };
            Ok(Self {
                app_search: None,
                app_search_names: std::sync::Arc::new(Vec::new()),
                app_search_icons: std::sync::Arc::new(Vec::new()),
                app_search_descriptions: std::sync::Arc::new(Vec::new()),
                wallpaper_titles: std::sync::Arc::new(Vec::new()),
                wallpaper_thumbs: std::sync::Arc::new(Vec::new()),
                app_search_text_cache: RefCell::new(std::collections::BTreeMap::new()),
                fonts: Default::default(),
                wallpaper_cache: Vec::new(),
                next_wallpapers: Vec::new(),
                wallpaper_index: 0,
                d3d,
                d3d_context,
                d2d,
                factory,
                text_factory: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?,
                dxgi_factory,
                composition,
                raster_scratch: RefCell::new(None),
                label_paths: RefCell::new(Vec::new()),
                text_formats: RefCell::new(Vec::new()),
                gpu,
                gpu_failure,
                presents: 0,
                label_redraws: 0,
                commits: 0,
                last_path_ns: 0,
                last_draw_ns: 0,
                last_present_wait_ns: 0,
                last_gpu_ns: None,
                quick_controls: None,
                system_drawer: None,
                performance: None,
                capture: None,
                status_window: None,
                island: None,
                ext_sections: Vec::new(),
                ext_images: Default::default(),
                capture_image: None,
                capture_serial: 0,
                theme: Default::default(),
                theme_wipe: None,
                paint_theme: std::cell::Cell::new(None),
                logo: None,
            festive: None,
                dock_icons: Vec::new(),
                background_icons: Vec::new(),
                scene_rebuilds: 0,
                populated_swaps: 0,
                empty_content_commits: 0,
                frame_underlay: false,
                border_opacity: 1.,
                section_tint: 1.,
                contrast: 1.,
                home_dock: None,
                reveal: 1.,
                detail_close: false,
                detail_usage: None,
                usage_reveal: 1.,
                dock_revision: 0,
                last_frame_statistics: Vec::new(),
            })
        }
    }
    pub fn gpu_active(&self) -> bool {
        self.gpu.is_some()
    }
    pub fn gpu_failure(&self) -> Option<&str> {
        self.gpu_failure.as_deref()
    }
    pub fn is_device_loss(error: &Error) -> bool {
        matches!(
            error.code(),
            DXGI_ERROR_DEVICE_REMOVED | DXGI_ERROR_DEVICE_RESET | DXGI_ERROR_DEVICE_HUNG
        ) || error.code() == D2DERR_RECREATE_TARGET
    }
    pub fn video_memory_snapshot(&self) -> Result<VideoMemorySnapshot> {
        unsafe {
            let dxgi: IDXGIDevice = self.d3d.cast()?;
            let adapter: IDXGIAdapter3 = dxgi.GetAdapter()?.cast()?;
            let mut local = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
            let mut nonlocal = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
            adapter.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut local)?;
            adapter.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, &mut nonlocal)?;
            Ok(VideoMemorySnapshot {
                local_usage: local.CurrentUsage,
                local_budget: local.Budget,
                nonlocal_usage: nonlocal.CurrentUsage,
                nonlocal_budget: nonlocal.Budget,
            })
        }
    }

    pub fn release_scene(&self, mut scene: FrameScene) {
        unsafe {
            self.d2d.SetTarget(None);
            self.d3d_context.ClearState();
            self.d3d_context.Flush();
            for strip in &mut scene._strips {
                strip.label = None;
                let _ = strip._visual.SetContent(None);
            }
            let _ = scene._root.RemoveAllVisuals();
            let _ = scene._target.SetRoot(None);
            let _ = self.composition.Commit();
            let _ = self.composition.WaitForCommitCompletion();
            scene._strips.clear();
        }
    }

    pub fn purge_caches(&self) {
        self.raster_scratch.borrow_mut().take();
        self.label_paths.borrow_mut().clear();
        self.text_formats.borrow_mut().clear();
    }

    pub fn report_live_objects(&self) {
        if let Ok(debug) = self.d3d.cast::<ID3D11Debug>() {
            unsafe {
                let _ = debug.ReportLiveDeviceObjects(D3D11_RLDO_DETAIL);
            }
        }
    }

    pub fn set_injected_device_loss_trials(count: u32) {
        INJECTED_LOSS_INITIALIZED.store(true, Ordering::Relaxed);
        INJECTED_LOSS_REMAINING.store(count, Ordering::Relaxed);
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            self.purge_caches();
            self.d2d.SetTarget(None);
            self.d3d_context.ClearState();
            self.d3d_context.Flush();
            self.gpu = None;
        }
    }
}

impl Renderer {
    pub fn attach(
        &mut self,
        hwnd: HWND,
        frame: &FrameGeometry,
        rgba: [f32; 4],
    ) -> Result<FrameScene> {
        let target = unsafe { self.composition.CreateTargetForHwnd(hwnd, true)? };
        self.attach_cpu_content(target, frame, rgba)
    }
    fn attach_cpu_content(
        &mut self,
        target: IDCompositionTarget,
        frame: &FrameGeometry,
        rgba: [f32; 4],
    ) -> Result<FrameScene> {
        self.last_present_wait_ns = 0;
        unsafe {
            let root = self.composition.CreateVisual()?;
            let path = self.path(frame)?;
            let color = D2D1_COLOR_F {
                r: rgba[0],
                g: rgba[1],
                b: rgba[2],
                a: rgba[3] * self.border_opacity,
            };
            let brush = self.d2d.CreateSolidColorBrush(&color, None)?;
            let mut strips = Vec::new();
            for (index, band) in frame
                .strips
                .iter()
                .filter(|r| r.width > 0 && r.height > 0)
                .enumerate()
            {
                let desc = DXGI_SWAP_CHAIN_DESC1 {
                    Width: band.width as u32,
                    Height: band.height as u32,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    BufferCount: 2,
                    Scaling: DXGI_SCALING_STRETCH,
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                    AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                    ..Default::default()
                };
                let chain = self
                    .dxgi_factory
                    .CreateSwapChainForComposition(&self.d3d, &desc, None)?;
                let surface: IDXGISurface = chain.GetBuffer(0)?;
                let properties = D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.0,
                    dpiY: 96.0,
                    bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                    ..Default::default()
                };
                let bitmap = self
                    .d2d
                    .CreateBitmapFromDxgiSurface(&surface, Some(&properties))?;
                self.draw_band(&bitmap, band, &path, &brush, &frame.labels)?;
                self.erase_covered(
                    &chain,
                    *band,
                    &strips
                        .iter()
                        .map(|s: &StripScene| s.band)
                        .collect::<Vec<_>>(),
                )?;
                let present = std::time::Instant::now();
                chain
                    .Present1(1, DXGI_PRESENT(0), &DXGI_PRESENT_PARAMETERS::default())
                    .ok()?;
                self.last_present_wait_ns += present.elapsed().as_nanos();
                self.presents += 1;
                let visual = self.composition.CreateVisual()?;
                let (x, y) = Self::reveal_position(*band, index, self.reveal);
                visual.SetOffsetX2(x)?;
                visual.SetOffsetY2(y)?;
                visual.SetContent(&chain)?;
                root.AddVisual(&visual, true, None)?;
                strips.push(StripScene {
                    chain,
                    _visual: visual,
                    band: *band,
                    label: None,
                    old_label: RefCell::new(None),
                    label_revision: RefCell::new(None),
                });
            }
            if strips.is_empty() {
                self.empty_content_commits += 1;
            }
            target.SetRoot(&root)?;
            self.composition.Commit()?;
            self.commits += 1;
            Ok(FrameScene {
                _target: target,
                _root: root,
                _strips: strips,
                pixel_buffer_bytes: frame.buffer_bytes(),
                label_texture_bytes: 0,
            })
        }
    }
    pub fn redraw(
        &mut self,
        scene: &FrameScene,
        frame: &FrameGeometry,
        rgba: [f32; 4],
    ) -> Result<()> {
        let total = std::time::Instant::now();
        let mut wait = 0;
        unsafe {
            let start = std::time::Instant::now();
            let path = self.path(frame)?;
            self.last_path_ns = start.elapsed().as_nanos();
            let brush = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: rgba[0],
                    g: rgba[1],
                    b: rgba[2],
                    a: rgba[3] * self.border_opacity,
                },
                None,
            )?;
            for (index, (strip, band)) in scene._strips.iter().zip(&frame.strips).enumerate() {
                let surface: IDXGISurface = strip.chain.GetBuffer(0)?;
                let properties = D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.,
                    dpiY: 96.,
                    bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                    ..Default::default()
                };
                let bitmap = self
                    .d2d
                    .CreateBitmapFromDxgiSurface(&surface, Some(&properties))?;
                self.draw_band(&bitmap, band, &path, &brush, &frame.labels)?;
                self.erase_covered(
                    &strip.chain,
                    strip.band,
                    &scene._strips[..index]
                        .iter()
                        .map(|s| s.band)
                        .collect::<Vec<_>>(),
                )?;
                let present = std::time::Instant::now();
                strip
                    .chain
                    .Present1(1, DXGI_PRESENT(0), &DXGI_PRESENT_PARAMETERS::default())
                    .ok()?;
                wait += present.elapsed().as_nanos();
                self.presents += 1;
            }
            self.composition.Commit()?;
            self.commits += 1;
        }
        self.last_present_wait_ns = wait;
        self.last_draw_ns = total
            .elapsed()
            .as_nanos()
            .saturating_sub(wait + self.last_path_ns);
        Ok(())
    }
    pub fn attach_field(
        &mut self,
        hwnd: HWND,
        frame: &FrameGeometry,
        field: &ShaderField,
        rgba: [f32; 4],
    ) -> Result<FrameScene> {
        let target = unsafe { self.composition.CreateTargetForHwnd(hwnd, true)? };
        self.attach_gpu_content(target, frame, field, rgba)
    }
    fn attach_gpu_content(
        &mut self,
        target: IDCompositionTarget,
        frame: &FrameGeometry,
        field: &ShaderField,
        rgba: [f32; 4],
    ) -> Result<FrameScene> {
        if self.gpu.is_none() {
            return self.attach_cpu_content(target, frame, rgba);
        }
        self.last_present_wait_ns = 0;
        unsafe {
            let root = self.composition.CreateVisual()?;
            let mut strips = Vec::new();
            let mut label_texture_bytes = 0u64;
            self.gpu.as_ref().unwrap().begin_timing();
            for (index, band) in frame
                .strips
                .iter()
                .filter(|r| r.width > 0 && r.height > 0)
                .enumerate()
            {
                let desc = DXGI_SWAP_CHAIN_DESC1 {
                    Width: band.width as u32,
                    Height: band.height as u32,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    BufferCount: 2,
                    Scaling: DXGI_SCALING_STRETCH,
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                    AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                    ..Default::default()
                };
                let chain = self
                    .dxgi_factory
                    .CreateSwapChainForComposition(&self.d3d, &desc, None)?;
                let label = self.create_label_surface(*band)?;
                self.draw_shader_labels(&label.bitmap, *band, field)?;
                let old_label = self.make_old_labels(*band, field)?;
                let target_texture: ID3D11Texture2D = chain.GetBuffer(0)?;
                self.gpu.as_ref().unwrap().draw(
                    &self.d3d,
                    &target_texture,
                    &label.view,
                    old_label.as_ref().map(|label| &label.view),
                    self.current_wallpaper(),
                    self.next_wallpaper(),
                    field,
                    *band,
                    self.color_output(rgba),
                )?;
                self.erase_covered(
                    &chain,
                    *band,
                    &strips
                        .iter()
                        .map(|s: &StripScene| s.band)
                        .collect::<Vec<_>>(),
                )?;
                let present = std::time::Instant::now();
                chain
                    .Present1(1, DXGI_PRESENT(0), &DXGI_PRESENT_PARAMETERS::default())
                    .ok()?;
                self.last_present_wait_ns += present.elapsed().as_nanos();
                self.presents += 1;
                let visual = self.composition.CreateVisual()?;
                let (x, y) = Self::reveal_position(*band, index, self.reveal);
                visual.SetOffsetX2(x)?;
                visual.SetOffsetY2(y)?;
                visual.SetContent(&chain)?;
                root.AddVisual(&visual, true, None)?;
                label_texture_bytes += band.width as u64
                    * band.height as u64
                    * 4
                    * if old_label.is_some() { 2 } else { 1 };
                strips.push(StripScene {
                    chain,
                    _visual: visual,
                    band: *band,
                    label: Some(label),
                    old_label: RefCell::new(old_label),
                    label_revision: RefCell::new(Some((
                        *band,
                        field.dpi,
                        field.outer,
                        Self::labels_for_band(field, *band),
                        self.detail_usage,
                        self.usage_reveal.to_bits(),
                        self.detail_close,
                        self.dock_revision,
                        self.home_dock.clone(),
                        self.quick_for_band(*band),
                        self.drawer_for_band(*band),
                        (
                            self.performance_for_band(*band),
                            self.capture_for_band(*band),
                            self.status_for_band(*band),
                            self.island_for_band(*band),
                            self.festive,
                            self.lights_for_band(field, *band),
                        ),
                    ))),
                });
            }
            self.gpu.as_ref().unwrap().end_timing();
            if strips.is_empty() {
                self.empty_content_commits += 1;
            }
            target.SetRoot(&root)?;
            self.composition.Commit()?;
            self.commits += 1;
            self.last_gpu_ns = self.gpu.as_ref().and_then(|gpu| gpu.read_timing());
            Ok(FrameScene {
                _target: target,
                _root: root,
                _strips: strips,
                pixel_buffer_bytes: frame.buffer_bytes(),
                label_texture_bytes,
            })
        }
    }
    pub fn redraw_field(
        &mut self,
        scene: &FrameScene,
        field: &ShaderField,
        rgba: [f32; 4],
    ) -> Result<()> {
        if self.gpu.is_none() {
            return Err(Error::new(
                E_NOTIMPL,
                "pixel shader unavailable; CPU frame required",
            ));
        }
        if !INJECTED_LOSS_INITIALIZED.swap(true, Ordering::Relaxed) {
            if let Ok(val) = std::env::var("AWL_TEST_DEVICE_LOSS_TRIALS") {
                if let Ok(count) = val.parse::<u32>() {
                    INJECTED_LOSS_REMAINING.store(count, Ordering::Relaxed);
                }
            } else if std::env::var_os("AWL_TEST_DEVICE_LOSS_ONCE").is_some() {
                INJECTED_LOSS_REMAINING.store(1, Ordering::Relaxed);
            }
        }
        let should_inject = INJECTED_LOSS_REMAINING
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| {
                if n > 0 { Some(n - 1) } else { None }
            })
            .is_ok();
        if should_inject {
            return Err(Error::from(DXGI_ERROR_DEVICE_REMOVED));
        }
        let total = std::time::Instant::now();
        let mut wait = 0u128;
        self.last_frame_statistics.clear();
        unsafe {
            self.gpu.as_ref().unwrap().begin_timing();
            for (index, strip) in scene._strips.iter().enumerate() {
                let label = strip
                    .label
                    .as_ref()
                    .ok_or_else(|| Error::new(E_FAIL, "GPU label surface absent"))?;
                let revision = (
                    strip.band,
                    field.dpi,
                    field.outer,
                    Self::labels_for_band(field, strip.band),
                    self.detail_usage,
                    self.usage_reveal.to_bits(),
                    self.detail_close,
                    self.dock_revision,
                    self.home_dock.clone(),
                    self.quick_for_band(strip.band),
                    self.drawer_for_band(strip.band),
                    // New samples repaint the open panel (2026-12-03 fix).
                    (
                        self.performance_for_band(strip.band),
                        self.capture_for_band(strip.band),
                        self.status_for_band(strip.band),
                        self.island_for_band(strip.band),
                        self.festive,
                        self.lights_for_band(field, strip.band),
                    ),
                );
                let mut old_label = strip.old_label.borrow_mut();
                let changed = strip.label_revision.borrow().as_ref() != Some(&revision)
                    || (self.theme_wipe.is_some() && old_label.is_none());
                if changed {
                    self.draw_shader_labels(&label.bitmap, strip.band, field)?;
                    *old_label = self.make_old_labels(strip.band, field)?;
                    *strip.label_revision.borrow_mut() = Some(revision);
                    self.label_redraws += 1;
                }
                if self.theme_wipe.is_none() {
                    *old_label = None;
                }
                let target: ID3D11Texture2D = strip.chain.GetBuffer(0)?;
                self.gpu.as_ref().unwrap().draw(
                    &self.d3d,
                    &target,
                    &label.view,
                    old_label.as_ref().map(|label| &label.view),
                    self.current_wallpaper(),
                    self.next_wallpaper(),
                    field,
                    strip.band,
                    self.color_output(rgba),
                )?;
                self.erase_covered(
                    &strip.chain,
                    strip.band,
                    &scene._strips[..index]
                        .iter()
                        .map(|s| s.band)
                        .collect::<Vec<_>>(),
                )?;
                // The active message loop already paces at DwmFlush. Queue all
                // composition strips together without a second vertical-blank wait.
                let present = std::time::Instant::now();
                strip
                    .chain
                    .Present1(0, DXGI_PRESENT(0), &DXGI_PRESENT_PARAMETERS::default())
                    .ok()?;
                wait += present.elapsed().as_nanos();
                self.presents += 1;
                let stats = strip
                    .chain
                    .cast::<IDXGISwapChainMedia>()
                    .ok()
                    .and_then(|media| {
                        let mut stats = DXGI_FRAME_STATISTICS_MEDIA::default();
                        media
                            .GetFrameStatisticsMedia(&mut stats)
                            .ok()
                            .map(|_| stats)
                    });
                self.last_frame_statistics.push(stats);
            }
            self.gpu.as_ref().unwrap().end_timing();
            self.composition.Commit()?;
            self.commits += 1;
            self.last_gpu_ns = self.gpu.as_ref().and_then(|gpu| gpu.read_timing());
        }
        self.last_path_ns = 0;
        self.last_present_wait_ns = wait;
        self.last_draw_ns = total.elapsed().as_nanos().saturating_sub(wait);
        Ok(())
    }
    /// Mask ownership at integer pixel boundaries. Fixed blob allocations can
    /// overlap edge allocations, while each field pixel is composed once.
    fn erase_covered(&self, chain: &IDXGISwapChain1, band: Rect, earlier: &[Rect]) -> Result<()> {
        let covered: Vec<_> = earlier
            .iter()
            .filter(|r| {
                r.x < band.right()
                    && band.x < r.right()
                    && r.y < band.bottom()
                    && band.y < r.bottom()
            })
            .collect();
        if covered.is_empty() {
            return Ok(());
        }
        unsafe {
            self.d3d_context.OMSetRenderTargets(None, None);
            let surface: IDXGISurface = chain.GetBuffer(0)?;
            let bitmap = self.d2d.CreateBitmapFromDxgiSurface(
                &surface,
                Some(&D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.,
                    dpiY: 96.,
                    bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                    ..Default::default()
                }),
            )?;
            self.d2d.SetTarget(&bitmap);
            self.d2d.SetDpi(96., 96.);
            self.d2d.SetTransform(&Matrix3x2::identity());
            self.d2d.BeginDraw();
            for r in covered {
                self.d2d.PushAxisAlignedClip(
                    &D2D_RECT_F {
                        left: (r.x.max(band.x) - band.x) as f32,
                        top: (r.y.max(band.y) - band.y) as f32,
                        right: (r.right().min(band.right()) - band.x) as f32,
                        bottom: (r.bottom().min(band.bottom()) - band.y) as f32,
                    },
                    D2D1_ANTIALIAS_MODE_ALIASED,
                );
                self.d2d.Clear(Some(&D2D1_COLOR_F::default()));
                self.d2d.PopAxisAlignedClip();
            }
            let result = self.d2d.EndDraw(None, None);
            self.d2d.SetTarget(None);
            result
        }
    }

    pub fn update_scene(
        &mut self,
        scene: &mut FrameScene,
        frame: &FrameGeometry,
        field: &ShaderField,
        color: [f32; 4],
    ) -> Result<()> {
        let same_sizes = scene._strips.len() == frame.strips.len()
            && scene
                ._strips
                .iter()
                .zip(&frame.strips)
                .all(|(strip, band)| {
                    strip.band.width == band.width && strip.band.height == band.height
                });
        if same_sizes {
            for (index, (strip, band)) in scene._strips.iter_mut().zip(&frame.strips).enumerate() {
                unsafe {
                    let (x, y) = Self::reveal_position(*band, index, self.reveal);
                    strip._visual.SetOffsetX2(x)?;
                    strip._visual.SetOffsetY2(y)?;
                }
                strip.band = *band;
            }
            if self.gpu_active() {
                let result = self.redraw_field(scene, field, color);
                scene.label_texture_bytes = scene
                    ._strips
                    .iter()
                    .map(|s| {
                        s.band.width as u64
                            * s.band.height as u64
                            * 4
                            * if s.old_label.borrow().is_some() { 2 } else { 1 }
                    })
                    .sum();
                result
            } else {
                self.redraw(scene, frame, color)
            }
        } else {
            // Preparation leaves the old root and all its surfaces installed.
            let replacement = if self.gpu_active() {
                self.attach_gpu_content(scene._target.clone(), frame, field, color)?
            } else {
                self.attach_cpu_content(scene._target.clone(), frame, color)?
            };
            *scene = replacement;
            self.scene_rebuilds += 1;
            self.populated_swaps += 1;
            Ok(())
        }
    }
    fn create_label_surface(&self, band: Rect) -> Result<LabelSurface> {
        unsafe {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: band.width as u32,
                Height: band.height as u32,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
                ..Default::default()
            };
            let mut texture = None;
            self.d3d.CreateTexture2D(&desc, None, Some(&mut texture))?;
            let texture = texture.ok_or_else(|| Error::new(E_FAIL, "label texture absent"))?;
            let surface: IDXGISurface = texture.cast()?;
            let bitmap = self.d2d.CreateBitmapFromDxgiSurface(
                &surface,
                Some(&D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.,
                    dpiY: 96.,
                    bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                    ..Default::default()
                }),
            )?;
            let mut view = None;
            self.d3d
                .CreateShaderResourceView(&texture, None, Some(&mut view))?;
            Ok(LabelSurface {
                _texture: texture,
                bitmap,
                view: view.ok_or_else(|| Error::new(E_FAIL, "label view absent"))?,
            })
        }
    }
    // A label cannot paint beyond its analytic section clip. Keep this test
    // conservative at antialiased edges; it never samples the monitor field.
    fn labels_for_band(field: &ShaderField, band: Rect) -> Vec<ShaderLabel> {
        let scale = field.dpi as f32 / 96.;
        field
            .labels
            .iter()
            .filter(|label| {
                let b = label.section_bounds;
                let left = field.outer.x as f32 + (b[0] - b[2]) * scale - 2.;
                let top = field.outer.y as f32 + (b[1] - b[3]) * scale - 2.;
                let right = field.outer.x as f32 + (b[0] + b[2]) * scale + 2.;
                let bottom = field.outer.y as f32 + (b[1] + b[3]) * scale + 2.;
                left < (band.x + band.width) as f32
                    && right > band.x as f32
                    && top < (band.y + band.height) as f32
                    && bottom > band.y as f32
            })
            .cloned()
            .collect()
    }
    fn quick_for_band(&self, band: Rect) -> Option<awl_core::quick_controls::View> {
        self.quick_controls
            .as_ref()
            .filter(|v| {
                v.bounds[0] < band.right() as f32
                    && v.bounds[2] > band.x as f32
                    && v.bounds[1] < band.bottom() as f32
                    && v.bounds[3] > band.y as f32
            })
            .cloned()
    }
    fn make_old_labels(&self, band: Rect, field: &ShaderField) -> Result<Option<LabelSurface>> {
        let Some(wipe) = self.theme_wipe else {
            return Ok(None);
        };
        let surface = self.create_label_surface(band)?;
        let previous = self.paint_theme.replace(Some(wipe.from));
        let result = self.draw_shader_labels(&surface.bitmap, band, field);
        self.paint_theme.set(previous);
        result?;
        Ok(Some(surface))
    }
    fn draw_shader_labels(
        &self,
        target: &ID2D1Bitmap1,
        band: Rect,
        field: &ShaderField,
    ) -> Result<()> {
        unsafe {
            self.d2d.SetTarget(target);
            self.d2d.SetDpi(96., 96.);
            self.d2d.SetTransform(&Matrix3x2 {
                M11: 1.,
                M12: 0.,
                M21: 0.,
                M22: 1.,
                M31: -band.x as f32,
                M32: -band.y as f32,
            });
            self.d2d.BeginDraw();
            self.d2d.Clear(Some(&D2D1_COLOR_F {
                r: 0.,
                g: 0.,
                b: 0.,
                a: 0.,
            }));
            let white = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.9,
                    g: 0.94,
                    b: 0.96,
                    a: 1.,
                },
                None,
            )?;
            self.draw_lights(field, band)?;
            for label in &Self::labels_for_band(field, band) {
                self.draw_shader_label(label, field, &white)?;
            }
            if self.home_intersects(band) {
                self.draw_home_dock()?;
                self.draw_quick_controls()?;
                self.draw_system_drawer()?;
                self.draw_app_search()?;
                self.draw_performance()?;
                self.draw_status_window()?;
            }
            self.draw_capture(band)?;
            self.draw_island()?;
            self.draw_ext_sections()?;

            self.d2d.EndDraw(None, None)?;
            self.d2d.SetTarget(None);
            Ok(())
        }
    }
    unsafe fn draw_shader_label(
        &self,
        label: &ShaderLabel,
        field: &ShaderField,
        brush: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        unsafe {
            let scale = field.dpi as f32 / 96.;
            let b = label.section_bounds;
            let rounded = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: field.outer.x as f32 + (b[0] - b[2]) * scale,
                    top: field.outer.y as f32 + (b[1] - b[3]) * scale,
                    right: field.outer.x as f32 + (b[0] + b[2]) * scale,
                    bottom: field.outer.y as f32 + (b[1] + b[3]) * scale,
                },
                radiusX: label.section_radius * scale,
                radiusY: label.section_radius * scale,
            };
            let clip = self.factory.CreateRoundedRectangleGeometry(&rounded)?;
            let mut mask = D2D1_LAYER_PARAMETERS1 {
                contentBounds: rounded.rect,
                geometricMask: std::mem::ManuallyDrop::new(Some(clip.cast()?)),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: Matrix3x2::identity(),
                opacity: 1.,
                ..Default::default()
            };
            self.d2d.PushLayer(&mask, None);
            std::mem::ManuallyDrop::drop(&mut mask.geometricMask);
            if let Some(horizontal) = label.dock_horizontal {
                let result = self.draw_dock(label.bounds_physical, horizontal, scale, brush);
                self.d2d.PopLayer();
                return result;
            }
            let mut formats = self.text_formats.borrow_mut();
            let font_size = if label.detail
                && label.bounds_physical[3] - label.bounds_physical[1] > 60. * scale
            {
                11. * scale
            } else {
                label.font_size_physical
            };
            let key = font_size.to_bits();
            let format = if let Some((_, value)) = formats.iter().find(|(size, _)| *size == key) {
                value.clone()
            } else {
                let value = self.text_factory.CreateTextFormat(
                    self.fonts.ui(),
                    self.fonts.ui_set(),
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    font_size,
                    w!("en-US"),
                )?;
                if formats.len() >= 32 {
                    formats.remove(0);
                }
                formats.push((key, value.clone()));
                value
            };
            drop(formats);
            let detail = label.detail;
            format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING)?;
            format.SetParagraphAlignment(if detail {
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER
            } else {
                DWRITE_PARAGRAPH_ALIGNMENT_NEAR
            })?;
            format.SetWordWrapping(if detail {
                DWRITE_WORD_WRAPPING_NO_WRAP
            } else {
                DWRITE_WORD_WRAPPING_WRAP
            })?;
            let text = label.text.encode_utf16().collect::<Vec<_>>();
            self.d2d.DrawText(
                &text,
                &format,
                &D2D_RECT_F {
                    left: label.bounds_physical[0],
                    top: label.bounds_physical[1],
                    right: label.bounds_physical[2]
                        - if label.detail && self.detail_close {
                            22. * scale
                        } else {
                            0.
                        },
                    bottom: if label.detail
                        && label.bounds_physical[3] - label.bounds_physical[1] > 60. * scale
                    {
                        label.bounds_physical[1] + 28. * scale
                    } else {
                        label.bounds_physical[3]
                    },
                },
                brush,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
                DWRITE_MEASURING_MODE_NATURAL,
            );
            if label.detail && self.detail_close {
                self.draw_detail_close(label.bounds_physical, scale)?;
            }
            if label.detail && label.bounds_physical[3] - label.bounds_physical[1] > 60. * scale {
                self.draw_usage_rings(label.bounds_physical, scale, brush)?;
            }
            self.d2d.PopLayer();
            Ok(())
        }
    }
    fn draw_dock(
        &self,
        bounds: [f32; 4],
        horizontal: bool,
        scale: f32,
        brush: &ID2D1SolidColorBrush,
    ) -> Result<()> {
        let Some(layout) = DockLayout::new(bounds, horizontal, scale, self.dock_icons.len()) else {
            return Ok(());
        };
        let icon = layout.icon;
        for (index, entry) in self.dock_icons.iter().take(layout.count).enumerate() {
            if !(1..=64).contains(&entry.size)
                || entry.pixels.len() != (entry.size * entry.size * 4) as usize
            {
                return Err(Error::new(E_INVALIDARG, "invalid dock bitmap"));
            }
            let (x, y) = layout.center(index);
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.,
                dpiY: 96.,
                ..Default::default()
            };
            unsafe {
                let bitmap = self.d2d.CreateBitmap(
                    D2D_SIZE_U {
                        width: entry.size,
                        height: entry.size,
                    },
                    Some(entry.pixels.as_ptr().cast()),
                    4 * entry.size,
                    &props,
                )?;
                let rect = D2D_RECT_F {
                    left: x - icon / 2.,
                    top: y - icon / 2.,
                    right: x + icon / 2.,
                    bottom: y + icon / 2.,
                };
                self.d2d.DrawBitmap(
                    &bitmap,
                    Some(&rect),
                    1.,
                    D2D1_INTERPOLATION_MODE_LINEAR,
                    None,
                    None,
                );
                if !entry.running {
                    continue;
                }
                let half = if entry.active { 9. } else { 2. } * scale;
                let mark = if horizontal {
                    D2D_RECT_F {
                        left: x - half,
                        right: x + half,
                        top: rect.bottom + scale,
                        bottom: rect.bottom + 3. * scale,
                    }
                } else {
                    D2D_RECT_F {
                        left: rect.right + scale,
                        right: rect.right + 3. * scale,
                        top: y - half,
                        bottom: y + half,
                    }
                };
                self.d2d.FillRectangle(&mark, brush);
            }
        }
        Ok(())
    }
    pub fn raster_scratch_bytes(&self) -> u64 {
        self.raster_scratch
            .borrow()
            .as_ref()
            .map(|(w, h, _)| *w as u64 * *h as u64 * 4)
            .unwrap_or(0)
    }
    /// Test-only readback of the production pixel shader's signed field for one bounded strip.
    pub fn sample_shader_distance(&self, field: &ShaderField, band: Rect) -> Result<Vec<f32>> {
        let gpu = self
            .gpu
            .as_ref()
            .ok_or_else(|| Error::new(E_NOTIMPL, "pixel shader unavailable"))?;
        unsafe {
            let desc = D3D11_TEXTURE2D_DESC {
                Width: band.width as u32,
                Height: band.height as u32,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_R32_FLOAT,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
                ..Default::default()
            };
            let mut target = None;
            self.d3d.CreateTexture2D(&desc, None, Some(&mut target))?;
            let target = target.ok_or_else(|| Error::new(E_FAIL, "distance target absent"))?;
            let dummy_desc = D3D11_TEXTURE2D_DESC {
                Width: 1,
                Height: 1,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
                ..Default::default()
            };
            let mut dummy = None;
            self.d3d
                .CreateTexture2D(&dummy_desc, None, Some(&mut dummy))?;
            let dummy = dummy.ok_or_else(|| Error::new(E_FAIL, "dummy label absent"))?;
            let mut view = None;
            self.d3d
                .CreateShaderResourceView(&dummy, None, Some(&mut view))?;
            gpu.draw(
                &self.d3d,
                &target,
                &view.ok_or_else(|| Error::new(E_FAIL, "dummy view absent"))?,
                None,
                None,
                None,
                field,
                band,
                ShaderOutput::Distance,
            )?;
            let mut staging_desc = desc;
            staging_desc.Usage = D3D11_USAGE_STAGING;
            staging_desc.BindFlags = 0;
            staging_desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            let mut staging = None;
            self.d3d
                .CreateTexture2D(&staging_desc, None, Some(&mut staging))?;
            let staging = staging.ok_or_else(|| Error::new(E_FAIL, "distance staging absent"))?;
            self.d3d_context.CopyResource(&staging, &target);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.d3d_context
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            let mut result = Vec::with_capacity(band.width as usize * band.height as usize);
            for y in 0..band.height as usize {
                let row = std::slice::from_raw_parts(
                    (mapped.pData as *const u8).add(y * mapped.RowPitch as usize) as *const f32,
                    band.width as usize,
                );
                result.extend_from_slice(row);
            }
            self.d3d_context.Unmap(&staging, 0);
            Ok(result)
        }
    }
    /// Test-only production pixel-shader timing over caller-supplied bounded strips.
    pub fn benchmark_shader_gpu(
        &self,
        field: &ShaderField,
        bands: &[Rect],
        warmup: usize,
        measured: usize,
    ) -> Result<GpuBenchmark> {
        let gpu = self
            .gpu
            .as_ref()
            .ok_or_else(|| Error::new(E_NOTIMPL, "pixel shader unavailable"))?;
        unsafe {
            let mut resources = Vec::new();
            for band in bands {
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: band.width as u32,
                    Height: band.height as u32,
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
                self.d3d.CreateTexture2D(&desc, None, Some(&mut target))?;
                resources.push((
                    *band,
                    target.ok_or_else(|| Error::new(E_FAIL, "benchmark target absent"))?,
                    self.create_label_surface(*band)?,
                ));
            }
            let last = resources
                .last()
                .ok_or_else(|| Error::new(E_INVALIDARG, "no benchmark strips"))?;
            let mut staging_desc = D3D11_TEXTURE2D_DESC::default();
            last.1.GetDesc(&mut staging_desc);
            staging_desc.Usage = D3D11_USAGE_STAGING;
            staging_desc.BindFlags = 0;
            staging_desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            let mut staging = None;
            self.d3d
                .CreateTexture2D(&staging_desc, None, Some(&mut staging))?;
            let staging = staging.ok_or_else(|| Error::new(E_FAIL, "benchmark staging absent"))?;
            let mut samples = Vec::new();
            for iteration in 0..warmup + measured {
                gpu.begin_timing();
                for (band, target, label) in &resources {
                    self.draw_shader_labels(&label.bitmap, *band, field)?;
                    let old_label = self.make_old_labels(*band, field)?;
                    gpu.draw(
                        &self.d3d,
                        target,
                        &label.view,
                        old_label.as_ref().map(|label| &label.view),
                        self.current_wallpaper(),
                        self.next_wallpaper(),
                        field,
                        *band,
                        ShaderOutput::Color([0.094, 0.145, 0.176, 1.]),
                    )?;
                }
                gpu.end_timing();
                self.d3d_context.CopyResource(&staging, &last.1);
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                self.d3d_context
                    .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
                self.d3d_context.Unmap(&staging, 0);
                let elapsed = gpu
                    .read_timing()
                    .ok_or_else(|| Error::new(E_FAIL, "invalid/disjoint GPU timestamp"))?;
                if iteration >= warmup {
                    samples.push(elapsed);
                }
            }
            let bytes = bands
                .iter()
                .map(|band| band.width as u64 * band.height as u64 * 4)
                .sum();
            Ok(GpuBenchmark {
                samples_ns: samples,
                target_bytes: bytes,
                label_bytes: bytes,
            })
        }
    }
    /// All live and diagnostic paths use the same bounded 2x coverage resolve.
    /// Vertical strips transpose into landscape storage, avoiding a monitor-sized scratch.
    fn draw_band(
        &self,
        target: &ID2D1Bitmap1,
        band: &Rect,
        path: &ID2D1PathGeometry1,
        brush: &ID2D1SolidColorBrush,
        labels: &[awl_core::SectionLabel],
    ) -> Result<()> {
        let vertical = band.height > band.width;
        let long = band.width.max(band.height) as u32 * 2;
        let short = band.width.min(band.height) as u32 * 2;
        unsafe {
            let mut cache = self.raster_scratch.borrow_mut();
            if cache
                .as_ref()
                .is_none_or(|(w, h, _)| *w < long || *h < short)
            {
                let width = cache.as_ref().map(|v| v.0).unwrap_or(0).max(long);
                let height = cache.as_ref().map(|v| v.1).unwrap_or(0).max(short);
                let properties = D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.,
                    dpiY: 96.,
                    bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
                    ..Default::default()
                };
                let bitmap =
                    self.d2d
                        .CreateBitmap(D2D_SIZE_U { width, height }, None, 0, &properties)?;
                *cache = Some((width, height, bitmap));
            }
            let scratch = &cache
                .as_ref()
                .ok_or_else(|| Error::new(E_FAIL, "raster scratch absent"))?
                .2;
            self.d2d.SetTarget(scratch);
            self.d2d.SetDpi(96., 96.);
            let band_transform = if vertical {
                Matrix3x2 {
                    M11: 0.,
                    M12: 2.,
                    M21: 2.,
                    M22: 0.,
                    M31: -2. * band.y as f32,
                    M32: -2. * band.x as f32,
                }
            } else {
                Matrix3x2 {
                    M11: 2.,
                    M12: 0.,
                    M21: 0.,
                    M22: 2.,
                    M31: -2. * band.x as f32,
                    M32: -2. * band.y as f32,
                }
            };
            self.d2d.SetTransform(&band_transform);
            self.d2d.BeginDraw();
            let clear = D2D1_COLOR_F {
                r: 0.,
                g: 0.,
                b: 0.,
                a: 0.,
            };
            self.d2d.Clear(Some(&clear));
            if self.frame_underlay {
                let white = self.d2d.CreateSolidColorBrush(
                    &D2D1_COLOR_F {
                        r: 1.,
                        g: 1.,
                        b: 1.,
                        a: 0.14,
                    },
                    None,
                )?;
                let mut translated = band_transform;
                translated.M31 += 1.5 * band_transform.M21;
                translated.M32 += 1.5 * band_transform.M22;
                self.d2d.SetTransform(&translated);
                self.d2d.FillGeometry(path, &white, None);
                self.d2d.SetTransform(&band_transform);
            }
            self.fill_themed_field(path, brush)?;
            for label in labels {
                let mut cache = self.label_paths.borrow_mut();
                let clip = if let Some((_, path)) = cache.iter().find(|(p, _)| *p == label.clip) {
                    path.clone()
                } else {
                    let clip = self.factory.CreatePathGeometry()?;
                    let sink = clip.Open()?;
                    sink.SetFillMode(D2D1_FILL_MODE_ALTERNATE);
                    for polygon in &label.clip {
                        add_polygon(&sink, polygon);
                    }
                    sink.Close()?;
                    if cache.len() >= 32 {
                        cache.remove(0);
                    }
                    cache.push((label.clip.clone(), clip.clone()));
                    clip
                };
                drop(cache);
                let mut formats = self.text_formats.borrow_mut();
                let font_size = if label.detail
                    && label.bounds[3] - label.bounds[1] > 60. * f64::from(label.font_size / 14.)
                {
                    11. * label.font_size / 14.
                } else {
                    label.font_size
                };
                let size = font_size.to_bits();
                let format = if let Some((_, f)) = formats.iter().find(|(v, _)| *v == size) {
                    f.clone()
                } else {
                    let f = self.text_factory.CreateTextFormat(
                        self.fonts.ui(),
                        self.fonts.ui_set(),
                        DWRITE_FONT_WEIGHT_NORMAL,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        font_size,
                        w!("en-US"),
                    )?;
                    if formats.len() >= 32 {
                        formats.remove(0);
                    }
                    formats.push((size, f.clone()));
                    f
                };
                drop(formats);
                let detail = label.detail;
                format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING)?;
                format.SetParagraphAlignment(if detail {
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER
                } else {
                    DWRITE_PARAGRAPH_ALIGNMENT_NEAR
                })?;
                format.SetWordWrapping(if detail {
                    DWRITE_WORD_WRAPPING_NO_WRAP
                } else {
                    DWRITE_WORD_WRAPPING_WRAP
                })?;
                let text: Vec<u16> = label.text.encode_utf16().collect();
                let white = self.d2d.CreateSolidColorBrush(
                    &D2D1_COLOR_F {
                        r: 0.9,
                        g: 0.94,
                        b: 0.96,
                        a: 1.,
                    },
                    None,
                )?;
                let mut mask: D2D1_LAYER_PARAMETERS1 = D2D1_LAYER_PARAMETERS1 {
                    contentBounds: D2D_RECT_F {
                        left: band.x as f32,
                        top: band.y as f32,
                        right: band.right() as f32,
                        bottom: band.bottom() as f32,
                    },
                    geometricMask: std::mem::ManuallyDrop::new(Some(clip.cast()?)),
                    maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    maskTransform: Matrix3x2::identity(),
                    opacity: 1.,
                    ..Default::default()
                };
                self.d2d.PushLayer(&mask, None);
                std::mem::ManuallyDrop::drop(&mut mask.geometricMask);
                if let Some(horizontal) = label.dock_horizontal {
                    let result = self.draw_dock(
                        label.bounds.map(|v| v as f32),
                        horizontal,
                        label.font_size / 18.,
                        &white,
                    );
                    self.d2d.PopLayer();
                    result?;
                    continue;
                }
                self.d2d.DrawText(
                    &text,
                    &format,
                    &D2D_RECT_F {
                        left: label.bounds[0] as f32,
                        top: label.bounds[1] as f32,
                        right: label.bounds[2] as f32
                            - if label.detail && self.detail_close {
                                22. * label.font_size / 14.
                            } else {
                                0.
                            },
                        bottom: if label.detail
                            && label.bounds[3] - label.bounds[1]
                                > 60. * f64::from(label.font_size / 14.)
                        {
                            (label.bounds[1] + 28. * f64::from(label.font_size / 14.)) as f32
                        } else {
                            label.bounds[3] as f32
                        },
                    },
                    &white,
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                if label.detail && self.detail_close {
                    self.draw_detail_close(label.bounds.map(|v| v as f32), label.font_size / 14.)?;
                }
                if label.detail
                    && label.bounds[3] - label.bounds[1] > 60. * f64::from(label.font_size / 14.)
                {
                    self.draw_usage_rings(
                        label.bounds.map(|v| v as f32),
                        label.font_size / 14.,
                        &white,
                    )?;
                }
                self.d2d.PopLayer();
            }

            if self.home_intersects(*band) || self.capture_intersects(*band) {
                let mut mask = D2D1_LAYER_PARAMETERS1 {
                    contentBounds: D2D_RECT_F {
                        left: band.x as f32,
                        top: band.y as f32,
                        right: band.right() as f32,
                        bottom: band.bottom() as f32,
                    },
                    geometricMask: std::mem::ManuallyDrop::new(Some(path.cast()?)),
                    maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    maskTransform: Matrix3x2::identity(),
                    opacity: 1.,
                    ..Default::default()
                };
                self.d2d.PushLayer(&mask, None);
                std::mem::ManuallyDrop::drop(&mut mask.geometricMask);
                let result = self
                    .draw_themed_home()
                    .and_then(|_| self.draw_quick_controls())
                    .and_then(|_| self.draw_system_drawer())
                    .and_then(|_| self.draw_app_search())
                    .and_then(|_| self.draw_performance())
                    .and_then(|_| self.draw_status_window())
                    .and_then(|_| self.draw_capture(*band))
                    .and_then(|_| self.draw_island())
                    .and_then(|_| self.draw_ext_sections());
                self.d2d.PopLayer();
                result?;
            }

            self.d2d.EndDraw(None, None)?;
            self.d2d.SetTarget(target);
            self.d2d.SetTransform(&if vertical {
                Matrix3x2 {
                    M11: 0.,
                    M12: 1.,
                    M21: 1.,
                    M22: 0.,
                    M31: 0.,
                    M32: 0.,
                }
            } else {
                Matrix3x2 {
                    M11: 1.,
                    M12: 0.,
                    M21: 0.,
                    M22: 1.,
                    M31: 0.,
                    M32: 0.,
                }
            });
            self.d2d.BeginDraw();
            self.d2d.Clear(Some(&clear));
            let source = D2D_RECT_F {
                left: 0.,
                top: 0.,
                right: long as f32,
                bottom: short as f32,
            };
            let destination = D2D_RECT_F {
                left: 0.,
                top: 0.,
                right: long as f32 / 2.,
                bottom: short as f32 / 2.,
            };
            self.d2d.DrawBitmap(
                scratch,
                Some(&destination),
                1.,
                D2D1_INTERPOLATION_MODE_LINEAR,
                Some(&source),
                None,
            );
            self.d2d.EndDraw(None, None)?;
            self.d2d.SetTarget(None);
        }
        Ok(())
    }
    fn path(&self, frame: &FrameGeometry) -> Result<ID2D1PathGeometry1> {
        unsafe {
            let path = self.factory.CreatePathGeometry()?;
            let sink = path.Open()?;
            sink.SetFillMode(D2D1_FILL_MODE_ALTERNATE);
            for polygon in &frame.polygons {
                add_polygon(&sink, polygon);
            }
            sink.Close()?;
            Ok(path)
        }
    }
    /// Diagnostic export of the production pixel shader into the same bounded strips.
    pub fn export_shader_frame(
        &self,
        frame: &FrameGeometry,
        field: &ShaderField,
        rgba: [f32; 4],
        output: &std::path::Path,
    ) -> std::result::Result<(), Box<dyn std::error::Error>> {
        use std::io::{Seek, SeekFrom, Write};
        let gpu = self.gpu.as_ref().ok_or("pixel shader unavailable")?;
        let mut file = std::fs::File::create(output)?;
        file.set_len(frame.outer.width as u64 * frame.outer.height as u64 * 4)?;
        unsafe {
            for band in &frame.strips {
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: band.width as u32,
                    Height: band.height as u32,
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
                self.d3d.CreateTexture2D(&desc, None, Some(&mut target))?;
                let target = target.ok_or("shader export target absent")?;
                let label = self.create_label_surface(*band)?;
                self.draw_shader_labels(&label.bitmap, *band, field)?;
                let old_label = self.make_old_labels(*band, field)?;
                gpu.draw(
                    &self.d3d,
                    &target,
                    &label.view,
                    old_label.as_ref().map(|label| &label.view),
                    self.current_wallpaper(),
                    self.next_wallpaper(),
                    field,
                    *band,
                    self.color_output(rgba),
                )?;
                let mut staging_desc = desc;
                staging_desc.Usage = D3D11_USAGE_STAGING;
                staging_desc.BindFlags = 0;
                staging_desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
                let mut staging = None;
                self.d3d
                    .CreateTexture2D(&staging_desc, None, Some(&mut staging))?;
                let staging = staging.ok_or("shader export staging absent")?;
                self.d3d_context.CopyResource(&staging, &target);
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                self.d3d_context
                    .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
                let write = (|| -> std::io::Result<()> {
                    for y in 0..band.height {
                        let row = std::slice::from_raw_parts(
                            (mapped.pData as *const u8).add(y as usize * mapped.RowPitch as usize),
                            band.width as usize * 4,
                        );
                        let offset = ((y + band.y - frame.outer.y) as u64
                            * frame.outer.width as u64
                            + (band.x - frame.outer.x) as u64)
                            * 4;
                        file.seek(SeekFrom::Start(offset))?;
                        file.write_all(row)?;
                    }
                    Ok(())
                })();
                self.d3d_context.Unmap(&staging, 0);
                write?;
            }
        }
        Ok(())
    }
    /// Diagnostic export: actual D2D path rasterization into the same bounded strips.
    /// No full-monitor GPU texture; rows assemble directly into a raw BGRA evidence file.
    pub fn export_frame(
        &self,
        frame: &FrameGeometry,
        rgba: [f32; 4],
        output: &std::path::Path,
    ) -> std::result::Result<(), Box<dyn std::error::Error>> {
        use std::io::{Seek, SeekFrom, Write};
        let mut file = std::fs::File::create(output)?;
        file.set_len(frame.outer.width as u64 * frame.outer.height as u64 * 4)?;
        unsafe {
            let path = self.path(frame)?;
            let brush = self.d2d.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: rgba[0],
                    g: rgba[1],
                    b: rgba[2],
                    a: rgba[3] * self.border_opacity,
                },
                None,
            )?;
            for b in &frame.strips {
                let props = D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.,
                    dpiY: 96.,
                    bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                    ..Default::default()
                };
                let size = D2D_SIZE_U {
                    width: b.width as u32,
                    height: b.height as u32,
                };
                let target = self.d2d.CreateBitmap(size, None, 0, &props)?;
                self.draw_band(&target, b, &path, &brush, &frame.labels)?;
                let read_props = D2D1_BITMAP_PROPERTIES1 {
                    bitmapOptions: D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                    ..props
                };
                let read = self.d2d.CreateBitmap(size, None, 0, &read_props)?;
                read.CopyFromBitmap(None, &target, None)?;
                let mapped = read.Map(D2D1_MAP_OPTIONS_READ)?;
                // SAFETY: Map guarantees pitch*height storage until Unmap; rows limited to bitmap width.
                let result = (|| -> std::io::Result<()> {
                    for y in 0..b.height {
                        let row = std::slice::from_raw_parts(
                            mapped.bits.add(y as usize * mapped.pitch as usize),
                            b.width as usize * 4,
                        );
                        let offset = ((y + b.y - frame.outer.y) as u64 * frame.outer.width as u64
                            + (b.x - frame.outer.x) as u64)
                            * 4;
                        file.seek(SeekFrom::Start(offset))?;
                        file.write_all(row)?;
                    }
                    Ok(())
                })();
                read.Unmap()?;
                result?;
            }
        }
        Ok(())
    }
}

unsafe fn add_polygon(sink: &ID2D1GeometrySink, points: &[Point]) {
    if let Some(first) = points.first() {
        unsafe {
            sink.BeginFigure(
                Vector2 {
                    X: first.x as f32,
                    Y: first.y as f32,
                },
                D2D1_FIGURE_BEGIN_FILLED,
            );
            let rest: Vec<Vector2> = points[1..]
                .iter()
                .map(|p| Vector2 {
                    X: p.x as f32,
                    Y: p.y as f32,
                })
                .collect();
            sink.AddLines(&rest);
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        }
    }
}

#[cfg(test)]
mod reveal_cache_tests {
    use super::*;
    use windows::Win32::{System::Com::*, UI::WindowsAndMessaging::*};
    #[test]
    #[ignore = "native hidden GPU scene; checks progress-only label reuse and release"]
    fn native_reveal_progress_reuses_label_textures_then_releases_old_planes() {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
            let hwnd = CreateWindowExW(
                WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("STATIC"),
                w!("Synthetic reveal cache"),
                WS_POPUP,
                0,
                0,
                320,
                240,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let bounds = Rect {
                x: 0,
                y: 0,
                width: 320,
                height: 240,
            };
            let field =
                awl_core::BorderField::new(320., 240., awl_core::BorderSpec::default()).unwrap();
            let frame = FrameGeometry::from_field(bounds, 96, &field).unwrap();
            let snapshot = field.shader_snapshot(bounds, 96).unwrap();
            let mut renderer = Renderer::new().unwrap();
            assert!(renderer.gpu_active());
            let old = awl_core::theme::Theme {
                border: [0.02, 0.08, 0.05, 1.],
                themed: true,
                ..Default::default()
            };
            renderer.theme = awl_core::theme::Theme {
                border: [0.02, 0.05, 0.12, 1.],
                themed: true,
                ..Default::default()
            };
            renderer.theme_wipe = Some(ThemeWipe {
                from: old,
                progress: 0.1,
                bounds,
                shape: Some(awl_core::wallpaper_reveal::Shape {
                    sides: 5,
                    rotation: 0.3,
                }),
            });
            let mut scene = renderer
                .attach_field(hwnd, &frame, &snapshot, renderer.theme.border)
                .unwrap();
            let views: Vec<_> = scene
                ._strips
                .iter()
                .map(|s| s.old_label.borrow().as_ref().unwrap().view.clone())
                .collect();
            for progress in [0.2, 0.4, 0.6, 0.8] {
                renderer.theme_wipe.as_mut().unwrap().progress = progress;
                renderer
                    .update_scene(&mut scene, &frame, &snapshot, renderer.theme.border)
                    .unwrap();
                for (strip, view) in scene._strips.iter().zip(&views) {
                    assert_eq!(
                        strip.old_label.borrow().as_ref().unwrap().view.as_raw(),
                        view.as_raw()
                    );
                }
            }
            renderer.theme_wipe = None;
            renderer
                .update_scene(&mut scene, &frame, &snapshot, renderer.theme.border)
                .unwrap();
            assert!(scene._strips.iter().all(|s| s.old_label.borrow().is_none()));
            drop(views);
            drop(scene);
            drop(renderer);
            let _ = DestroyWindow(hwnd);
            CoUninitialize();
        }
    }
}
