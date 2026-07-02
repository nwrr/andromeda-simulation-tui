use glam::{Vec2, Vec3};

use super::model::OrbitParams;

/// Kurva rotasi galaksi (kpc/Myr): naik ~solid-body di inti, mendatar di luar.
/// `v_flat` dalam kpc/Myr, `r_core` radius transisi (kpc) — lihat GalaxyPhys.
pub fn rotation_velocity(r: f32, v_flat: f32, r_core: f32) -> f32 {
    v_flat * (r / r_core).tanh()
}

/// Kecepatan sudut orbit (rad/Myr) pada radius r.
pub fn omega(r: f32, v_flat: f32, r_core: f32) -> f32 {
    let r = r.max(0.05);
    rotation_velocity(r, v_flat, r_core) / r
}

/// Bungkus sudut ke [0, 2π) — menjaga presisi f32 untuk t besar; rumus persis
/// sama dengan versi WGSL (x - floor(x/τ)·τ) demi paritas GPU/CPU.
#[inline]
pub fn wrap_angle(x: f32) -> f32 {
    use core::f32::consts::TAU;
    x - (x / TAU).floor() * TAU
}

/// Posisi orbit density-wave pada waktu t — SATU-SATUNYA rumus posisi.
/// KEEP IN SYNC WITH render/shader.wgsl (fn accumulate).
///
/// θ = θ0 + ω·t; tilt_eff = tilt + pattern_ω·t (hanya anchor inti);
/// p = Rot2(tilt_eff)·(a·cosθ, b·sinθ); world = anchor + (p.x, p.y, z)
#[inline]
#[allow(clippy::too_many_arguments)] // parameter = field StarGpu apa adanya, mirror shader
pub fn eval(
    a: f32,
    b: f32,
    tilt: f32,
    theta0: f32,
    omega: f32,
    z: f32,
    anchor_idx: usize,
    t_myr: f32,
    pattern_omega: f32,
    anchors: &[Vec3; 3],
) -> Vec3 {
    let theta = wrap_angle(theta0 + omega * t_myr);
    let tilt_eff = if anchor_idx == 0 {
        wrap_angle(tilt + pattern_omega * t_myr)
    } else {
        tilt
    };
    let (st, ct) = theta.sin_cos();
    let p = Vec2::new(a * ct, b * st);
    let (s, c) = tilt_eff.sin_cos();
    let xy = Vec2::new(p.x * c - p.y * s, p.x * s + p.y * c);
    anchors[anchor_idx] + Vec3::new(xy.x, xy.y, z)
}

pub fn orbit_position(
    o: &OrbitParams,
    t_myr: f32,
    pattern_omega: f32,
    anchors: &[Vec3; 3],
) -> Vec3 {
    eval(
        o.a,
        o.b,
        o.tilt,
        o.theta0,
        o.omega,
        o.z,
        o.anchor as usize,
        t_myr,
        pattern_omega,
        anchors,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::model::AnchorId;
    use crate::galaxy::spec::{GalaxyKind, spec};
    use core::f32::consts::TAU;

    #[test]
    fn rotation_curve_rises_then_flattens() {
        for s in [spec(GalaxyKind::Andromeda), spec(GalaxyKind::MilkyWay)] {
            let (vf, rc) = (s.phys.v_flat(), s.phys.r_core);
            assert!(rotation_velocity(rc / 4.0, vf, rc) < 0.4 * vf);
            assert!((rotation_velocity(20.0, vf, rc) - vf).abs() < 0.01 * vf);
            // monoton naik
            let mut prev = 0.0;
            for i in 1..300 {
                let v = rotation_velocity(i as f32 * 0.1, vf, rc);
                assert!(v >= prev);
                prev = v;
            }
        }
    }

    #[test]
    fn period_at_ring_radius() {
        // M31: periode di r=10 kpc ≈ 2π·r/v ≈ 246 Myr
        let m31 = spec(GalaxyKind::Andromeda).phys;
        let p = TAU / omega(10.0, m31.v_flat(), m31.r_core);
        assert!((p - 246.0).abs() < 5.0, "period = {p}");
        // Bimasakti: satu "tahun galaksi" Matahari (r=8,2 kpc) ≈ 230 Myr
        let mw = spec(GalaxyKind::MilkyWay).phys;
        let p_sun = TAU / mw.omega(8.2);
        assert!((p_sun - 230.0).abs() < 8.0, "sun period = {p_sun}");
    }

    #[test]
    fn orbit_is_periodic_and_finite() {
        let s = spec(GalaxyKind::Andromeda);
        let anchors = s.anchors;
        for i in 0..40 {
            let a = 0.01 + i as f32 * 0.75; // 0.01 .. 30
            let o = OrbitParams {
                a,
                b: a * 0.9,
                tilt: a * 0.15,
                theta0: 1.3,
                omega: s.phys.omega(a),
                z: 0.2,
                anchor: AnchorId::Core,
            };
            let period = TAU / o.omega;
            // gunakan pattern_omega = 0 agar periodisitas eksak
            let p0 = orbit_position(&o, 0.0, 0.0, &anchors);
            let p1 = orbit_position(&o, period, 0.0, &anchors);
            assert!(p0.is_finite() && p1.is_finite());
            assert!((p0 - p1).length() < 1e-3 * a.max(1.0), "a={a}");
            // dengan presesi pola tetap finite
            let p2 = orbit_position(&o, 12_345.0, s.phys.pattern_omega, &anchors);
            assert!(p2.is_finite());
        }
    }
}
