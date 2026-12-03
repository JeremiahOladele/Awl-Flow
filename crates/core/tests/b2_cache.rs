use awl_core::{
    BorderField, BorderSpec, ContourCache, FrameGeometry, Rect, WindowBite, WindowSpec,
};

#[test]
fn event_scoped_cached_contours_equal_fresh_extraction_across_lifecycles() {
    let outer = Rect {
        x: 0,
        y: 0,
        width: 320,
        height: 180,
    };
    let mut cache = ContourCache::default();
    for step in 0..36 {
        let spec = BorderSpec {
            thickness: 8.,
            inner_corner_radius: 12.,
            end_fillet: 6.,
            border_box_corner_radius: 8.,
            ..Default::default()
        };
        let windows = if step % 9 == 0 {
            Vec::new()
        } else {
            vec![
                WindowBite {
                    creation_id: 1,
                    piece_index: 0,
                    x0: (step * 9 - 60) as f64,
                    y0: -10.,
                    x1: (step * 9 + 40) as f64,
                    y1: 80.,
                },
                WindowBite {
                    creation_id: 2,
                    piece_index: 0,
                    x0: 210.,
                    y0: 80.,
                    x1: 350.,
                    y1: 195.,
                },
            ]
        };
        let field = BorderField::new(320., 180., spec)
            .unwrap()
            .with_windows(windows, WindowSpec::default())
            .unwrap();
        let field = if step % 7 == 0 {
            field
                .without_rects(vec![WindowBite {
                    creation_id: 3,
                    piece_index: 0,
                    x0: 0.,
                    y0: 0.,
                    x1: 160.,
                    y1: 180.,
                }])
                .unwrap()
        } else {
            field
        };
        let reused = FrameGeometry::from_field_cached(outer, 96, &field, &mut cache).unwrap();
        let fresh = FrameGeometry::from_field(outer, 96, &field).unwrap();
        assert_eq!(
            reused.polygons, fresh.polygons,
            "stale contour after state{step}"
        );
        let again = FrameGeometry::from_field_cached(outer, 96, &field, &mut cache).unwrap();
        assert_eq!(again.polygons, fresh.polygons);
        assert_eq!(
            cache.rebuilt_tiles, 0,
            "unchanged state must not extract contours"
        );
    }
}
