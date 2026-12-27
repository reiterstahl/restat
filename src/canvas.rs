//! Lienzo en unidades lógicas: formas con tiny-skia y texto con la letra propia.
use ab_glyph::{Font, FontRef, Glyph, PxScale, ScaleFont};
use tiny_skia::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub f32);

pub const fn hex(v: u32) -> Rgba {
    Rgba((v >> 16) as u8, (v >> 8) as u8, v as u8, 1.0)
}

impl Rgba {
    pub fn alpha(self, a: f32) -> Rgba {
        Rgba(self.0, self.1, self.2, self.3 * a)
    }
    /// Mezcla con otro color: 0 lo deja igual, 1 da el otro.
    pub fn mix(self, to: Rgba, k: f32) -> Rgba {
        let f = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * k).round() as u8;
        Rgba(f(self.0, to.0), f(self.1, to.1), f(self.2, to.2), self.3)
    }
    fn color(self) -> Color {
        Color::from_rgba8(self.0, self.1, self.2, (self.3.clamp(0.0, 1.0) * 255.0).round() as u8)
    }
}

#[derive(Clone, Copy)]
pub enum Ink {
    Flat(Rgba),
    /// Degradado diagonal del logo, de abajo a la izquierda hacia arriba a la derecha.
    Logo([Rgba; 3]),
}

impl From<Rgba> for Ink {
    fn from(c: Rgba) -> Ink {
        Ink::Flat(c)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy)]
pub enum Weight {
    Regular,
    Medium,
    Semi,
    Bold,
}

