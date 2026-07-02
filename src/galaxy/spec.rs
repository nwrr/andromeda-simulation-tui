use glam::Vec3;

use crate::i18n::LStr;

use super::model::KMS_TO_KPC_PER_MYR;
use super::orbit;

/// Galaksi yang tersedia; urutan varian = urutan siklus tombol `g`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GalaxyKind {
    MilkyWay,
    Andromeda,
}

/// Parameter fisik per galaksi — hanya dipakai generator (ω dibake per bintang).
#[derive(Clone, Copy, Debug)]
pub struct GalaxyPhys {
    /// Kecepatan rotasi datar (km/s).
    pub v_flat_kms: f32,
    /// Radius transisi kurva rotasi solid-body -> datar (kpc).
    pub r_core: f32,
    /// Skala radial disk eksponensial (kpc).
    pub r_d: f32,
    /// Batas radial disk (kpc).
    pub disk_r_min: f32,
    pub disk_r_max: f32,
    /// Puntiran orientasi elips per kpc — membentuk pola spiral/cincin.
    pub twist_rad_per_kpc: f32,
    /// Presesi lambat pola (rad/Myr) untuk tilt bintang anchor inti.
    pub pattern_omega: f32,
}

impl GalaxyPhys {
    /// Kecepatan datar dalam kpc/Myr.
    pub fn v_flat(&self) -> f32 {
        self.v_flat_kms * KMS_TO_KPC_PER_MYR
    }

    /// Kecepatan sudut orbit (rad/Myr) pada radius r.
    pub fn omega(&self, r: f32) -> f32 {
        orbit::omega(r, self.v_flat(), self.r_core)
    }
}

/// Sudut pandang default galaksi di viewport.
#[derive(Clone, Copy, Debug)]
pub struct GalaxyView {
    pub inclination_deg: f32,
    pub position_angle_deg: f32,
    /// Lebar dunia (kpc) yang dimuat viewport pada zoom overview.
    pub span_kpc: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct GalaxySpec {
    pub kind: GalaxyKind,
    pub name: LStr,
    pub phys: GalaxyPhys,
    pub view: GalaxyView,
    /// Posisi pusat [inti, satelit-1, satelit-2] (kpc) — artistik, statis
    /// (periode orbit satelit nyata ~Gyr). Arti satelit bergantung galaksi.
    pub anchors: [Vec3; 3],
}

pub fn spec(kind: GalaxyKind) -> GalaxySpec {
    match kind {
        // Bimasakti: spiral berbatang SBbc, hampir face-on agar bar terlihat.
        GalaxyKind::MilkyWay => GalaxySpec {
            kind,
            name: LStr::new("Milky Way", "Bimasakti"),
            phys: GalaxyPhys {
                v_flat_kms: 220.0,
                r_core: 2.0,
                r_d: 2.6,
                disk_r_min: 0.3,
                disk_r_max: 16.0,
                twist_rad_per_kpc: 7.0 * core::f32::consts::PI / 180.0,
                pattern_omega: 0.004,
            },
            view: GalaxyView {
                inclination_deg: 35.0,
                position_angle_deg: 15.0,
                span_kpc: 44.0,
            },
            // LMC & SMC di bawah bidang galaksi; jarak dikompresi artistik
            // (aslinya 50/61 kpc) agar tampil satu layar, seperti M32/M110.
            anchors: [
                Vec3::ZERO,
                Vec3::new(10.0, -12.0, -5.0),
                Vec3::new(13.5, -15.0, -7.0),
            ],
        },
        // Andromeda: nilai-nilai historis proyek ini (foto referensi assets/).
        GalaxyKind::Andromeda => GalaxySpec {
            kind,
            name: LStr::new("Andromeda (M31)", "Andromeda (M31)"),
            phys: GalaxyPhys {
                v_flat_kms: 250.0,
                r_core: 4.0,
                r_d: 5.0,
                disk_r_min: 0.4,
                disk_r_max: 22.0,
                twist_rad_per_kpc: 9.0 * core::f32::consts::PI / 180.0,
                pattern_omega: 0.0025,
            },
            view: GalaxyView {
                inclination_deg: 77.0,
                position_angle_deg: -38.0,
                span_kpc: 56.0,
            },
            anchors: [
                Vec3::ZERO,
                Vec3::new(1.0, -2.0, -3.5),
                Vec3::new(-6.0, 3.0, 8.0),
            ],
        },
    }
}

pub fn all_specs() -> Vec<GalaxySpec> {
    vec![spec(GalaxyKind::MilkyWay), spec(GalaxyKind::Andromeda)]
}
