//! Small strip swap chains, one visual root/target per monitor. UI-thread only.
use awl_core::{FrameGeometry, Point};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            Direct3D::*,
            Direct3D11::*,
            DirectComposition::*,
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
    dxgi_factory: IDXGIFactory2,
    composition: IDCompositionDevice,
    pub presents: u64,
    pub commits: u64,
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
                dxgi_factory,
                composition,
                presents: 0,
                commits: 0,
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
                self.d2d.SetTarget(&bitmap);
                self.d2d.SetDpi(96.0, 96.0); // Geometry already scaled to physical pixels.
                self.d2d.SetTransform(&Matrix3x2 {
                    M11: 1.0,
                    M12: 0.0,
                    M21: 0.0,
                    M22: 1.0,
                    M31: -band.x as f32,
                    M32: -band.y as f32,
                });
                self.d2d.BeginDraw();
                self.d2d.Clear(Some(&D2D1_COLOR_F {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                }));
                self.d2d.FillGeometry(&path, &brush, None);
                self.d2d.EndDraw(None, None)?;
                self.d2d.SetTarget(None);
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
                self.d2d.SetTarget(&target);
                self.d2d.SetDpi(96., 96.);
                self.d2d.SetTransform(&Matrix3x2 {
                    M11: 1.,
                    M12: 0.,
                    M21: 0.,
                    M22: 1.,
                    M31: -b.x as f32,
                    M32: -b.y as f32,
                });
                self.d2d.BeginDraw();
                self.d2d.Clear(Some(&D2D1_COLOR_F {
                    r: 0.,
                    g: 0.,
                    b: 0.,
                    a: 0.,
                }));
                self.d2d.FillGeometry(&path, &brush, None);
                self.d2d.EndDraw(None, None)?;
                self.d2d.SetTarget(None);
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
