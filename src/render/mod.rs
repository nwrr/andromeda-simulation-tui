pub mod cpu;
pub mod gpu;
pub mod tonemap;

use crate::galaxy::model::{StarGpu, Uniforms};

/// Batas backend simulasi. Buffer bintang hanya berubah lewat `set_stars`
/// (ganti galaksi); input per frame hanya `Uniforms` (+ ukuran via `resize`).
/// GPU dan CPU harus menghasilkan gambar identik (± pembulatan float).
pub trait SimBackend {
    /// Label untuk status bar, mis. "GPU: NVIDIA ... (Vulkan)".
    fn name(&self) -> String;
    /// Buat ulang buffer piksel; wajib dipanggil sebelum render pertama.
    fn resize(&mut self, w: u32, h: u32);
    /// Ganti seluruh isi buffer bintang (perpindahan galaksi).
    fn set_stars(&mut self, stars: &[StarGpu]);
    /// Render satu frame -> RGBA8 (panjang w*h*4).
    fn render(&mut self, uniforms: &Uniforms) -> anyhow::Result<&[u8]>;
}

pub enum Probe {
    Gpu(Box<gpu::GpuContext>),
    Cpu { reason: String },
}

impl Probe {
    pub fn is_gpu(&self) -> bool {
        matches!(self, Probe::Gpu(_))
    }
}

/// Deteksi GPU sebelum generate (jumlah bintang default bergantung backend).
pub fn probe(force_cpu: bool) -> Probe {
    if force_cpu {
        return Probe::Cpu {
            reason: "--cpu".into(),
        };
    }
    match gpu::probe() {
        Ok(ctx) => Probe::Gpu(Box::new(ctx)),
        Err(reason) => Probe::Cpu { reason },
    }
}

/// Bangun backend; kegagalan konstruksi GPU jatuh ke CPU (alasan dikembalikan).
pub fn create_backend(probe: Probe, stars: Vec<StarGpu>) -> (Box<dyn SimBackend>, Option<String>) {
    match probe {
        Probe::Gpu(ctx) => match gpu::GpuBackend::new(*ctx, &stars) {
            Ok(b) => (Box::new(b), None),
            Err(e) => (Box::new(cpu::CpuBackend::new(stars)), Some(e.to_string())),
        },
        Probe::Cpu { reason } => (Box::new(cpu::CpuBackend::new(stars)), Some(reason)),
    }
}
