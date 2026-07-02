use glam::Vec3;

use crate::galaxy::model::{AnchorId, GalaxyModel, OrbitParams, PATTERN_OMEGA, PoiOrbitKey};
use crate::galaxy::orbit;
use crate::i18n::{LStr, t};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoiKind {
    Smbh,
    StarCloud,
    Globular,
    Satellite,
    Exoplanet,
    Ring,
}

pub fn kind_name(k: PoiKind) -> LStr {
    match k {
        PoiKind::Smbh => t::K_SMBH,
        PoiKind::StarCloud => t::K_STAR_CLOUD,
        PoiKind::Globular => t::K_GLOBULAR,
        PoiKind::Satellite => t::K_SATELLITE,
        PoiKind::Exoplanet => t::K_EXOPLANET,
        PoiKind::Ring => t::K_RING,
    }
}

pub struct PoiFacts {
    pub mass: &'static str,
    pub distance: LStr,
    pub discovery: LStr,
    pub description: LStr,
}

pub struct Poi {
    pub name: &'static str,
    pub kind: PoiKind,
    /// Orbit tercatat dari generator (objek yang ikut mengorbit), atau None.
    pub orbit: Option<OrbitParams>,
    pub anchor: AnchorId,
    /// Dipakai bila orbit None: posisi = anchors[anchor] + offset.
    pub offset: Vec3,
    /// Zoom fokus relatif terhadap zoom overview.
    pub zoom_factor: f32,
    pub marker: Option<char>,
    pub facts: PoiFacts,
}

impl Poi {
    pub fn world_pos(&self, t_myr: f32, anchors: &[Vec3; 3]) -> Vec3 {
        match &self.orbit {
            Some(o) => orbit::orbit_position(o, t_myr, PATTERN_OMEGA, anchors),
            None => anchors[self.anchor as usize] + self.offset,
        }
    }
}

