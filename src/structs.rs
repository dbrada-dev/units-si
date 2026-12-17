use core::{cmp::Ordering, fmt::Display, ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign}};

use crate::utils::{fmt_base_dims, implement};

/// Physical quantity storing a numeric value paired with a [`Unit`] of matching SI dimensions.
///
/// The first 8 const generics encode the SI base dimension exponents (`[L, M, T, I, TH, N, J, A]`),
/// and `SPEC` distinguishes distinct quantities sharing identical dimensions (e.g. energy vs. torque).
///
/// Example usage:
/// ```rust,ignore
/// type Length = Value<1, 0, 0, 0, 0, 0, 0, 0>;
/// let d = Length::new(5.0, Length::KILOMETER);
/// let meters = d.get_base_value(); // 5000.0
/// ```
///
/// - `L`: length exponent (`m`); `i32`
/// - `M`: mass exponent (`kg`); `i32`
/// - `T`: time exponent (`s`); `i32`
/// - `I`: electric current exponent (`A`); `i32`
/// - `TH`: thermodynamic temperature exponent (`K`); `i32`
/// - `N`: amount of substance exponent (`mol`); `i32`
/// - `J`: luminous intensity exponent (`cd`); `i32`
/// - `A`: plane angle exponent (`rad`); `i32`
/// - `SPEC`: specialization tag differentiating same-dimension types; `i32`, defaults to `0`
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
    const SPEC: i32 = 0,
