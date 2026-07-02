use glam::Vec3;

/// Konversi km/s -> kpc/Myr.
pub const KMS_TO_KPC_PER_MYR: f32 = 0.001_022_71;
/// Kecepatan rotasi datar Andromeda (~250 km/s) dalam kpc/Myr.
pub const V_FLAT: f32 = 250.0 * KMS_TO_KPC_PER_MYR;
/// Skala radius transisi kurva rotasi (solid-body -> datar).
pub const R_CORE: f32 = 4.0;
/// Puntiran orientasi elips per kpc — membentuk pola spiral/cincin.
pub const TWIST_RAD_PER_KPC: f32 = 9.0 * core::f32::consts::PI / 180.0;
/// Presesi lambat pola spiral (rad/Myr), hanya untuk bintang anchor inti.
pub const PATTERN_OMEGA: f32 = 0.0025;
/// Skala radial disk eksponensial (kpc).
pub const R_D: f32 = 5.0;
/// Batas radial disk (kpc).
pub const DISK_R_MIN: f32 = 0.4;
pub const DISK_R_MAX: f32 = 22.0;
/// Laju simulasi default: Myr per detik nyata (dikali multiplier).
pub const MYR_PER_SEC: f32 = 15.0;
/// Batas atas weight per bintang; menjaga budget overflow akumulasi u32:
/// weight(16) * warna(255) * ~2e5 bintang/piksel ≈ 8e8 < 2^32.
pub const MAX_WEIGHT: u32 = 16;
/// Kalibrasi tonemap: akumulasi (ternormalisasi) yang dianggap "putih penuh".
pub const L_REF: f32 = 200.0;
/// Normalisasi fixed-point akumulasi: 1.0 = satu bintang weight-16 warna-255.
pub const FIXED_NORM: f32 = 1.0 / (255.0 * 16.0);
/// Koefisien ekstingsi debu relatif (memerah: biru paling teredam).
pub const DUST_BASE: [f32; 3] = [0.6, 1.0, 1.6];
/// Kekuatan ekstingsi debu pada zoom overview dengan 400k bintang.
pub const DUST_STRENGTH: f32 = 0.065;
/// Jumlah bintang acuan untuk normalisasi exposure/debu.
pub const N_REF: f32 = 400_000.0;

pub const FLAG_ANCHOR_MASK: u32 = 0b11;
pub const FLAG_DUST: u32 = 1 << 2;

/// Satu bintang/partikel. 32 byte, layout identik dengan `Star` di shader.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct StarGpu {
    /// Sumbu semi-mayor elips (kpc). Untuk anggota satelit: radius lokal.
    pub a: f32,
    /// Sumbu semi-minor elips (kpc).
    pub b: f32,
    /// Orientasi elips φ(a) (rad) — puntiran radial membentuk spiral.
    pub tilt: f32,
    /// Fase awal orbit (rad).
    pub theta0: f32,
    /// Kecepatan sudut (rad/Myr), dari kurva rotasi.
    pub omega: f32,
    /// Offset vertikal tetap dari bidang anchor (kpc).
    pub z: f32,
    /// Packed: R | G<<8 | B<<16 | weight<<24 (weight 1..=MAX_WEIGHT).
    pub color: u32,
    /// bit 0..1: indeks anchor (0=inti M31, 1=M32, 2=M110); bit 2: debu.
    pub flags: u32,
}

impl StarGpu {
    pub fn pack_color(rgb: [u8; 3], weight: u32) -> u32 {
        let w = weight.clamp(1, MAX_WEIGHT);
        (rgb[0] as u32) | ((rgb[1] as u32) << 8) | ((rgb[2] as u32) << 16) | (w << 24)
    }

    pub fn weight(&self) -> u32 {
        (self.color >> 24) & 0xff
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorId {
    Core = 0,
    M32 = 1,
    M110 = 2,
}

/// Parameter orbit density-wave; posisi = fungsi murni waktu (lihat orbit.rs).
#[derive(Clone, Copy, Debug)]
pub struct OrbitParams {
    pub a: f32,
    pub b: f32,
    pub tilt: f32,
    pub theta0: f32,
    pub omega: f32,
    pub z: f32,
    pub anchor: AnchorId,
}

/// Objek yang parameter orbitnya dicatat saat generate agar POI bisa mengikutinya.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PoiOrbitKey {
    Ngc206,
    MayallII,
    Pa99N2,
}

pub struct GalaxyModel {
    pub stars: Vec<StarGpu>,
    /// Posisi pusat: [inti M31, M32, M110] (kpc, statis — periode orbit nyata ~Gyr).
    pub anchors: [Vec3; 3],
    pub poi_orbits: Vec<(PoiOrbitKey, OrbitParams)>,
}

impl GalaxyModel {
    pub fn poi_orbit(&self, key: PoiOrbitKey) -> Option<OrbitParams> {
        self.poi_orbits
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, o)| *o)
    }
}

/// Uniform per frame — layout HARUS identik dengan struct `Uniforms` di shader.wgsl
/// (baris-baris teratur 16 byte; total 128 byte).
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uniforms {
    pub time_myr: f32,
    pub pattern_omega: f32,
    pub zoom: f32,
    /// Exposure FINAL (sudah dikompensasi zoom & jumlah bintang).
    pub exposure: f32,

    pub view_center: [f32; 2],
    pub screen: [f32; 2],

    pub incl_cs: [f32; 2],
    pub pa_cs: [f32; 2],

    /// xyz: koefisien ekstingsi debu FINAL; w: cell_aspect (dipakai proyeksi).
    pub dust_k: [f32; 4],

    pub anchors: [[f32; 4]; 3],

    pub star_count: u32,
    /// Penyebut tonemap: asinh(exposure * L_REF), dihitung di CPU.
    pub tonemap_denom: f32,
    pub _pad: [u32; 2],
}

const _: () = assert!(size_of::<Uniforms>() == 128);
const _: () = assert!(size_of::<StarGpu>() == 32);
