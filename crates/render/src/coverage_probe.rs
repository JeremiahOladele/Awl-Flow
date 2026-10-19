//! Offscreen experiment only. Not used by attach, redraw, or export_frame.
//! Clips an encoded polygon to each unit pixel and transfers its area through A8.
use super::*;

fn clipped_area(polygon: &[(f64, f64)], x: f64, y: f64) -> f64 {
    let mut points: Vec<_> = polygon.iter().map(|&(a, b)| (a - x, b - y)).collect();
    for (axis, bound, keep_greater) in
        [(0, 0., true), (0, 1., false), (1, 0., true), (1, 1., false)]
    {
        let previous = std::mem::take(&mut points);
        if previous.is_empty() {
            return 0.;
        }
        let coordinate = |p: (f64, f64)| if axis == 0 { p.0 } else { p.1 };
        let inside = |p| {
            if keep_greater {
                coordinate(p) >= bound
            } else {
                coordinate(p) <= bound
            }
        };
        let mut a = *previous.last().unwrap();
        for b in previous {
            if inside(a) != inside(b) {
                let t = (bound - coordinate(a)) / (coordinate(b) - coordinate(a));
                let mut hit = (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
                if axis == 0 {
                    hit.0 = bound;
                } else {
                    hit.1 = bound;
                }
                points.push(hit);
            }
            if inside(b) {
                points.push(b);
            }
            a = b;
        }
    }
    if points.is_empty() {
        return 0.;
    }
    let mut previous = *points.last().unwrap();
    let mut twice = 0.;
    for current in points {
        twice += previous.0 * current.1 - current.0 * previous.1;
        previous = current;
    }
    twice.abs() * 0.5
}

// Even-odd scan conversion for non-crossing contour rings. Split at vertices,
// sort crossings within each slab, integrate each linear occupied interval.
// No sample grid or raster-result-dependent correction is involved.
fn scanline_areas(rings: &[Vec<(f64, f64)>], width: usize, height: usize) -> Vec<f64> {
    let mut output = vec![0.; width * height];
    let edges: Vec<_> = rings
        .iter()
        .flat_map(|ring| {
            ring.iter()
                .copied()
                .zip(ring.iter().copied().cycle().skip(1))
                .take(ring.len())
        })
        .filter(|(a, b)| a.1 != b.1)
        .collect();
    let at = |a: (f64, f64), b: (f64, f64), y: f64| a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1);
    fn integral(a: f64, b: f64) -> f64 {
        if a <= 0. && b <= 0. {
            return 0.;
        }
        if a >= 1. && b >= 1. {
            return 1.;
        }
        if a == b {
            return a.clamp(0., 1.);
        }
        let mut cuts = vec![0., 1.];
        for z in [0., 1.] {
            let t = (z - a) / (b - a);
            if t > 0. && t < 1. {
                cuts.push(t);
            }
        }
        cuts.sort_by(f64::total_cmp);
        cuts.windows(2)
            .map(|t| {
                let left = (a + (b - a) * t[0]).clamp(0., 1.);
                let right = (a + (b - a) * t[1]).clamp(0., 1.);
                (t[1] - t[0]) * (left + right) / 2.
            })
            .sum()
    }
    for row in 0..height {
        let lo = row as f64;
        let hi = lo + 1.;
        let row_edges: Vec<_> = edges
            .iter()
            .copied()
            .filter(|(a, b)| a.1.min(b.1) < hi && a.1.max(b.1) > lo)
            .collect();
        let mut cuts = vec![lo, hi];
        for (a, b) in &row_edges {
            for y in [a.1, b.1] {
                if y > lo && y < hi {
                    cuts.push(y);
                }
            }
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        for ys in cuts.windows(2) {
            let mid = (ys[0] + ys[1]) / 2.;
            let mut active: Vec<_> = row_edges
                .iter()
                .copied()
                .filter(|(a, b)| mid > a.1.min(b.1) && mid < a.1.max(b.1))
                .collect();
            active.sort_by(|(a, b), (c, d)| at(*a, *b, mid).total_cmp(&at(*c, *d, mid)));
            assert_eq!(active.len() % 2, 0, "closed even-odd rings");
            for pair in active.chunks_exact(2) {
                let (a, b) = pair[0];
                let (c, d) = pair[1];
                let left = [at(a, b, ys[0]), at(a, b, ys[1])];
                let right = [at(c, d, ys[0]), at(c, d, ys[1])];
                let first = left[0].min(left[1]).floor().max(0.) as usize;
                let last = right[0].max(right[1]).ceil().min(width as f64).max(0.) as usize;
                for x in first..last {
                    let x = x as f64;
                    output[row * width + x as usize] += (ys[1] - ys[0])
                        * (integral(right[0] - x, right[1] - x)
                            - integral(left[0] - x, left[1] - x));
                }
            }
        }
    }
    output
}

#[test]
fn analytic_scanline_matches_clipping_for_holes_and_tile_joins() {
    let outer = vec![(0.5, 0.), (32.5, 0.), (32.5, 33.), (0.5, 33.)];
    let hole = vec![(5.25, 4.125), (28.5, 7.5), (15.75, 29.875)];
    let rings = vec![outer.clone(), hole.clone()];
    let areas = scanline_areas(&rings, 33, 33);
    for y in 0..33 {
        for x in 0..33 {
            let expected =
                clipped_area(&outer, x as f64, y as f64) - clipped_area(&hole, x as f64, y as f64);
            assert!(
                (areas[y * 33 + x] - expected).abs() < 1e-12,
                "hole ({x},{y})"
            );
        }
    }
    let tiles = vec![
        vec![(0.5, 0.), (16., 0.), (16., 33.), (0.5, 33.)],
        vec![(16., 0.), (32.5, 0.), (32.5, 33.), (16., 33.)],
    ];
    let areas = scanline_areas(&tiles, 33, 33);
    for y in 0..33 {
        for x in 0..33 {
            assert_eq!(
                areas[y * 33 + x],
                clipped_area(&outer, x as f64, y as f64),
                "tile join ({x},{y})"
            );
        }
    }
    let triangle = vec![(0., 0.), (33., 33.), (0., 33.)];
    let areas = scanline_areas(&[triangle], 33, 33);
    for i in 0..33 {
        assert_eq!(areas[i * 33 + i], 0.5);
    }
}

#[test]
#[ignore = "explicit CPU-only contour/area benchmark; no HWND or desktop capture"]
fn analytic_real_bite_contour_benchmark() {
    use awl_core::{BorderField, BorderSpec, WindowBite, WindowSpec};
    let field = BorderField::new(960., 540., BorderSpec::default())
        .unwrap()
        .with_windows(
            vec![WindowBite {
                creation_id: 1,
                x0: 300.,
                y0: -20.,
                x1: 660.,
                y1: 90.,
            }],
            WindowSpec::default(),
        )
        .unwrap();
    let frame = FrameGeometry::from_field(
        Rect {
            x: 0,
            y: 0,
            width: 960,
            height: 540,
        },
        96,
        &field,
    )
    .unwrap();
    let rings: Vec<Vec<(f64, f64)>> = frame
        .polygons
        .iter()
        .map(|ring| ring.iter().map(|p| (p.x, p.y)).collect())
        .collect();
    let start = std::time::Instant::now();
    let areas = scanline_areas(&rings, 960, 540);
    let elapsed = start.elapsed();
    assert!(
        areas
            .iter()
            .all(|a| a.is_finite() && *a >= -1e-12 && *a <= 1. + 1e-12)
    );
    let positive = areas.iter().filter(|a| **a > 0.).count();
    assert!(positive > 0 && positive < 960 * 540);
    println!(
        "real top-bite96: {} rings, {} vertices, {} positive pixels, {:?} analytic conversion; prototype allocates full CPU area array (not GPU); live path unchanged",
        rings.len(),
        frame.vertex_count,
        positive,
        elapsed
    );
}

#[test]
fn analytic_primitive_areas() {
    let triangle = [(0., 0.), (33., 33.), (0., 33.)];
    for i in 0..33 {
        assert_eq!(clipped_area(&triangle, i as f64, i as f64), 0.5);
    }
    let rectangle = [(0.5, 0.), (32.5, 0.), (32.5, 33.), (0.5, 33.)];
    for y in 0..33 {
        assert_eq!(clipped_area(&rectangle, 0., y as f64), 0.5);
        assert_eq!(clipped_area(&rectangle, 32., y as f64), 0.5);
        assert_eq!(clipped_area(&rectangle, 16., y as f64), 1.);
    }
    // A real, sub-grid strip must keep positive area even when its byte is zero.
    let strip = [(0.0001, 0.), (0.0002, 0.), (0.0002, 1.), (0.0001, 1.)];
    assert_eq!(clipped_area(&strip, 0., 0.), 0.0001);
}

#[test]
#[ignore = "requires D3D11 hardware; offscreen A8 experiment, no HWND or desktop capture"]
fn analytic_a8_half_coverage_readback() {
    use windows::Win32::System::Com::*;
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap() };
    let renderer = Renderer::new().unwrap();
    for (name, polygon) in [
        ("diagonal", vec![(0., 0.), (33., 33.), (0., 33.)]),
        (
            "half-rectangle",
            vec![(0.5, 0.), (32.5, 0.), (32.5, 33.), (0.5, 33.)],
        ),
    ] {
        let mask: Vec<u8> = scanline_areas(&[polygon], 33, 33)
            .into_iter()
            .map(|area| (255. * area).round() as u8)
            .collect();
        unsafe {
            let size = D2D_SIZE_U {
                width: 33,
                height: 33,
            };
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.,
                dpiY: 96.,
                ..Default::default()
            };
            let opacity = renderer
                .d2d
                .CreateBitmap(size, Some(mask.as_ptr().cast()), 33, &props)
                .unwrap();
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
                ..props
            };
            let target = renderer.d2d.CreateBitmap(size, None, 0, &props).unwrap();
            let brush = renderer
                .d2d
                .CreateSolidColorBrush(
                    &D2D1_COLOR_F {
                        r: 0.1,
                        g: 0.2,
                        b: 0.3,
                        a: 1.,
                    },
                    None,
                )
                .unwrap();
            renderer.d2d.SetTarget(&target);
            renderer.d2d.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
            renderer.d2d.BeginDraw();
            renderer.d2d.Clear(Some(&D2D1_COLOR_F {
                r: 0.,
                g: 0.,
                b: 0.,
                a: 0.,
            }));
            renderer.d2d.FillOpacityMask(&opacity, &brush, None, None);
            renderer.d2d.EndDraw(None, None).unwrap();
            renderer.d2d.SetTarget(None);
            let read_props = D2D1_BITMAP_PROPERTIES1 {
                bitmapOptions: D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                ..props
            };
            let read = renderer
                .d2d
                .CreateBitmap(size, None, 0, &read_props)
                .unwrap();
            read.CopyFromBitmap(None, &target, None).unwrap();
            let mapped = read.Map(D2D1_MAP_OPTIONS_READ).unwrap();
            for y in 0..33usize {
                let row =
                    std::slice::from_raw_parts(mapped.bits.add(y * mapped.pitch as usize), 33 * 4);
                for x in 0..33usize {
                    assert_eq!(
                        row[x * 4 + 3],
                        mask[y * 33 + x],
                        "{name} transfer ({x},{y})"
                    );
                }
            }
            read.Unmap().unwrap();
            println!(
                "{name}: all 1089 D2D alpha bytes exactly match analytic A8 mask, including half128"
            );
        }
    }
    drop(renderer);
    unsafe { CoUninitialize() };
}
