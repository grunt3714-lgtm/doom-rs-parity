//! 16.16 fixed-point arithmetic (m_fixed.c) and the distance estimate from
//! p_maputl.c. C's silent 32-bit wrap-around is spelled out.

pub type Fixed = i32;

pub const FRACBITS: u32 = 16;
pub const FRACUNIT: Fixed = 1 << FRACBITS;

/// `FixedMul`
pub fn mul(a: Fixed, b: Fixed) -> Fixed {
    ((i64::from(a) * i64::from(b)) >> FRACBITS) as Fixed
}

/// `FixedDiv`: saturates when the quotient would not fit.
pub fn div(a: Fixed, b: Fixed) -> Fixed {
    if (a.wrapping_abs() >> 14) >= b.wrapping_abs() {
        if (a ^ b) < 0 {
            i32::MIN
        } else {
            i32::MAX
        }
    } else {
        ((i64::from(a) << FRACBITS) / i64::from(b)) as Fixed
    }
}

/// `P_AproxDistance`: the longer side plus half the shorter one.
pub fn approx_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let (dx, dy) = (dx.wrapping_abs(), dy.wrapping_abs());
    dx.wrapping_add(dy).wrapping_sub(dx.min(dy) >> 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplication_rounds_down_and_wraps() {
        assert_eq!(mul(3 * FRACUNIT, FRACUNIT / 2), 3 * FRACUNIT / 2);
        assert_eq!(mul(-1, 1), -1);
        assert_eq!(mul(i32::MIN, i32::MIN), 0);
    }

    #[test]
    fn division_truncates_and_saturates() {
        assert_eq!(div(FRACUNIT, 3 * FRACUNIT), 21845);
        assert_eq!(div(-FRACUNIT, 3 * FRACUNIT), -21845);
        assert_eq!(div(1, 0), i32::MAX);
        assert_eq!(div(-1, 0), i32::MIN);
        assert_eq!(div(FRACUNIT, -1), i32::MIN);
    }

    #[test]
    fn distance_ignores_signs() {
        assert_eq!(approx_distance(-10, 4), 12);
        assert_eq!(approx_distance(4, -10), 12);
    }
}
