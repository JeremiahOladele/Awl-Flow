//! Awl Runner drawing (AWL_RUNNER.md) inside the drawer's Notifications tab:
//! an original mascot, rocks and drifting shapes, all from the core view.
use super::system_drawer::Align;
use super::*;
use awl_core::runner::{Kind, Screen, View};

pub(super) struct RunnerInk<'a> {
    pub ink: &'a ID2D1SolidColorBrush,
    pub muted: &'a ID2D1SolidColorBrush,
    pub raised: &'a ID2D1SolidColorBrush,
    pub hover: &'a ID2D1SolidColorBrush,
    pub accent: &'a ID2D1SolidColorBrush,
}

fn rect(r: [f32; 4]) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r[0],
        top: r[1],
        right: r[2],
        bottom: r[3],
    }
}
fn rounded(r: [f32; 4], radius: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: rect(r),
        radiusX: radius,
        radiusY: radius,
    }
}
fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32) -> D2D1_ELLIPSE {
    D2D1_ELLIPSE {
        point: Vector2 { X: cx, Y: cy },
        radiusX: rx,
        radiusY: ry,
    }
}

impl Renderer {
    pub(super) fn solid(&self, r: f32, g: f32, b: f32, a: f32) -> Result<ID2D1SolidColorBrush> {
        unsafe {
            self.d2d
                .CreateSolidColorBrush(&D2D1_COLOR_F { r, g, b, a }, None)
        }
    }
    /// A filled closed polygon through `points` (pixels).
    unsafe fn polygon(&self, points: &[[f32; 2]], brush: &ID2D1SolidColorBrush) -> Result<()> {
        unsafe {
            let path = self.factory.CreatePathGeometry()?;
            let sink = path.Open()?;
            let p = |q: [f32; 2]| Vector2 { X: q[0], Y: q[1] };
            sink.BeginFigure(p(points[0]), D2D1_FIGURE_BEGIN_FILLED);
            for &q in &points[1..] {
                sink.AddLine(p(q));
            }
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close()?;
            self.d2d.FillGeometry(&path, brush, None);
            Ok(())
        }
    }
    /// The mascot: a rounded teal body with one big eye looking ahead, a
    /// sprout on top and two stubby feet (original Awl character).
    unsafe fn mascot(&self, v: &View, s: f32) -> Result<()> {
        let r = v.runner;
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        // AWL_150: a game extension's player picture or colour.
        let skin = v.skin.as_deref();
        if let Some(sp) = skin.and_then(|k| k.sprites[0].as_ref()) {
            return unsafe { self.sprite(sp, r) };
        }
        let [br, bg, bb] = skin
            .and_then(|k| k.player)
            .map_or([0.45, 0.78, 0.74], |c| [c[0], c[1], c[2]]);
        let body_c = self.solid(br, bg, bb, 1.)?;
        let shade = self.solid(br * 0.66, bg * 0.74, bb * 0.76, 1.)?;
        let white = self.solid(0.97, 0.98, 0.98, 1.)?;
        let pupil = self.solid(0.08, 0.10, 0.12, 1.)?;
        unsafe {
            // Feet (below the body's bottom third), alternating with the stride.
            let foot_h = (h * 0.18).max(3. * s);
            let body = [r[0], r[1], r[2], r[3] - foot_h * 0.6];
            if !v.airborne {
                let lift = |k: u8| if v.stride == k { foot_h * 0.45 } else { 0. };
                for (k, fx) in [(0u8, 0.22f32), (1, 0.6)] {
                    let x0 = r[0] + w * fx;
                    self.d2d.FillRoundedRectangle(
                        &rounded(
                            [x0, r[3] - foot_h - lift(k), x0 + w * 0.22, r[3] - lift(k)],
                            foot_h * 0.45,
                        ),
                        &shade,
                    );
                }
            } else {
                self.d2d.FillRoundedRectangle(
                    &rounded(
                        [
                            r[0] + w * 0.3,
                            body[3] - foot_h * 0.5,
                            r[0] + w * 0.7,
                            body[3] + foot_h * 0.3,
                        ],
                        foot_h * 0.4,
                    ),
                    &shade,
                );
            }
            let radius = (body[3] - body[1]).min(body[2] - body[0]) * 0.45;
            self.d2d
                .FillRoundedRectangle(&rounded(body, radius), &body_c);
            // Belly highlight.
            let bw = body[2] - body[0];
            let bh = body[3] - body[1];
            self.d2d.FillEllipse(
                &ellipse(
                    body[0] + bw * 0.42,
                    body[1] + bh * 0.68,
                    bw * 0.24,
                    bh * 0.16,
                ),
                &self.solid(0.62, 0.88, 0.84, 1.)?,
            );
            // Sprout on top (not while ducking); AWL_160: a Santa hat instead.
            if self.festive.is_some() && skin.is_none() {
                let half = if v.ducking { 0.2 } else { 0.38 };
                self.santa_hat(body[0] + bw * (0.5 - half), body[0] + bw * (0.5 + half), body[1] + 4. * s)?;
            } else if !v.ducking {
                let sx = body[0] + bw * 0.46;
                self.polygon(
                    &[
                        [sx, body[1] + 2. * s],
                        [sx + 3. * s, body[1] - 5. * s],
                        [sx + 10. * s, body[1] - 8. * s],
                        [sx + 6. * s, body[1] - 2. * s],
                    ],
                    &shade,
                )?;
            }
            // The eye, looking ahead (right).
            let er = (bh * 0.24).min(bw * 0.2);
            let (ex, ey) = (body[0] + bw * 0.68, body[1] + bh * 0.38);
            self.d2d.FillEllipse(&ellipse(ex, ey, er, er), &white);
            self.d2d
                .FillEllipse(&ellipse(ex + er * 0.35, ey, er * 0.5, er * 0.55), &pupil);
        }
        Ok(())
    }
    pub(super) unsafe fn draw_runner(&self, v: &View, ink: &RunnerInk<'_>) -> Result<()> {
        let s = v.scale;
        let f = v.field;
        unsafe {
            self.d2d
                .PushAxisAlignedClip(&rect(f), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            let result = (|| -> Result<()> {
                let faint = self.solid(0.92, 0.92, 0.94, 0.16)?;
                for c in &v.clouds {
                    let (w, h) = (c[2] - c[0], c[3] - c[1]);
                    self.d2d.FillRoundedRectangle(
                        &rounded([c[0], c[1] + h * 0.4, c[2], c[3]], h * 0.3),
                        &faint,
                    );
                    self.d2d.FillEllipse(
                        &ellipse(c[0] + w * 0.38, c[1] + h * 0.45, w * 0.22, h * 0.45),
                        &faint,
                    );
                    self.d2d.FillEllipse(
                        &ellipse(c[0] + w * 0.62, c[1] + h * 0.55, w * 0.18, h * 0.35),
                        &faint,
                    );
                }
                // Ground line and pebbles.
                let ground = self.solid(0.92, 0.92, 0.94, 0.35)?;
                self.d2d.FillRectangle(
                    &rect([f[0] + 6. * s, v.ground, f[2] - 6. * s, v.ground + 1.5 * s]),
                    &ground,
                );
                for (k, &x) in v.pebbles.iter().enumerate() {
                    let y = v.ground + (4. + 3. * (k % 3) as f32) * s;
                    self.d2d.FillRectangle(
                        &rect([x, y, x + (2. + (k % 2) as f32 * 3.) * s, y + 1.5 * s]),
                        &ground,
                    );
                }
                // AWL_150: a game extension's hazard picture or colour.
                let skin = v.skin.as_deref();
                let hz = skin.and_then(|k| k.hazard);
                let rock = match hz {
                    Some(c) => self.solid(c[0], c[1], c[2], 1.)?,
                    None => self.solid(0.56, 0.60, 0.66, 1.)?,
                };
                let rock_lit = match hz {
                    Some(c) => self.solid((c[0] + 0.15).min(1.), (c[1] + 0.15).min(1.), (c[2] + 0.15).min(1.), 1.)?,
                    None => self.solid(0.70, 0.74, 0.79, 1.)?,
                };
                let drift = match skin.and_then(|k| k.item).or(hz) {
                    Some(c) => self.solid(c[0], c[1], c[2], 1.)?,
                    None => self.solid(0.86, 0.62, 0.42, 1.)?,
                };
                let hazard_sprite = skin.and_then(|k| k.sprites[2].as_ref());
                for &(kind, o) in &v.obstacles {
                    let (w, h) = (o[2] - o[0], o[3] - o[1]);
                    if let Some(sp) = hazard_sprite {
                        self.sprite(sp, o)?;
                        continue;
                    }
                    // AWL_160: presents and baubles in season.
                    if self.festive.is_some() && skin.is_none() {
                        match kind {
                            Kind::Rock => self.present(o)?,
                            Kind::Drifter(_) => self.bauble(o)?,
                        }
                        continue;
                    }
                    match kind {
                        Kind::Rock => {
                            self.polygon(
                                &[
                                    [o[0], o[3]],
                                    [o[0] + w * 0.08, o[1] + h * 0.35],
                                    [o[0] + w * 0.4, o[1]],
                                    [o[0] + w * 0.78, o[1] + h * 0.12],
                                    [o[2], o[1] + h * 0.55],
                                    [o[2], o[3]],
                                ],
                                &rock,
                            )?;
                            self.polygon(
                                &[
                                    [o[0] + w * 0.12, o[1] + h * 0.38],
                                    [o[0] + w * 0.4, o[1] + h * 0.06],
                                    [o[0] + w * 0.52, o[1] + h * 0.3],
                                    [o[0] + w * 0.26, o[1] + h * 0.55],
                                ],
                                &rock_lit,
                            )?;
                        }
                        Kind::Drifter(_) => {
                            // A spinning-top diamond with a small glow.
                            let (cx, cy) = ((o[0] + o[2]) / 2., (o[1] + o[3]) / 2.);
                            self.polygon(
                                &[[cx, o[1]], [o[2], cy], [cx, o[3]], [o[0], cy]],
                                &drift,
                            )?;
                            self.d2d.FillEllipse(
                                &ellipse(cx - w * 0.1, cy - h * 0.12, w * 0.1, h * 0.1),
                                &self.solid(1., 0.9, 0.78, 0.9)?,
                            );
                        }
                    }
                }
                self.mascot(v, s)?;
                Ok(())
            })();
            self.d2d.PopAxisAlignedClip();
            result?;
            // Texts and controls over the field.
            let (title, detail) = match v.screen {
                Screen::Idle if self.festive.is_some_and(|f| f.christmas) => {
                    ("Merry Christmas!".to_owned(), "All up to date · Pick a game".to_owned())
                }
                Screen::Idle => ("All up to date!".to_owned(), "Pick a game".to_owned()),
                Screen::Ready => (
                    v.skin.as_ref().map_or_else(|| "AWL RUNNER".to_owned(), |k| k.title.clone()),
                    "Space to start · Down to duck".to_owned(),
                ),
                Screen::Running => (String::new(), String::new()),
                Screen::Over => (
                    "GAME OVER".to_owned(),
                    format!("Best {} · Space to play again", v.best),
                ),
            };
            if !title.is_empty() {
                self.drawer_text(
                    &title,
                    v.title,
                    15. * s,
                    true,
                    Align::Center,
                    ink.ink,
                    false,
                )?;
                self.drawer_text(
                    &detail,
                    v.detail,
                    11.5 * s,
                    false,
                    Align::Center,
                    ink.muted,
                    false,
                )?;
            }
            // AWL_146: the idle scene's game buttons.
            if v.screen == Screen::Idle {
                for (k, b) in v.picks.iter().enumerate() {
                    let on = v.pick_hover == Some(k as u8);
                    let radius = (b[3] - b[1]) / 2.;
                    self.d2d.FillRoundedRectangle(&rounded(*b, radius), if on { ink.hover } else { ink.raised });
                    if on {
                        self.d2d.FillRoundedRectangle(&rounded(*b, radius), ink.raised);
                    }
                    self.drawer_text(
                        v.pick_labels.get(k).map_or("", String::as_str),
                        *b,
                        12.5 * s,
                        true,
                        Align::Center,
                        if on { ink.accent } else { ink.ink },
                        false,
                    )?;
                }
            }
            if v.screen != Screen::Idle {
                let c = v.close;
                let fill = if v.close_hover { ink.hover } else { ink.raised };
                self.d2d.FillRoundedRectangle(&rounded(c, 9. * s), fill);
                if v.close_hover {
                    self.d2d
                        .FillRoundedRectangle(&rounded(c, 9. * s), ink.raised);
                }
                let x = String::from_utf16_lossy(&[0xE711]);
                self.drawer_text(&x, c, 12. * s, false, Align::Center, ink.ink, true)?;
                self.drawer_text(
                    &v.score,
                    [
                        f[2] - 96. * s,
                        f[1] + 14. * s,
                        f[2] - 12. * s,
                        f[1] + 34. * s,
                    ],
                    12. * s,
                    true,
                    Align::Trailing,
                    ink.ink,
                    false,
                )?;
                // AWL_150: the saved best beside the score.
                self.drawer_text(
                    &format!("BEST {:05}", v.best),
                    [f[2] - 220. * s, f[1] + 14. * s, f[2] - 70. * s, f[1] + 34. * s],
                    12. * s,
                    false,
                    Align::Trailing,
                    ink.muted,
                    false,
                )?;
            }
            let _ = ink.accent;
        }
        Ok(())
    }
    /// AWL_146: Awl Snake: a faint dot grid on the drawer's background, an
    /// amber gem, and a teal segmented snake whose head has the Runner
    /// mascot's eye, looking where it goes.
    pub(super) unsafe fn draw_snake(&self, v: &awl_core::snake::View, ink: &RunnerInk<'_>) -> Result<()> {
        use awl_core::snake::{Dir, Screen as S};
        let s = v.scale;
        let b = v.board;
        let c = v.cell;
        unsafe {
            // The board: a soft panel and dots at every other cell corner.
            let panel = self.solid(0.92, 0.92, 0.94, 0.05)?;
            self.d2d.FillRoundedRectangle(&rounded([b[0] - 4. * s, b[1] - 4. * s, b[2] + 4. * s, b[3] + 4. * s], 10. * s), &panel);
            let dots = self.solid(0.92, 0.92, 0.94, 0.14)?;
            let (cols, rows) = (((b[2] - b[0]) / c).round() as i32, ((b[3] - b[1]) / c).round() as i32);
            let d = (1.2 * s).max(1.);
            for y in (2..rows).step_by(2) {
                for x in (2..cols).step_by(2) {
                    let (px, py) = (b[0] + x as f32 * c, b[1] + y as f32 * c);
                    self.d2d.FillRectangle(&rect([px - d / 2., py - d / 2., px + d / 2., py + d / 2.]), &dots);
                }
            }
            // The gem: an amber diamond with a glint.
            let f = v.food;
            let (fx, fy) = ((f[0] + f[2]) / 2., (f[1] + f[3]) / 2.);
            let r = c * 0.44;
            // AWL_150: a game extension's item picture or colour.
            let skin = v.skin.as_deref();
            if let Some(sp) = skin.and_then(|k| k.sprites[1].as_ref()) {
                self.sprite(sp, f)?;
            } else {
                let [ir, ig, ib] = skin.and_then(|k| k.item).map_or([0.86, 0.62, 0.42], |c| [c[0], c[1], c[2]]);
                self.polygon(&[[fx, fy - r], [fx + r, fy], [fx, fy + r], [fx - r, fy]], &self.solid(ir, ig, ib, 1.)?)?;
                self.d2d.FillEllipse(&ellipse(fx - r * 0.25, fy - r * 0.3, r * 0.2, r * 0.2), &self.solid(1., 0.9, 0.78, 0.9)?);
            }
            let player = skin.and_then(|k| k.player);
            // The snake, tail first so the head sits on top; segments get a
            // little lighter toward the head.
            let n = v.segments.len().max(1) as f32;
            for (k, seg) in v.segments.iter().enumerate().rev() {
                let t = 1. - k as f32 / n;
                let fill = match player {
                    Some(p) => self.solid(p[0] * (0.7 + 0.3 * t), p[1] * (0.7 + 0.3 * t), p[2] * (0.7 + 0.3 * t), 1.)?,
                    None => self.solid(0.30 + 0.15 * t, 0.58 + 0.20 * t, 0.56 + 0.18 * t, 1.)?,
                };
                let inset = if k == 0 { 0.25 * s } else { 1. * s };
                let cell = [seg[0] + inset, seg[1] + inset, seg[2] - inset, seg[3] - inset];
                self.d2d.FillRoundedRectangle(&rounded(cell, c * 0.36), &fill);
                // Bridge to the next segment so the body reads as one.
                if let Some(next) = v.segments.get(k + 1) {
                    let (ax, ay) = ((seg[0] + seg[2]) / 2., (seg[1] + seg[3]) / 2.);
                    let (bx, by) = ((next[0] + next[2]) / 2., (next[1] + next[3]) / 2.);
                    let w = c - 2. * s;
                    self.d2d.FillRectangle(
                        &rect([ax.min(bx) - w / 2., ay.min(by) - w / 2., ax.max(bx) + w / 2., ay.max(by) + w / 2.]),
                        &fill,
                    );
                }
            }
            let head_sprite = skin.and_then(|k| k.sprites[0].as_ref());
            if let (Some(sp), Some(h)) = (head_sprite, v.segments.first()) {
                self.sprite(sp, *h)?;
            } else if let Some(h) = v.segments.first() {
                let (hx, hy) = ((h[0] + h[2]) / 2., (h[1] + h[3]) / 2.);
                let (dx, dy) = match v.dir {
                    Dir::Up => (0., -1.),
                    Dir::Down => (0., 1.),
                    Dir::Left => (-1., 0.),
                    Dir::Right => (1., 0.),
                };
                let er = c * 0.2;
                let (ex, ey) = (hx + dx * c * 0.14, hy + dy * c * 0.14);
                self.d2d.FillEllipse(&ellipse(ex, ey, er, er), &self.solid(0.97, 0.98, 0.98, 1.)?);
                self.d2d.FillEllipse(
                    &ellipse(ex + dx * er * 0.4, ey + dy * er * 0.4, er * 0.5, er * 0.5),
                    &self.solid(0.08, 0.10, 0.12, 1.)?,
                );
            }
            // Texts, the close button and the score.
            let (title, detail) = match v.screen {
                S::Ready => (
                    v.skin.as_ref().map_or_else(|| "AWL SNAKE".to_owned(), |k| k.title.clone()),
                    "Arrows to steer · Space to start".to_owned(),
                ),
                S::Over if v.won => ("BOARD CLEARED!".to_owned(), format!("Best {} · Space to play again", v.best)),
                S::Over => ("GAME OVER".to_owned(), format!("Best {} · Space to play again", v.best)),
                _ => (String::new(), String::new()),
            };
            if !title.is_empty() {
                let back = self.solid(0.08, 0.09, 0.11, 0.72)?;
                self.d2d.FillRoundedRectangle(
                    &rounded([b[0] + 12. * s, v.title[1] - 8. * s, b[2] - 12. * s, v.detail[3] + 8. * s], 12. * s),
                    &back,
                );
                self.drawer_text(&title, v.title, 15. * s, true, Align::Center, ink.ink, false)?;
                self.drawer_text(&detail, v.detail, 11.5 * s, false, Align::Center, ink.muted, false)?;
            }
            let x = v.close;
            self.d2d.FillRoundedRectangle(&rounded(x, 9. * s), if v.close_hover { ink.hover } else { ink.raised });
            if v.close_hover {
                self.d2d.FillRoundedRectangle(&rounded(x, 9. * s), ink.raised);
            }
            let glyph = String::from_utf16_lossy(&[0xE711]);
            self.drawer_text(&glyph, x, 12. * s, false, Align::Center, ink.ink, true)?;
            let fl = v.field;
            self.drawer_text(
                &v.score,
                [fl[2] - 96. * s, fl[1] + 14. * s, fl[2] - 12. * s, fl[1] + 34. * s],
                12. * s,
                true,
                Align::Trailing,
                ink.ink,
                false,
            )?;
            // AWL_150: the saved best beside the score.
            self.drawer_text(
                &format!("BEST {:03}", v.best),
                [fl[2] - 200. * s, fl[1] + 14. * s, fl[2] - 52. * s, fl[1] + 34. * s],
                12. * s,
                false,
                Align::Trailing,
                ink.muted,
                false,
            )?;
        }
        Ok(())
    }
    /// AWL_155: a game-maker game: its world, objects (pictures, shapes and
    /// texts), the score line, the close button and the Ready/Over cards.
    pub(super) unsafe fn draw_custom(&self, v: &awl_core::game_maker::View, ink: &RunnerInk<'_>) -> Result<()> {
        use awl_core::game_maker::Screen as S;
        let s = v.scale;
        let w = v.world;
        unsafe {
            let bg = v.background;
            self.d2d.FillRoundedRectangle(&rounded(w, 8. * s), &self.solid(bg[0], bg[1], bg[2], 1.)?);
            self.d2d.PushAxisAlignedClip(&rect(w), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            for item in &v.items {
                let r = item.rect;
                if let Some(text) = &item.text {
                    let c = item.color;
                    let size = item.size.clamp(6. * s, 48. * s);
                    self.drawer_text(text, r, size, true, Align::Center, &self.solid(c[0], c[1], c[2], 1.)?, false)?;
                    continue;
                }
                let sprite = item.image.and_then(|k| v.images.as_ref()?.get(k)?.as_ref());
                if let Some(sp) = sprite {
                    self.sprite(sp, r)?;
                    continue;
                }
                let c = item.color;
                let fill = self.solid(c[0], c[1], c[2], c[3])?;
                if item.round {
                    let (cx, cy) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.);
                    self.d2d.FillEllipse(&ellipse(cx, cy, (r[2] - r[0]) / 2., (r[3] - r[1]) / 2.), &fill);
                } else {
                    let radius = ((r[2] - r[0]).min(r[3] - r[1]) * 0.18).min(4. * s);
                    self.d2d.FillRoundedRectangle(&rounded(r, radius), &fill);
                }
            }
            self.d2d.PopAxisAlignedClip();
            let (title, detail) = match v.screen {
                S::Ready => (v.title.clone(), v.hint.clone()),
                S::Over if v.won => ("YOU WIN!".to_owned(), format!("Best {} · Space to play again", v.best)),
                S::Over => ("GAME OVER".to_owned(), format!("Best {} · Space to play again", v.best)),
                _ => (String::new(), String::new()),
            };
            if !title.is_empty() {
                let back = self.solid(0.08, 0.09, 0.11, 0.78)?;
                self.d2d.FillRoundedRectangle(
                    &rounded([w[0] + 12. * s, v.title_rect[1] - 8. * s, w[2] - 12. * s, v.detail_rect[3] + 8. * s], 12. * s),
                    &back,
                );
                self.drawer_text(&title, v.title_rect, 15. * s, true, Align::Center, ink.ink, false)?;
                self.drawer_text(&detail, v.detail_rect, 11.5 * s, false, Align::Center, ink.muted, false)?;
            }
            let x = v.close;
            self.d2d.FillRoundedRectangle(&rounded(x, 9. * s), if v.close_hover { ink.hover } else { ink.raised });
            let glyph = String::from_utf16_lossy(&[0xE711]);
            self.drawer_text(&glyph, x, 12. * s, false, Align::Center, ink.ink, true)?;
            let fl = v.field;
            self.drawer_text(&v.score, [fl[2] - 96. * s, fl[1] + 14. * s, fl[2] - 12. * s, fl[1] + 34. * s], 12. * s, true, Align::Trailing, ink.ink, false)?;
            self.drawer_text(&format!("BEST {:03}", v.best), [fl[2] - 200. * s, fl[1] + 14. * s, fl[2] - 52. * s, fl[1] + 34. * s], 12. * s, false, Align::Trailing, ink.muted, false)?;
            let _ = ink.accent;
        }
        Ok(())
    }
}
