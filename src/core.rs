use std::ops::{ Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign };
use std::{ cmp::Ordering, fmt::{ Debug, Display } };

use crate::utils::implement;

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
    pub const fn convert_to(&self, unit: Unit<L, M, T, I, TH, N, J, A>) -> Self {
        Value { value: unit.from_base(self.unit.to_base(self.value)), unit: unit }
    }
    pub const fn approx_eq(&self, other: &Self) -> bool {
        let a = self.unit.to_base(self.value);
        let b = other.unit.to_base(other.value);
        (a - b).abs() <= 1e-12_f64.max(1e-6 * a.abs().max(b.abs()))
    }

    pub const fn get_value(&self) -> f64 { self.value }
    pub const fn get_unit(&self) -> Unit<L, M, T, I, TH, N, J, A> { self.unit }
    pub const DIMS: [i32; 8] = [L, M, T, I, TH, N, J, A];
});
implement!(Value, Display, {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.value, self.unit.symbol)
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
    pub const fn to_base(&self, value: f64) -> f64 {
        value * self.scale + self.offset
    }
    pub const fn from_base(&self, value: f64) -> f64 {
        (value - self.offset) / self.scale
    }
    pub const fn base_delta(&self, value: f64) -> f64 {
        value * self.scale
    }

    pub const fn get_name(&self) -> &str { self.name }
    pub const fn get_symbol(&self) -> &str { self.symbol }
    pub const fn get_scale(&self) -> f64 { self.scale }
    pub const fn get_offset(&self) -> f64 { self.offset }
});
implement!(Unit, Display, {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Unit: {} [{}], base: {} * value {} {}", self.name, self.symbol, self.scale,
            if f64::is_sign_positive(self.offset) { "+" } else { "-" }, self.offset.abs())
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
implement!(Value, Neg, {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self { value: -self.value, unit: self.unit }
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
