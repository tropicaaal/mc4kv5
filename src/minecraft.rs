use core::f64::consts::{FRAC_PI_2, TAU};

/// https://en.wikipedia.org/wiki/Xorshift
pub struct XorShift64(u64);

impl XorShift64 {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 7;
        x ^= x >> 9;
        self.0 = x;
        return self.0;
    }

    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() as f64) / (u64::MAX as f64)
    }
}

/// https://jsfiddle.net/uzMPU/
pub struct Minecraft<'a> {
    map: &'a mut [u8; Minecraft::MAP_SIZE],
    texmap: &'a mut [u32; Minecraft::TEXMAP_SIZE],
}

impl<'a> Minecraft<'a> {
    pub const MAP_SIZE: usize = 64 * 64 * 64;
    pub const TEXMAP_SIZE: usize = 16 * 16 * 3 * 16;

    pub fn new(
        seed: u64,
        map: &'a mut [u8; Minecraft::MAP_SIZE],
        texmap: &'a mut [u32; Minecraft::TEXMAP_SIZE],
    ) -> Self {
        let mut rng = XorShift64::new(seed);

        // texmap
        for i in 1usize..16 {
            let mut br = 255u32.saturating_sub((rng.next_f64() * 96.0) as u32);
            for y in 0usize..48 {
                for x in 0usize..16 {
                    let mut color: u32 = 0x966C4A;
                    if i == 4 {
                        color = 0x7F7F7F;
                    }
                    if i != 4 || (rng.next_f64() * 3.0) as u32 == 0 {
                        br = 255 - (rng.next_f64() * 96.0) as u32;
                    }

                    // grass
                    if i == 1 {
                        let threshold = (((x * x * 3 + x * 81) >> 2) & 3) + 18;
                        if y < threshold {
                            color = 0x6AAA40;
                        } else if y < threshold + 1 {
                            br = br * 2 / 3;
                        }
                    }

                    // wood
                    if i == 7 {
                        color = 0x675231;
                        if x > 0 && x < 15 && ((y > 0 && y < 15) || (y > 32 && y < 47)) {
                            color = 0xBC9862;
                            let xd = if x as i32 - 7 < 0 {
                                1 - (x as i32 - 7)
                            } else {
                                x as i32 - 7
                            } as u32;
                            let yd_raw = (y & 15) as i32 - 7;
                            let yd = if yd_raw < 0 { 1 - yd_raw } else { yd_raw } as u32;
                            let xd = xd.max(yd);
                            br =
                                196u32.saturating_sub((rng.next_f64() * 32.0) as u32) + xd % 3 * 32;
                        } else if (rng.next_f64() * 2.0) as u32 == 0 {
                            br = br * (150 - (x as u32 & 1) * 100) / 100;
                        }
                    }

                    // brick
                    if i == 5 {
                        color = 0xB53A15;
                        if (x + (y >> 2) * 4) % 8 == 0 || y % 4 == 0 {
                            color = 0xBCAFA5;
                        }
                    }

                    // water
                    if i == 9 {
                        color = 0x4040FF;
                    }

                    let mut brr = br;
                    if y >= 32 {
                        brr /= 2;
                    }

                    // leaves
                    if i == 8 {
                        color = 0x50D937;
                        if (rng.next_f64() * 2.0) as u32 == 0 {
                            color = 0;
                            brr = 255;
                        }
                    }

                    let col = (((color >> 16) & 0xff) * brr / 255) << 16
                        | (((color >> 8) & 0xff) * brr / 255) << 8
                        | ((color & 0xff) * brr / 255);

                    texmap[x + y * 16 + i * 256 * 3] = col;
                }
            }
        }

        // map
        for x in 0usize..64 {
            for y in 0usize..64 {
                for z in 0usize..64 {
                    let idx = z << 12 | y << 6 | x;
                    let yd = (y as f64 - 32.5) * 0.4;
                    let zd = (z as f64 - 32.5) * 0.4;
                    map[idx] = (rng.next_f64() * 16.0) as u8;
                    let radius = (yd * yd + zd * zd).sqrt().sqrt();
                    if rng.next_f64() > radius - 0.8 {
                        map[idx] = 0;
                    }
                }
            }
        }

        Self { map, texmap }
    }

