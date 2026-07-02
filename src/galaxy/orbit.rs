use glam::{Vec2, Vec3};

use super::model::{OrbitParams, R_CORE, V_FLAT};

/// Kurva rotasi Andromeda (kpc/Myr): naik ~solid-body di inti, mendatar di luar.
pub fn rotation_velocity(r: f32) -> f32 {
    V_FLAT * (r / R_CORE).tanh()
}

/// Kecepatan sudut orbit (rad/Myr) pada radius r.
pub fn omega(r: f32) -> f32 {
    let r = r.max(0.05);
    rotation_velocity(r) / r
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
    use crate::galaxy::model::{AnchorId, PATTERN_OMEGA};
    use core::f32::consts::TAU;

    #[test]
    fn rotation_curve_rises_then_flattens() {
        assert!(rotation_velocity(1.0) < 0.4 * V_FLAT);
        assert!((rotation_velocity(20.0) - V_FLAT).abs() < 0.01 * V_FLAT);
        // monoton naik
        let mut prev = 0.0;
        for i in 1..300 {
            let v = rotation_velocity(i as f32 * 0.1);
            assert!(v >= prev);
            prev = v;
        }
    }

    #[test]
    fn period_at_ring_radius() {
        // periode di r=10 kpc ≈ 2π·r/v ≈ 246 Myr
        let p = TAU / omega(10.0);
        assert!((p - 246.0).abs() < 5.0, "period = {p}");
    }

    #[test]
    fn orbit_is_periodic_and_finite() {
        let anchors = [
            Vec3::ZERO,
            Vec3::new(1.0, -2.0, -3.5),
            Vec3::new(-6.0, 3.0, 8.0),
        ];
        for i in 0..40 {
            let a = 0.01 + i as f32 * 0.75; // 0.01 .. 30
            let o = OrbitParams {
                a,
                b: a * 0.9,
                tilt: a * 0.15,
                theta0: 1.3,
                omega: omega(a),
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
            let p2 = orbit_position(&o, 12_345.0, PATTERN_OMEGA, &anchors);
            assert!(p2.is_finite());
        }
    }
}
