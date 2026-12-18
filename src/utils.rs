/// Evaluates a left-to-right chain of cross-dimension multiplications and divisions
/// with compile-time dimensional verification.
///
/// Accepts `Value`, `&Value`, `f64`, and `i32` operands. Operations are evaluated strictly
/// left-to-right in base SI units, returning a `Value` with a dummy base unit.
///
/// Syntax: comma-separated operands and `*` / `/` operators, with optional `=> OutType`
///   - if `=> OutType` is omitted, the output type is inferred from the binding or return type
///
/// Example usage:
/// ```rust,ignore
/// let p: Power = op!(force, *, dist, /, time);
/// let ke = op!(0.5, *, mass, *, vel, *, vel => Energy);
/// ```
///
/// - `first`: initial operand; `expr` implementing `OpExpr`
/// - `*` / `/`: binary operator applied to the accumulated expression and the next operand
/// - `next`: subsequent operand; `expr` implementing `OpExpr`
/// - `out`: explicit target `Value` type; optional `ty`
#[macro_export]
macro_rules! op {
    (@build $acc:expr) => {
        $crate::structs::eval($acc)
    };
    (@build $acc:expr =>$out:ty) => {{
        let res: $out = $crate::structs::eval($acc);
        res
    }};
    (@build $acc:expr, *,$next:expr $(,$($rest:tt)*)?) => {$crate::op!(@build $crate::structs::MulExpr($acc, $next)$(, $($rest)*)?)
    };
    (@build $acc:expr, *,$next:expr => $out:ty) => {$crate::op!(@build $crate::structs::MulExpr($acc, $next) =>$out)
    };
    (@build $acc:expr, /,$next:expr $(,$($rest:tt)*)?) => {$crate::op!(@build $crate::structs::DivExpr($acc, $next)$(, $($rest)*)?)
    };
    (@build $acc:expr, /,$next:expr => $out:ty) => {$crate::op!(@build $crate::structs::DivExpr($acc, $next) =>$out)
    };
    ($first:expr, $($rest:tt)*) => {
        $crate::op!(@build $first, $($rest)*)
    };
}

/// Defines one or more standalone [`Unit`](crate::structs::Unit) public constants for a given dimension `Value` type.
///
/// Unlike `implement_unit!`, this expands to free `pub const` items in the current module rather than
/// associated constants on the `Value` type, making it usable from external crates.
///
/// Syntax:
///   - single unit: dimension type, constant name, unit name, unit symbol, scale factor, offset
///   - multiple units: dimension type followed by a `{ ... }` block of `;`-separated unit definitions
///
/// Example usage:
/// ```rust,ignore
/// define_unit!(Length, SMOOT, "smoot", "smoot", 1.7018, 0.0);
///
/// define_unit!(Length, {
///     CUBIT,  "cubit",  "cbt", 0.4572,    0.0;
///     LEAGUE, "league", "lea", 4_828.032, 0.0;
/// });
/// ```
///
/// - `value`: the dimension type; `Value<L, M, T, I, TH, N, J, A, SPEC>`
/// - `type_name`: identifier of the constant; `ident`
/// - `name`: full name of the unit; `&'static str`
/// - `symbol`: short unit symbol (empty string formats base SI dims); `&'static str`
/// - `scale`: multiplicative factor to base SI (`base = value * scale + offset`); `f64`
/// - `offset`: additive offset to base SI; `f64`
#[macro_export]
macro_rules! define_unit {
    ($value:ty, $type_name:ident, $name:expr, $symbol:expr, $scale:expr, $offset:expr) => {
        $crate::define_unit!($value, {
            $type_name, $name, $symbol, $scale, $offset;
        });
    };
    ($value:ty, { $( $type_name:ident, $name:expr, $symbol:expr, $scale:expr, $offset:expr );* $(;)? }) => {
        $(
            pub const $type_name: $crate::structs::Unit<
                { <$value>::DIMS[0] }, { <$value>::DIMS[1] },
                { <$value>::DIMS[2] }, { <$value>::DIMS[3] },
                { <$value>::DIMS[4] }, { <$value>::DIMS[5] },
                { <$value>::DIMS[6] }, { <$value>::DIMS[7] },
            > = $crate::structs::Unit::new($name, $symbol, $scale, $offset);
        )*
    };
}