    pub fn render(&self, framebuffer: &mut [u8], w: usize, h: usize, tick: u64) {
        let t = (tick % 10_000) as f64 / 10_000.0 * TAU;

        let x_rot = t.sin() * 0.4 + FRAC_PI_2;
        let y_rot = t.cos() * 0.4;

        let x_sin = x_rot.sin();
        let y_sin = y_rot.sin();
        let x_cos = x_rot.cos();
        let y_cos = y_rot.cos();

        let ox = 32.5 + (tick % 10_000) as f64 / 10_000.0 * 64.0;
        let oy = 32.5f64;
        let oz = 32.5f64;

        for px in 0..w {
            let xd_screen = (px as f64 - w as f64 / 2.0) / h as f64;
            for py in 0..h {
                let yd_screen = (py as f64 - h as f64 / 2.0) / h as f64;
                let zd_screen = 1.0f64;

                let zd_y = zd_screen * y_cos + yd_screen * y_sin;
                let yd = yd_screen * y_cos - zd_screen * y_sin;

                let xd = xd_screen * x_cos + zd_y * x_sin;
                let zd = zd_y * x_cos - xd_screen * x_sin;

                let mut col: u32 = 0;
                let mut br: f64 = 255.0;
                let mut ddist: f64 = 0.0;
                let mut closest: f64 = 32.0;

                for d in 0usize..3 {
                    let dim_len = [xd, yd, zd][d];
                    let ll = 1.0 / dim_len.abs();

                    let ray = [xd * ll, yd * ll, zd * ll];

                    let mut pos = [ox, oy, oz];

                    let initial = {
                        let p = pos[d];
                        let frac = p - p.floor();
                        if dim_len > 0.0 { 1.0 - frac } else { frac }
                    };

                    let mut dist = ll * initial;

                    for i in 0..3 {
                        pos[i] += ray[i] * initial;
                    }

                    if dim_len < 0.0 {
                        pos[d] -= 1.0;
                    }

                    while dist < closest {
                        let xp = pos[0] as i64;
                        let yp = pos[1] as i64;
                        let zp = pos[2] as i64;

                        let map_idx = ((zp & 63) << 12 | (yp & 63) << 6 | (xp & 63)) as usize;
                        let tex = self.map[map_idx] as usize;

                        if tex > 0 {
                            let (u, v) = if d == 1 {
                                let u = ((pos[0] * 16.0) as i64 & 15) as usize;
                                let v_base = ((pos[2] * 16.0) as i64 & 15) as usize;
                                let v = if yd < 0.0 { v_base + 32 } else { v_base };
                                (u, v)
                            } else {
                                let u = (((pos[0] + pos[2]) * 16.0) as i64 & 15) as usize;
                                let v = ((pos[1] * 16.0) as i64 & 15) as usize + 16;
                                (u, v)
                            };

                            let cc = self.texmap[u + v * 16 + tex * 256 * 3];
                            if cc > 0 {
                                col = cc;
                                ddist = 255.0 - (dist / 32.0 * 255.0).floor();
                                br = 255.0 * (255.0 - ((d + 2) % 3) as f64 * 50.0) / 255.0;
                                closest = dist;
                            }
                        }

                        for i in 0..3 {
                            pos[i] += ray[i];
                        }
                        dist += ll;
                    }
                }

                let r = ((col >> 16) & 0xff) as f64 * br * ddist / (255.0 * 255.0);
                let g = ((col >> 8) & 0xff) as f64 * br * ddist / (255.0 * 255.0);
                let b = (col & 0xff) as f64 * br * ddist / (255.0 * 255.0);

                let base = (px + py * w) * 4;
                framebuffer[base] = b as u8;
                framebuffer[base + 1] = g as u8;
                framebuffer[base + 2] = r as u8;
            }
        }
    }
}