> {
    value: f64,
    unit: Unit<L, M, T, I, TH, N, J, A>,
}
implement!(Value, {
    /// SI base dimension exponents `[L, M, T, I, TH, N, J, A]` of this quantity.
    pub const DIMS: [i32; 8] = [L, M, T, I, TH, N, J, A];
    /// Specialization tag (`SPEC`) of this quantity.
    pub const SPEC: i32 = SPEC;

    /// Creates a new `Value` with the given numeric magnitude and `Unit`.
    ///
    /// - `value`: numeric magnitude expressed in `unit`; `f64`
    /// - `unit`: unit describing `value`; `Unit<L, M, T, I, TH, N, J, A>`
    pub const fn new(value: f64, unit: Unit<L, M, T, I, TH, N, J, A>) -> Self {
        Self {
            value: value,
            unit: unit,
        }
    }

    /// Returns the raw numeric magnitude in this value's current unit.
    pub const fn get_value(&self) -> f64 { self.value }
    /// Returns the `Unit` currently attached to this value.
    pub const fn get_unit(&self) -> Unit<L, M, T, I, TH, N, J, A> { self.unit }

    /// Converts this value into another `Unit` of the same dimension.
    ///
    /// - `unit`: target unit to convert into; `Unit<L, M, T, I, TH, N, J, A>`
    pub const fn convert_to(&self, unit: Unit<L, M, T, I, TH, N, J, A>) -> Self {
        Value { value: unit.from_base(self.unit.to_base(self.value)), unit: unit }
    }
    /// Returns the numeric magnitude converted to coherent base SI units.
    pub const fn get_base_value(&self) -> f64 {
        self.unit.to_base(self.value)
    }
    /// Returns the numeric magnitude expressed in `unit` without wrapping it in a `Value`.
    ///
    /// - `unit`: target unit to express the magnitude in; `Unit<L, M, T, I, TH, N, J, A>`
    pub const fn get_value_of(&self, unit: Unit<L, M, T, I, TH, N, J, A>) -> f64 {
        self.convert_to(unit).value
    }
    /// Returns the dimensionless ratio `self / other` computed in base SI units.
    ///
    /// - `other`: divisor value of the same type; `&Self`
    pub const fn ratio(&self, other: &Self) -> f64 {
        self.get_base_value()/other.get_base_value()
    }
    /// Compares two values in base SI units using combined absolute (`1e-12`) and relative (`1e-6`) tolerance.
    ///
    /// - `other`: value to compare against; `&Self`
    pub const fn approx_eq(&self, other: &Self) -> bool {
        let a = self.unit.to_base(self.value);
        let b = other.unit.to_base(other.value);
        (a - b).abs() <= 1e-12_f64.max(1e-6 * a.abs().max(b.abs()))
    }
    /// Computes the true difference `self - other` in base SI units.
    ///
    /// Preserves `self`'s unit for linear units (`offset == 0.0`); for affine units,
    /// returns the delta in coherent base SI units with a dummy unit.
    ///
    /// - `other`: value to subtract; `&Self`
    pub const fn diff(&self, other: &Self) -> Self {
        let diff = self.unit.to_base(self.value) - other.unit.to_base(other.value);
        if self.unit.offset == 0.0 {
            Self::new(self.unit.from_base(diff), self.unit)
        } else {
            Self::new(diff, Unit::new_dummy())
        }
    }
    /// Divides two values of the same type, returning a dimensionless `Value` in base SI units.
    ///
    /// - `rhs`: divisor value of the same type; `&Self`
    pub const fn div_self(&self, rhs: &Self) -> Value<0, 0, 0, 0, 0, 0, 0, 0> {
        Value::<0, 0, 0, 0, 0, 0, 0, 0>::new(self.get_base_value() / rhs.get_base_value(), Unit::<0, 0, 0, 0, 0, 0, 0, 0>::new_dummy())
    }

    /// Multiplies two `Value`s of arbitrary dimensions into a target output `Value` type.
    ///
    /// Verifies at compile time that output dimensions equal `lhs + rhs` (ignoring `SPEC`).
    /// The result is computed in coherent base SI units and assigned a dummy unit.
    ///
    /// Example usage:
    /// ```rust,ignore
    /// let force: Force = mass.mul_any(&accel);
    /// ```
    ///
    /// - `rhs`: right-hand operand of any dimension; `&Value<L2..A2, SPEC2>`
    pub const fn mul_any<
        const L2: i32, const M2: i32, const T2: i32, const I2: i32,
        const TH2: i32, const N2: i32, const J2: i32, const A2: i32, const SPEC2: i32, 
        const LO: i32, const MO: i32, const TO: i32, const IO: i32,
        const THO: i32, const NO: i32, const JO: i32, const AO: i32, const SPECO: i32, 
    >(&self, rhs: &Value<L2, M2, T2, I2, TH2, N2, J2, A2, SPEC2>) -> Value<LO, MO, TO, IO, THO, NO, JO, AO, SPECO> {
        const { assert!(
            L + L2 == LO && M + M2 == MO && T + T2 == TO && I + I2 == IO
                && TH + TH2 == THO && N + N2 == NO && J + J2 == JO && A + A2 == AO,
            "mul_any: output dimensions must equal lhs - rhs, SPEC excluded"
        ); }
        let val = self.unit.to_base(self.value) * rhs.unit.to_base(rhs.value);
        Value::new(val, Unit::new_dummy())
    }
    /// Divides two `Value`s of arbitrary dimensions into a target output `Value` type.
    ///
    /// Verifies at compile time that output dimensions equal `lhs - rhs` (ignoring `SPEC`).
    /// The result is computed in coherent base SI units and assigned a dummy unit.
    ///
    /// Example usage:
    /// ```rust,ignore
    /// let velocity: Velocity = distance.div_any(&time);
    /// ```
    ///
    /// - `rhs`: divisor operand of any dimension; `&Value<L2..A2, SPEC2>`
    pub const fn div_any<
        const L2: i32, const M2: i32, const T2: i32, const I2: i32,
        const TH2: i32, const N2: i32, const J2: i32, const A2: i32, const SPEC2: i32, 
        const LO: i32, const MO: i32, const TO: i32, const IO: i32,
        const THO: i32, const NO: i32, const JO: i32, const AO: i32, const SPECO: i32, 
    >(&self, rhs: &Value<L2, M2, T2, I2, TH2, N2, J2, A2, SPEC2>) -> Value<LO, MO, TO, IO, THO, NO, JO, AO, SPECO> {
        const { assert!(
            L - L2 == LO && M - M2 == MO && T - T2 == TO && I - I2 == IO
                && TH - TH2 == THO && N - N2 == NO && J - J2 == JO && A - A2 == AO,
            "div_any: output dimensions must equal lhs - rhs, SPEC excluded"
        ); }
        let val = self.unit.to_base(self.value) / rhs.unit.to_base(rhs.value);
        Value::new(val, Unit::new_dummy())
    }
});
implement!(Value, Display, {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if !self.unit.symbol.is_empty() {
            write!(f, "{} {}", self.value, self.unit.symbol)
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

/// Measurement unit for a specific SI dimension, defined by a linear/affine mapping to base SI.
///
/// Base conversion follows `base = value * scale + offset`.
///
/// Example usage:
/// ```rust,ignore
/// const CELSIUS: Unit<0, 0, 0, 0, 1, 0, 0, 0> = Unit::new("celsius", "°C", 1.0, 273.15);
/// ```
///
/// - `L`, `M`, `T`, `I`, `TH`, `N`, `J`, `A`: SI base dimension exponents; `i32`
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
    offset: f64,
}
implement!(@no_spec Unit, {
    /// SI base dimension exponents `[L, M, T, I, TH, N, J, A]` of this unit.
    pub const DIMS: [i32; 8] = [L, M, T, I, TH, N, J, A];

    /// Creates a new `Unit` with its metadata and affine conversion parameters.
    ///
    /// - `name`: full display name of the unit; `&'static str`
    /// - `symbol`: short unit symbol (empty string falls back to formatted base SI dimensions); `&'static str`
    /// - `scale`: multiplicative factor to base SI (`base = value * scale + offset`); `f64`
    /// - `offset`: additive offset to base SI; `f64`
    pub const fn new(name: &'static str, symbol: &'static str, scale: f64, offset: f64) -> Self {
        Self { name: name, symbol: symbol, scale: scale, offset: offset}
    }
    /// Creates an unnamed coherent base SI unit (`scale = 1.0`, `offset = 0.0`).
    ///
    /// When formatted with `Display`, its symbol is generated dynamically from `DIMS`.
    pub const fn new_dummy() -> Self {
        Self { name: "", symbol: "", scale: 1.0, offset: 0.0 }
    }

    /// Returns the full name of this unit.
    pub const fn get_name(&self) -> &str { self.name }
    /// Returns the short symbol of this unit.
    pub const fn get_symbol(&self) -> &str { self.symbol }
    /// Returns the multiplicative scale factor to base SI.
    pub const fn get_scale(&self) -> f64 { self.scale }
    /// Returns the additive offset to base SI.
    pub const fn get_offset(&self) -> f64 { self.offset }

    /// Converts a magnitude from this unit into coherent base SI (`value * scale + offset`).
    ///
    /// - `value`: magnitude in this unit; `f64`
    pub const fn to_base(&self, value: f64) -> f64 {
        value * self.scale + self.offset
    }
    /// Converts a magnitude from coherent base SI into this unit (`(value - offset) / scale`).
    ///
    /// - `value`: magnitude in base SI; `f64`
    pub const fn from_base(&self, value: f64) -> f64 {
        (value - self.offset) / self.scale
    }
    /// Converts a relative difference (delta) from this unit into base SI, ignoring `offset`.
    ///
    /// - `value`: delta magnitude in this unit; `f64`
    pub const fn base_delta(&self, value: f64) -> f64 {
        value * self.scale
    }
});
implement!(@no_spec Unit, Display, {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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

implement!(@double_spec Value, Add, {
    type Output = Self;
    fn add(self, rhs: Value<L, M, T, I, TH, N, J, A, SPEC2>) -> Self::Output {
        Self { value: self.value + rhs.value * (rhs.unit.scale / self.unit.scale), unit: self.unit }
    }
});
implement!(@double_spec Value, AddAssign, {
    fn add_assign(&mut self, rhs: Value<L, M, T, I, TH, N, J, A, SPEC2>) {
        self.value += rhs.value * (rhs.unit.scale / self.unit.scale);
    }
});
implement!(@double_spec Value, Sub, {
    type Output = Self;
    fn sub(self, rhs: Value<L, M, T, I, TH, N, J, A, SPEC2>) -> Self::Output {
        Self { value: self.value - rhs.value * (rhs.unit.scale / self.unit.scale), unit: self.unit }
    }
});
implement!(@double_spec Value, SubAssign, {
    fn sub_assign(&mut self, rhs: Value<L, M, T, I, TH, N, J, A, SPEC2>) {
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

implement!(Value, Mul<i32>, {
    type Output = Self;
    fn mul(self, rhs: i32) -> Self::Output {
        Self { value: self.value * (rhs as f64), unit: self.unit }
    }
});
implement!(Value, MulAssign<i32>, {
    fn mul_assign(&mut self, rhs: i32) {
        self.value *= rhs as f64;
    }
});
implement!(Value, Div<i32>, {
    type Output = Self;
    fn div(self, rhs: i32) -> Self::Output {
        Self { value: self.value / (rhs as f64), unit: self.unit }
    }
});
implement!(Value, DivAssign<i32>, {
    fn div_assign(&mut self, rhs: i32) {
        self.value /= rhs as f64;
    }
});

implement!(Value, Neg, {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self { value: -self.value, unit: self.unit }
    }
});

implement!(@double_spec Value, Mul<Value<0, 0, 0, 0, 0, 0, 0, 0, SPEC2>>, {
    type Output = Self;
    fn mul(self, rhs: Value<0, 0, 0, 0, 0, 0, 0, 0, SPEC2>) -> Self::Output {
        Self { value: self.value * rhs.get_base_value(), unit: self.unit }
    }
});
implement!(@double_spec Value, MulAssign<Value<0, 0, 0, 0, 0, 0, 0, 0, SPEC2>>, {
    fn mul_assign(&mut self, rhs: Value::<0, 0, 0, 0, 0, 0, 0, 0, SPEC2>) {
        self.value *= rhs.get_base_value();
    }
});
implement!(@double_spec Value, Div<Value<0, 0, 0, 0, 0, 0, 0, 0, SPEC2>>, {
    type Output = Self;
    fn div(self, rhs: Value<0, 0, 0, 0, 0, 0, 0, 0, SPEC2>) -> Self::Output {
        Self { value: self.value / rhs.get_base_value(), unit: self.unit }
    }
});
implement!(@double_spec Value, DivAssign<Value<0, 0, 0, 0, 0, 0, 0, 0, SPEC2>>, {
    fn div_assign(&mut self, rhs: Value::<0, 0, 0, 0, 0, 0, 0, 0, SPEC2>) {
        self.value /= rhs.get_base_value();
    }
});

// █▀▀ █▀█ █▀█ █▀ █▀  █▀▄▀█ █░█ █░░  ░░▄▀  █▀▄ █ █░█ 
// █▄▄ █▀▄ █▄█ ▄█ ▄█  █░▀░█ █▄█ █▄▄  ▄▀░░  █▄▀ █ ▀▄▀ 

/// Expression tree node used by [`op!`] to accumulate SI dimensions at compile time
/// and evaluate chained multiplications and divisions in base SI units.
///
/// Implemented for `Value`, `&T` (where `T: OpExpr`), `f64`, `i32`, [`MulExpr`], and [`DivExpr`].
pub trait OpExpr {
    /// Resulting SI base dimension exponents `[L, M, T, I, TH, N, J, A]` of this expression.
    const DIMS: [i32; 8];
    /// Evaluates this expression node in coherent base SI units.
    fn eval_base(&self) -> f64;
}

implement!(Value, OpExpr, {
    const DIMS: [i32; 8] = [L, M, T, I, TH, N, J, A];
    #[inline(always)]
    fn eval_base(&self) -> f64 {
        self.get_base_value()
    }
});

impl<T: OpExpr> OpExpr for &T {
    const DIMS: [i32; 8] = T::DIMS;
    #[inline(always)]
    fn eval_base(&self) -> f64 { (*self).eval_base() }
}

impl OpExpr for f64 {
    const DIMS: [i32; 8] = [0; 8];
    #[inline(always)]
    fn eval_base(&self) -> f64 { *self }
}

impl OpExpr for i32 {
    const DIMS: [i32; 8] = [0; 8];
    #[inline(always)]
    fn eval_base(&self) -> f64 { *self as f64 }
}

/// Multiplication node in an [`OpExpr`] tree; adds the dimensions of `A` and `B`.
pub struct MulExpr<A, B>(pub A, pub B);
/// Division node in an [`OpExpr`] tree; subtracts the dimensions of `B` from `A`.
pub struct DivExpr<A, B>(pub A, pub B);

impl<A: OpExpr, B: OpExpr> OpExpr for MulExpr<A, B> {
    const DIMS: [i32; 8] = [
        A::DIMS[0] + B::DIMS[0], A::DIMS[1] + B::DIMS[1],
        A::DIMS[2] + B::DIMS[2], A::DIMS[3] + B::DIMS[3],
        A::DIMS[4] + B::DIMS[4], A::DIMS[5] + B::DIMS[5],
        A::DIMS[6] + B::DIMS[6], A::DIMS[7] + B::DIMS[7],
    ];
    #[inline(always)]
    fn eval_base(&self) -> f64 { self.0.eval_base() * self.1.eval_base() }
}

impl<A: OpExpr, B: OpExpr> OpExpr for DivExpr<A, B> {
    const DIMS: [i32; 8] = [
        A::DIMS[0] - B::DIMS[0], A::DIMS[1] - B::DIMS[1],
        A::DIMS[2] - B::DIMS[2], A::DIMS[3] - B::DIMS[3],
        A::DIMS[4] - B::DIMS[4], A::DIMS[5] - B::DIMS[5],
        A::DIMS[6] - B::DIMS[6], A::DIMS[7] - B::DIMS[7],
    ];
    #[inline(always)]
    fn eval_base(&self) -> f64 { self.0.eval_base() / self.1.eval_base() }
}

/// Evaluates an [`OpExpr`] tree into a target `Value` type with compile-time dimensional verification.
///
/// Asserts at compile time that `E::DIMS` matches `[LO, MO, TO, IO, THO, NO, JO, AO]` (ignoring `SPECO`).
/// Returns the computed value in coherent base SI units with a dummy unit.
///
/// - `expr`: expression tree built from `Value`s, scalars, `MulExpr`, and `DivExpr`; `E: OpExpr`
#[inline(always)]
pub fn eval<
    E: OpExpr,
    const LO: i32, const MO: i32, const TO: i32, const IO: i32,
    const THO: i32, const NO: i32, const JO: i32, const AO: i32, const SPECO: i32,
>(expr: E) -> Value<LO, MO, TO, IO, THO, NO, JO, AO, SPECO> {
    const {
        let d = E::DIMS;
        assert!(
            d[0] == LO && d[1] == MO && d[2] == TO && d[3] == IO
                && d[4] == THO && d[5] == NO && d[6] == JO && d[7] == AO,
            "op: output dimensions do not match expression",
        );
    }
    Value::new(expr.eval_base(), Unit::new_dummy())
}
