use glam::Vec3;

use crate::galaxy::milky_way::BAR_ANGLE;
use crate::galaxy::model::{AnchorId, GalaxyModel, OrbitParams, PoiOrbitKey};
use crate::galaxy::orbit;
use crate::galaxy::spec::{GalaxyKind, GalaxySpec};
use crate::i18n::{LStr, t};
use core::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoiKind {
    Smbh,
    Star,
    StarCloud,
    Nebula,
    Globular,
    Satellite,
    Exoplanet,
    Ring,
    Bar,
}

pub fn kind_name(k: PoiKind) -> LStr {
    match k {
        PoiKind::Smbh => t::K_SMBH,
        PoiKind::Star => t::K_STAR,
        PoiKind::StarCloud => t::K_STAR_CLOUD,
        PoiKind::Nebula => t::K_NEBULA,
        PoiKind::Globular => t::K_GLOBULAR,
        PoiKind::Satellite => t::K_SATELLITE,
        PoiKind::Exoplanet => t::K_EXOPLANET,
        PoiKind::Ring => t::K_RING,
        PoiKind::Bar => t::K_BAR,
    }
}

/// Sumber posisi sub-objek.
pub enum SubPos {
    /// Orbit dunia tercatat generator — label menempel pada gumpalan yang dirender.
    Recorded(OrbitParams),
    /// Orbit lokal artistik di bidang galaksi, berpusat pada posisi parent.
    Local { radius: f32, phase0: f32, omega: f32 },
}

/// Objek pendamping yang muncul saat kamera *mengikuti* POI induknya.
/// Radius orbit artistik — skala nyata (AU untuk planet, mpc untuk bintang-S)
/// mustahil dibaca pada unit kpc, jadi ini "preview" seperti penempatan satelit.
pub struct SubObject {
    pub name: LStr,
    pub glyph: char,
    pub color: [u8; 3],
    pub pos: SubPos,
}

impl SubObject {
    pub fn world_pos(
        &self,
        parent: Vec3,
        t_myr: f32,
        pattern_omega: f32,
        anchors: &[Vec3; 3],
    ) -> Vec3 {
        match &self.pos {
            SubPos::Recorded(o) => orbit::orbit_position(o, t_myr, pattern_omega, anchors),
            SubPos::Local {
                radius,
                phase0,
                omega,
            } => {
                let th = orbit::wrap_angle(phase0 + omega * t_myr);
                parent + Vec3::new(radius * th.cos(), radius * th.sin(), 0.0)
            }
        }
    }
}

fn sub(en: &'static str, id: &'static str, glyph: char, color: [u8; 3], pos: SubPos) -> SubObject {
    SubObject {
        name: LStr::new(en, id),
        glyph,
        color,
        pos,
    }
}

fn local(radius: f32, phase0: f32, omega: f32) -> SubPos {
    SubPos::Local {
        radius,
        phase0,
        omega,
    }
}

/// ω artistik ala Kepler: lebih jauh = lebih lambat (ω ∝ r^-1.5).
fn kepler(r: f32, r_ref: f32, om_ref: f32) -> f32 {
    om_ref * (r_ref / r).powf(1.5)
}

pub struct PoiFacts {
    pub mass: &'static str,
    pub distance: LStr,
    pub discovery: LStr,
    pub description: LStr,
}

pub struct Poi {
    pub name: LStr,
    pub kind: PoiKind,
    /// Orbit tercatat dari generator (objek yang ikut mengorbit), atau None.
    pub orbit: Option<OrbitParams>,
    pub anchor: AnchorId,
    /// Dipakai bila orbit None: posisi = anchors[anchor] + offset.
    pub offset: Vec3,
    /// Zoom fokus relatif terhadap zoom overview — cukup dekat agar sub-objek terbaca.
    pub zoom_factor: f32,
    pub marker: Option<char>,
    pub subs: Vec<SubObject>,
    pub facts: PoiFacts,
}

