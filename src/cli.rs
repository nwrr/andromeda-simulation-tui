use clap::{Parser, ValueEnum};

use crate::galaxy::GalaxyKind;
use crate::i18n::Lang;

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum LangArg {
    Id,
    En,
}

impl From<LangArg> for Lang {
    fn from(v: LangArg) -> Self {
        match v {
            LangArg::Id => Lang::Id,
            LangArg::En => Lang::En,
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum GalaxyArg {
    MilkyWay,
    Andromeda,
}

impl From<GalaxyArg> for GalaxyKind {
    fn from(v: GalaxyArg) -> Self {
        match v {
            GalaxyArg::MilkyWay => GalaxyKind::MilkyWay,
            GalaxyArg::Andromeda => GalaxyKind::Andromeda,
        }
    }
}

/// Simulasi multi-galaksi di terminal (GPU compute + fallback CPU).
#[derive(Parser, Debug, Clone)]
#[command(name = "galaxy-simulation-terminal", version, about)]
pub struct Cli {
    /// Galaksi awal (tombol `g` berpindah saat berjalan)
    #[arg(long, value_enum, default_value_t = GalaxyArg::MilkyWay)]
    pub galaxy: GalaxyArg,

    /// Paksa backend CPU (rayon) meski GPU tersedia
    #[arg(long)]
    pub cpu: bool,

    /// Jumlah bintang (default: 400000 di GPU, 96000 di CPU)
    #[arg(long)]
    pub stars: Option<u32>,

    /// Bahasa awal UI
    #[arg(long, value_enum, default_value_t = LangArg::Id)]
    pub lang: LangArg,

    /// Target frame per detik
    #[arg(long, default_value_t = 30)]
    pub fps: u32,

    /// Seed generator galaksi (deterministik)
    #[arg(long, default_value_t = 31)]
    pub seed: u64,

    /// Koreksi aspek piksel half-block (1.0 = sel terminal 1:2)
    #[arg(long, default_value_t = 1.0)]
    pub cell_aspect: f32,

    /// Mulai dalam keadaan jeda
    #[arg(long)]
    pub paused: bool,

    /// Render satu frame 256x128 ke file PPM lalu keluar (uji paritas GPU/CPU)
    #[arg(long, value_name = "PATH")]
    pub dump_frame: Option<std::path::PathBuf>,
}

pub const DEFAULT_STARS_GPU: u32 = 400_000;
pub const DEFAULT_STARS_CPU: u32 = 96_000;
