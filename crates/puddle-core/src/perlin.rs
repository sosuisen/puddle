use std::array;

const TABLE_SIZE: usize = 256;

pub(crate) struct Noise2D {
    permutation: [usize; TABLE_SIZE * 2],
}

impl Noise2D {
    pub(crate) fn new(seed: u32) -> Self {
        let mut table: [usize; TABLE_SIZE] = array::from_fn(|index| index);
        let mut state = seed;
        for index in (1..TABLE_SIZE).rev() {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            table.swap(index, state as usize % (index + 1));
        }
        Self {
            permutation: array::from_fn(|index| table[index % TABLE_SIZE]),
        }
    }

    pub(crate) fn at(&self, x: f64, y: f64) -> f64 {
        let xi = cell(x);
        let yi = cell(y);
        let xf = x - x.floor();
        let yf = y - y.floor();
        let u = fade(xf);
        let v = fade(yf);
        let p = &self.permutation;
        let aa = p[p[xi] + yi];
        let ab = p[p[xi] + yi + 1];
        let ba = p[p[xi + 1] + yi];
        let bb = p[p[xi + 1] + yi + 1];
        lerp(
            lerp(grad(aa, xf, yf), grad(ba, xf - 1.0, yf), u),
            lerp(grad(ab, xf, yf - 1.0), grad(bb, xf - 1.0, yf - 1.0), u),
            v,
        )
    }
}

fn cell(coordinate: f64) -> usize {
    (coordinate.floor() as i64).rem_euclid(TABLE_SIZE as i64) as usize
}

fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + t * (b - a)
}

fn grad(hash: usize, x: f64, y: f64) -> f64 {
    let (u, v) = if hash & 3 < 2 { (x, y) } else { (y, x) };
    let u = if hash & 1 == 0 { u } else { -u };
    let v = if hash & 2 == 0 { v } else { -v };
    u + v
}

#[cfg(test)]
mod tests {
    use super::*;

    // ノイズの値は-1以上1以下である。
    #[test]
    fn noise_is_between_minus_one_and_one() {
        let noise = Noise2D::new(42);
        for step in 0..100 {
            let value = noise.at(f64::from(step) * 0.1, f64::from(step) * 0.1 - 5.0);
            assert!((-1.0..=1.0).contains(&value));
        }
    }

    // 同じシードのノイズは同じ値を返す。
    #[test]
    fn same_seed_gives_the_same_value() {
        assert_eq!(Noise2D::new(42).at(0.5, 0.5), Noise2D::new(42).at(0.5, 0.5));
    }

    // 違うシードのノイズは違う値を返す。
    #[test]
    fn different_seeds_give_different_values() {
        assert_ne!(Noise2D::new(42).at(0.5, 0.5), Noise2D::new(99).at(0.5, 0.5));
    }

    // 隣り合う位置のノイズの値は近い。
    #[test]
    fn adjacent_samples_are_close() {
        let noise = Noise2D::new(42);
        assert!((noise.at(1.0, 1.0) - noise.at(1.01, 1.0)).abs() < 0.1);
    }

    // 移植元のJavaScriptの実装と同じ値を返す。
    #[test]
    fn noise_matches_the_original_implementation() {
        let expected = [
            (
                42,
                [
                    (0.5, 0.5, -0.25),
                    (1.3, 2.7, -0.147_291_224_64),
                    (-0.4, 3.2, -0.034_779_750_400_000_11),
                    (10.25, -7.75, 0.0),
                    (200.1, 300.9, 0.013_578_762_240_030_962),
                    (255.5, 255.5, 0.25),
                    (0.25, 0.0, -0.146_484_375),
                    (3.7, 0.2, 0.371_671_999_999_999_9),
                    (7.9, 7.1, 0.001_697_345_280_000_628),
                    (-3.3, -9.6, 0.130_430_492_159_999_7),
                    (100.6, 0.4, 0.312_421_908_480_003_1),
                    (0.4, 100.6, -0.425_126_215_680_001_36),
                ],
            ),
            (
                99,
                [
                    (0.5, 0.5, 0.25),
                    (1.3, 2.7, -0.191_949_051_840_000_22),
                    (-0.4, 3.2, 0.069_083_750_399_999_99),
                    (10.25, -7.75, -0.246_568_679_809_570_3),
                    (200.1, 300.9, -0.196_458_762_240_009_58),
                    (255.5, 255.5, 0.5),
                    (0.25, 0.0, -0.146_484_375),
                    (3.7, 0.2, -0.194_067_356_159_999_84),
                    (7.9, 7.1, 0.183_011_892_479_998_83),
                    (-3.3, -9.6, -0.123_268_869_119_999_85),
                    (100.6, 0.4, -0.380_928_000_000_009_5),
                    (0.4, 100.6, 0.0),
                ],
            ),
        ];
        for (seed, samples) in expected {
            let noise = Noise2D::new(seed);
            for (x, y, value) in samples {
                assert!(
                    (noise.at(x, y) - value).abs() < 1e-9,
                    "seed {seed} at ({x}, {y}): {}",
                    noise.at(x, y)
                );
            }
        }
    }

    // 格子点の上ではノイズは0である。
    #[test]
    fn noise_is_zero_on_lattice_points() {
        let noise = Noise2D::new(42);
        assert_eq!(noise.at(3.0, -2.0), 0.0);
    }

    // ノイズは格子の間で0以外の値をとる。
    #[test]
    fn noise_is_not_zero_between_lattice_points() {
        let noise = Noise2D::new(42);
        assert!((0..20).any(|step| noise.at(f64::from(step) + 0.5, 0.5).abs() > 0.1));
    }
}