impl Poi {
    pub fn world_pos(&self, t_myr: f32, pattern_omega: f32, anchors: &[Vec3; 3]) -> Vec3 {
        match &self.orbit {
            Some(o) => orbit::orbit_position(o, t_myr, pattern_omega, anchors),
            None => anchors[self.anchor as usize] + self.offset,
        }
    }
}

/// Katalog objek nyata galaksi terpilih; orbit objek yang ikut mengorbit
/// diambil dari parameter yang dicatat generator agar kamera mengikutinya.
pub fn catalog(spec: &GalaxySpec, model: &GalaxyModel) -> Vec<Poi> {
    match spec.kind {
        GalaxyKind::MilkyWay => milky_way_catalog(spec, model),
        GalaxyKind::Andromeda => andromeda_catalog(spec, model),
    }
}

fn milky_way_catalog(spec: &GalaxySpec, model: &GalaxyModel) -> Vec<Poi> {
    // Planet: ω Kepler dengan acuan Bumi (r 0,09 kpc -> ±30 dtk/putaran pada 1×).
    let planet = |en: &'static str,
                  id: &'static str,
                  glyph: char,
                  color: [u8; 3],
                  r: f32,
                  phase0: f32| { sub(en, id, glyph, color, local(r, phase0, kepler(r, 0.09, 0.14))) };
    vec![
        Poi {
            name: LStr::new("Sgr A*", "Sgr A*"),
            kind: PoiKind::Smbh,
            orbit: None,
            anchor: AnchorId::Core,
            offset: Vec3::ZERO,
            zoom_factor: 25.0,
            marker: Some('✚'),
            subs: vec![
                sub("S2 (star)", "S2 (bintang)", '•', [190, 210, 255], local(0.06, 0.5, 0.9)),
                sub("S62", "S62", '•', [200, 215, 255], local(0.045, 2.6, 1.2)),
                sub("S4714", "S4714", '•', [185, 205, 255], local(0.08, 4.4, 0.7)),
                sub(
                    "Arches cluster",
                    "Gugus Arches",
                    '✦',
                    [200, 210, 255],
                    local(0.22, 1.2, 0.25),
                ),
                sub(
                    "Quintuplet cluster",
                    "Gugus Quintuplet",
                    '✦',
                    [255, 220, 180],
                    local(0.28, 3.6, 0.2),
                ),
                sub(
                    "Sgr B2 (molecular cloud)",
                    "Sgr B2 (awan molekul)",
                    '✧',
                    [255, 150, 170],
                    local(0.35, 5.5, 0.15),
                ),
            ],
            facts: PoiFacts {
                mass: "≈ 4,15×10⁶ M☉",
                distance: LStr::new("galactic center", "pusat galaksi"),
                discovery: LStr::new(
                    "Radio source: Balick & Brown 1974; EHT image 2022",
                    "Sumber radio: Balick & Brown 1974; citra EHT 2022",
                ),
                description: LStr::new(
                    "The Milky Way's supermassive black hole. Stars whip around it — S2 passes within ~120 AU at 7,700 km/s — and tracking those orbits earned the 2020 Nobel Prize (Genzel & Ghez). The Event Horizon Telescope imaged its shadow in 2022.",
                    "Lubang hitam supermasif Bimasakti. Bintang-bintang mengitarinya — S2 melintas sedekat ~120 SA pada 7.700 km/s — dan pelacakan orbit itu berbuah Nobel 2020 (Genzel & Ghez). Event Horizon Telescope memotret bayangannya pada 2022.",
                ),
            },
        },
        Poi {
            name: LStr::new("Sun", "Matahari"),
            kind: PoiKind::Star,
            orbit: model.poi_orbit(PoiOrbitKey::Sun),
            anchor: AnchorId::Core,
            offset: Vec3::new(8.2, 0.0, 0.0),
            zoom_factor: 40.0,
            marker: Some('☉'),
            subs: vec![
                planet("Mercury", "Merkurius", '•', [169, 169, 169], 0.04, 0.0),
                planet("Venus", "Venus", '•', [235, 220, 180], 0.06, 2.4),
                planet("Earth", "Bumi", '⊕', [110, 160, 255], 0.09, 4.8),
                planet("Mars", "Mars", '•', [255, 120, 80], 0.125, 1.2),
                planet("Jupiter", "Jupiter", '•', [230, 190, 140], 0.19, 3.6),
                planet("Saturn", "Saturnus", '•', [240, 220, 170], 0.26, 6.0),
                planet("Uranus", "Uranus", '•', [170, 230, 235], 0.33, 1.8),
                planet("Neptune", "Neptunus", '•', [110, 140, 255], 0.40, 4.2),
            ],
            facts: PoiFacts {
                mass: "1 M☉ (≈ 333.000 M⊕)",
                distance: LStr::new(
                    "≈ 8.2 kpc from Sgr A* (26,700 ly)",
                    "≈ 8,2 kpc dari Sgr A* (26.700 tc)",
                ),
                discovery: LStr::new(
                    "Known since antiquity; heliocentrism: Copernicus 1543",
                    "Dikenal sejak purba; heliosentrisme: Copernicus 1543",
                ),
                description: LStr::new(
                    "Our home star: a 4.6-billion-year-old G2V dwarf carrying the Solar System's 8 planets. It completes one galactic orbit every ~230 million years — follow it here as it circles the disk.",
                    "Bintang rumah kita: katai G2V berumur 4,6 miliar tahun yang membawa 8 planet Tata Surya. Satu putaran galaksi ditempuhnya tiap ~230 juta tahun — ikuti ia mengelilingi disk di sini.",
                ),
            },
        },
        Poi {
            name: LStr::new("Orion Nebula (M42)", "Nebula Orion (M42)"),
            kind: PoiKind::Nebula,
            orbit: model.poi_orbit(PoiOrbitKey::OrionNebula),
            anchor: AnchorId::Core,
            offset: Vec3::new(8.3, 0.0, 0.0),
            zoom_factor: 30.0,
            marker: Some('✦'),
            subs: vec![
                sub("θ¹ Ori C", "θ¹ Ori C", '•', [190, 210, 255], local(0.035, 0.0, 0.5)),
                sub("θ¹ Ori A", "θ¹ Ori A", '•', [195, 212, 255], local(0.05, 1.6, 0.4)),
                sub("θ¹ Ori B", "θ¹ Ori B", '•', [200, 215, 255], local(0.065, 3.2, 0.33)),
                sub("θ¹ Ori D", "θ¹ Ori D", '•', [190, 208, 255], local(0.08, 4.8, 0.28)),
                sub(
                    "Proplyd (protoplanetary disk)",
                    "Proplyd (cakram protoplanet)",
                    '✧',
                    [255, 180, 150],
                    local(0.11, 2.4, 0.2),
                ),
            ],
            facts: PoiFacts {
                mass: "≈ 2.000 M☉ (gas + bintang)",
                distance: LStr::new(
                    "≈ 1,344 ly from the Sun (Orion Arm)",
                    "≈ 1.344 tc dari Matahari (Lengan Orion)",
                ),
                discovery: LStr::new(
                    "Nicolas-Claude Fabri de Peiresc, 1610",
                    "Nicolas-Claude Fabri de Peiresc, 1610",
                ),
                description: LStr::new(
                    "The nearest massive star-forming region to Earth and the brightest nebula in our sky. At its heart, the newborn O stars of the Trapezium cluster set the surrounding gas aglow in Hα pink.",
                    "Wilayah pembentukan bintang masif terdekat dari Bumi dan nebula paling terang di langit kita. Di jantungnya, bintang O muda gugus Trapezium menyalakan gas sekitarnya dalam merah muda Hα.",
                ),
            },
        },
        Poi {
            name: LStr::new("Omega Centauri", "Omega Centauri"),
            kind: PoiKind::Globular,
            orbit: model.poi_orbit(PoiOrbitKey::OmegaCen),
            anchor: AnchorId::Core,
            offset: Vec3::new(6.4, 0.0, 2.5),
            zoom_factor: 25.0,
            marker: Some('◦'),
            subs: vec![
                sub(
                    "IMBH candidate",
                    "Kandidat IMBH",
                    '✚',
                    [255, 240, 200],
                    local(0.0, 0.0, 0.0),
                ),
                sub(
                    "Millisecond pulsar",
                    "Pulsar milidetik",
                    '✧',
                    [200, 255, 255],
                    local(0.07, 1.0, 0.5),
                ),
                sub(
                    "Red giant V42",
                    "Raksasa merah V42",
                    '•',
                    [255, 150, 90],
                    local(0.11, 3.0, 0.3),
                ),
                sub(
                    "Hot white dwarf",
                    "Katai putih panas",
                    '•',
                    [220, 220, 255],
                    local(0.15, 5.0, 0.25),
                ),
            ],
            facts: PoiFacts {
                mass: "≈ 4×10⁶ M☉",
                distance: LStr::new(
                    "≈ 6.4 kpc from the galactic center",
                    "≈ 6,4 kpc dari pusat galaksi",
                ),
                discovery: LStr::new(
                    "Listed by Ptolemy ~150 AD; nonstellar: Halley 1677",
                    "Dicatat Ptolemy ~150 M; nonbintang: Halley 1677",
                ),
                description: LStr::new(
                    "The Milky Way's largest globular cluster — roughly 10 million stars. Its layered stellar populations hint it is the stripped nucleus of a dwarf galaxy, possibly hiding an intermediate-mass black hole.",
                    "Gugus bola terbesar Bimasakti — sekitar 10 juta bintang. Populasi bintangnya yang berlapis mengisyaratkan ia inti galaksi katai yang terkoyak, mungkin menyimpan lubang hitam massa-menengah.",
                ),
            },
        },
        Poi {
            name: LStr::new("Large Magellanic Cloud", "Awan Magellan Besar"),
            kind: PoiKind::Satellite,
            orbit: None,
            anchor: AnchorId::Sat1,
            offset: Vec3::ZERO,
            zoom_factor: 4.0,
            marker: Some('◇'),
            subs: vec![
                SubObject {
                    name: LStr::new("30 Doradus (Tarantula)", "30 Doradus (Tarantula)"),
                    glyph: '✦',
                    color: [255, 140, 170],
                    pos: model
                        .poi_orbit(PoiOrbitKey::Tarantula)
                        .map(SubPos::Recorded)
                        .unwrap_or(local(1.1, 0.0, 0.05)),
                },
                sub("SN 1987A", "SN 1987A", '✷', [255, 220, 180], local(0.9, 2.0, 0.05)),
                sub(
                    "NGC 1850 (young cluster)",
                    "NGC 1850 (gugus muda)",
                    '◦',
                    [180, 200, 255],
                    local(1.5, 4.2, 0.04),
                ),
            ],
            facts: PoiFacts {
                mass: "≈ 1,4×10¹¹ M☉ (total)",
                distance: LStr::new("≈ 50 kpc (163,000 ly)", "≈ 50 kpc (163.000 tc)"),
                discovery: LStr::new(
                    "Known to southern skywatchers since antiquity; Magellan's log, 1519",
                    "Dikenal pengamat langit selatan sejak purba; catatan Magellan, 1519",
                ),
                description: LStr::new(
                    "The Milky Way's largest satellite: a barred dwarf disk galaxy. It hosts the Tarantula Nebula (30 Doradus) — the most furious star factory in the Local Group — and supernova SN 1987A.",
                    "Satelit terbesar Bimasakti: galaksi katai berpiringan dengan batang. Rumah Nebula Tarantula (30 Doradus) — pabrik bintang paling ganas di Grup Lokal — dan supernova SN 1987A.",
                ),
            },
        },
        Poi {
            name: LStr::new("Small Magellanic Cloud", "Awan Magellan Kecil"),
            kind: PoiKind::Satellite,
            orbit: None,
            anchor: AnchorId::Sat2,
            offset: Vec3::ZERO,
            zoom_factor: 5.0,
            marker: Some('◇'),
            subs: vec![
                sub(
                    "NGC 346 (HII region)",
                    "NGC 346 (region HII)",
                    '✦',
                    [255, 150, 170],
                    local(0.45, 0.8, 0.12),
                ),
                sub(
                    "NGC 121 (oldest cluster)",
                    "NGC 121 (gugus tertua)",
                    '◦',
                    [255, 210, 150],
                    local(0.8, 2.9, 0.07),
                ),
                sub("HD 5980", "HD 5980", '•', [190, 210, 255], local(0.3, 5.1, 0.2)),
            ],
            facts: PoiFacts {
                mass: "≈ 7×10⁹ M☉",
                distance: LStr::new("≈ 61 kpc (200,000 ly)", "≈ 61 kpc (200.000 tc)"),
                discovery: LStr::new(
                    "Known to southern skywatchers since antiquity; Magellan's log, 1519",
                    "Dikenal pengamat langit selatan sejak purba; catatan Magellan, 1519",
                ),
                description: LStr::new(
                    "A gas-rich irregular dwarf, warped by tides from the LMC and the Milky Way. The Magellanic Bridge — a stream of gas and stars — links it to its larger sibling.",
                    "Katai irregular kaya gas, terpelintir pasang-surut LMC dan Bimasakti. Jembatan Magellan — arus gas dan bintang — menautkannya ke saudara besarnya.",
                ),
            },
        },
        Poi {
            name: LStr::new("Central Bar", "Batang Pusat"),
            kind: PoiKind::Bar,
            orbit: None,
            anchor: AnchorId::Core,
            offset: Vec3::ZERO,
            zoom_factor: 1.3,
            marker: None,
            subs: vec![
                // ujung batang ikut presesi pola — persis rotasi bar di generator
                sub(
                    "Bar end (ansa)",
                    "Ujung batang (ansa)",
                    '•',
                    [255, 210, 160],
                    local(4.6, BAR_ANGLE, spec.phys.pattern_omega),
                ),
                sub(
                    "Bar end (ansa)",
                    "Ujung batang (ansa)",
                    '•',
                    [255, 210, 160],
                    local(4.6, BAR_ANGLE + PI, spec.phys.pattern_omega),
                ),
                sub(
                    "Molecular ring 4.7 kpc",
                    "Cincin molekul 4,7 kpc",
                    '✧',
                    [160, 190, 255],
                    local(4.7, BAR_ANGLE + FRAC_PI_2, 0.03),
                ),
            ],
            facts: PoiFacts {
                mass: "—",
                distance: LStr::new(
                    "half-length ≈ 5 kpc, tilted ~27° to our sightline",
                    "setengah-panjang ≈ 5 kpc, miring ~27° dari garis pandang",
                ),
                discovery: LStr::new(
                    "Mapped in infrared (COBE/DIRBE 1990s, 2MASS)",
                    "Terpetakan inframerah (COBE/DIRBE 1990-an, 2MASS)",
                ),
                description: LStr::new(
                    "The Milky Way is a barred spiral (SBbc): a boxy, peanut-shaped bar of old stars spans its center, funneling gas inward and anchoring the great spiral arms.",
                    "Bimasakti adalah spiral berbatang (SBbc): batang bintang tua berbentuk kotak-kacang membentang di pusatnya, menyalurkan gas ke dalam dan menambat lengan-lengan spiral besar.",
                ),
            },
        },
    ]
}

