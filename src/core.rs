use std::ops::{ Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign };
use std::{ cmp::Ordering, fmt::{ Debug, Display } };

use crate::utils::implement;

const BASE_SYMBOLS: [&str; 8] = ["m", "kg", "s", "A", "K", "mol", "cd", "rad"];

fn fmt_base_dims(dims: [i32; 8], f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    for (sym, exp) in BASE_SYMBOLS.into_iter().zip(dims) {
        if exp != 0 {
            write!(f, "{sym}^{exp}")?;
        }
    }
    Ok(())
}

// █▀▀ █▀█ █▀█ █▀▀  █▀ ▀█▀ █▀█ █░█ █▀▀ ▀█▀ █▀ 
// █▄▄ █▄█ █▀▄ ██▄  ▄█ ░█░ █▀▄ █▄█ █▄▄ ░█░ ▄█

#[derive(Clone, Copy, Debug)]
pub struct Value<
    const L: i32,
    const M: i32,
    const T: i32,
    const I: i32,
    const TH: i32,
    const N: i32,
    const J: i32,
    const A: i32,
> {
    value: f64,
    unit: Unit<L, M, T, I, TH, N, J, A>,
}
implement!(Value, {
    pub const fn new(value: f64, unit: Unit<L, M, T, I, TH, N, J, A>) -> Self {
        Value { value: value , unit: unit }
    }

    pub const fn get_value(&self) -> f64 { self.value }
    pub const fn get_unit(&self) -> Unit<L, M, T, I, TH, N, J, A> { self.unit }
    pub const DIMS: [i32; 8] = [L, M, T, I, TH, N, J, A];

    pub const fn convert_to(&self, unit: Unit<L, M, T, I, TH, N, J, A>) -> Self {
        Value { value: unit.from_base(self.unit.to_base(self.value)), unit: unit }
    }
    pub const fn approx_eq(&self, other: &Self) -> bool {
        let a = self.unit.to_base(self.value);
        let b = other.unit.to_base(other.value);
        (a - b).abs() <= 1e-12_f64.max(1e-6 * a.abs().max(b.abs()))
    }
    pub const fn diff(&self, other: &Self) -> Self {
        let diff = self.unit.to_base(self.value) - other.unit.to_base(other.value);
        if self.unit.offset == 0.0 {
            Self::new(self.unit.from_base(diff), self.unit)
        } else {
            Self::new(diff, Unit::dummy_base())
        }
    }
    pub const fn mul_any<
        const L2: i32, const M2: i32, const T2: i32, const I2: i32,
        const TH2: i32, const N2: i32, const J2: i32, const A2: i32,
        const LO: i32, const MO: i32, const TO: i32, const IO: i32,
        const THO: i32, const NO: i32, const JO: i32, const AO: i32,
    >(&self, rhs: &Value<L2, M2, T2, I2, TH2, N2, J2, A2>,
    ) -> Value<LO, MO, TO, IO, THO, NO, JO, AO> {
        const { assert!(
            L + L2 == LO && M + M2 == MO && T + T2 == TO && I + I2 == IO
                && TH + TH2 == THO && N + N2 == NO && J + J2 == JO && A + A2 == AO,
            "mul_any: output dimensions must equal lhs + rhs"
        ); }
        let val = self.unit.to_base(self.value) * rhs.unit.to_base(rhs.value);
        Value::new(val, Unit::dummy_base())
    }
    pub const fn div_any<
        const L2: i32, const M2: i32, const T2: i32, const I2: i32,
        const TH2: i32, const N2: i32, const J2: i32, const A2: i32,
        const LO: i32, const MO: i32, const TO: i32, const IO: i32,
        const THO: i32, const NO: i32, const JO: i32, const AO: i32
    >(&self, rhs: &Value<L2, M2, T2, I2, TH2, N2, J2, A2>
    ) -> Value<LO, MO, TO, IO, THO, NO, JO, AO> {
        const { assert!(
            L - L2 == LO && M - M2 == MO && T - T2 == TO && I - I2 == IO
                && TH - TH2 == THO && N - N2 == NO && J - J2 == JO && A - A2 == AO,
            "div_any: output dimensions must equal lhs - rhs"
        ); }
        let val = self.unit.to_base(self.value) / rhs.unit.to_base(rhs.value);
        Value::new(val, Unit::dummy_base())
    }
});
implement!(Value, Display, {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if !self.unit.symbol.is_empty() {
            write!(f, "{} {}", self.value, self.unit.symbol)
        } else if Self::DIMS == [0; 8] {
            write!(f, "{}", self.value)
        } else {
            write!(f, "{} ", self.value)?;
            fmt_base_dims(Self::DIMS, f)
        }
    }
});
implement!(Value, PartialEq,{
    fn eq(&self, other: &Self) -> bool {
        self.unit.to_base(self.value) == other.unit.to_base(other.value)
    }
});
implement!(Value, PartialOrd, {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.unit.to_base(self.value).partial_cmp(&other.unit.to_base(other.value))
    }
});

#[derive(Clone, Copy, Debug)]
pub struct Unit<
    const L: i32,
    const M: i32,
    const T: i32,
    const I: i32,
    const TH: i32,
    const N: i32,
    const J: i32,
    const A: i32,