/// Generates generic `impl` blocks for types parameterized by the SI dimension const generics.
///
/// Syntax: optional mode tag (`@double_spec` or `@no_spec`), type name, optional trait path, impl body
///   - default (no tag): 9 const params (`L..A, SPEC`), inherent or trait impl
///   - `@double_spec`: 10 const params (`L..A, SPEC1, SPEC2`); bare trait paths auto-fill `<Type<L..A, SPEC2>>`,
///     while explicit generic paths (e.g. `Mul<Value<0, .., SPEC2>>`) are used as written
///   - `@no_spec`: 8 const params (`L..A`), inherent or trait impl (used for `Unit`)
///
/// Example usage:
/// ```rust,ignore
/// implement!(Value, Display, {
///     fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
///         write!(f, "{} {}", self.value, self.unit.symbol)
///     }
/// });
/// implement!(@double_spec Value, Add, {
///     type Output = Self;
///     fn add(self, rhs: Value<L, M, T, I, TH, N, J, A, SPEC2>) -> Self::Output {
///         Self { value: self.value + rhs.value * (rhs.unit.scale / self.unit.scale), unit: self.unit }
///     }
/// });
/// implement!(@no_spec Unit, {
///     pub const fn new(name: &'static str, symbol: &'static str, scale: f64, offset: f64) -> Self {
///         Self { name, symbol, scale, offset }
///     }
/// });
/// ```
///
/// - `for_type`: the type being implemented; `ident`
/// - `trait`: the trait being implemented for `for_type`; optional `path`
/// - `body`: items inside the `impl` block
macro_rules! implement {
    ($for_type:ident, { $($body:tt)* }) => {
        impl<
            const L: i32, const M: i32, const T: i32, const I: i32,
            const TH: i32, const N: i32, const J: i32, const A: i32,
            const SPEC: i32,
        > $for_type<L, M, T, I, TH, N, J, A, SPEC> {
            $($body)*
        }
    };
    ($for_type:ident, $trait:path, { $($body:tt)* }) => {
        impl<
            const L: i32, const M: i32, const T: i32, const I: i32,
            const TH: i32, const N: i32, const J: i32, const A: i32,
            const SPEC: i32,
        > $trait for $for_type<L, M, T, I, TH, N, J, A, SPEC> {
            $($body)*
        }
    };
    (@double_spec $for_type:ident, $($trait:ident)::+, { $($body:tt)* }) => {
        impl<
            const L: i32, const M: i32, const T: i32, const I: i32,
            const TH: i32, const N: i32, const J: i32, const A: i32,
            const SPEC1: i32, const SPEC2: i32,
        > $($trait)::+<$for_type<L, M, T, I, TH, N, J, A, SPEC2>>
            for $for_type<L, M, T, I, TH, N, J, A, SPEC1>
        {
            $($body)*
        }
    };
    (@double_spec $for_type:ident, $trait:path, { $($body:tt)* }) => {
        impl<
            const L: i32, const M: i32, const T: i32, const I: i32,
            const TH: i32, const N: i32, const J: i32, const A: i32,
            const SPEC1: i32, const SPEC2: i32,
        > $trait for $for_type<L, M, T, I, TH, N, J, A, SPEC1>
        {
            $($body)*
        }
    };
    (@no_spec $for_type:ident, { $($body:tt)* }) => {
        impl<
            const L: i32, const M: i32, const T: i32, const I: i32,
            const TH: i32, const N: i32, const J: i32, const A: i32,
        > $for_type<L, M, T, I, TH, N, J, A> {
            $($body)*
        }
    };
    (@no_spec $for_type:ident,$trait:path, { $($body:tt)* }) => {
        impl<
            const L: i32, const M: i32, const T: i32, const I: i32,
            const TH: i32, const N: i32, const J: i32, const A: i32,
        > $trait for$for_type<L, M, T, I, TH, N, J, A> {
            $($body)*
        }
    };
} pub(crate) use implement;

/// Implements one or more [`Unit`](crate::structs::Unit)s as public associated constants on their dimension `Value` type.
///
/// Syntax:
///   - single unit: dimension type, constant name, unit name, unit symbol, scale factor, offset
///   - multiple units: dimension type followed by a `{ ... }` block of `;`-separated unit definitions
///
/// Example usage:
/// ```rust,ignore
/// implement_unit!(Length, KILOMETER, "kilometer", "km", 1e3, 0.0);
///
/// implement_unit!(Length, {
///     CENTIMETER, "centimeter", "cm", 1e-2,   0.0;
///     INCH,       "inch",       "in", 0.0254, 0.0;
/// });
/// ```
///
/// - `value`: the dimension type; `Value<L, M, T, I, TH, N, J, A, SPEC>`
/// - `type_name`: identifier of the associated constant; `ident`
/// - `name`: full name of the unit; `&'static str`
/// - `symbol`: short unit symbol (empty string formats base SI dims); `&'static str`
/// - `scale`: multiplicative factor to base SI (`base = value * scale + offset`); `f64`
/// - `offset`: additive offset to base SI; `f64`
macro_rules! implement_unit {
    ($value:ty, $type_name:ident, $name:expr, $symbol:expr, $scale:expr, $offset:expr) => {
        crate::utils::implement_unit!($value, {
            $type_name, $name, $symbol, $scale, $offset;
        });
    };
    ($value:ty, { $( $type_name:ident, $name:expr, $symbol:expr, $scale:expr, $offset:expr );* $(;)? }) => {
        impl $value {
            $(
                pub const $type_name: crate::structs::Unit<
                    { <$value>::DIMS[0] }, { <$value>::DIMS[1] },
                    { <$value>::DIMS[2] }, { <$value>::DIMS[3] },
                    { <$value>::DIMS[4] }, { <$value>::DIMS[5] },
                    { <$value>::DIMS[6] }, { <$value>::DIMS[7] },
                > = crate::structs::Unit::new($name, $symbol, $scale, $offset);
            )*
        }
    };
} pub(crate) use implement_unit;