pub struct Fonts([FontRef<'static>; 4]);

impl Fonts {
    pub fn load() -> Fonts {
        let f = |b: &'static [u8]| FontRef::try_from_slice(b).expect("letra incluida en el programa");
        Fonts([
            f(include_bytes!("../assets/letra/restat-400.ttf")),
            f(include_bytes!("../assets/letra/restat-500.ttf")),
            f(include_bytes!("../assets/letra/restat-600.ttf")),
            f(include_bytes!("../assets/letra/restat-650.ttf")),
        ])
    }

    fn get(&self, w: Weight, em: f32) -> (&FontRef<'static>, PxScale) {
        let f = &self.0[w as usize];
        // ab_glyph mide por alto total; acá se piensa en cuerpos de letra.
        (f, PxScale::from(em * f.height_unscaled() / f.units_per_em().unwrap_or(1000.0)))
    }

    pub fn width(&self, text: &str, size: f32, w: Weight) -> f32 {
        let (f, s) = self.get(w, size);
        let f = f.as_scaled(s);
        text.chars().map(|c| f.h_advance(f.glyph_id(c))).sum()
    }
}

pub struct Canvas<'f> {
    pub pix: Pixmap,
    pub scale: f32,
    fonts: &'f Fonts,
    /// Solo mide: no pinta nada.
    dry: bool,
}

impl<'f> Canvas<'f> {
    pub fn new(fonts: &'f Fonts, w: f32, h: f32, scale: f32) -> Self {
        let px = |v: f32| (v * scale).round().max(1.0) as u32;
        Canvas { pix: Pixmap::new(px(w), px(h)).expect("tamaño válido"), scale, fonts, dry: false }
    }

    pub fn measuring(fonts: &'f Fonts) -> Self {
        Canvas { dry: true, ..Canvas::new(fonts, 1.0, 1.0, 1.0) }
    }

    fn paint(ink: Ink, b: Rect) -> Paint<'static> {
        let mut p = Paint { anti_alias: true, ..Default::default() };
        match ink {
            Ink::Flat(c) => p.set_color(c.color()),
            Ink::Logo([a, m, z]) => {
                let stops = vec![GradientStop::new(0.0, a.color()), GradientStop::new(0.58, m.color()), GradientStop::new(1.0, z.color())];
                let (from, to) = (Point::from_xy(b.left(), b.bottom()), Point::from_xy(b.right(), b.top()));
                match LinearGradient::new(from, to, stops, SpreadMode::Pad, Transform::identity()) {
                    Some(g) => p.shader = g,
                    None => p.set_color(m.color()),
                }
            }
        }
        p
    }

    fn fill(&mut self, path: Option<Path>, ink: Ink) {
        if let (Some(path), false) = (path, self.dry) {
            let t = Transform::from_scale(self.scale, self.scale);
            self.pix.fill_path(&path, &Self::paint(ink, path.bounds()), FillRule::Winding, t, None);
        }
    }

    fn stroke(&mut self, path: Option<Path>, width: f32, ink: Ink, dash: Option<[f32; 2]>, area: Option<Rect>) {
        if let (Some(path), false) = (path, self.dry) {
            let t = Transform::from_scale(self.scale, self.scale);
            let s = Stroke {
                width,
                line_cap: if dash.is_some() { LineCap::Butt } else { LineCap::Round },
                line_join: LineJoin::Round,
                dash: dash.and_then(|d| StrokeDash::new(d.to_vec(), 0.0)),
                ..Default::default()
            };
            self.pix.stroke_path(&path, &Self::paint(ink, area.unwrap_or(path.bounds())), &s, t, None);
        }
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, ink: impl Into<Ink>) {
        self.fill(round_rect(x, y, w, h, r), ink.into());
    }

    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, width: f32, c: Rgba) {
        let i = width / 2.0;
        self.stroke(round_rect(x + i, y + i, w - width, h - width, r - i), width, c.into(), None, None);
    }

    /// Línea recta de un píxel lógico, sin suavizado raro entre píxeles.
    pub fn hline(&mut self, x: f32, y: f32, w: f32, c: Rgba) {
        let px = 1.0 / self.scale;
        let y = (y * self.scale).round() * px;
        self.rect(x, y, w, self.scale.floor().max(1.0) * px, 0.0, c);
    }

    pub fn lines(&mut self, at: (f32, f32), width: f32, c: Rgba, strokes: &[&[(f32, f32)]]) {
        let mut b = PathBuilder::new();
        for s in strokes {
            for (i, p) in s.iter().enumerate() {
                if i == 0 {
                    b.move_to(at.0 + p.0, at.1 + p.1)
                } else {
                    b.line_to(at.0 + p.0, at.1 + p.1)
                }
            }
        }
        self.stroke(b.finish(), width, c.into(), None, None);
    }

    pub fn dashes(&mut self, x0: f32, x1: f32, y: f32, width: f32, c: Rgba) {
        let mut b = PathBuilder::new();
        b.move_to(x0, y);
        b.line_to(x1, y);
        self.stroke(b.finish(), width, c.into(), Some([4.0, 3.0]), None);
    }

    pub fn poly(&mut self, points: &[(f32, f32)], c: Rgba) {
        let mut b = PathBuilder::new();
        for (i, p) in points.iter().enumerate() {
            if i == 0 {
                b.move_to(p.0, p.1)
            } else {
                b.line_to(p.0, p.1)
            }
        }
        b.close();
        self.fill(b.finish(), c.into());
    }

    /// Arco de medidor: 270° abiertos abajo, como el del logo. `level` va de 0 a 1.
    pub fn gauge(&mut self, cx: f32, cy: f32, r: f32, width: f32, level: f32, ink: impl Into<Ink>) {
        if level <= 0.0 {
            return;
        }
        let (from, sweep) = (135f32.to_radians(), (270.0 * level.min(1.0)).to_radians());
        let n = (sweep / 0.6).ceil().max(1.0) as usize;
        let step = sweep / n as f32;
        let k = 4.0 / 3.0 * (step / 4.0).tan() * r;
        let mut b = PathBuilder::new();
        b.move_to(cx + r * from.cos(), cy + r * from.sin());
        for i in 0..n {
            let (a, z) = (from + step * i as f32, from + step * (i + 1) as f32);
            let (x0, y0, x1, y1) = (cx + r * a.cos(), cy + r * a.sin(), cx + r * z.cos(), cy + r * z.sin());
            b.cubic_to(x0 - k * a.sin(), y0 + k * a.cos(), x1 + k * z.sin(), y1 - k * z.cos(), x1, y1);
        }
        self.stroke(b.finish(), width, ink.into(), None, Rect::from_ltrb(cx - r, cy - r, cx + r, cy + r));
    }

    /// Marca corta que cruza el arco en la posición dada.
    pub fn gauge_tick(&mut self, cx: f32, cy: f32, r0: f32, r1: f32, at: f32, width: f32, c: Rgba) {
        let a = (135.0 + 270.0 * at.clamp(0.0, 1.0)).to_radians();
        self.lines((cx, cy), width, c, &[&[(r0 * a.cos(), r0 * a.sin()), (r1 * a.cos(), r1 * a.sin())]]);
    }

    pub fn width(&self, text: &str, size: f32, w: Weight) -> f32 {
        self.fonts.width(text, size, w)
    }

    /// Recorta con puntos suspensivos si no entra en `max`.
    pub fn fit(&self, text: &str, size: f32, w: Weight, max: f32) -> String {
        if self.width(text, size, w) <= max {
            return text.to_string();
        }
        let mut s: Vec<char> = text.chars().collect();
        while !s.is_empty() {
            s.pop();
            let t = s.iter().collect::<String>().trim_end().to_string() + "…";
            if self.width(&t, size, w) <= max {
                return t;
            }
        }
        String::new()
    }

    /// Escribe con la base en `y`. Devuelve dónde termina.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, x: f32, y: f32, text: &str, size: f32, w: Weight, c: Rgba, align: Align) -> f32 {
        let wide = self.width(text, size, w);
        let x = match align {
            Align::Left => x,
            Align::Center => x - wide / 2.0,
            Align::Right => x - wide,
        };
        if !self.dry {
            let (f, s) = self.fonts.get(w, size * self.scale);
            let sf = f.as_scaled(s);
            // La base cae en un píxel entero: así las letras no quedan borrosas.
            let (mut px, py) = (x * self.scale, (y * self.scale).round());
            for ch in text.chars() {
                let id = sf.glyph_id(ch);
                self.glyph(f, Glyph { id, scale: s, position: ab_glyph::point(px, py) }, c);
                px += sf.h_advance(id);
            }
        }
        x + wide
    }

    fn glyph(&mut self, f: &FontRef, g: Glyph, c: Rgba) {
        let Some(o) = f.outline_glyph(g) else { return };
        let b = o.px_bounds();
        let (w, h) = (self.pix.width() as i32, self.pix.height() as i32);
        let data = self.pix.data_mut();
        o.draw(|gx, gy, cover| {
            let (x, y) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
            if x < 0 || y < 0 || x >= w || y >= h {
                return;
            }
            let a = cover.clamp(0.0, 1.0) * c.3;
            let i = ((y * w + x) * 4) as usize;
            for (p, s) in data[i..i + 4].iter_mut().zip([c.0, c.1, c.2, 255]) {
                *p = (s as f32 * a + *p as f32 * (1.0 - a)).round() as u8;
            }
        });
    }
}

fn round_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    if r <= 0.0 {
        return Some(PathBuilder::from_rect(Rect::from_xywh(x, y, w, h)?));
    }
    let k = r * 0.447_715;
    let (x1, y1) = (x + w, y + h);
    let mut b = PathBuilder::new();
    b.move_to(x + r, y);
    b.line_to(x1 - r, y);
    b.cubic_to(x1 - k, y, x1, y + k, x1, y + r);
    b.line_to(x1, y1 - r);
    b.cubic_to(x1, y1 - k, x1 - k, y1, x1 - r, y1);
    b.line_to(x + r, y1);
    b.cubic_to(x + k, y1, x, y1 - k, x, y1 - r);
    b.line_to(x, y + r);
    b.cubic_to(x, y + k, x + k, y, x + r, y);
    b.close();
    b.finish()
}
