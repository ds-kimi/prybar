//! First guess of a block's endpoints: the ends of its principal axis.

use super::Block;

type Vec3 = [f32; 3];

/// Mean and covariance of the pixels whose `mask` bit is set.
fn stats(px: &Block, mask: u16) -> (Vec3, [Vec3; 3]) {
    let on: Vec<Vec3> = (0..16)
        .filter(|i| mask >> i & 1 == 1)
        .map(|i| [0, 1, 2].map(|c| f32::from(px[i][c])))
        .collect();
    let n = on.len().max(1) as f32;
    let mut mean = [0f32; 3];
    on.iter()
        .for_each(|p| (0..3).for_each(|c| mean[c] += p[c] / n));
    let mut cov = [[0f32; 3]; 3];
    for p in &on {
        let d = [0, 1, 2].map(|c| p[c] - mean[c]);
        (0..9).for_each(|k| cov[k / 3][k % 3] += d[k / 3] * d[k % 3]);
    }
    (mean, cov)
}

/// Both ends of the pixels' spread along the principal axis, found by
/// power iteration from the covariance row with the largest variance.
pub fn ends(px: &Block, mask: u16) -> (Vec3, Vec3) {
    let (mean, cov) = stats(px, mask);
    let start = (0..3)
        .max_by(|&a, &b| cov[a][a].total_cmp(&cov[b][b]))
        .unwrap_or(0);
    let mut v = cov[start];
    for _ in 0..8 {
        let next = cov.map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2]);
        let len = next.iter().map(|c| c * c).sum::<f32>().sqrt();
        if len < 1e-9 {
            return (mean, mean);
        }
        v = next.map(|c| c / len);
    }
    let (lo, hi) = (0..16)
        .filter(|i| mask >> i & 1 == 1)
        .map(|i| {
            (0..3)
                .map(|c| (f32::from(px[i][c]) - mean[c]) * v[c])
                .sum::<f32>()
        })
        .fold((f32::MAX, f32::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)));
    let at = |t: f32| [0, 1, 2].map(|c| mean[c] + v[c] * t);
    (at(hi), at(lo))
}