/// Katalog objek nyata Andromeda; orbit NGC 206 / Mayall II / PA-99-N2 diambil
/// dari parameter yang dicatat generator sehingga kamera mengikuti gumpalannya.
pub fn catalog(model: &GalaxyModel) -> Vec<Poi> {
    vec![
        Poi {
            name: "M31* (inti)",
            kind: PoiKind::Smbh,
            orbit: None,
            anchor: AnchorId::Core,
            offset: Vec3::ZERO,
            zoom_factor: 10.0,
            marker: Some('✚'),
            facts: PoiFacts {
                mass: "≈ 1,4×10⁸ M☉",
                distance: LStr::new("galactic center", "pusat galaksi"),
                discovery: LStr::new(
                    "Mass measured 2005 (Bender et al., HST)",
                    "Massa terukur 2005 (Bender dkk., HST)",
                ),
                description: LStr::new(
                    "The supermassive black hole at the heart of Andromeda's double nucleus (P1/P2). Its mass — about 35× that of the Milky Way's Sagittarius A* — was measured from a compact disk of blue stars (P3) orbiting it at up to 1,700 km/s.",
                    "Lubang hitam supermasif di jantung nukleus ganda Andromeda (P1/P2). Massanya — sekitar 35× Sagittarius A* milik Bimasakti — diukur dari piringan kompak bintang biru (P3) yang mengorbitnya hingga 1.700 km/s.",
                ),
            },
        },
        Poi {
            name: "NGC 206",
            kind: PoiKind::StarCloud,
            orbit: model.poi_orbit(PoiOrbitKey::Ngc206),
            anchor: AnchorId::Core,
            offset: Vec3::new(11.5, 0.0, 0.0),
            zoom_factor: 4.0,
            marker: Some('✦'),
            facts: PoiFacts {
                mass: "≳ 10⁵ M☉ (bintang muda)",
                distance: LStr::new("≈ 11.5 kpc from the core", "≈ 11,5 kpc dari inti"),
                discovery: LStr::new("William Herschel, 1786", "William Herschel, 1786"),
                description: LStr::new(
                    "The brightest star cloud in Andromeda: a giant OB association ~1,200 ly across in a spiral arm, packed with hot blue stars younger than ~30 million years.",
                    "Awan bintang paling terang di Andromeda: asosiasi OB raksasa ~1.200 tahun cahaya di sebuah lengan spiral, penuh bintang biru panas berumur < 30 juta tahun.",
                ),
            },
        },
        Poi {
            name: "Mayall II (G1)",
            kind: PoiKind::Globular,
            orbit: model.poi_orbit(PoiOrbitKey::MayallII),
            anchor: AnchorId::Core,
            offset: Vec3::new(22.0, 0.0, 3.0),
            zoom_factor: 3.0,
            marker: Some('◦'),
            facts: PoiFacts {
                mass: "≈ 7,5×10⁶ M☉",
                distance: LStr::new(
                    "≈ 40 kpc projected from the core",
                    "≈ 40 kpc (proyeksi) dari inti",
                ),
                discovery: LStr::new(
                    "Nicholas Mayall & Olin Eggen, 1953",
                    "Nicholas Mayall & Olin Eggen, 1953",
                ),
                description: LStr::new(
                    "The most luminous globular cluster in the Local Group — twice the mass of Omega Centauri. Its center may harbor a ~20,000 M☉ intermediate-mass black hole (still debated).",
                    "Gugus bola paling bercahaya di Grup Lokal — dua kali massa Omega Centauri. Pusatnya mungkin menyimpan lubang hitam massa-menengah ~20.000 M☉ (masih diperdebatkan).",
                ),
            },
        },
        Poi {
            name: "M32",
            kind: PoiKind::Satellite,
            orbit: None,
            anchor: AnchorId::M32,
            offset: Vec3::ZERO,
            zoom_factor: 3.5,
            marker: Some('◇'),
            facts: PoiFacts {
                mass: "≈ 3×10⁹ M☉",
                distance: LStr::new(
                    "≈ 5 kpc projected from the core",
                    "≈ 5 kpc (proyeksi) dari inti",
                ),
                discovery: LStr::new("Guillaume Le Gentil, 1749", "Guillaume Le Gentil, 1749"),
                description: LStr::new(
                    "A compact elliptical (cE2) — the first elliptical galaxy ever observed. It hosts its own 2.5-million-M☉ black hole, and a head-on plunge by M32 may have carved Andromeda's 10-kpc ring.",
                    "Galaksi eliptis kompak (cE2) — eliptis pertama yang pernah diamati. Punya lubang hitam sendiri 2,5 juta M☉, dan terjangan frontal M32 diduga memahat cincin 10 kpc Andromeda.",
                ),
            },
        },
        Poi {
            name: "M110 (NGC 205)",
            kind: PoiKind::Satellite,
            orbit: None,
            anchor: AnchorId::M110,
            offset: Vec3::ZERO,
            zoom_factor: 2.2,
            marker: Some('◇'),
            facts: PoiFacts {
                mass: "≈ 9×10⁹ M☉",
                distance: LStr::new(
                    "≈ 8 kpc projected from the core",
                    "≈ 8 kpc (proyeksi) dari inti",
                ),
                discovery: LStr::new(
                    "Charles Messier 1773; Caroline Herschel 1783",
                    "Charles Messier 1773; Caroline Herschel 1783",
                ),
                description: LStr::new(
                    "A dwarf elliptical companion with a surprise: dust clouds and young blue stars near its center — unusual for a galaxy type that should have stopped forming stars long ago.",
                    "Satelit eliptis katai dengan kejutan: awan debu dan bintang biru muda dekat pusatnya — tak lazim untuk jenis galaksi yang semestinya sudah lama berhenti membentuk bintang.",
                ),
            },
        },
        Poi {
            name: "PA-99-N2 b",
            kind: PoiKind::Exoplanet,
            orbit: model.poi_orbit(PoiOrbitKey::Pa99N2),
            anchor: AnchorId::Core,
            offset: Vec3::new(8.0, 0.0, 0.0),
            zoom_factor: 7.0,
            marker: Some('◆'),
            facts: PoiFacts {
                mass: "≈ 6,3 M♃ (pendamping)",
                distance: LStr::new(
                    "in the M31 disk, ~22' from core",
                    "di disk M31, ~22′ dari inti",
                ),
                discovery: LStr::new(
                    "POINT-AGAPE microlensing event, 1999",
                    "Event microlensing POINT-AGAPE, 1999",
                ),
                description: LStr::new(
                    "A microlensing brightening whose light-curve anomaly fits a ~6-Jupiter-mass companion — the first candidate planet found beyond the Milky Way. A one-off event, so it can never be re-observed.",
                    "Pencerahan microlensing yang anomali kurva cahayanya cocok dengan pendamping ~6 massa Jupiter — kandidat planet pertama di luar Bimasakti. Kejadian sekali lewat, jadi mustahil diamati ulang.",
                ),
            },
        },
        Poi {
            name: "Cincin 10 kpc",
            kind: PoiKind::Ring,
            orbit: None,
            anchor: AnchorId::Core,
            offset: Vec3::ZERO,
            zoom_factor: 1.15,
            marker: None,
            facts: PoiFacts {
                mass: "—",
                distance: LStr::new("radius ≈ 10 kpc (32,000 ly)", "radius ≈ 10 kpc (32.000 tc)"),
                discovery: LStr::new(
                    "Mapped in infrared (IRAS, Spitzer 2006)",
                    "Terpetakan inframerah (IRAS, Spitzer 2006)",
                ),
                description: LStr::new(
                    "Nearly all of Andromeda's star formation concentrates in this dusty blue ring. Spitzer imaging suggests it is a splash-like wave from M32 punching through the disk ~200 million years ago.",
                    "Hampir semua pembentukan bintang Andromeda terpusat di cincin biru berdebu ini. Citra Spitzer menunjukkan ia bak gelombang percikan akibat M32 menembus disk ~200 juta tahun lalu.",
                ),
            },
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::generate;

    #[test]
    fn catalog_complete_and_bilingual() {
        let model = generate(31, 5_000);
        let pois = catalog(&model);
        assert_eq!(pois.len(), 7);
        for p in &pois {
            assert!(!p.name.is_empty());
            assert!(!p.facts.mass.is_empty());
            for l in [crate::i18n::Lang::En, crate::i18n::Lang::Id] {
                assert!(!p.facts.distance.get(l).is_empty(), "{}", p.name);
                assert!(!p.facts.discovery.get(l).is_empty(), "{}", p.name);
                assert!(!p.facts.description.get(l).is_empty(), "{}", p.name);
                assert!(!kind_name(p.kind).get(l).is_empty());
            }
            assert!(p.zoom_factor > 0.0);
        }
        // objek yang ikut mengorbit harus dapat orbit tercatat dari generator
        assert!(pois.iter().filter(|p| p.orbit.is_some()).count() >= 3);
    }

    #[test]
    fn world_pos_finite_over_time() {
        let model = generate(31, 5_000);
        let pois = catalog(&model);
        for p in &pois {
            for t in [0.0_f32, 123.0, 4567.0, 100_000.0] {
                assert!(p.world_pos(t, &model.anchors).is_finite(), "{}", p.name);
            }
        }
    }
}