> {
    name: &'static str,
    symbol: &'static str,
    scale: f64,
    offset: f64
}
implement!(Unit, {
    pub const fn new(name: &'static str, symbol: &'static str, scale: f64, offset: f64) -> Self {
        Self { name: name, symbol: symbol, scale: scale, offset: offset }
    }
    pub const fn dummy_base() -> Self {
        Self { name: "", symbol: "", scale: 1.0, offset: 0.0 }
    }

    pub const fn get_name(&self) -> &str { self.name }
    pub const fn get_symbol(&self) -> &str { self.symbol }
    pub const fn get_scale(&self) -> f64 { self.scale }
    pub const fn get_offset(&self) -> f64 { self.offset }
    pub const DIMS: [i32; 8] = [L, M, T, I, TH, N, J, A];

    pub const fn to_base(&self, value: f64) -> f64 {
        value * self.scale + self.offset
    }
    pub const fn from_base(&self, value: f64) -> f64 {
        (value - self.offset) / self.scale
    }
    pub const fn base_delta(&self, value: f64) -> f64 {
        value * self.scale
    }

    pub fn base_unit_str(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        for (sym, exp) in BASE_SYMBOLS.into_iter().zip(Self::DIMS) {
            if exp != 0 {
                let _ = write!(out, "{sym}^{exp}");
            }
        }
        out
    }
});
implement!(Unit, Display, {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = if self.name.is_empty() { "base" } else { self.name };
        write!(f, "Unit: {name} [")?;
        if !self.symbol.is_empty() {
            write!(f, "{}", self.symbol)?;
        } else {
            fmt_base_dims(Self::DIMS, f)?;
        }
        write!(f, "], base: {} * value {} {}", self.scale, if self.offset.is_sign_positive() { "+" } else { "-" }, self.offset.abs())
    }
});

// █▀█ █▀█ █▀▀ █▀█ ▄▀█ ▀█▀ █▀█ █▀█ █▀
// █▄█ █▀▀ ██▄ █▀▄ █▀█ ░█░ █▄█ █▀▄ ▄█

implement!(Value, Add, {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self { value: self.value + rhs.value * (rhs.unit.scale / self.unit.scale), unit: self.unit }
    }
});
implement!(Value, AddAssign, {
    fn add_assign(&mut self, rhs: Self) {
        self.value += rhs.value * (rhs.unit.scale / self.unit.scale);
    }
});
implement!(Value, Sub, {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self { value: self.value - rhs.value * (rhs.unit.scale / self.unit.scale), unit: self.unit }
    }
});
implement!(Value, SubAssign, {
    fn sub_assign(&mut self, rhs: Self) {
        self.value -= rhs.value * (rhs.unit.scale / self.unit.scale);
    }
});

implement!(Value, Mul<f64>, {
    type Output = Self;
    fn mul(self, rhs: f64) -> Self::Output {
        Self { value: self.value * rhs, unit: self.unit }
    }
});
implement!(Value, MulAssign<f64>, {
    fn mul_assign(&mut self, rhs: f64) {
        self.value *= rhs;
    }
});
implement!(Value, Div<f64>, {
    type Output = Self;
    fn div(self, rhs: f64) -> Self::Output {
        Self { value: self.value / rhs, unit: self.unit }
    }
});
implement!(Value, DivAssign<f64>, {
    fn div_assign(&mut self, rhs: f64) {
        self.value /= rhs;
    }
});
impl<const L: i32, const M: i32, const T: i32, const I: i32,
    const TH: i32, const N: i32, const J: i32, const A: i32,
> Mul<Value<L, M, T, I, TH, N, J, A>> for f64 {
    type Output = Value<L, M, T, I, TH, N, J, A>;
    fn mul(self, rhs: Value<L, M, T, I, TH, N, J, A>) -> Self::Output {
        Value { value: rhs.value * self, unit: rhs.unit }
    }
}

implement!(Value, Neg, {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self { value: -self.value, unit: self.unit }
    }
});

implement!(Value, Mul<Value<0,0,0,0,0,0,0,0>>, {
    type Output = Self;
    fn mul(self, rhs: Value:: <0, 0, 0, 0, 0, 0, 0, 0>) -> Self::Output {
        Self { value: self.value * rhs.unit.to_base(rhs.value), unit: self.unit }
    }
});
implement!(Value, MulAssign<Value<0,0,0,0,0,0,0,0>>, {
    fn mul_assign(&mut self, rhs: Value:: <0, 0, 0, 0, 0, 0, 0, 0>) {
        self.value *= rhs.unit.to_base(rhs.value);
    }
});
implement!(Value, Div<Value<0,0,0,0,0,0,0,0>>, {
    type Output = Self;
    fn div(self, rhs: Value:: <0, 0, 0, 0, 0, 0, 0, 0>) -> Self::Output {
        Self { value: self.value / rhs.unit.to_base(rhs.value), unit: self.unit }
    }
});
implement!(Value, DivAssign<Value<0,0,0,0,0,0,0,0>>, {
    fn div_assign(&mut self, rhs: Value:: <0, 0, 0, 0, 0, 0, 0, 0>) {
        self.value /= rhs.unit.to_base(rhs.value);
    }
});