/// Defines a public `Value` type alias along with its default unit constant (`DEF_UNIT`)
/// and convenience constructor (`new_def`).
///
/// Syntax: alias name, underlying `Value` type, default unit constant name,
///     unit name, unit symbol, scale factor, offset
///
/// Example usage:
/// ```rust,ignore
/// implement_value_def!(Length, Value<1, 0, 0, 0, 0, 0, 0, 0>, METER, "meter", "m", 1.0, 0.0);
/// ```
///
/// - `type_name`: public type alias identifier; `ident`
/// - `type`: concrete `Value<...>` type; `ty`
/// - `def_unit`: identifier of the default unit associated constant; `ident`
/// - `def_unit_name`: full name of the default unit; `&'static str`
/// - `def_unit_symbol`: short symbol of the default unit; `&'static str`
/// - `def_unit_scale`: multiplicative factor to base SI; `f64`
/// - `def_unit_offset`: additive offset to base SI; `f64`
macro_rules! implement_value_def {
    ($type_name:ident, $type:ty, $def_unit:ident, $def_unit_name:expr, $def_unit_symbol:expr, $def_unit_scale:expr, $def_unit_offset:expr) => {
        pub type $type_name = $type;
        crate::utils::implement_unit!($type, $def_unit, $def_unit_name, $def_unit_symbol, $def_unit_scale, $def_unit_offset);
        impl $type_name {
            /// Default unit associated with this quantity.
            pub const DEF_UNIT: crate::structs::Unit<
                { <$type>::DIMS[0] }, { <$type>::DIMS[1] },
                { <$type>::DIMS[2] }, { <$type>::DIMS[3] },
                { <$type>::DIMS[4] }, { <$type>::DIMS[5] },
                { <$type>::DIMS[6] }, { <$type>::DIMS[7] },
            > = Self::$def_unit; 
            
            /// Creates a new value using this quantity's [`Self::DEF_UNIT`].
            ///
            /// - `value`: numeric magnitude in `DEF_UNIT`; `f64`
            pub const fn new_def(value: f64) -> $type_name {
                Self::new(value, Self::DEF_UNIT)
            }
        }
    };
} pub(crate) use implement_value_def;

/// Formats SI base dimension exponents `[L, M, T, I, TH, N, J, A]` directly into a formatter
/// using Unicode superscripts (e.g. `m·kg·s⁻²`), or `[-]` when dimensionless.
///
/// - `dims`: array of 8 SI base dimension exponents; `[i32; 8]`
/// - `f`: target formatter; `&mut core::fmt::Formatter<'_>`
pub(crate) fn fmt_base_dims(dims: [i32; 8], f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    const BASE_SYMBOLS: [&str; 8] = ["m", "kg", "s", "A", "K", "mol", "cd", "rad"];
    fn write_sup(exp: i32, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        const DIGITS: [&str; 10] = ["⁰", "¹", "²", "³", "⁴", "⁵", "⁶", "⁷", "⁸", "⁹"];

        if exp < 0 {
            f.write_str("⁻")?;
        }

        let mut n = exp.unsigned_abs();
        let mut buf = [0u8; 10];
        let mut len = 0;
        while n > 0 {
            buf[len] = (n % 10) as u8;
            n /= 10;
            len += 1;
        }

        for &d in buf[..len].iter().rev() {
            f.write_str(DIGITS[d as usize])?;
        }
        Ok(())
    }

    let mut first = true;
    for (sym, exp) in BASE_SYMBOLS.into_iter().zip(dims) {
        if exp == 0 {
            continue;
        }
        if !first {
            f.write_str("·")?;
        }
        first = false;

        f.write_str(sym)?;
        if exp != 1 {
            write_sup(exp, f)?;
        }
    }

    if first {
        f.write_str("[-]")?;
    }
    Ok(())
}
