use glam::Vec3;
use rayon::prelude::*;

use super::SimBackend;
use super::tonemap::tonemap_pixel;
use crate::galaxy::model::{FLAG_ANCHOR_MASK, FLAG_DUST, StarGpu, Uniforms};
use crate::galaxy::orbit;

/// Backend CPU (rayon): matematika fixed-point identik dengan shader GPU,
/// akumulasi per-thread lalu direduksi, tonemap paralel per piksel.
pub struct CpuBackend {
    stars: Vec<StarGpu>,
    out: Vec<u8>,
    w: u32,
    h: u32,
}

impl CpuBackend {
    pub fn new(stars: Vec<StarGpu>) -> Self {
        Self {
            stars,
            out: Vec::new(),
            w: 0,
            h: 0,
        }
    }
}

/// Mirror `accumulate` di shader.wgsl.
#[inline]
fn accumulate_star(s: &StarGpu, u: &Uniforms, anchors: &[Vec3; 3], w: usize, buf: &mut [u32]) {
    let anchor = (s.flags & FLAG_ANCHOR_MASK) as usize;
    let world = orbit::eval(
        s.a,
        s.b,
        s.tilt,
        s.theta0,
        s.omega,
        s.z,
        anchor,
        u.time_myr,
        u.pattern_omega,
        anchors,
    );
    let vy = world.y * u.incl_cs[0] - world.z * u.incl_cs[1];
    let qx = world.x * u.pa_cs[0] - vy * u.pa_cs[1] - u.view_center[0];
    let qy = world.x * u.pa_cs[1] + vy * u.pa_cs[0] - u.view_center[1];
    let px = qx * u.zoom + u.screen[0] * 0.5;
    let py = qy * u.zoom * u.dust_k[3] + u.screen[1] * 0.5;
    if px < 0.0 || py < 0.0 || px >= u.screen[0] || py >= u.screen[1] {
        return;
    }
    let idx = (py as usize * w + px as usize) * 4;
    let weight = s.weight();
    if s.flags & FLAG_DUST != 0 {
        buf[idx + 3] += weight;
    } else {
        buf[idx] += (s.color & 0xff) * weight;
        buf[idx + 1] += ((s.color >> 8) & 0xff) * weight;
        buf[idx + 2] += ((s.color >> 16) & 0xff) * weight;
    }
}

impl SimBackend for CpuBackend {
    fn name(&self) -> String {
        format!("CPU: rayon {} threads", rayon::current_num_threads())
    }

    fn resize(&mut self, w: u32, h: u32) {
        self.w = w;
        self.h = h;
        self.out = vec![0; (w * h * 4) as usize];
    }

    fn render(&mut self, u: &Uniforms) -> anyhow::Result<&[u8]> {
        let (w, h) = (self.w as usize, self.h as usize);
        anyhow::ensure!(w > 0 && h > 0, "render sebelum resize");
        let len = w * h * 4;
        let anchors = [
            Vec3::from_slice(&u.anchors[0][..3]),
            Vec3::from_slice(&u.anchors[1][..3]),
            Vec3::from_slice(&u.anchors[2][..3]),
        ];

        let accum = self
            .stars
            .par_chunks(8192)
            .fold(
                || vec![0u32; len],
                |mut buf, chunk| {
                    for s in chunk {
                        accumulate_star(s, u, &anchors, w, &mut buf);
                    }
                    buf
                },
            )
            .reduce(
                || vec![0u32; len],
                |mut a, b| {
                    a.iter_mut().zip(&b).for_each(|(x, y)| *x += *y);
                    a
                },
            );

        self.out
            .par_chunks_exact_mut(4)
            .enumerate()
            .for_each(|(i, px)| {
                let o = tonemap_pixel(
                    accum[i * 4],
                    accum[i * 4 + 1],
                    accum[i * 4 + 2],
                    accum[i * 4 + 3],
                    u.exposure,
                    u.dust_k,
                    u.tonemap_denom,
                );
                px.copy_from_slice(&o);
            });

        Ok(&self.out)
    }
}
