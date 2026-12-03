use crate::{Overlay, Region};
use awl_core::Rect;
use windows::{Win32::Graphics::Gdi::*, core::Result};

#[derive(Default)]
pub struct MotionRegion {
    envelopes: Vec<Rect>,
    excluded: Vec<Rect>,
    valid: bool,
}

impl MotionRegion {
    pub fn clear(&mut self) {
        self.valid = false;
        self.envelopes.clear();
    }

    pub fn ensure(
        &mut self,
        overlay: &Overlay,
        attached: &Region,
        blobs: &[Rect],
        excluded: &[Rect],
    ) -> Result<Option<(u128, u128)>> {
        let scale = f64::from(overlay.dpi) / 96.;
        let margin = (16. * scale).ceil() as i32;
        let covered = self.valid
            && self.excluded == excluded
            && self.envelopes.len() == blobs.len()
            && self.envelopes.iter().zip(blobs).all(|(outer, inner)| {
                inner.x >= outer.x + margin
                    && inner.y >= outer.y + margin
                    && inner.right() <= outer.right() - margin
                    && inner.bottom() <= outer.bottom() - margin
            });
        if covered {
            return Ok(None);
        }
        let started = std::time::Instant::now();
        let mut region = Region::new(unsafe { CreateRectRgn(0, 0, 0, 0) })?;
        if unsafe { CombineRgn(Some(region.0), Some(attached.0), Some(attached.0), RGN_COPY) }
            == RGN_ERROR
        {
            return Err(windows::core::Error::from_thread());
        }
        let pad = (128. * scale).ceil() as i32;
        let next: Vec<_> = blobs
            .iter()
            .map(|r| Rect {
                x: r.x - pad,
                y: r.y - pad,
                width: r.width + 2 * pad,
                height: r.height + 2 * pad,
            })
            .collect();
        let bounds = overlay.frame_bounds();
        for r in self.envelopes.iter().chain(&next) {
            let left = r.x.max(0);
            let top = r.y.max(0);
            let right = r.right().min(bounds.width);
            let bottom = r.bottom().min(bounds.height);
            if left < right && top < bottom {
                let rectangle = Region::new(unsafe { CreateRectRgn(left, top, right, bottom) })?;
                region.union_with(&rectangle)?;
            }
        }
        region.subtract_rects(excluded)?;
        let build = started.elapsed().as_micros();
        let install = overlay.install_prepared_region(region)?;
        self.envelopes = next;
        self.excluded = excluded.to_vec();
        self.valid = true;
        Ok(Some((build, install)))
    }
}

pub fn wake(hwnd: windows::Win32::Foundation::HWND) -> Result<()> {
    unsafe {
        windows::Win32::UI::WindowsAndMessaging::PostMessageW(
            Some(hwnd),
            crate::pointer::WAKE,
            windows::Win32::Foundation::WPARAM(0),
            windows::Win32::Foundation::LPARAM(0),
        )
    }
}
