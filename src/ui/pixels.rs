use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::Widget;

/// Taburan bintang latar depan (screen-space, diam saat kamera bergerak) —
/// deterministik terhadap (x, y, seed) sehingga stabil antar frame.
pub struct Starfield {
    w: u32,
    h: u32,
    rgb: Vec<[u8; 3]>,
}

fn hash(x: u32, y: u32, seed: u64) -> u32 {
    let mut h = (x as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64 + 1).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ seed.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    h as u32
}

impl Starfield {
    pub fn empty() -> Self {
        Self {
            w: 0,
            h: 0,
            rgb: Vec::new(),
        }
    }

    pub fn generate(w: u32, h: u32, seed: u64) -> Self {
        let mut sf = Self {
            w,
            h,
            rgb: vec![[0; 3]; (w * h) as usize],
        };
        // ~70% oranye-kuning (medan bintang GALEX), ~30% biru
        let tint = |warm: bool, b: u32| -> [u8; 3] {
            let b = b as f32 / 255.0;
            if warm {
                [(255.0 * b) as u8, (196.0 * b) as u8, (128.0 * b) as u8]
            } else {
                [(158.0 * b) as u8, (196.0 * b) as u8, (255.0 * b) as u8]
            }
        };
        for y in 0..h {
            for x in 0..w {
                let hsh = hash(x, y, seed);
                let p = hsh & 0xffff;
                // ~1 bintang redup / 600 piksel
                if p < 109 {
                    let b = 36 + ((hsh >> 16) & 63);
                    let warm = ((hsh >> 22) & 15) < 11;
                    sf.set(x as i64, y as i64, tint(warm, b));
                }
            }
        }
        // ~1 bintang terang / 6000 piksel, dengan halo + cross diffraction kecil
        for y in 0..h {
            for x in 0..w {
                let hsh = hash(x ^ 0xABCD, y.wrapping_add(7717), seed ^ 0x5A5A);
                if (hsh & 0xffff) < 11 {
                    let warm = ((hsh >> 20) & 15) < 11;
                    let core = tint(warm, 180 + ((hsh >> 16) & 63).min(75));
                    let dim = tint(warm, 60);
                    let faint = tint(warm, 26);
                    let (xi, yi) = (x as i64, y as i64);
                    for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                        sf.add(xi + dx, yi + dy, faint);
                    }
                    for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                        sf.add(xi + dx, yi + dy, dim);
                    }
                    for (dx, dy) in [(0, -2), (0, 2), (-2, 0), (2, 0)] {
                        sf.add(xi + dx, yi + dy, faint);
                    }
                    sf.set(xi, yi, core);
                }
            }
        }
        sf
    }

    fn idx(&self, x: i64, y: i64) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            None
        } else {
            Some((y as u32 * self.w + x as u32) as usize)
        }
    }

    fn set(&mut self, x: i64, y: i64, c: [u8; 3]) {
        if let Some(i) = self.idx(x, y) {
            self.rgb[i] = c;
        }
    }

    fn add(&mut self, x: i64, y: i64, c: [u8; 3]) {
        if let Some(i) = self.idx(x, y) {
            for (dst, src) in self.rgb[i].iter_mut().zip(c) {
                *dst = dst.saturating_add(src);
            }
        }
    }

    fn get(&self, x: u32, y: u32) -> [u8; 3] {
        if x < self.w && y < self.h {
            self.rgb[(y * self.w + x) as usize]
        } else {
            [0; 3]
        }
    }
}

/// Marker POI yang digambar di atas medan piksel.
pub struct Marker {
    pub px: f32,
    pub py: f32,
    pub glyph: char,
    pub label: String,
    pub emphasized: bool,
}

/// Renderer half-block: tiap sel terminal `▀` = 2 piksel vertikal
/// (fg = piksel atas, bg = piksel bawah), warna 24-bit.
pub struct PixelWidget<'a> {
    pub rgba: &'a [u8],
    pub w: u32,
    pub h: u32,
    pub backdrop: &'a Starfield,
    pub markers: &'a [Marker],
}

impl PixelWidget<'_> {
    fn pixel(&self, x: u32, y: u32) -> (u8, u8, u8) {
        if x >= self.w || y >= self.h {
            return (0, 0, 0);
        }
        let i = ((y * self.w + x) * 4) as usize;
        if i + 2 >= self.rgba.len() {
            return (0, 0, 0);
        }
        let s = self.backdrop.get(x, y);
        (
            self.rgba[i].saturating_add(s[0]),
            self.rgba[i + 1].saturating_add(s[1]),
            self.rgba[i + 2].saturating_add(s[2]),
        )
    }
}

impl Widget for PixelWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        for cy in 0..area.height {
            for cx in 0..area.width {
                let (tr, tg, tb) = self.pixel(cx as u32, cy as u32 * 2);
                let (br, bg_, bb) = self.pixel(cx as u32, cy as u32 * 2 + 1);
                let cell = &mut buf[(area.x + cx, area.y + cy)];
                cell.set_char('▀');
                cell.set_fg(Color::Rgb(tr, tg, tb));
                cell.set_bg(Color::Rgb(br, bg_, bb));
            }
        }

        for m in self.markers {
            if m.px < 0.0 || m.py < 0.0 {
                continue;
            }
            let cx = m.px as u32;
            let cy = (m.py / 2.0) as u32;
            if cx >= area.width as u32 || cy >= area.height as u32 {
                continue;
            }
            let color = if m.emphasized {
                Color::Rgb(255, 235, 130)
            } else {
                Color::Rgb(160, 170, 190)
            };
            let cell = &mut buf[(area.x + cx as u16, area.y + cy as u16)];
            cell.set_char(m.glyph);
            cell.set_fg(color);
            // label di kanan marker, potong bila keluar area
            for (lx, ch) in (cx as u16 + 2..area.width).zip(m.label.chars()) {
                let cell = &mut buf[(area.x + lx, area.y + cy as u16)];
                cell.set_char(ch);
                cell.set_fg(color);
            }
        }
    }
}
