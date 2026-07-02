use crate::galaxy::model::FIXED_NORM;

/// Tonemap asinh hue-preserving + ekstingsi debu, dari akumulasi fixed-point.
/// KEEP IN SYNC WITH render/shader.wgsl (fn tonemap).
#[inline]
pub fn tonemap_pixel(
    r: u32,
    g: u32,
    b: u32,
    d: u32,
    exposure: f32,
    dust_k: [f32; 4],
    denom: f32,
) -> [u8; 4] {
    let dn = d as f32 / 16.0;
    let c = [
        r as f32 * FIXED_NORM * (-dust_k[0] * dn).exp(),
        g as f32 * FIXED_NORM * (-dust_k[1] * dn).exp(),
        b as f32 * FIXED_NORM * (-dust_k[2] * dn).exp(),
    ];
    let l = c[0].max(c[1]).max(c[2]);
    if l <= 0.0 {
        return [0, 0, 0, 255];
    }
    let lt = ((exposure * l).asinh() / denom).clamp(0.0, 1.0);
    let k = lt / l;
    [
        ((c[0] * k).clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
        ((c[1] * k).clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
        ((c[2] * k).clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
        255,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::model::L_REF;

    const DK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

    fn denom(exposure: f32) -> f32 {
        (exposure * L_REF).asinh()
    }

    #[test]
    fn zero_input_is_black_not_nan() {
        assert_eq!(
            tonemap_pixel(0, 0, 0, 0, 1.0, DK, denom(1.0)),
            [0, 0, 0, 255]
        );
    }

    #[test]
    fn monotone_and_bounded() {
        let mut prev = 0u8;
        for raw in [1u32, 10, 100, 1_000, 10_000, 100_000, 10_000_000] {
            let px = tonemap_pixel(raw, raw, raw, 0, 1.0, DK, denom(1.0));
            assert!(px[0] >= prev);
            prev = px[0];
        }
        // jauh melampaui L_REF pun tetap <= 255 (di-clamp)
        let px = tonemap_pixel(u32::MAX, u32::MAX, u32::MAX, 0, 4.0, DK, denom(4.0));
        assert_eq!(px[0], 255);
    }

    #[test]
    fn hue_preserved() {
        // rasio r:g harus bertahan setelah tonemap (untuk piksel tak jenuh)
        let px = tonemap_pixel(2000, 1000, 500, 0, 1.0, DK, denom(1.0));
        let (r, g, b) = (px[0] as f32, px[1] as f32, px[2] as f32);
        assert!((r / g - 2.0).abs() < 0.1, "r/g = {}", r / g);
        assert!((g / b - 2.0).abs() < 0.1);
    }

    #[test]
    fn dust_darkens_and_reddens() {
        let dk = [0.06, 0.1, 0.16, 1.0];
        let clear = tonemap_pixel(5000, 5000, 5000, 0, 1.0, dk, denom(1.0));
        let dusty = tonemap_pixel(5000, 5000, 5000, 200, 1.0, dk, denom(1.0));
        assert!(dusty[0] < clear[0]);
        assert!(dusty[2] < dusty[0]); // biru teredam lebih kuat -> memerah
    }
}
