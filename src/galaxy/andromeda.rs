use rand::RngExt;
use rand_distr::{Distribution, Exp, Normal};

use super::generate::{Gen, sample_clipped, sample_mix};
use super::model::*;
use super::palette::{HII_PINK, kelvin_to_rgb};
use super::spec::GalaxySpec;

/// Resep populasi Andromeda (M31). Urutan penarikan RNG dipertahankan persis
/// dari implementasi satu-galaksi awal: seed lama = galaksi byte-identik.
pub(super) fn build(spec: &GalaxySpec, seed: u64, n: usize) -> GalaxyModel {
    let phys = &spec.phys;
    let twist = phys.twist_rad_per_kpc;
    let mut g = Gen::new(seed, n);
    let mut poi_orbits = Vec::new();

    let n_bulge = n * 22 / 100;
    let n_young = n * 17 / 100;
    let n_knots = n * 12 / 100;
    let n_dust = n * 8 / 100;
    let n_halo = n * 3 / 100;
    let n_m32 = n * 15 / 1000;
    let n_m110 = n * 15 / 1000;
    // sisa (≈32% + pembulatan) menjadi disk tua; -1 untuk bintang host PA-99-N2
    let n_disk = n - n_bulge - n_young - n_knots - n_dust - n_halo - n_m32 - n_m110 - 1;

    let exp_bulge = Exp::new(1.0 / 1.2).unwrap();
    let exp_disk = Exp::new(1.0 / phys.r_d).unwrap();
    let ring = Normal::new(10.5, 1.6).unwrap();
    let inner_arm = Normal::new(5.5, 0.8).unwrap();
    let dust_ring = Normal::new(9.0, 1.6).unwrap();

    // ── 1. Bulge: sferoid kuning hangat, orientasi acak (tanpa pola spiral) ──
    for _ in 0..n_bulge {
        let r = loop {
            let r: f32 = exp_bulge.sample(&mut g.rng);
            if r <= 3.5 {
                break r.max(0.03);
            }
        };
        let q = g.uniform(0.95, 1.0);
        let tilt = g.angle();
        let theta0 = g.angle();
        let z = g.n() * 0.55 * r;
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

    // ── 2. Disk tua: eksponensial, spiral halus ──
    for _ in 0..n_disk {
        let a = sample_clipped(&mut g, &exp_disk, phys.disk_r_min, phys.disk_r_max);
        let q = g.uniform(0.92, 0.98);
        let tilt = a * twist + g.n() * 0.25;
        g.push_disk_star(a, q, tilt, 0.35, (4800.0, 7200.0), (1, 3), phys.omega(a));
    }

    // ── Bintang host PA-99-N2 (kandidat eksoplanet) — dicatat untuk POI ──
    {
        let a = 8.0;
        let o = OrbitParams {
            a,
            b: a * 0.95,
            tilt: a * twist,
            theta0: g.angle(),
            omega: phys.omega(a),
            z: 0.05,
            anchor: AnchorId::Core,
        };
        g.push(
            o.a,
            0.95,
            o.tilt,
            o.theta0,
            o.omega,
            o.z,
            kelvin_to_rgb(9500.0),
            10,
            AnchorId::Core,
            false,
        );
        poi_orbits.push((PoiOrbitKey::Pa99N2, o));
    }

    // ── 3. Cincin/lengan muda biru-putih ──
    for _ in 0..n_young {
        let a = sample_mix(
            &mut g,
            0.8,
            &ring,
            &inner_arm,
            phys.disk_r_min,
            phys.disk_r_max,
        );
        let q = g.uniform(0.85, 0.92);
        let tilt = a * twist + g.n() * 0.10;
        g.push_disk_star(a, q, tilt, 0.15, (9000.0, 17000.0), (4, 8), phys.omega(a));
    }

    // ── 4. Knot: gugus muda + region HII, anggota kaku (ω induk bersama) ──
    {
        let mut remaining = n_knots;

        // Knot pertama = NGC 206 (awan bintang OB), lebih kaya & dicatat untuk POI.
        let ngc_members = (n_knots / 40).clamp(120, 800).min(remaining.max(1));
        let a_p = 11.5;
        let q_p = 0.88;
        let o = OrbitParams {
            a: a_p,
            b: a_p * q_p,
            tilt: a_p * twist + g.n() * 0.05,
            theta0: g.angle(),
            omega: phys.omega(a_p),
            z: 0.0,
            anchor: AnchorId::Core,
        };
        for _ in 0..ngc_members {
            let a = o.a + g.n() * 0.25;
            let theta0 = o.theta0 + g.n() * 0.03;
            let z = g.n() * 0.08;
            let t = g.uniform(12_000.0, 25_000.0);
            let w = g.rng.random_range(6..=10);
            g.push(
                a,
                q_p,
                o.tilt,
                theta0,
                o.omega,
                z,
                kelvin_to_rgb(t),
                w,
                AnchorId::Core,
                false,
            );
        }
        poi_orbits.push((PoiOrbitKey::Ngc206, o));
        remaining -= ngc_members;

        while remaining > 0 {
            let a_p = sample_mix(
                &mut g,
                0.8,
                &ring,
                &inner_arm,
                phys.disk_r_min,
                phys.disk_r_max,
            );
            let q_p = g.uniform(0.85, 0.92);
            let tilt_p = a_p * twist + g.n() * 0.08;
            let theta0_p = g.angle();
            let omega_p = phys.omega(a_p);
            let z_p = g.n() * 0.1;
            let is_blue = g.rng.random_bool(0.78);
            let size = (g.rng.random_range(50..=150) as usize).min(remaining);
            for _ in 0..size {
                let a = a_p + g.n() * 0.15;
                let theta0 = theta0_p + g.n() * 0.02;
                let z = z_p + g.n() * 0.05;
                let (rgb, w) = if is_blue {
                    (
                        kelvin_to_rgb(g.uniform(12_000.0, 20_000.0)),
                        g.rng.random_range(4..=10),
                    )
                } else {
                    // region HII: pink Hα dengan sedikit variasi, lebih redup dari gugus biru
                    let j = g.rng.random_range(0..20) as i16;
                    let rgb = [
                        HII_PINK[0],
                        (HII_PINK[1] as i16 + j - 10).clamp(0, 255) as u8,
                        (HII_PINK[2] as i16 + j - 10).clamp(0, 255) as u8,
                    ];
                    (rgb, g.rng.random_range(3..=6))
                };
                g.push(
                    a,
                    q_p,
                    tilt_p,
                    theta0,
                    omega_p,
                    z,
                    rgb,
                    w,
                    AnchorId::Core,
                    false,
                );
            }
            remaining -= size;
        }
    }

    // ── 5. Debu: jalur gelap di tepi dalam cincin (offset tilt −6°) ──
    for _ in 0..n_dust {
        let a = loop {
            let r = if g.rng.random_bool(0.7) {
                dust_ring.sample(&mut g.rng)
            } else {
                exp_disk.sample(&mut g.rng)
            };
            if (1.0..=20.0).contains(&r) {
                break r;
            }
        };
        let q = g.uniform(0.88, 0.94);
        let tilt = a * twist - 6.0_f32.to_radians() + g.n() * 0.08;
        let theta0 = g.angle();
        let z = g.n() * 0.12;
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

    // ── 6. Halo + gugus bola ──
    {
        let mut remaining = n_halo;

        // 12 gugus bola: blob rapat kaku; yang pertama = Mayall II (G1), dicatat.
        for gi in 0..12 {
            if remaining == 0 {
                break;
            }
            let members = (g.rng.random_range(40..=80)).min(remaining as u32) as usize;
            let (a_c, z_c) = if gi == 0 {
                (22.0, 3.0)
            } else {
                let a = g.uniform(5.0, 25.0);
                (a, g.n() * 0.25 * a)
            };
            let theta0_c = g.angle();
            let tilt_c = g.angle();
            let omega_c = phys.omega(a_c);
            if gi == 0 {
                poi_orbits.push((
                    PoiOrbitKey::MayallII,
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
        let (s_min, s_max) = (5.0_f32.powf(-0.5), 30.0_f32.powf(-0.5));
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

    // ── 7. M32: eliptis kompak kuning (anchor 1) ──
    for _ in 0..n_m32 {
        let a = g.n().abs() * 0.35 + 0.02;
        let tilt = g.angle();
        let theta0 = g.angle();
        // dinamika internal satelit lebih cepat daripada kurva rotasi M31 lokal
        let om = phys.omega(a) * 4.0;
        let z = g.n() * 0.3 * (1.0 + a);
        let t = g.uniform(4300.0, 5200.0);
        let w = g.rng.random_range(2..=4);
        g.push(
            a,
            1.0,
            tilt,
            theta0,
            om,
            z,
            kelvin_to_rgb(t),
            w,
            AnchorId::Sat1,
            false,
        );
    }

    // ── 8. M110: eliptis katai redup memanjang (anchor 2) ──
    {
        let shared_tilt = g.angle();
        for _ in 0..n_m110 {
            let a = g.n().abs() * 0.85 + 0.02;
            let theta0 = g.angle();
            let om = phys.omega(a) * 2.0;
            let z = g.n() * 0.5;
            let t = g.uniform(4600.0, 5600.0);
            let w = g.rng.random_range(1..=2);
            g.push(
                a,
                0.75,
                shared_tilt,
                theta0,
                om,
                z,
                kelvin_to_rgb(t),
                w,
                AnchorId::Sat2,
                false,
            );
        }
    }

    // Genapkan ke jumlah persis (pembulatan pembagian) dengan disk tua.
    while g.stars.len() < n {
        let a = sample_clipped(&mut g, &exp_disk, phys.disk_r_min, phys.disk_r_max);
        let q = g.uniform(0.92, 0.98);
        let tilt = a * twist + g.n() * 0.25;
        g.push_disk_star(a, q, tilt, 0.35, (4500.0, 6500.0), (1, 3), phys.omega(a));
    }
    g.stars.truncate(n);

    GalaxyModel {
        stars: g.stars,
        anchors: spec.anchors,
        poi_orbits,
    }
}
