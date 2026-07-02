use rand::RngExt;
use rand_distr::{Distribution, Exp, Normal};

use super::generate::{Gen, sample_clipped, sample_mix};
use super::model::*;
use super::palette::{HII_PINK, kelvin_to_rgb};
use super::spec::GalaxySpec;

/// Sudut batang pusat terhadap sumbu x model (≈26°); berotasi kaku lewat
/// presesi pattern_omega karena seluruh tilt anchor-inti ikut berpresesi.
/// Dipakai juga poi.rs untuk menempatkan sub-marker ujung batang (ansae).
pub(crate) const BAR_ANGLE: f32 = 0.45;

/// Resep populasi Bimasakti: spiral berbatang SBbc — batang pusat + bulge
/// klasik kecil, cincin molekul ~4,7 kpc, dua lengan besar
/// (Scutum–Centaurus/Perseus dari elips q rendah), Matahari di 8,2 kpc,
/// satelit LMC (dengan 30 Doradus) & SMC.
pub(super) fn build(spec: &GalaxySpec, seed: u64, n: usize) -> GalaxyModel {
    let phys = &spec.phys;
    let twist = phys.twist_rad_per_kpc;
    let mut g = Gen::new(seed, n);
    let mut poi_orbits = Vec::new();

    let n_bar = n * 12 / 100;
    let n_bulge = n * 8 / 100;
    let n_young = n * 16 / 100;
    let n_knots = n * 11 / 100;
    let n_dust = n * 8 / 100;
    let n_halo = n * 3 / 100;
    let n_lmc = n * 25 / 1000;
    let n_smc = n * 12 / 1000;
    // sisa (≈38% + pembulatan) menjadi disk tua; -1 untuk Matahari
    let n_disk = n - n_bar - n_bulge - n_young - n_knots - n_dust - n_halo - n_lmc - n_smc - 1;

    let exp_bulge = Exp::new(1.0 / 0.7).unwrap();
    let exp_disk = Exp::new(1.0 / phys.r_d).unwrap();
    let mol_ring = Normal::new(4.7, 0.9).unwrap();
    let arms = Normal::new(9.0, 2.2).unwrap();
    let dust_lane = Normal::new(5.0, 1.5).unwrap();

    // ── 1. Batang pusat: elips lonjong dengan orientasi seragam = bar kaku ──
    for _ in 0..n_bar {
        let a = (g.n().abs() * 1.6 + 0.4).min(4.8);
        let q = g.uniform(0.35, 0.5);
        let tilt = BAR_ANGLE + g.n() * 0.06;
        let theta0 = g.angle();
        let z = g.n() * 0.25 * (0.4 + a / 5.0);
        let t = g.uniform(3800.0, 5200.0);
        let w = g.rng.random_range(2..=5);
        g.push(
            a,
            q,
            tilt,
            theta0,
            phys.omega(a),
            z,
            kelvin_to_rgb(t),
            w,
            AnchorId::Core,
            false,
        );
    }

    // ── 2. Bulge klasik kecil: sferoid kuning hangat di dalam batang ──
    for _ in 0..n_bulge {
        let r = loop {
            let r: f32 = exp_bulge.sample(&mut g.rng);
            if r <= 2.0 {
                break r.max(0.03);
            }
        };
        let q = g.uniform(0.9, 1.0);
        let tilt = g.angle();
        let theta0 = g.angle();
        let z = g.n() * 0.5 * r;
        let t = g.uniform(4200.0, 5400.0);
        let w = g.rng.random_range(2..=5);
        g.push(
            r,
            q,
            tilt,
            theta0,
            phys.omega(r),
            z,
            kelvin_to_rgb(t),
            w,
            AnchorId::Core,
            false,
        );
    }

    // ── 3. Disk tua: eksponensial R_D 2,6 kpc, spiral halus ──
    for _ in 0..n_disk {
        let a = sample_clipped(&mut g, &exp_disk, phys.disk_r_min, phys.disk_r_max);
        let q = g.uniform(0.90, 0.97);
        let tilt = a * twist + g.n() * 0.25;
        g.push_disk_star(a, q, tilt, 0.3, (4500.0, 7000.0), (1, 3), phys.omega(a));
    }

    // ── Matahari: bintang G2V di 8,2 kpc — dicatat untuk POI ──
    let sun_theta0;
    {
        let a = 8.2;
        let o = OrbitParams {
            a,
            b: a * 0.97,
            tilt: a * twist,
            theta0: g.angle(),
            omega: phys.omega(a),
            z: 0.015,
            anchor: AnchorId::Core,
        };
        sun_theta0 = o.theta0;
        g.push(
            o.a,
            0.97,
            o.tilt,
            o.theta0,
            o.omega,
            o.z,
            kelvin_to_rgb(5778.0),
            10,
            AnchorId::Core,
            false,
        );
        poi_orbits.push((PoiOrbitKey::Sun, o));
    }

    // ── 4. Populasi muda biru: cincin molekul 4,7 kpc + lengan lebar ──
    for _ in 0..n_young {
        let a = sample_mix(
            &mut g,
            0.25,
            &mol_ring,
            &arms,
            phys.disk_r_min,
            phys.disk_r_max,
        );
        let q = g.uniform(0.78, 0.88);
        let tilt = a * twist + g.n() * 0.10;
        g.push_disk_star(a, q, tilt, 0.12, (9000.0, 18000.0), (4, 8), phys.omega(a));
    }

    // ── 5. Knot: gugus muda + region HII, anggota kaku (ω induk bersama) ──
    {
        let mut remaining = n_knots;

        // Knot pertama = Nebula Orion (M42): region HII dekat orbit Matahari.
        let orion_members = (n_knots / 50).clamp(80, 400).min(remaining.max(1));
        let a_p = 8.3;
        let q_p = 0.9;
        let o = OrbitParams {
            a: a_p,
            b: a_p * q_p,
            tilt: a_p * twist + g.n() * 0.04,
            theta0: sun_theta0 + 0.05,
            omega: phys.omega(a_p),
            z: 0.02,
            anchor: AnchorId::Core,
        };
        for _ in 0..orion_members {
            let a = o.a + g.n() * 0.12;
            let theta0 = o.theta0 + g.n() * 0.015;
            let z = o.z + g.n() * 0.04;
            let (rgb, w) = if g.rng.random_bool(0.3) {
                // gugus Trapezium: bintang O/B panas di jantung nebula
                (
                    kelvin_to_rgb(g.uniform(15_000.0, 30_000.0)),
                    g.rng.random_range(5..=9),
                )
            } else {
                let j = g.rng.random_range(0..20) as i16;
                let rgb = [
                    HII_PINK[0],
                    (HII_PINK[1] as i16 + j - 10).clamp(0, 255) as u8,
                    (HII_PINK[2] as i16 + j - 10).clamp(0, 255) as u8,
                ];
                (rgb, g.rng.random_range(4..=7))
            };
            g.push(a, q_p, o.tilt, theta0, o.omega, z, rgb, w, AnchorId::Core, false);
        }
        poi_orbits.push((PoiOrbitKey::OrionNebula, o));
        remaining -= orion_members;

        while remaining > 0 {
            let a_p = sample_mix(
                &mut g,
                0.25,
                &mol_ring,
                &arms,
                phys.disk_r_min,
                phys.disk_r_max,
            );
            let q_p = g.uniform(0.78, 0.88);
            let tilt_p = a_p * twist + g.n() * 0.08;
            let theta0_p = g.angle();
            let omega_p = phys.omega(a_p);
            let z_p = g.n() * 0.08;
            let is_blue = g.rng.random_bool(0.75);
            let size = (g.rng.random_range(50..=150) as usize).min(remaining);
            for _ in 0..size {
                let a = a_p + g.n() * 0.12;
                let theta0 = theta0_p + g.n() * 0.02;
                let z = z_p + g.n() * 0.04;
                let (rgb, w) = if is_blue {
                    (
                        kelvin_to_rgb(g.uniform(12_000.0, 20_000.0)),
                        g.rng.random_range(4..=10),
                    )
                } else {
                    let j = g.rng.random_range(0..20) as i16;
                    let rgb = [
                        HII_PINK[0],
                        (HII_PINK[1] as i16 + j - 10).clamp(0, 255) as u8,
                        (HII_PINK[2] as i16 + j - 10).clamp(0, 255) as u8,
                    ];
                    (rgb, g.rng.random_range(3..=6))
                };
                g.push(a, q_p, tilt_p, theta0, omega_p, z, rgb, w, AnchorId::Core, false);
            }
            remaining -= size;
        }
    }

    // ── 6. Debu: jalur gelap sepanjang lengan & tepi batang (offset −6°) ──
    for _ in 0..n_dust {
        let a = loop {
            let r = if g.rng.random_bool(0.6) {
                dust_lane.sample(&mut g.rng)
            } else {
                exp_disk.sample(&mut g.rng)
            };
            if (1.0..=14.0).contains(&r) {
                break r;
            }
        };
        let q = g.uniform(0.85, 0.93);
        let tilt = a * twist - 6.0_f32.to_radians() + g.n() * 0.08;
        let theta0 = g.angle();
        let z = g.n() * 0.1;
        let w = g.rng.random_range(4..=10);
        g.push(
            a,
            q,
            tilt,
            theta0,
            phys.omega(a),
            z,
            [0, 0, 0],
            w,
            AnchorId::Core,
            true,
        );
    }

    // ── 7. Halo + gugus bola ──
    {
        let mut remaining = n_halo;

        // 12 gugus bola; yang pertama = Omega Centauri (NGC 5139), dicatat.
        for gi in 0..12 {
            if remaining == 0 {
                break;
            }
            let members = (g.rng.random_range(40..=80)).min(remaining as u32) as usize;
            let (a_c, z_c) = if gi == 0 {
                (6.4, 2.5)
            } else {
                let a = g.uniform(4.0, 22.0);
                (a, g.n() * 0.3 * a)
            };
            let theta0_c = g.angle();
            let tilt_c = g.angle();
            let omega_c = phys.omega(a_c);
            if gi == 0 {
                poi_orbits.push((
                    PoiOrbitKey::OmegaCen,
                    OrbitParams {
                        a: a_c,
                        b: a_c,
                        tilt: tilt_c,
                        theta0: theta0_c,
                        omega: omega_c,
                        z: z_c,
                        anchor: AnchorId::Core,
                    },
                ));
            }
            for _ in 0..members {
                let a = (a_c + g.n() * 0.05).max(0.1);
                let theta0 = theta0_c + g.n() * (0.06 / a_c);
                let z = z_c + g.n() * 0.05;
                let t = g.uniform(4000.0, 5200.0);
                let w = g.rng.random_range(2..=4);
                g.push(
                    a,
                    1.0,
                    tilt_c,
                    theta0,
                    omega_c,
                    z,
                    kelvin_to_rgb(t),
                    w,
                    AnchorId::Core,
                    false,
                );
            }
            remaining -= members;
        }

        // Bintang halo tersebar: hukum pangkat r^-3.5 (p(r) ∝ r^-1.5), sferis.
        let (s_min, s_max) = (4.0_f32.powf(-0.5), 26.0_f32.powf(-0.5));
        for _ in 0..remaining {
            let u: f32 = g.rng.random();
            let r = (s_min - u * (s_min - s_max)).powi(-2);
            let cos_phi = g.uniform(-1.0, 1.0);
            let z = r * cos_phi;
            let a = (r * (1.0 - cos_phi * cos_phi).sqrt()).max(0.3);
            let tilt = g.angle();
            let theta0 = g.angle();
            let t = g.uniform(4000.0, 5000.0);
            let w = g.rng.random_range(1..=2);
            g.push(
                a,
                1.0,
                tilt,
                theta0,
                phys.omega(a),
                z,
                kelvin_to_rgb(t),
                w,
                AnchorId::Core,
                false,
            );
        }
    }

    // ── 8. LMC: katai irregular berbatang + knot 30 Doradus (anchor 1) ──
    {
        let lmc_tilt = g.angle();
        let n_dor = n_lmc * 8 / 100;
        let n_lbar = (n_lmc - n_dor) * 3 / 5;
        let n_spread = n_lmc - n_dor - n_lbar;

        // batang LMC: elips q rendah dengan orientasi bersama
        for _ in 0..n_lbar {
            let a = g.n().abs() * 0.9 + 0.02;
            let theta0 = g.angle();
            let om = phys.omega(a) * 3.0;
            let z = g.n() * 0.25;
            let (rgb, w) = if g.rng.random_bool(0.35) {
                (
                    kelvin_to_rgb(g.uniform(9_000.0, 15_000.0)),
                    g.rng.random_range(3..=6),
                )
            } else {
                (
                    kelvin_to_rgb(g.uniform(4_500.0, 5_500.0)),
                    g.rng.random_range(1..=3),
                )
            };
            g.push(a, 0.5, lmc_tilt, theta0, om, z, rgb, w, AnchorId::Sat1, false);
        }

        // sebaran irregular di sekeliling batang
        for _ in 0..n_spread {
            let a = g.n().abs() * 1.4 + 0.05;
            let tilt = g.angle();
            let theta0 = g.angle();
            let om = phys.omega(a) * 3.0;
            let z = g.n() * 0.35;
            let (rgb, w) = if g.rng.random_bool(0.3) {
                (
                    kelvin_to_rgb(g.uniform(9_000.0, 15_000.0)),
                    g.rng.random_range(3..=6),
                )
            } else {
                (
                    kelvin_to_rgb(g.uniform(4_500.0, 5_500.0)),
                    g.rng.random_range(1..=3),
                )
            };
            g.push(a, 1.0, tilt, theta0, om, z, rgb, w, AnchorId::Sat1, false);
        }

        // 30 Doradus (Nebula Tarantula): knot HII pink terang di tepi batang
        let dor_theta0 = g.angle();
        let a_d = 1.1_f32;
        let om_d = phys.omega(a_d) * 3.0;
        poi_orbits.push((
            PoiOrbitKey::Tarantula,
            OrbitParams {
                a: a_d,
                b: a_d * 0.9,
                tilt: lmc_tilt,
                theta0: dor_theta0,
                omega: om_d,
                z: 0.0,
                anchor: AnchorId::Sat1,
            },
        ));
        for _ in 0..n_dor {
            let a = a_d + g.n() * 0.07;
            let theta0 = dor_theta0 + g.n() * 0.06;
            let z = g.n() * 0.06;
            let (rgb, w) = if g.rng.random_bool(0.25) {
                // R136: gugus super-bintang di jantung Tarantula
                (
                    kelvin_to_rgb(g.uniform(18_000.0, 30_000.0)),
                    g.rng.random_range(6..=10),
                )
            } else {
                let j = g.rng.random_range(0..20) as i16;
                let rgb = [
                    HII_PINK[0],
                    (HII_PINK[1] as i16 + j - 10).clamp(0, 255) as u8,
                    (HII_PINK[2] as i16 + j - 10).clamp(0, 255) as u8,
                ];
                (rgb, g.rng.random_range(4..=8))
            };
            g.push(a, 0.9, lmc_tilt, theta0, om_d, z, rgb, w, AnchorId::Sat1, false);
        }
    }

    // ── 9. SMC: katai irregular kecil memanjang, lebih redup (anchor 2) ──
    {
        let smc_tilt = g.angle();
        for _ in 0..n_smc {
            let a = g.n().abs() * 0.6 + 0.02;
            let theta0 = g.angle();
            let om = phys.omega(a) * 3.0;
            let z = g.n() * 0.4;
            let (rgb, w) = if g.rng.random_bool(0.3) {
                (
                    kelvin_to_rgb(g.uniform(8_000.0, 14_000.0)),
                    g.rng.random_range(2..=4),
                )
            } else {
                (
                    kelvin_to_rgb(g.uniform(4_500.0, 5_600.0)),
                    g.rng.random_range(1..=2),
                )
            };
            g.push(a, 0.6, smc_tilt, theta0, om, z, rgb, w, AnchorId::Sat2, false);
        }
    }

    // Genapkan ke jumlah persis (pembulatan pembagian) dengan disk tua.
    while g.stars.len() < n {
        let a = sample_clipped(&mut g, &exp_disk, phys.disk_r_min, phys.disk_r_max);
        let q = g.uniform(0.90, 0.97);
        let tilt = a * twist + g.n() * 0.25;
        g.push_disk_star(a, q, tilt, 0.3, (4500.0, 6500.0), (1, 3), phys.omega(a));
    }
    g.stars.truncate(n);

    GalaxyModel {
        stars: g.stars,
        anchors: spec.anchors,
        poi_orbits,
    }
}
