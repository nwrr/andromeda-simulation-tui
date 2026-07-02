use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use rand_distr::{Distribution, Normal, StandardNormal};

use super::model::*;
use super::palette::kelvin_to_rgb;
use super::spec::{GalaxyKind, GalaxySpec};
use core::f32::consts::TAU;

/// RNG + akumulator bintang yang dipakai bersama semua resep galaksi.
pub(super) struct Gen {
    pub(super) rng: StdRng,
    pub(super) stars: Vec<StarGpu>,
}

impl Gen {
    pub(super) fn new(seed: u64, cap: usize) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed),
            stars: Vec::with_capacity(cap),
        }
    }

    pub(super) fn n(&mut self) -> f32 {
        self.rng.sample(StandardNormal)
    }

    pub(super) fn uniform(&mut self, lo: f32, hi: f32) -> f32 {
        self.rng.random_range(lo..hi)
    }

    pub(super) fn angle(&mut self) -> f32 {
        self.rng.random_range(0.0..TAU)
    }

    #[allow(clippy::too_many_arguments)] // satu parameter per field StarGpu
    pub(super) fn push(
        &mut self,
        a: f32,
        q: f32,
        tilt: f32,
        theta0: f32,
        omega: f32,
        z: f32,
        rgb: [u8; 3],
        weight: u32,
        anchor: AnchorId,
        dust: bool,
    ) {
        let mut flags = anchor as u32;
        if dust {
            flags |= FLAG_DUST;
        }
        self.stars.push(StarGpu {
            a,
            b: a * q,
            tilt,
            theta0,
            omega,
            z,
            color: StarGpu::pack_color(rgb, weight),
            flags,
        });
    }

    #[allow(clippy::too_many_arguments)] // parameter fisik per bintang apa adanya
    pub(super) fn push_disk_star(
        &mut self,
        a: f32,
        q: f32,
        tilt: f32,
        z_sigma: f32,
        kelvin: (f32, f32),
        w: (u32, u32),
        omega: f32,
    ) {
        let t = self.uniform(kelvin.0, kelvin.1);
        let weight = self.rng.random_range(w.0..=w.1);
        let theta0 = self.angle();
        let z = self.n() * z_sigma;
        self.push(
            a,
            q,
            tilt,
            theta0,
            omega,
            z,
            kelvin_to_rgb(t),
            weight,
            AnchorId::Core,
            false,
        );
    }
}

/// Sampel distribusi, tolak-ulang sampai masuk [lo, hi].
pub(super) fn sample_clipped(
    g: &mut Gen,
    dist: &impl Distribution<f32>,
    lo: f32,
    hi: f32,
) -> f32 {
    loop {
        let r = dist.sample(&mut g.rng);
        if (lo..=hi).contains(&r) {
            return r;
        }
    }
}

/// Sampel campuran dua Normal (peluang `p` memilih `d1`), di-clip [lo, hi].
pub(super) fn sample_mix(
    g: &mut Gen,
    p: f64,
    d1: &Normal<f32>,
    d2: &Normal<f32>,
    lo: f32,
    hi: f32,
) -> f32 {
    loop {
        let r = if g.rng.random_bool(p) {
            d1.sample(&mut g.rng)
        } else {
            d2.sample(&mut g.rng)
        };
        if (lo..=hi).contains(&r) {
            return r;
        }
    }
}

/// Bangun model galaksi secara deterministik dari (spec, seed, jumlah bintang).
pub fn generate(spec: &GalaxySpec, seed: u64, n_stars: u32) -> GalaxyModel {
    let n = n_stars.max(1000) as usize;
    match spec.kind {
        GalaxyKind::MilkyWay => super::milky_way::build(spec, seed, n),
        GalaxyKind::Andromeda => super::andromeda::build(spec, seed, n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::spec::all_specs;

    #[test]
    fn deterministic_and_exact_count_all_galaxies() {
        for spec in all_specs() {
            let m1 = generate(&spec, 31, 20_000);
            let m2 = generate(&spec, 31, 20_000);
            assert_eq!(m1.stars.len(), 20_000, "{:?}", spec.kind);
            assert_eq!(
                bytemuck::cast_slice::<_, u8>(&m1.stars),
                bytemuck::cast_slice::<_, u8>(&m2.stars),
                "{:?}",
                spec.kind
            );
        }
    }

    #[test]
    fn weights_within_overflow_budget() {
        for spec in all_specs() {
            let m = generate(&spec, 7, 30_000);
            assert!(
                m.stars
                    .iter()
                    .all(|s| (1..=MAX_WEIGHT).contains(&s.weight())),
                "{:?}",
                spec.kind
            );
        }
    }

    #[test]
    fn poi_orbits_recorded() {
        let by_kind = |k: GalaxyKind| generate(&crate::galaxy::spec::spec(k), 31, 10_000);

        let m31 = by_kind(GalaxyKind::Andromeda);
        assert!(m31.poi_orbit(PoiOrbitKey::Ngc206).is_some());
        assert!(m31.poi_orbit(PoiOrbitKey::MayallII).is_some());
        assert!(m31.poi_orbit(PoiOrbitKey::Pa99N2).is_some());

        let mw = by_kind(GalaxyKind::MilkyWay);
        assert!(mw.poi_orbit(PoiOrbitKey::Sun).is_some());
        assert!(mw.poi_orbit(PoiOrbitKey::OrionNebula).is_some());
        assert!(mw.poi_orbit(PoiOrbitKey::OmegaCen).is_some());
        // Nebula Orion dekat orbit Matahari (satu lengan, fase berdampingan)
        let sun = mw.poi_orbit(PoiOrbitKey::Sun).unwrap();
        let orion = mw.poi_orbit(PoiOrbitKey::OrionNebula).unwrap();
        assert!((sun.a - orion.a).abs() < 0.5);
        assert!((sun.theta0 - orion.theta0).abs() < 0.2);
    }

    #[test]
    fn radii_finite_and_positive() {
        for spec in all_specs() {
            let m = generate(&spec, 3, 15_000);
            for s in &m.stars {
                assert!(s.a.is_finite() && s.a > 0.0 && s.a < 40.0);
                assert!(s.b.is_finite() && s.b > 0.0);
                assert!(s.z.is_finite() && s.z.abs() < 35.0);
            }
        }
    }

    #[test]
    fn milky_way_has_bar_and_satellites() {
        let spec = crate::galaxy::spec::spec(GalaxyKind::MilkyWay);
        let m = generate(&spec, 31, 20_000);
        // batang: cukup banyak bintang inti dengan elips lonjong (q < 0.55)
        let bar = m
            .stars
            .iter()
            .filter(|s| s.flags & FLAG_ANCHOR_MASK == 0 && s.a > 0.3 && s.b / s.a < 0.55)
            .count();
        assert!(bar > 1_000, "bar stars = {bar}");
        let sat1 = m
            .stars
            .iter()
            .filter(|s| s.flags & FLAG_ANCHOR_MASK == AnchorId::Sat1 as u32)
            .count();
        let sat2 = m
            .stars
            .iter()
            .filter(|s| s.flags & FLAG_ANCHOR_MASK == AnchorId::Sat2 as u32)
            .count();
        assert!(sat1 > sat2 && sat2 > 50, "LMC={sat1} SMC={sat2}");
    }
}
