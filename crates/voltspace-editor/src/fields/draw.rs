use super::*;
fn color(u: f64) -> Color32 {
    let t = u.clamp(0., 1.).sqrt();
    let stops = [
        [10., 22., 40.],
        [22., 73., 117.],
        [17., 160., 170.],
        [145., 211., 143.],
        [255., 242., 146.],
    ];
    let i = ((4. * t) as usize).min(3);
    let [r, g, b] = std::array::from_fn(|j| {
        (stops[i][j] + (4. * t - i as f64) * (stops[i + 1][j] - stops[i][j])) as u8
    });
    Color32::from_rgb(r, g, b)
}
fn direction(v: V, xy: bool) -> Vec2 {
    vec2(v.x as f32, -(if xy { v.y } else { v.z }) as f32).normalized()
}
impl Lab {
    pub(super) fn draw(&mut self, ui: &mut Ui, drive: f64, en: bool) {
        let Some(Ok(s)) = &self.cache else { return };
        let k = self.key.kind;
        let n = self.key.n;
        let width = (ui.available_width() - 8.)
            .min(ui.available_height() - 34.)
            .max(230.);
        let (r, response) = ui.allocate_exact_size(Vec2::splat(width), Sense::click_and_drag());
        let p = ui.painter_at(r);
        let point = |[x, y]: [f64; 2]| r.center() + vec2(x as f32, -y as f32) * (width / 0.2);
        let label = |pos, anchor, t: String| {
            p.text(
                pos + vec2(1., 1.),
                anchor,
                &t,
                FontId::monospace(12.),
                Color32::BLACK,
            );
            p.text(pos, anchor, t, FontId::monospace(12.), Color32::WHITE);
        };
        p.rect_filled(r, 0, color(0.));
        let amplitude = if self.mode == 1 {
            self.drive.abs()
        } else {
            drive.abs()
        };
        let scale = s.reference * amplitude;
        let tag = if k.electric() { "|E|" } else { "|B|" };
        if self.iso {
            if response.dragged() {
                self.angle = (self.angle + response.drag_delta().y * 0.01).clamp(-1.5, 1.5);
            }
            let level = self.level * scale;
            if drive != 0. {
                surface(&p, r, s, level / drive.abs(), self.angle);
            }
            label(
                r.left_top() + vec2(8., 8.),
                Align2::LEFT_TOP,
                format!("{tag} = {}", quantity(level, k.unit())),
            );
        } else {
            if (response.clicked() || response.dragged())
                && let Some(at) = response.interact_pointer_pos()
            {
                let v = (at - r.center()) / width;
                self.probes[self.active] =
                    [v.x as f64, -v.y as f64].map(|x| (x * 0.2).clamp(-HALF, HALF));
            }
            let cell = width / n as f32;
            let at = |i: usize, j: usize| r.left_bottom() + vec2(i as f32, -(j as f32)) * cell;
            for j in 0..=n {
                for i in 0..=n {
                    if let Some(v) = s.node(i, j)
                        && self.map
                        && scale > 0.
                    {
                        p.rect_filled(
                            Rect::from_center_size(at(i, j), Vec2::splat(cell + 0.6)),
                            0,
                            color(v.norm() * drive.abs() / scale),
                        );
                    }
                }
            }
            for i in 1..4 {
                let c = Color32::from_white_alpha(if i == 2 { 76 } else { 28 });
                p.hline(r.x_range(), at(0, n * i / 4).y, Stroke::new(1., c));
                p.vline(at(n * i / 4, 0).x, r.y_range(), Stroke::new(1., c));
            }
            if self.lines && drive != 0. {
                let trace = |start: [f64; 2], sign: f64| {
                    let mut pos = start;
                    let mut path = vec![point(pos)];
                    let step = |pt: [f64; 2]| {
                        let f = s.interpolate(pt)?;
                        let v = direction(f, k.xy());
                        if v == Vec2::ZERO {
                            return None;
                        }
                        Some([v.x as f64 * sign * 0.0015, -v.y as f64 * sign * 0.0015])
                    };
                    for _ in 0..400 {
                        let Some([a, b]) = step(pos) else { break };
                        let Some([c, d]) = step([pos[0] + a / 2., pos[1] + b / 2.]) else {
                            break;
                        };
                        if a * c + b * d <= 0. {
                            break;
                        }
                        pos = [pos[0] + c, pos[1] + d];
                        path.push(point(pos));
                        if path.len() > 10 && point(pos).distance(point(start)) < width * 0.007 {
                            break;
                        }
                    }
                    if path.len() > 1 {
                        p.add(Shape::line(
                            path,
                            Stroke::new(1.25, Color32::from_white_alpha(150)),
                        ));
                    }
                };
                let seeds = n / 2;
                for i in 0..seeds {
                    let a = (i as f64 + 0.5) / seeds as f64;
                    let start = match k {
                        Charge | Phi => [0.018 * (TAU * a).cos(), 0.018 * (TAU * a).sin()],
                        Wire | Az => [a * 0.098, 0.],
                        _ => [(2. * a - 1.) * 0.098, 0.],
                    };
                    trace(start, 1.);
                    if !matches!(k, Wire | Az) {
                        trace(start, -1.);
                    }
                }
            }
            if self.vectors && drive != 0. {
                for j in (1..n).step_by(3) {
                    for i in (1..n).step_by(3) {
                        if let Some(v) = s.node(i, j) {
                            let a = direction(v, k.xy()) * drive.signum() as f32 * cell * 1.35;
                            if a.length() > 0. && v.norm() > s.reference * 1e-10 {
                                let q = at(i, j) - a * 0.5;
                                p.arrow(q, a, Stroke::new(3.1, Color32::from_black_alpha(200)));
                                p.arrow(q, a, Stroke::new(1.25, Color32::WHITE));
                            }
                        }
                    }
                }
            }
            let copper = Color32::from_rgb(255, 157, 72);
            if k == Plates {
                for z in [-0.5, 0.5] {
                    p.hline(
                        r.x_range(),
                        point([0., z * self.key.length]).y,
                        Stroke::new(3., copper),
                    );
                }
            } else if matches!(k, Loop | Coil) && self.key.offset.abs() <= self.key.radius {
                let turns = if k == Loop { 1 } else { self.key.turns };
                for i in 0..turns {
                    let z = ((i as f64 + 0.5) / turns as f64 - 0.5) * self.key.length;
                    for sign in [-1., 1.] {
                        let x = sign * (self.key.radius.powi(2) - self.key.offset.powi(2)).sqrt();
                        p.circle(point([x, z]), 4., copper, Stroke::new(1.5, Color32::BLACK));
                    }
                }
            } else if matches!(k, Charge | Wire) && self.key.offset == 0. {
                p.circle_filled(r.center(), 4., copper);
            }
            for (i, &pt) in self.probes.iter().enumerate() {
                let at = point(pt);
                p.circle(
                    at,
                    8.,
                    Color32::from_black_alpha(210),
                    Stroke::new(
                        1.5,
                        if self.active == i {
                            Color32::WHITE
                        } else {
                            Color32::GRAY
                        },
                    ),
                );
                label(
                    at,
                    Align2::CENTER_CENTER,
                    if i == 0 { "A".into() } else { "B".into() },
                );
            }
            label(
                r.left_top() + vec2(6., 6.),
                Align2::LEFT_TOP,
                if k.xy() { "+Y".into() } else { "+Z".into() },
            );
            label(
                r.right_bottom() - vec2(6., 6.),
                Align2::RIGHT_BOTTOM,
                "+X".into(),
            );
            if self.map {
                let bar = r.left_bottom() + vec2(8., -23.);
                p.rect_filled(
                    Rect::from_min_size(bar - vec2(4., 6.), vec2(256., 20.)),
                    1,
                    Color32::from_black_alpha(213),
                );
                for i in 0..96 {
                    p.rect_filled(
                        Rect::from_min_size(bar + vec2(i as f32, 0.), vec2(1.2, 8.)),
                        0,
                        color(i as f64 / 95.),
                    );
                }
                label(
                    bar + vec2(101., 4.),
                    Align2::LEFT_CENTER,
                    format!("{tag} 0 … {}  P95", quantity(scale, k.unit())),
                );
            }
        }
        let tip = match (self.iso, en) {
            (true, true) => "Axial symmetry · drag to tilt",
            (true, false) => "Осевая симметрия · тяните для наклона",
            (false, true) => "200 × 200 mm · click to probe · projected lines",
            _ => "200 × 200 мм · щелчок ставит зонд · линии в проекции",
        };
        ui.painter().text(
            r.left_bottom() + vec2(0., 6.),
            Align2::LEFT_TOP,
            tip,
            FontId::proportional(12.),
            ui.visuals().text_color(),
        );
    }
}
/// March a triangulated meridian and revolve its level curves about Z.
fn surface(p: &Painter, r: Rect, s: &Section, level: f64, angle: f32) {
    let n = s.key.n;
    let pos = |i: usize, j: usize| {
        vec2(
            (2. * i as f32 / n as f32 - 1.).max(0.),
            2. * j as f32 / n as f32 - 1.,
        )
    };
    let sample = |i: usize, j: usize| {
        if s.key.kind == Wire {
            s.node(i, n / 2)
        } else {
            s.node(i, j)
        }
    };
    let mut faces = Vec::new();
    let (sn, cs) = angle.sin_cos();
    let rotate = |q: Vec2, m: usize| {
        let (a, b) = (std::f32::consts::TAU * m as f32 / 32.).sin_cos();
        V3::new(q.x * a, q.x * b * sn - q.y * cs, q.x * b * cs + q.y * sn)
    };
    for j in 0..n {
        for i in n / 2..n {
            let (a, b, c, d) = ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1));
            for tri in [[a, b, c], [a, c, d]] {
                let mut hits = vec![];
                for m in 0..3 {
                    let (x, y) = tri[m];
                    let (u, v) = tri[(m + 1) % 3];
                    let (Some(f), Some(g)) = (sample(x, y), sample(u, v)) else {
                        continue;
                    };
                    let (lo, hi) = (f.norm(), g.norm());
                    if (lo < level) != (hi < level) {
                        hits.push(
                            pos(x, y) + (pos(u, v) - pos(x, y)) * ((level - lo) / (hi - lo)) as f32,
                        );
                    }
                }
                if let [a, b] = hits[..] {
                    for m in 0..32 {
                        let quad = [
                            rotate(a, m),
                            rotate(b, m),
                            rotate(b, m + 1),
                            rotate(a, m + 1),
                        ];
                        let normal = (quad[2] - quad[0])
                            .cross(quad[3] - quad[1])
                            .normalize_or_zero();
                        let light = normal.dot(V3::new(-0.4, -0.6, 0.69)).abs();
                        let depth = quad.iter().map(|v| v.z).sum::<f32>();
                        let points = quad.map(|v| r.center() + vec2(v.x, v.y) * r.width() * 0.345);
                        faces.push((depth, points, light));
                    }
                }
            }
        }
    }
    faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    // At the rotation axis two corners coincide. Indexed triangles avoid
    // miter joins and handle a collapsed triangle without changing its neighbours.
    let mut mesh = Mesh::default();
    for (_, q, l) in faces {
        let color = Color32::from_rgb(
            (20. + 50. * l) as u8,
            (80. + 145. * l) as u8,
            (112. + 120. * l) as u8,
        );
        let i = mesh.vertices.len() as u32;
        for pos in q {
            mesh.colored_vertex(pos, color);
        }
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i, i + 2, i + 3);
    }
    if !mesh.is_empty() {
        p.add(Shape::mesh(mesh));
    }
}
