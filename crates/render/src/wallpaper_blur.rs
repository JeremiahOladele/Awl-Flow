//! Worker-only preparation, shared read-only GPU result. No capture or readback.
use super::*;
use awl_core::wallpaper_blur::{Image, Position, Still, bounded, destination};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(1);
pub struct BlurredWallpaper {
    pub id: u64,
    pub size: [u32; 2],
    pub handle: usize,
    _texture: ID3D11Texture2D,
}
// D3D11 resources are free-threaded. Only immutable resource ownership crosses
// threads; the worker's D2D/immediate contexts never leave their creating thread.
unsafe impl Send for BlurredWallpaper {}
unsafe impl Sync for BlurredWallpaper {}
impl BlurredWallpaper {
    pub fn bytes(&self) -> u64 {
        u64::from(self.size[0]) * u64::from(self.size[1]) * 4
    }
}
pub struct BlurMaker {
    renderer: Renderer,
}
impl BlurMaker {
    pub fn new() -> Result<Self> {
        Ok(Self {
            renderer: Renderer::new()?,
        })
    }
    pub fn prepare(
        &self,
        still: &Still,
        image: Option<&Image>,
        radius: f32,
        dpi: u32,
    ) -> Result<Arc<BlurredWallpaper>> {
        let r = &self.renderer;
        let size = bounded(
            still.monitor.width.max(1) as u32,
            still.monitor.height.max(1) as u32,
        );
        unsafe {
            let descriptor = |shared| D3D11_TEXTURE2D_DESC {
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
                BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
                MiscFlags: if shared {
                    D3D11_RESOURCE_MISC_SHARED_KEYEDMUTEX.0 as u32
                } else {
                    0
                },
                ..Default::default()
            };
            let mut compose = None;
            r.d3d
                .CreateTexture2D(&descriptor(false), None, Some(&mut compose))?;
            let compose = compose.unwrap();
            let mut output = None;
            r.d3d
                .CreateTexture2D(&descriptor(true), None, Some(&mut output))?;
            let output = output.unwrap();
            let bitmap = |t: &ID3D11Texture2D| -> Result<ID2D1Bitmap1> {
                r.d2d.CreateBitmapFromDxgiSurface(
                    &t.cast::<IDXGISurface>()?,
                    Some(&D2D1_BITMAP_PROPERTIES1 {
                        pixelFormat: D2D1_PIXEL_FORMAT {
                            format: DXGI_FORMAT_B8G8R8A8_UNORM,
                            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                        },
                        dpiX: 96.,
                        dpiY: 96.,
                        bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
                        ..Default::default()
                    }),
                )
            };
            let composed = bitmap(&compose)?;
            let out = bitmap(&output)?;
            r.d2d.SetTarget(&composed);
            r.d2d.SetTransform(&Matrix3x2::identity());
            r.d2d.BeginDraw();
            let bg = still.background;
            r.d2d.Clear(Some(&D2D1_COLOR_F {
                r: bg[0],
                g: bg[1],
                b: bg[2],
                a: 1.,
            }));
            let sx = size[0] as f32 / still.monitor.width as f32;
            let sy = size[1] as f32 / still.monitor.height as f32;
            if let Some(image) = image {
                let source = r.d2d.CreateBitmap(
                    D2D_SIZE_U {
                        width: image.size[0],
                        height: image.size[1],
                    },
                    Some(image.pixels.as_ptr().cast()),
                    image.size[0] * 4,
                    &D2D1_BITMAP_PROPERTIES1 {
                        pixelFormat: D2D1_PIXEL_FORMAT {
                            format: DXGI_FORMAT_B8G8R8A8_UNORM,
                            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                        },
                        dpiX: 96.,
                        dpiY: 96.,
                        ..Default::default()
                    },
                )?;
                let draw = |rect: [f32; 4]| {
                    r.d2d.DrawBitmap(
                        &source,
                        Some(&D2D_RECT_F {
                            left: rect[0] * sx,
                            top: rect[1] * sy,
                            right: rect[2] * sx,
                            bottom: rect[3] * sy,
                        }),
                        1.,
                        D2D1_INTERPOLATION_MODE_LINEAR,
                        None,
                        None,
                    )
                };
                if still.position == Position::Tile {
                    let iw = image.original[0] as i32;
                    let ih = image.original[1] as i32;
                    let [x0, y0] = awl_core::wallpaper_blur::tile_origin(still, image.original);
                    let nx = (still.monitor.width - x0 + iw - 1) / iw;
                    let ny = (still.monitor.height - y0 + ih - 1) / ih;
                    if i64::from(nx) * i64::from(ny) > 65536 {
                        r.d2d.EndDraw(None, None)?;
                        return Err(Error::new(
                            E_BOUNDS,
                            "wallpaper tile count exceeds bounded preparation",
                        ));
                    }
                    for yy in 0..ny {
                        for xx in 0..nx {
                            let x = x0 + xx * iw;
                            let y = y0 + yy * ih;
                            draw([x as f32, y as f32, (x + iw) as f32, (y + ih) as f32]);
                        }
                    }
                } else {
                    draw(destination(still, image.original));
                }
            }
            r.d2d.EndDraw(None, None)?;
            let mutex: IDXGIKeyedMutex = output.cast()?;
            mutex.AcquireSync(0, 5000)?;
            let gaussian = r.d2d.CreateEffect(&CLSID_D2D1GaussianBlur)?;
            let sigma = (radius * dpi as f32 / 96. * sx.max(sy)).max(0.);
            gaussian.SetValue(
                D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION.0 as u32,
                D2D1_PROPERTY_TYPE_FLOAT,
                &sigma.to_ne_bytes(),
            )?;
            gaussian.SetValue(
                D2D1_GAUSSIANBLUR_PROP_BORDER_MODE.0 as u32,
                D2D1_PROPERTY_TYPE_ENUM,
                &(D2D1_BORDER_MODE_HARD.0 as u32).to_ne_bytes(),
            )?;
            gaussian.SetInput(0, &composed, true);
            r.d2d.SetTarget(&out);
            r.d2d.BeginDraw();
            r.d2d.Clear(None);
            r.d2d.DrawImage(
                &gaussian.GetOutput()?,
                None,
                None,
                D2D1_INTERPOLATION_MODE_LINEAR,
                D2D1_COMPOSITE_MODE_SOURCE_OVER,
            );
            let result = r.d2d.EndDraw(None, None);
            r.d2d.SetTarget(None);
            r.d3d_context.Flush();
            mutex.ReleaseSync(1)?;
            result?;
            let handle = output.cast::<IDXGIResource>()?.GetSharedHandle()?;
            Ok(Arc::new(BlurredWallpaper {
                id: NEXT.fetch_add(1, Ordering::Relaxed),
                size,
                handle: handle.0 as usize,
                _texture: output,
            }))
        }
    }
}
pub(crate) struct WallpaperImport {
    pub id: u64,
    pub view: ID3D11ShaderResourceView,
    mutex: IDXGIKeyedMutex,
    pub settings: [f32; 4],
}
impl Drop for WallpaperImport {
    fn drop(&mut self) {
        unsafe {
            let _ = self.mutex.ReleaseSync(1);
        }
    }
}
impl Renderer {
    pub fn set_wallpaper(
        &mut self,
        index: usize,
        value: Option<&Arc<BlurredWallpaper>>,
        saturation: f32,
        grain: f32,
    ) -> Result<()> {
        if !self.gpu_active() {
            self.clear_wallpapers();
            return Ok(());
        }
        while self.wallpaper_cache.len() <= index {
            self.wallpaper_cache.push(None);
        }
        self.wallpaper_index = index;
        let slot = &mut self.wallpaper_cache[index];
        if slot.as_ref().map(|v| v.id) == value.map(|v| v.id) {
            return Ok(());
        }
        *slot = None;
        if let Some(value) = value {
            let import = Self::import(&self.d3d, value, [1., saturation, grain, 0.])?;
            self.wallpaper_cache[index] = Some(import);
        }
        Ok(())
    }
    fn import(
        d3d: &ID3D11Device,
        value: &Arc<BlurredWallpaper>,
        settings: [f32; 4],
    ) -> Result<WallpaperImport> {
        unsafe {
            let mut texture: Option<ID3D11Texture2D> = None;
            d3d.OpenSharedResource(HANDLE(value.handle as *mut _), &mut texture)?;
            let texture = texture.ok_or_else(|| Error::new(E_FAIL, "shared wallpaper absent"))?;
            let mutex: IDXGIKeyedMutex = texture.cast()?;
            mutex.AcquireSync(1, 5000)?;
            let mut view = None;
            if let Err(e) = d3d.CreateShaderResourceView(&texture, None, Some(&mut view)) {
                let _ = mutex.ReleaseSync(1);
                return Err(e);
            }
            Ok(WallpaperImport {
                id: value.id,
                view: view.unwrap(),
                mutex,
                settings,
            })
        }
    }
    /// The blurred backdrop of a switch target on monitor `index`; drawn
    /// inside the reveal shape while a shaped theme wipe runs. None removes it.
    pub fn set_next_wallpaper(
        &mut self,
        index: usize,
        value: Option<&Arc<BlurredWallpaper>>,
    ) -> Result<()> {
        if !self.gpu_active() {
            self.next_wallpapers.clear();
            return Ok(());
        }
        while self.next_wallpapers.len() <= index {
            self.next_wallpapers.push(None);
        }
        if self.next_wallpapers[index].as_ref().map(|v| v.id) == value.map(|v| v.id) {
            return Ok(());
        }
        // Release first: the same texture may be imported as the current one next.
        self.next_wallpapers[index] = None;
        if let Some(value) = value {
            self.next_wallpapers[index] = Some(Self::import(&self.d3d, value, [0.; 4])?);
        }
        Ok(())
    }
    /// The switch target's backdrop, only while a shaped reveal is drawn.
    pub(super) fn next_wallpaper(&self) -> Option<&WallpaperImport> {
        self.theme_wipe.and_then(|w| w.shape)?;
        self.next_wallpapers
            .get(self.wallpaper_index)
            .and_then(Option::as_ref)
    }
    pub fn clear_wallpapers(&mut self) {
        self.wallpaper_cache.clear();
        self.next_wallpapers.clear();
    }
    pub(super) fn current_wallpaper(&self) -> Option<&WallpaperImport> {
        self.wallpaper_cache
            .get(self.wallpaper_index)
            .and_then(Option::as_ref)
    }
}