fn andromeda_catalog(spec: &GalaxySpec, model: &GalaxyModel) -> Vec<Poi> {
    vec![
        Poi {
            name: LStr::new("M31* (core)", "M31* (inti)"),
            kind: PoiKind::Smbh,
            orbit: None,
            anchor: AnchorId::Core,
            offset: Vec3::ZERO,
            zoom_factor: 30.0,
            marker: Some('✚'),
            subs: vec![
                sub(
                    "P3 (blue disk)",
                    "P3 (piringan biru)",
                    '•',
                    [170, 200, 255],
                    local(0.05, 0.4, 0.6),
                ),
                sub(
                    "P1 (bright nucleus)",
                    "P1 (nukleus terang)",
                    '•',
                    [255, 220, 170],
                    local(0.09, 2.6, 0.32),
                ),
                sub("P2", "P2", '•', [255, 200, 150], local(0.13, 5.0, 0.25)),
            ],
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
            name: LStr::new("NGC 206", "NGC 206"),
            kind: PoiKind::StarCloud,
            orbit: model.poi_orbit(PoiOrbitKey::Ngc206),
            anchor: AnchorId::Core,
            offset: Vec3::new(11.5, 0.0, 0.0),
            zoom_factor: 8.0,
            marker: Some('✦'),
            subs: vec![
                sub(
                    "Hottest OB stars",
                    "Bintang OB terpanas",
                    '•',
                    [190, 210, 255],
                    local(0.15, 0.5, 0.3),
                ),
                sub(
                    "Cepheid variable",
                    "Cepheid variabel",
                    '✧',
                    [255, 240, 200],
                    local(0.25, 2.7, 0.2),
                ),
                sub(
                    "HII region rim",
                    "Region HII tepi",
                    '✦',
                    [255, 150, 170],
                    local(0.35, 4.9, 0.15),
                ),
            ],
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
            name: LStr::new("Mayall II (G1)", "Mayall II (G1)"),
            kind: PoiKind::Globular,
            orbit: model.poi_orbit(PoiOrbitKey::MayallII),
            anchor: AnchorId::Core,
            offset: Vec3::new(22.0, 0.0, 3.0),
            zoom_factor: 25.0,
            marker: Some('◦'),
            subs: vec![
                sub(
                    "IMBH candidate ~20,000 M☉",
                    "Kandidat IMBH ~20.000 M☉",
                    '✚',
                    [255, 240, 200],
                    local(0.0, 0.0, 0.0),
                ),
                sub(
                    "Red giant",
                    "Raksasa merah",
                    '•',
                    [255, 150, 90],
                    local(0.08, 1.4, 0.35),
                ),
                sub(
                    "Blue straggler",
                    "Blue straggler",
                    '•',
                    [180, 210, 255],
                    local(0.12, 3.9, 0.3),
                ),
            ],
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
            name: LStr::new("M32", "M32"),
            kind: PoiKind::Satellite,
            orbit: None,
            anchor: AnchorId::Sat1,
            offset: Vec3::ZERO,
            zoom_factor: 10.0,
            marker: Some('◇'),
            subs: vec![
                sub(
                    "Central black hole (2.5M M☉)",
                    "Lubang hitam pusat (2,5 jt M☉)",
                    '✚',
                    [255, 240, 200],
                    local(0.0, 0.0, 0.0),
                ),
                sub(
                    "Compact nucleus",
                    "Nukleus kompak",
                    '•',
                    [255, 220, 180],
                    local(0.2, 1.1, 0.3),
                ),
                sub(
                    "AGB star",
                    "Bintang AGB",
                    '•',
                    [255, 170, 120],
                    local(0.4, 3.3, 0.18),
                ),
            ],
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
            name: LStr::new("M110 (NGC 205)", "M110 (NGC 205)"),
            kind: PoiKind::Satellite,
            orbit: None,
            anchor: AnchorId::Sat2,
            offset: Vec3::ZERO,
            zoom_factor: 6.0,
            marker: Some('◇'),
            subs: vec![
                sub(
                    "Central dust cloud",
                    "Awan debu pusat",
                    '✧',
                    [180, 160, 150],
                    local(0.25, 0.6, 0.15),
                ),
                sub(
                    "Globular G73",
                    "Gugus bola G73",
                    '◦',
                    [255, 210, 160],
                    local(0.8, 2.4, 0.08),
                ),
                sub(
                    "Young blue stars",
                    "Bintang biru muda",
                    '•',
                    [180, 210, 255],
                    local(0.35, 4.6, 0.2),
                ),
            ],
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
            name: LStr::new("PA-99-N2 b", "PA-99-N2 b"),
            kind: PoiKind::Exoplanet,
            orbit: model.poi_orbit(PoiOrbitKey::Pa99N2),
            anchor: AnchorId::Core,
            offset: Vec3::new(8.0, 0.0, 0.0),
            zoom_factor: 45.0,
            marker: Some('◆'),
            subs: vec![sub(
                "PA-99-N2 b (≈6.3 M♃)",
                "PA-99-N2 b (≈6,3 M♃)",
                '•',
                [200, 220, 255],
                local(0.05, 0.9, 0.35),
            )],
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
            name: LStr::new("10-kpc Ring", "Cincin 10 kpc"),
            kind: PoiKind::Ring,
            orbit: None,
            anchor: AnchorId::Core,
            offset: Vec3::ZERO,
            zoom_factor: 1.15,
            marker: None,
            subs: vec![
                // menyusuri cincin dengan kecepatan sudut kurva rotasi
                sub(
                    "M31-V1 (Hubble's Cepheid)",
                    "M31-V1 (Cepheid Hubble)",
                    '✧',
                    [255, 240, 200],
                    local(10.3, 0.8, spec.phys.omega(10.3)),
                ),
                sub(
                    "Star-forming knot",
                    "Knot pembentukan bintang",
                    '✦',
                    [255, 150, 170],
                    local(9.8, 3.5, spec.phys.omega(9.8)),
                ),
            ],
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
    use crate::galaxy::{all_specs, generate};

    #[test]
    fn catalogs_complete_and_bilingual() {
        for spec in all_specs() {
            let model = generate(&spec, 31, 5_000);
            let pois = catalog(&spec, &model);
            assert_eq!(pois.len(), 7, "{:?}", spec.kind);
            for p in &pois {
                assert!(!p.facts.mass.is_empty());
                assert!(!p.subs.is_empty(), "{} tanpa sub-objek", p.name.en);
                for l in [crate::i18n::Lang::En, crate::i18n::Lang::Id] {
                    assert!(!p.name.get(l).is_empty());
                    assert!(!p.facts.distance.get(l).is_empty(), "{}", p.name.get(l));
                    assert!(!p.facts.discovery.get(l).is_empty(), "{}", p.name.get(l));
                    assert!(!p.facts.description.get(l).is_empty(), "{}", p.name.get(l));
                    assert!(!kind_name(p.kind).get(l).is_empty());
                    for s in &p.subs {
                        assert!(!s.name.get(l).is_empty(), "{}", p.name.get(l));
                    }
                }
                assert!(p.zoom_factor > 0.0);
            }
            // objek yang ikut mengorbit harus dapat orbit tercatat dari generator
            assert!(
                pois.iter().filter(|p| p.orbit.is_some()).count() >= 3,
                "{:?}",
                spec.kind
            );
        }
    }

    #[test]
    fn world_pos_finite_over_time() {
        for spec in all_specs() {
            let model = generate(&spec, 31, 5_000);
            let pois = catalog(&spec, &model);
            for p in &pois {
                for t in [0.0_f32, 123.0, 4567.0, 100_000.0] {
                    let parent = p.world_pos(t, spec.phys.pattern_omega, &model.anchors);
                    assert!(parent.is_finite(), "{}", p.name.en);
                    for s in &p.subs {
                        let w = s.world_pos(parent, t, spec.phys.pattern_omega, &model.anchors);
                        assert!(w.is_finite(), "{} / {}", p.name.en, s.name.en);
                        // sub tetap dekat parent (radius artistik < 12 kpc)
                        assert!((w - parent).length() < 12.0, "{}", s.name.en);
                    }
                }
            }
        }
    }

    #[test]
    fn tarantula_sub_rides_generated_knot() {
        let spec = crate::galaxy::spec::spec(GalaxyKind::MilkyWay);
        let model = generate(&spec, 31, 5_000);
        assert!(model.poi_orbit(PoiOrbitKey::Tarantula).is_some());
        let pois = catalog(&spec, &model);
        let lmc = pois
            .iter()
            .find(|p| p.anchor == AnchorId::Sat1 && p.kind == PoiKind::Satellite)
            .unwrap();
        assert!(
            lmc.subs
                .iter()
                .any(|s| matches!(s.pos, SubPos::Recorded(_))),
            "30 Doradus harus memakai orbit tercatat"
        );
    }
}
