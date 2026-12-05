// █▀▄▀█ ▄▀█ █▀▀ █▀█ █▀█ █▀ 
// █░▀░█ █▀█ █▄▄ █▀▄ █▄█ ▄█ 

/// Defines a public constant of `Unit` in current scope.
///
/// Syntax: name of the constant, its dimension, name of the unit, its symbol,
///     function converting to base unit, function converting from base unit 
///
/// Example usage:
/// ```rust
/// define_unit!(KILOMETER, Length, "kilometer", "km", 1e3, 0_f64);
/// ```
/// Note that the predefined units use an internal macro that implements the `Unit` constant to the `Value`. 
///
/// - `type_name`: identificator of the constant
/// - `value`: the type of the dimension; `Value<L, M, T, I, TH, N, J, A>`
/// - `name`: the name of the unit; `&str`
/// - `symbol`: the shortcut to write the unit; `&str`
/// - `to_base`: function taking the value and converting it to base SI unit; `fn`
/// - `from_base`: function taking the base SI value converting it to this unit; `fn`
#[macro_export]
macro_rules! define_unit {
    ($type_name:ident, $value:ty, $name:expr, $symbol:expr, $scale:expr, $offset:expr) => {
        pub const $type_name: Unit<
            { <$value>::DIMS[0] }, { <$value>::DIMS[1] },
            { <$value>::DIMS[2] }, { <$value>::DIMS[3] },
            { <$value>::DIMS[4] }, { <$value>::DIMS[5] },
            { <$value>::DIMS[6] }, { <$value>::DIMS[7] },
        > = Unit::new($name, $symbol, $scale, $offset);
    };
}

/// Implements cross unit multiplication and division (Length * Length = Area).
///
/// Syntax: muliplier 1, muliplier 1 base unit, muliplier 2, muliplier 2 base unit, product, product base unit
///   - In case the relation is squaring, the `Value` and its `Unit` are inputted only once
///
/// Example usage
/// ```rust
/// implement_mul_div!(Length, Length::METER, Area, Area::SQUARE_METER)
/// implement_mul_div!(Time, Time::SECOND, Velocity, Velocity::METER_PER_SECOND, Length, Length::METER)
/// ```
/// `mult`, `mult_1`, `mult_2`, `prod` define the dimensions; `Value<L, M, T, I, TH, N, J, A>`
/// `mult_out`, `mult_1_out`, `mult_2_out`, `prod_out` define the unit outputted; `Unit<L, M, T, I, TH, N, J, A>`
#[macro_export]
macro_rules! implement_mul_div {
    (@impl $trait:ident, $method:ident, $op:tt, $lhs:ty, $rhs:ty => $out:ty, $out_unit:expr) => {
        impl ::core::ops::$trait<$rhs> for $lhs {
            type Output = $out;
            fn $method(self, rhs: $rhs) -> Self::Output {
                let lhs_base = self.get_unit().to_base(self.get_value());
                let rhs_base = rhs.get_unit().to_base(rhs.get_value());
                let out_unit = $out_unit;
                Self::Output::new(out_unit.from_base(lhs_base $op rhs_base), out_unit)
            }
        }
    };
    ($mult_1:ty, $mult_1_out:expr, $mult_2:ty, $mult_2_out:expr, $prod:ty, $prod_out:expr $(,)?) => {
        implement_mul_div!(@impl Mul, mul, *, $mult_1, $mult_2 => $prod, $prod_out);
        implement_mul_div!(@impl Mul, mul, *, $mult_2, $mult_1 => $prod, $prod_out);
        implement_mul_div!(@impl Div, div, /, $prod, $mult_1 => $mult_2, $mult_2_out);
        implement_mul_div!(@impl Div, div, /, $prod, $mult_2 => $mult_1, $mult_1_out);
    };
    ($mult:ty, $mult_out:expr, $prod:ty, $prod_out:expr $(,)?) => {
        implement_mul_div!(@impl Mul, mul, *, $mult, $mult => $prod, $prod_out);
        implement_mul_div!(@impl Div, div, /, $prod, $mult => $mult, $mult_out);
    };
}

/// Implements `Unit` as public constant for its dimension.
///
/// Syntax: name of the constant, its dimension, name of the unit, its symbol,
///     function converting to base unit, function converting from base unit 
///
/// Example usage:
/// ```rust
/// implement_unit!(KILOMETER, Length, "kilometer", "km", 1e3, 0_f64);
/// ```
/// - `type_name`: identificator of the constant
/// - `value`: the type of the dimension; `Value<L, M, T, I, TH, N, J, A>`
/// - `name`: the name of the unit; `&str`
/// - `symbol`: the shortcut to write the unit; `&str`
/// - `to_base`: function taking the value and converting it to base SI unit; `fn`
/// - `from_base`: function taking the base SI value converting it to this unit; `fn`
macro_rules! implement_unit {
    ($type_name:ident, $value:ty, $name:expr, $symbol:expr, $scale:expr, $offset:expr) => {
        impl $value {
            pub const $type_name: Unit<
                { <$value>::DIMS[0] }, { <$value>::DIMS[1] },
                { <$value>::DIMS[2] }, { <$value>::DIMS[3] },
                { <$value>::DIMS[4] }, { <$value>::DIMS[5] },
                { <$value>::DIMS[6] }, { <$value>::DIMS[7] },
            > = Unit::new($name, $symbol, $scale, $offset);
        }
    };
} pub(crate) use implement_unit;

/// Implements for type with the 8 constant parameters.
///
/// Syntax: name of the type, path of the trait, implementing block
///   - if no traits is being implemented, the parameters is omitted
///
/// Example usage:
/// ```rust
/// implement!(Value, Display, {
///     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
///         write!(f, "{} {}", self.value, self.unit.symbol)
///     }
/// });
/// implement!(Unit, {
///     pub const fn new(name: &'static str, symbol: &'static str, to_base: fn(f64) -> f64, from_base: fn(f64) -> f64) -> Self {
///         Unit { name: name, symbol: symbol, to_base: to_base, from_base: from_base }
///     }
/// });
/// ```
///
/// - `for_type`: the type being implemented
/// - `path`: the trait being implemented for `for_type`; optional
/// - `body`: the contents found in in typical impl 
macro_rules! implement {
    ($for_type:ident, { $($body:tt)* }) => {
        impl<const L: i32, const M: i32, const T: i32, const I: i32,
            const TH: i32, const N: i32, const J: i32, const A: i32,
        > $for_type<L, M, T, I, TH, N, J, A> {
            $($body)*
        }
    };
    ($for_type:ident, $trait:path, { $($body:tt)* }) => {
        impl<const L: i32, const M: i32, const T: i32, const I: i32,
            const TH: i32, const N: i32, const J: i32, const A: i32,
        > $trait for $for_type<L, M, T, I, TH, N, J, A> {
            $($body)*
        }
    };
} pub(crate) use implement;
