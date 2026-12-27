use std::fmt::Write;

/// Appends `v` as `{:.6}` does, several times faster: animations are tens
/// of millions of numbers. A float times 1e6 fits a double exactly, so the
/// digits are those of the exact value; ties and what does not fit an
/// integer (NaN too) are left to the standard library.
pub fn push(s: &mut String, v: f32) {
    let scaled = f64::from(v).abs() * 1e6;
    let whole = scaled.trunc();
    if !(scaled < 9e15 && scaled - whole != 0.5) {
        let _ = write!(s, "{v:.6}");
        return;
    }
    let mut left = whole as u64 + u64::from(scaled - whole > 0.5);
    let mut digits = [0u8; 20];
    let mut at = digits.len();
    // The six decimals, the point, then at least one digit.
    while left > 0 || at > digits.len() - 8 {
        at -= 1;
        digits[at] = if at == digits.len() - 7 {
            b'.'
        } else {
            let digit = b'0' + (left % 10) as u8;
            left /= 10;
            digit
        };
    }
    if v.is_sign_negative() {
        s.push('-');
    }
    s.push_str(std::str::from_utf8(&digits[at..]).unwrap_or_default());
}

/// ` {:.6}` for each.
pub fn row(s: &mut String, values: &[f32]) {
    for v in values {
        s.push(' ');
        push(s, *v);
    }
}

#[cfg(test)]
mod tests {
    /// Every kind of float: a stride through all bit patterns, and ties.
    #[test]
    fn prints_what_the_standard_library_prints() {
        let ties = [0.0078125, 0.0234375, -0.0078125, 0.5, 1e-7, -1e-7, 9e9];
        let odd = [f32::NAN, f32::INFINITY, f32::MIN, -0.0, 0.0, 8_999_999.5];
        let bits = (0..=u32::MAX).step_by(8191).map(f32::from_bits);
        let mut s = String::new();
        for v in ties.into_iter().chain(odd).chain(bits) {
            s.clear();
            super::push(&mut s, v);
            assert_eq!(s, format!("{v:.6}"), "{v:e}");
        }
    }
}
