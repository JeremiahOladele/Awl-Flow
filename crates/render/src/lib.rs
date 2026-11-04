//! Small strip swap chains, one visual root/target per monitor. UI-thread only.
use awl_core::{FrameGeometry, Point, Rect};
use std::cell::RefCell;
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

pub struct Renderer {
    d3d: ID3D11Device,
    d2d: ID2D1DeviceContext,
    factory: ID2D1Factory1,
    text_factory: IDWriteFactory,
    dxgi_factory: IDXGIFactory2,
    composition: IDCompositionDevice,
    raster_scratch: RefCell<Option<(u32, u32, ID2D1Bitmap1)>>,
    label_paths: RefCell<Vec<(Vec<Vec<Point>>, ID2D1PathGeometry1)>>,
    text_formats: RefCell<Vec<(u32, IDWriteTextFormat)>>,
    pub presents: u64,
    pub commits: u64,
    pub last_path_ns: u128,
    pub last_draw_ns: u128,
    pub last_present_wait_ns: u128,
}

pub struct FrameScene {
    _target: IDCompositionTarget,
    _root: IDCompositionVisual,
    _strips: Vec<(IDXGISwapChain1, IDCompositionVisual)>,
    pub pixel_buffer_bytes: u64,
}

impl Renderer {
    pub fn new() -> Result<Self> {
        // SAFETY: all graphics calls stay on initialized UI thread, with COM RAII lifetimes.
        unsafe {
            let mut device = None;
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                None,
            )?;
            let d3d = device.ok_or_else(|| Error::new(E_FAIL, "D3D11 device absent"))?;
            let dxgi: IDXGIDevice = d3d.cast()?;
            let dxgi_factory: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
            let factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let d2d = factory
                .CreateDevice(&dxgi)?
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let composition = DCompositionCreateDevice(&dxgi)?;
            Ok(Self {
                d3d,
                d2d,
                factory,
                text_factory: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?,
                dxgi_factory,
                composition,
                raster_scratch: RefCell::new(None),
                label_paths: RefCell::new(Vec::new()),
                text_formats: RefCell::new(Vec::new()),
                presents: 0,
                commits: 0,
                last_path_ns: 0,
                last_draw_ns: 0,
                last_present_wait_ns: 0,
            })
        }
    }

    pub fn attach(
        &mut self,
        hwnd: HWND,
        frame: &FrameGeometry,
        rgba: [f32; 4],
    ) -> Result<FrameScene> {
        unsafe {
            let target = self.composition.CreateTargetForHwnd(hwnd, true)?;
            let root = self.composition.CreateVisual()?;
            target.SetRoot(&root)?;
            let path = self.path(frame)?;
            let color = D2D1_COLOR_F {
                r: rgba[0],
                g: rgba[1],
                b: rgba[2],
                a: rgba[3],
            };
            let brush = self.d2d.CreateSolidColorBrush(&color, None)?;
            let mut strips = Vec::new();
            for band in frame.strips.iter().filter(|r| r.width > 0 && r.height > 0) {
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
                chain
                    .Present1(1, DXGI_PRESENT(0), &DXGI_PRESENT_PARAMETERS::default())
                    .ok()?;
                self.presents += 1;
                let visual = self.composition.CreateVisual()?;
                visual.SetOffsetX2(band.x as f32)?;
                visual.SetOffsetY2(band.y as f32)?;
                visual.SetContent(&chain)?;
                root.AddVisual(&visual, true, None)?;
                strips.push((chain, visual));
            }
            self.composition.Commit()?;
            self.commits += 1;
            self.composition.WaitForCommitCompletion()?;
            Ok(FrameScene {
                _target: target,
                _root: root,
                _strips: strips,
                pixel_buffer_bytes: frame.buffer_bytes(),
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
                    a: rgba[3],
                },
                None,
            )?;
            for ((chain, _), band) in scene._strips.iter().zip(&frame.strips) {
                let surface: IDXGISurface = chain.GetBuffer(0)?;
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
                let present = std::time::Instant::now();
                chain
                    .Present1(1, DXGI_PRESENT(0), &DXGI_PRESENT_PARAMETERS::default())
                    .ok()?;
                wait += present.elapsed().as_nanos();
                self.presents += 1;
            }
            self.composition.Commit()?;
            self.commits += 1;
            let commit_wait = std::time::Instant::now();
            self.composition.WaitForCommitCompletion()?;
            wait += commit_wait.elapsed().as_nanos();
        }
        self.last_present_wait_ns = wait;
        self.last_draw_ns = total
            .elapsed()
            .as_nanos()
            .saturating_sub(wait + self.last_path_ns);
        Ok(())
    }
    pub fn raster_scratch_bytes(&self) -> u64 {
        self.raster_scratch
            .borrow()
            .as_ref()
            .map(|(w, h, _)| *w as u64 * *h as u64 * 4)
            .unwrap_or(0)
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
            self.d2d.SetTransform(&if vertical {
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
            });
            self.d2d.BeginDraw();
            let clear = D2D1_COLOR_F {
                r: 0.,
                g: 0.,
                b: 0.,
                a: 0.,
            };
            self.d2d.Clear(Some(&clear));
            self.d2d.FillGeometry(path, brush, None);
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
                let size = label.font_size.to_bits();
                let format = if let Some((_, f)) = formats.iter().find(|(v, _)| *v == size) {
                    f.clone()
                } else {
                    let f = self.text_factory.CreateTextFormat(
                        w!("Segoe UI"),
                        None,
                        DWRITE_FONT_WEIGHT_NORMAL,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        label.font_size,
                        w!("en-US"),
                    )?;
                    if formats.len() >= 32 {
                        formats.remove(0);
                    }
                    formats.push((size, f.clone()));
                    f
                };
                drop(formats);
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
                self.d2d.DrawText(
                    &text,
                    &format,
                    &D2D_RECT_F {
                        left: label.bounds[0] as f32,
                        top: label.bounds[1] as f32,
                        right: label.bounds[2] as f32,
                        bottom: label.bounds[3] as f32,
                    },
                    &white,
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                self.d2d.PopLayer();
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
                    a: rgba[3],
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
