use glam::{Vec2, Vec3};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::camera::{self, CAM_TAU, Camera};
use crate::cli::Cli;
use crate::galaxy::GalaxySpec;
use crate::galaxy::model::{
    DUST_BASE, DUST_STRENGTH, L_REF, MYR_PER_SEC, N_REF, StarGpu, Uniforms,
};
use crate::i18n::Lang;
use crate::poi::Poi;
use crate::ui::pixels::Starfield;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UiFocus {
    Sidebar,
    Viewport,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FocusState {
    /// Kamera bebas (pan/zoom manual).
    Free,
    /// Animasi menuju POI; setelah konvergen -> Following.
    Animating { poi: usize },
    /// Kamera mengikuti POI yang mengorbit.
    Following { poi: usize },
    /// Animasi kembali ke ikhtisar; setelah konvergen -> Free.
    Returning,
}

/// Satu galaksi siap-tampil: spec + hasil generator + katalog POI-nya.
pub struct GalaxyState {
    pub spec: GalaxySpec,
    pub anchors: [Vec3; 3],
    pub pois: Vec<Poi>,
    /// Disimpan di CPU agar bisa di-upload ulang ke backend saat pindah galaksi.
    pub stars: Vec<StarGpu>,
}

pub struct App {
    pub should_quit: bool,
    pub paused: bool,
    pub speed: f32,
    pub sim_time: f64,
    pub lang: Lang,
    pub camera: Camera,
    pub ui_focus: UiFocus,
    pub selected: usize,
    pub focus: FocusState,
    pub exposure_user: f32,
    pub help: bool,
    pub fps_ema: f32,
    pub backend_label: String,
    pub fallback_note: Option<String>,
    pub truecolor: bool,
    pub galaxies: Vec<GalaxyState>,
    pub active: usize,
    /// Permintaan pindah galaksi; dieksekusi loop utama (butuh akses backend).
    pub pending_galaxy: Option<usize>,
    pub seed: u64,
    pub backdrop: Starfield,
    pub px_w: u32,
    pub px_h: u32,
    zoom_initialized: bool,
}

impl App {
    pub fn new(
        cli: &Cli,
        galaxies: Vec<GalaxyState>,
        active: usize,
        backend_label: String,
        fallback_note: Option<String>,
        truecolor: bool,
    ) -> Self {
        let v = galaxies[active].spec.view;
        Self {
            should_quit: false,
            paused: cli.paused,
            speed: 1.0,
            sim_time: 0.0,
            lang: cli.lang.into(),
            camera: Camera::new(
                cli.cell_aspect,
                v.inclination_deg,
                v.position_angle_deg,
                v.span_kpc,
            ),
            ui_focus: UiFocus::Sidebar,
            selected: 0,
            focus: FocusState::Free,
            exposure_user: 1.0,
            help: false,
            fps_ema: 30.0,
            backend_label,
            fallback_note,
            truecolor,
            galaxies,
            active,
            pending_galaxy: None,
            seed: cli.seed,
            backdrop: Starfield::empty(),
            px_w: 0,
            px_h: 0,
            zoom_initialized: false,
        }
    }

    pub fn galaxy(&self) -> &GalaxyState {
        &self.galaxies[self.active]
    }

    pub fn active_pois(&self) -> &[Poi] {
        &self.galaxies[self.active].pois
    }

    /// Aktifkan galaksi `idx`: reset seleksi/fokus, kamera baru sesuai
    /// sudut pandang galaksi tsb (zoom overview dihitung ulang frame berikutnya).
    pub fn activate(&mut self, idx: usize) {
        self.active = idx.min(self.galaxies.len().saturating_sub(1));
        self.selected = 0;
        self.focus = FocusState::Free;
        let v = self.galaxies[self.active].spec.view;
        self.camera = Camera::new(
            self.camera.cell_aspect,
            v.inclination_deg,
            v.position_angle_deg,
            v.span_kpc,
        );
        self.zoom_initialized = false;
    }

    /// Seed taburan bintang latar — divariasikan per galaksi.
    pub fn backdrop_seed(&self) -> u64 {
        self.seed ^ ((self.active as u64) << 32)
    }

    /// Majukan simulasi + animasi kamera. Mengembalikan true bila dimensi
    /// piksel viewport berubah (pemanggil harus me-resize backend & backdrop).
    pub fn update(&mut self, dt: f32, pw: u32, ph: u32) -> bool {
        let resized = pw != self.px_w || ph != self.px_h;
        if resized {
            self.px_w = pw;
            self.px_h = ph;
        }
        // juga dijalankan setelah pindah galaksi (activate mereset flag ini)
        if !self.zoom_initialized && pw >= 2 {
            self.camera.zoom = self.camera.overview_zoom(pw as f32);
            self.zoom_initialized = true;
        }
        if !self.paused {
            self.sim_time += (dt * MYR_PER_SEC * self.speed) as f64;
            // jaga presisi f32 sudut; lompatan fase hanya setelah ~37 menit di laju maksimum
            if self.sim_time > 2.0e6 {
                self.sim_time = 0.0;
            }
        }
        if dt > 0.0 {
            self.fps_ema = 0.92 * self.fps_ema + 0.08 * (1.0 / dt).min(240.0);
        }
        self.tick_camera(dt);
        resized
    }

    fn overview_zoom(&self) -> f32 {
        self.camera.overview_zoom(self.px_w.max(2) as f32)
    }

    /// (lead, aktual) di view-plane. `lead` = posisi POI CAM_TAU detik nyata ke
    /// depan: approach eksponensial terhadap target bergerak menyisakan lag
    /// tunak v·τ — mengejar lead membuat kamera terpusat pada posisi aktual.
    fn poi_view_targets(&self, p: &Poi) -> (Vec2, Vec2) {
        let lookahead_myr = if self.paused {
            0.0
        } else {
            MYR_PER_SEC * self.speed * CAM_TAU
        };
        let g = &self.galaxies[self.active];
        let t = self.sim_time as f32;
        let at = |t_myr: f32| {
            self.camera
                .view_plane(p.world_pos(t_myr, g.spec.phys.pattern_omega, &g.anchors))
        };
        (at(t + lookahead_myr), at(t))
    }

    fn tick_camera(&mut self, dt: f32) {
        let (target_lead, target_actual, target_zoom, animating) = match self.focus {
            FocusState::Free => return,
            FocusState::Animating { poi } | FocusState::Following { poi } => {
                match self.active_pois().get(poi) {
                    Some(p) => {
                        let (lead, actual) = self.poi_view_targets(p);
                        (
                            lead,
                            actual,
                            p.zoom_factor * self.overview_zoom(),
                            matches!(self.focus, FocusState::Animating { .. }),
                        )
                    }
                    None => {
                        self.focus = FocusState::Free;
                        return;
                    }
                }
            }
            FocusState::Returning => (Vec2::ZERO, Vec2::ZERO, self.overview_zoom(), true),
        };

        self.camera.view_center =
            camera::approach_v2(self.camera.view_center, target_lead, dt, CAM_TAU);
        // saat Following, zoom sepenuhnya milik user; hanya animasi yang menyetel zoom
        if animating {
            self.camera.zoom =
                camera::approach(self.camera.zoom.ln(), target_zoom.ln(), dt, CAM_TAU).exp();
        }

        if animating {
            // konvergensi diukur terhadap posisi AKTUAL (bukan lead) — di keadaan
            // tunak kamera memusat pada posisi aktual objek yang bergerak
            let err_px = (self.camera.view_center - target_actual).length() * self.camera.zoom;
            let zoom_err = (self.camera.zoom / target_zoom).ln().abs();
            if err_px < 1.5 && zoom_err < 0.01 {
                self.focus = match self.focus {
                    FocusState::Animating { poi } => FocusState::Following { poi },
                    _ => FocusState::Free,
                };
            }
        }
    }

    /// POI yang sedang menjadi target kamera (untuk marker & panel info).
    pub fn focused_poi(&self) -> Option<usize> {
        match self.focus {
            FocusState::Animating { poi } | FocusState::Following { poi } => Some(poi),
            _ => None,
        }
    }

    pub fn uniforms(&self) -> Uniforms {
        let g = &self.galaxies[self.active];
        let star_count = g.stars.len() as u32;
        let z0 = self.overview_zoom();
        let zr = (self.camera.zoom / z0).max(0.01);
        // kompensasi: bintang menyebar saat zoom (∝zoom^-2) & jumlah bintang != acuan
        let n_scale = N_REF / star_count.max(1) as f32;
        let exposure = 1.2 * self.exposure_user * zr.powf(1.5).min(64.0) * n_scale;
        let dust_scale = (zr * zr).min(9.0) * n_scale;
        let a = &g.anchors;
        Uniforms {
            time_myr: self.sim_time as f32,
            pattern_omega: g.spec.phys.pattern_omega,
            zoom: self.camera.zoom,
            exposure,
            view_center: self.camera.view_center.to_array(),
            screen: [self.px_w as f32, self.px_h as f32],
            incl_cs: self.camera.incl_cs.to_array(),
            pa_cs: self.camera.pa_cs.to_array(),
            dust_k: [
                DUST_BASE[0] * DUST_STRENGTH * dust_scale,
                DUST_BASE[1] * DUST_STRENGTH * dust_scale,
                DUST_BASE[2] * DUST_STRENGTH * dust_scale,
                self.camera.cell_aspect,
            ],
            anchors: [
                [a[0].x, a[0].y, a[0].z, 0.0],
                [a[1].x, a[1].y, a[1].z, 0.0],
                [a[2].x, a[2].y, a[2].z, 0.0],
            ],
            star_count,
            tonemap_denom: (exposure * L_REF).asinh(),
            _pad: [0; 2],
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.should_quit = true;
            }
            KeyCode::Char(' ') => self.paused = !self.paused,
            KeyCode::Char('+') | KeyCode::Char('=') => self.speed = (self.speed * 2.0).min(64.0),
            KeyCode::Char('-') | KeyCode::Char('_') => self.speed = (self.speed * 0.5).max(0.0625),
            KeyCode::Char(',') if self.paused => self.sim_time -= 5.0,
            KeyCode::Char('.') if self.paused => self.sim_time += 5.0,
            KeyCode::Char('l') | KeyCode::Char('L') => self.lang = self.lang.toggle(),
            KeyCode::Char('g') | KeyCode::Char('G') => {
                if self.galaxies.len() > 1 {
                    self.pending_galaxy = Some((self.active + 1) % self.galaxies.len());
                }
            }
            KeyCode::Char('?') => self.help = !self.help,
            KeyCode::Char('[') => self.exposure_user = (self.exposure_user / 1.25).max(0.1),
            KeyCode::Char(']') => self.exposure_user = (self.exposure_user * 1.25).min(16.0),
            KeyCode::Char('r') => self.focus = FocusState::Returning,
            KeyCode::Esc => {
                if self.help {
                    self.help = false;
                } else if self.focus != FocusState::Free {
                    self.focus = FocusState::Returning;
                }
            }
            KeyCode::Tab | KeyCode::BackTab => {
                self.ui_focus = match self.ui_focus {
                    UiFocus::Sidebar => UiFocus::Viewport,
                    UiFocus::Viewport => UiFocus::Sidebar,
                };
            }
            KeyCode::Enter => {
                let len = self.active_pois().len();
                if len > 0 {
                    self.focus = FocusState::Animating {
                        poi: self.selected.min(len - 1),
                    };
                }
            }
            KeyCode::Char('z') | KeyCode::PageUp => self.zoom_by(1.3),
            KeyCode::Char('x') | KeyCode::PageDown => self.zoom_by(1.0 / 1.3),
            KeyCode::Up | KeyCode::Char('k') => match self.ui_focus {
                UiFocus::Sidebar => self.selected = self.selected.saturating_sub(1),
                UiFocus::Viewport => self.pan(0.0, -1.0),
            },
            KeyCode::Down | KeyCode::Char('j') => match self.ui_focus {
                UiFocus::Sidebar => {
                    self.selected =
                        (self.selected + 1).min(self.active_pois().len().saturating_sub(1));
                }
                UiFocus::Viewport => self.pan(0.0, 1.0),
            },
            KeyCode::Left | KeyCode::Char('h') if self.ui_focus == UiFocus::Viewport => {
                self.pan(-1.0, 0.0);
            }
            KeyCode::Right if self.ui_focus == UiFocus::Viewport => self.pan(1.0, 0.0),
            _ => {}
        }
    }

    fn zoom_by(&mut self, f: f32) {
        let z0 = self.overview_zoom();
        self.camera.zoom = (self.camera.zoom * f).clamp(z0 * 0.3, 5000.0);
        // zoom manual mempertahankan follow (hanya pan yang melepasnya);
        // selama Animating/Returning zoom akan dianimasikan lagi oleh tick_camera
    }

    fn pan(&mut self, dx: f32, dy: f32) {
        // pan manual melepaskan follow
        self.focus = FocusState::Free;
        let step_x = (self.px_w as f32 * 0.05).max(2.0);
        let step_y = (self.px_h as f32 * 0.05).max(2.0);
        self.camera.pan_px(dx * step_x, dy * step_y);
    }
}
