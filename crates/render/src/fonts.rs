//! AWL_149: the fonts and icon pictures Awl draws with. A pack extension
//! swaps them; without one they are Segoe UI and Segoe Fluent Icons.
use super::*;
use std::collections::HashMap;
use std::path::PathBuf;

pub(crate) struct Fonts {
    ui: HSTRING,
    icons: HSTRING,
    ui_set: Option<IDWriteFontCollection>,
    icon_set: Option<IDWriteFontCollection>,
    /// Icon code point → premultiplied BGRA picture.
    pub(crate) images: HashMap<u16, (std::sync::Arc<Vec<u8>>, u32, u32)>,
}
impl Default for Fonts {
    fn default() -> Self {
        Self {
            ui: HSTRING::from("Segoe UI"),
            icons: HSTRING::from("Segoe Fluent Icons"),
            ui_set: None,
            icon_set: None,
            images: HashMap::new(),
        }
    }
}
impl Fonts {
    pub(crate) fn ui(&self) -> PCWSTR {
        PCWSTR(self.ui.as_ptr())
    }
    pub(crate) fn icons(&self) -> PCWSTR {
        PCWSTR(self.icons.as_ptr())
    }
    pub(crate) fn ui_set(&self) -> Option<&IDWriteFontCollection> {
        self.ui_set.as_ref()
    }
    pub(crate) fn icon_set(&self) -> Option<&IDWriteFontCollection> {
        self.icon_set.as_ref()
    }
    /// The collection for a family pointer from `ui()` or `icons()`.
    pub(crate) fn set_for(&self, family: PCWSTR) -> Option<&IDWriteFontCollection> {
        if family.0 == self.icons.as_ptr() {
            self.icon_set()
        } else if family.0 == self.ui.as_ptr() {
            self.ui_set()
        } else {
            None
        }
    }
    /// The picture replacing a one-glyph icon text, if any.
    pub(crate) fn image_for(&self, text: &str) -> Option<&(std::sync::Arc<Vec<u8>>, u32, u32)> {
        let mut units = text.encode_utf16();
        let (Some(u), None) = (units.next(), units.next()) else {
            return None;
        };
        self.images.get(&u)
    }
}

/// What main asks for (paths already inside the extension's folder).
#[derive(Clone, Debug, Default)]
pub struct PackFonts {
    pub ui: Option<String>,
    pub ui_file: Option<PathBuf>,
    pub icons: Option<String>,
    pub icon_file: Option<PathBuf>,
    /// (code point, premultiplied BGRA, width, height).
    pub images: Vec<(u16, Vec<u8>, u32, u32)>,
}

/// A font file's collection and its first family name.
unsafe fn from_file(factory: &IDWriteFactory, path: &std::path::Path) -> Result<(IDWriteFontCollection, String)> {
    unsafe {
        let f5: IDWriteFactory5 = factory.cast()?;
        let wide = HSTRING::from(path.as_os_str());
        let file = f5.CreateFontFileReference(PCWSTR(wide.as_ptr()), None)?;
        let builder: IDWriteFontSetBuilder1 = f5.CreateFontSetBuilder()?.cast()?;
        builder.AddFontFile(&file)?;
        let set = builder.CreateFontSet()?;
        let collection: IDWriteFontCollection1 = f5.CreateFontCollectionFromFontSet(&set)?;
        let family = collection.GetFontFamily(0)?;
        let names = family.GetFamilyNames()?;
        let len = names.GetStringLength(0)? as usize;
        let mut buf = vec![0u16; len + 1];
        names.GetString(0, &mut buf)?;
        Ok((collection.cast()?, String::from_utf16_lossy(&buf[..len])))
    }
}
/// Whether Windows has the font family `name` installed.
unsafe fn installed(factory: &IDWriteFactory, name: &str) -> bool {
    unsafe {
        let mut collection = None;
        if factory.GetSystemFontCollection(&mut collection, false).is_err() {
            return false;
        }
        let Some(c) = collection else { return false };
        let wide = HSTRING::from(name);
        let mut index = 0u32;
        let mut exists = BOOL(0);
        c.FindFamilyName(PCWSTR(wide.as_ptr()), &mut index, &mut exists).is_ok() && exists.as_bool()
    }
}

impl Renderer {
    /// Use a pack's fonts and icons (None: Awl's own). Errors name what
    /// couldn't be used; what could is still applied.
    pub fn set_pack(&mut self, pack: Option<PackFonts>) -> std::result::Result<(), String> {
        let mut fonts = Fonts::default();
        let mut problems = Vec::new();
        if let Some(p) = pack {
            let pick = |file: &Option<PathBuf>, name: &Option<String>, what: &str, problems: &mut Vec<String>| {
                if let Some(path) = file {
                    match unsafe { from_file(&self.text_factory, path) } {
                        Ok((set, family)) => return Some((HSTRING::from(family), Some(set))),
                        Err(_) => problems.push(format!("the {what} font file couldn't be read")),
                    }
                }
                if let Some(name) = name {
                    if unsafe { installed(&self.text_factory, name) } {
                        return Some((HSTRING::from(name.as_str()), None));
                    }
                    problems.push(format!("{name} isn't installed"));
                }
                None
            };
            if let Some((family, set)) = pick(&p.ui_file, &p.ui, "text", &mut problems) {
                fonts.ui = family;
                fonts.ui_set = set;
            }
            if let Some((family, set)) = pick(&p.icon_file, &p.icons, "icon", &mut problems) {
                fonts.icons = family;
                fonts.icon_set = set;
            }
            for (code, pixels, w, h) in p.images {
                fonts.images.insert(code, (std::sync::Arc::new(pixels), w, h));
            }
        }
        self.fonts = fonts;
        self.app_search_text_cache.borrow_mut().clear();
        self.text_formats.borrow_mut().clear();
        self.invalidate_dock();
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems.join("; "))
        }
    }
    /// The text and icon font families and how many icon pictures (tests).
    pub fn font_names(&self) -> (String, String, usize) {
        (self.fonts.ui.to_string(), self.fonts.icons.to_string(), self.fonts.images.len())
    }
    /// Draw an icon picture fitted in `r` (pixels), centred or at the start.
    pub(super) unsafe fn icon_image(
        &self,
        image: &(std::sync::Arc<Vec<u8>>, u32, u32),
        r: [f32; 4],
        size: f32,
        center: bool,
    ) -> Result<()> {
        unsafe {
            let (pixels, w, h) = image;
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.,
                dpiY: 96.,
                ..Default::default()
            };
            let bitmap = self.d2d.CreateBitmap(
                D2D_SIZE_U { width: *w, height: *h },
                Some(pixels.as_ptr().cast()),
                w * 4,
                &props,
            )?;
            let side = (size * 1.15).min(r[2] - r[0]).min(r[3] - r[1]).max(1.);
            let k = side / (*w).max(*h) as f32;
            let (dw, dh) = (*w as f32 * k, *h as f32 * k);
            let x = if center { (r[0] + r[2] - dw) / 2. } else { r[0] };
            let y = (r[1] + r[3] - dh) / 2.;
            self.d2d.DrawBitmap(
                &bitmap,
                Some(&D2D_RECT_F { left: x, top: y, right: x + dw, bottom: y + dh }),
                1.,
                D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
                None,
                None,
            );
            Ok(())
        }
    }
}
