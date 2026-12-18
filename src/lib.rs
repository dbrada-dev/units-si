#![no_std]

use core::f64::consts::{PI, TAU};

use crate::structs::Value;
use crate::utils::{implement_unit, implement_value_def};

pub mod structs;
mod utils;

// █▀▄ █ █▀▄▀█ █▀▀ █▄░█ █▀ █ █▀█ █▄░█ █▀  ▄▀█ █▄░█ █▀▄  █░█ █▄░█ █ ▀█▀ █▀
// █▄▀ █ █░▀░█ ██▄ █░▀█ ▄█ █ █▄█ █░▀█ ▄█  █▀█ █░▀█ █▄▀  █▄█ █░▀█ █ ░█░ ▄█

// [-4, 0, 0, 0, 0, 1, 0, 0]
implement_value_def!(ConcentrationGradient, Value<-4, 0, 0, 0, 0, 1, 0, 0>, MOLE_PER_METER_TO_THE_FOURTH, "mole per meter to the fourth", "mol/m⁴", 1.0, 0.0);
implement_unit!(ConcentrationGradient, {
    MOLE_PER_LITER_METER, "mole per liter meter", "mol/(L·m)", 1e3, 0.0;
    MOLE_PER_CENTIMETER_TO_THE_FOURTH, "mole per centimeter to the fourth", "mol/cm⁴", 1e8, 0.0;
});

// [-4, 1, -1, 0, 0, 0, 0, 0]
implement_value_def!(HydraulicResistance, Value<-4, 1, -1, 0, 0, 0, 0, 0>, PASCAL_SECOND_PER_CUBIC_METER, "pascal second per cubic meter", "Pa·s/m³", 1.0, 0.0);
implement_value_def!(AcousticImpedance, Value<-4, 1, -1, 0, 0, 0, 0, 0, 1>, ACOUSTIC_OHM_SI, "SI acoustic ohm", "N·s/m⁵", 1.0, 0.0);
implement_unit!(AcousticImpedance, ACOUSTIC_OHM_CGS, "CGS acoustic ohm", "dyn·s/cm⁵", 1e5, 0.0);

// [-3, -1, 3, 2, 0, 0, 0, 0]
implement_value_def!(ElectricalConductivity, Value<-3, -1, 3, 2, 0, 0, 0, 0>, SIEMENS_PER_METER, "siemens per meter", "S/m", 1.0, 0.0);
implement_unit!(ElectricalConductivity, {
    MILLISIEMENS_PER_METER, "millisiemens per meter", "mS/m", 1e-3, 0.0;
    MICROSIEMENS_PER_METER, "microsiemens per meter", "µS/m", 1e-6, 0.0;
    SIEMENS_PER_CENTIMETER, "siemens per centimeter", "S/cm", 1e2, 0.0;
    MILLISIEMENS_PER_CENTIMETER, "millisiemens per centimeter", "mS/cm", 1e-1, 0.0;
    MICROSIEMENS_PER_CENTIMETER, "microsiemens per centimeter", "µS/cm", 1e-4, 0.0;
    MEGASIEMENS_PER_METER, "megasiemens per meter", "MS/m", 1e6, 0.0;
});

// [-3, -1, 4, 2, 0, 0, 0, 0]
implement_value_def!(Permittivity, Value<-3, -1, 4, 2, 0, 0, 0, 0>, FARAD_PER_METER, "farad per meter", "F/m", 1.0, 0.0);
implement_unit!(Permittivity, {
    PICOFARAD_PER_METER, "picofarad per meter", "pF/m", 1e-12, 0.0;
    NANOFARAD_PER_METER, "nanofarad per meter", "nF/m", 1e-9, 0.0;
    MICROFARAD_PER_METER, "microfarad per meter", "µF/m", 1e-6, 0.0;
    VACUUM_PERMITTIVITY, "vacuum permittivity", "ε₀", 8.854_187_812_8e-12, 0.0;
});

// [-3, 0, -1, 0, 0, 0, 0, 0]
implement_value_def!(VolumetricReactionRate, Value<-3, 0, -1, 0, 0, 0, 0, 0>, PER_CUBIC_METER_SECOND, "per cubic meter second", "1/(m³·s)", 1.0, 0.0);
implement_unit!(VolumetricReactionRate, {
    PER_CUBIC_CENTIMETER_SECOND, "per cubic centimeter second", "1/(cm³·s)", 1e6, 0.0;
    PER_LITER_SECOND, "per liter second", "1/(L·s)", 1e3, 0.0;
});

// [-3, 0, -1, 0, 0, 1, 0, 0]
implement_value_def!(CatalyticActivityConcentration, Value<-3, 0, -1, 0, 0, 1, 0, 0>, KATAL_PER_CUBIC_METER, "katal per cubic meter", "kat/m³", 1.0, 0.0);
implement_unit!(CatalyticActivityConcentration, {
    KATAL_PER_LITER, "katal per liter", "kat/L", 1e3, 0.0;
    MICROKATAL_PER_LITER, "microkatal per liter", "µkat/L", 1e-3, 0.0;
    NANOKATAL_PER_LITER, "nanokatal per liter", "nkat/L", 1e-6, 0.0;
    ENZYME_UNIT_PER_LITER, "enzyme unit per liter", "U/L", 1.0 / 6e4, 0.0;
});

// [-3, 0, 0, 0, 0, 0, 0, 0]
implement_value_def!(NumberDensity, Value<-3, 0, 0, 0, 0, 0, 0, 0>, PER_CUBIC_METER, "per cubic meter", "m⁻³", 1.0, 0.0);
implement_unit!(NumberDensity, {
    PER_CUBIC_CENTIMETER, "per cubic centimeter", "cm⁻³", 1e6, 0.0;
    PER_CUBIC_MILLIMETER, "per cubic millimeter", "mm⁻³", 1e9, 0.0;
    PER_LITER, "per liter", "L⁻¹", 1e3, 0.0;
    PER_CUBIC_FOOT, "per cubic foot", "ft⁻³", 1.0 / 0.028_316_846_592, 0.0;
});

// [-3, 0, 0, 0, 0, 1, 0, 0]
implement_value_def!(MolarConcentration, Value<-3, 0, 0, 0, 0, 1, 0, 0>, MOLE_PER_CUBIC_METER, "mole per cubic meter", "mol/m³", 1.0, 0.0);
implement_unit!(MolarConcentration, {
    MOLAR, "molar", "M", 1e3, 0.0;
    MILLIMOLAR, "millimolar", "mM", 1.0, 0.0;
    MICROMOLAR, "micromolar", "µM", 1e-3, 0.0;
    NANOMOLAR, "nanomolar", "nM", 1e-6, 0.0;
    PICOMOLAR, "picomolar", "pM", 1e-9, 0.0;
    MOLE_PER_CUBIC_CENTIMETER, "mole per cubic centimeter", "mol/cm³", 1e6, 0.0;
});

// [-3, 0, 1, 1, 0, 0, 0, 0]
implement_value_def!(ElectricChargeDensity, Value<-3, 0, 1, 1, 0, 0, 0, 0>, COULOMB_PER_CUBIC_METER, "coulomb per cubic meter", "C/m³", 1.0, 0.0);
implement_unit!(ElectricChargeDensity, {
    MILLICOULOMB_PER_CUBIC_METER, "millicoulomb per cubic meter", "mC/m³", 1e-3, 0.0;
    MICROCOULOMB_PER_CUBIC_METER, "microcoulomb per cubic meter", "µC/m³", 1e-6, 0.0;
    COULOMB_PER_CUBIC_CENTIMETER, "coulomb per cubic centimeter", "C/cm³", 1e6, 0.0;
    COULOMB_PER_CUBIC_MILLIMETER, "coulomb per cubic millimeter", "C/mm³", 1e9, 0.0;
});

// [-3, 1, 0, 0, 0, 0, 0, 0]
implement_value_def!(MassDensity, Value<-3, 1, 0, 0, 0, 0, 0, 0>, KILOGRAM_PER_CUBIC_METER, "kilogram per cubic meter", "kg/m³", 1.0, 0.0);
implement_unit!(MassDensity, {
    GRAM_PER_CUBIC_CENTIMETER, "gram per cubic centimeter", "g/cm³", 1e3, 0.0;
    GRAM_PER_MILLILITER, "gram per milliliter", "g/mL", 1e3, 0.0;
    KILOGRAM_PER_LITER, "kilogram per liter", "kg/L", 1e3, 0.0;
    GRAM_PER_LITER, "gram per liter", "g/L", 1.0, 0.0;
    MILLIGRAM_PER_LITER, "milligram per liter", "mg/L", 1e-3, 0.0;
    MICROGRAM_PER_LITER, "microgram per liter", "µg/L", 1e-6, 0.0;
    TONNE_PER_CUBIC_METER, "tonne per cubic meter", "t/m³", 1e3, 0.0;
    POUND_PER_CUBIC_FOOT, "pound per cubic foot", "lb/ft³", 0.453_592_37 / 0.028_316_846_592, 0.0;
    POUND_PER_CUBIC_INCH, "pound per cubic inch", "lb/in³", 0.453_592_37 / 1.638_706_4e-5, 0.0;
    POUND_PER_US_GALLON, "pound per US gallon", "lb/gal", 0.453_592_37 / 0.003_785_411_784, 0.0;
    OUNCE_PER_CUBIC_INCH, "ounce per cubic inch", "oz/in³", 0.028_349_523_125 / 1.638_706_4e-5, 0.0;
    SLUG_PER_CUBIC_FOOT, "slug per cubic foot", "slug/ft³", 14.593_902_937_206_364 / 0.028_316_846_592, 0.0;
});

// [-2, -1, 2, 0, 0, 0, 0, 0]
implement_value_def!(ThermodynamicBeta, Value<-2, -1, 2, 0, 0, 0, 0, 0>, RECIPROCAL_JOULE, "reciprocal joule", "J⁻¹", 1.0, 0.0);
implement_unit!(ThermodynamicBeta, RECIPROCAL_ELECTRONVOLT, "reciprocal electronvolt", "eV⁻¹", 1.0 / 1.602_176_634e-19, 0.0);

// [-2, -1, 2, 2, 0, 0, 0, 0]
implement_value_def!(MagneticReluctance, Value<-2, -1, 2, 2, 0, 0, 0, 0>, RECIPROCAL_HENRY, "reciprocal henry", "H⁻¹", 1.0, 0.0);
implement_unit!(MagneticReluctance, {
    AMPERE_PER_WEBER, "ampere per weber", "A/Wb", 1.0, 0.0;
    GILBERT_PER_MAXWELL, "gilbert per maxwell", "Gb/Mx", 2.5e8 / PI, 0.0;
});

// [-2, -1, 3, 0, 0, 0, 1, 2]
implement_value_def!(LuminousEfficacy, Value<-2, -1, 3, 0, 0, 0, 1, 2>, LUMEN_PER_WATT, "lumen per watt", "lm/W", 1.0, 0.0);

// [-2, -1, 3, 0, 1, 0, 0, 0]
implement_value_def!(ThermalResistance, Value<-2, -1, 3, 0, 1, 0, 0, 0>, KELVIN_PER_WATT, "kelvin per watt", "K/W", 1.0, 0.0);
implement_unit!(ThermalResistance, {
    CELSIUS_PER_WATT, "degree Celsius per watt", "°C/W", 1.0, 0.0;
    FAHRENHEIT_HOUR_PER_BTU, "degree Fahrenheit hour per BTU", "°F·h/BTU", 2_000.0 / 1_055.055_852_62, 0.0;
});

// [-2, -1, 3, 2, 0, 0, 0, 0]
implement_value_def!(ElectricalConductance, Value<-2, -1, 3, 2, 0, 0, 0, 0>, SIEMENS, "siemens", "S", 1.0, 0.0);
implement_unit!(ElectricalConductance, {
    KILOSIEMENS, "kilosiemens", "kS", 1e3, 0.0;
    MILLISIEMENS, "millisiemens", "mS", 1e-3, 0.0;
    MICROSIEMENS, "microsiemens", "µS", 1e-6, 0.0;
    NANOSIEMENS, "nanosiemens", "nS", 1e-9, 0.0;
    MHO, "mho", "℧", 1.0, 0.0;
});

// [-2, -1, 4, 2, 0, 0, 0, 0]
implement_value_def!(Capacitance, Value<-2, -1, 4, 2, 0, 0, 0, 0>, FARAD, "farad", "F", 1.0, 0.0);
implement_unit!(Capacitance, {
    MILLIFARAD, "millifarad", "mF", 1e-3, 0.0;
    MICROFARAD, "microfarad", "µF", 1e-6, 0.0;
    NANOFARAD, "nanofarad", "nF", 1e-9, 0.0;
    PICOFARAD, "picofarad", "pF", 1e-12, 0.0;
    FEMTOFARAD, "femtofarad", "fF", 1e-15, 0.0;
    ABFARAD, "abfarad", "abF", 1e9, 0.0;
    STATFARAD, "statfarad", "statF", 1.0 / 8.987_551_787_368_176e11, 0.0;
});

// [-2, 0, -1, 0, 0, 0, 0, 0]
implement_value_def!(ParticleFlux, Value<-2, 0, -1, 0, 0, 0, 0, 0>, PER_SQUARE_METER_SECOND, "per square meter second", "1/(m²·s)", 1.0, 0.0);
implement_unit!(ParticleFlux, PER_SQUARE_CENTIMETER_SECOND, "per square centimeter second", "1/(cm²·s)", 1e4, 0.0);

// [-2, 0, -1, 0, 0, 1, 0, 0]
implement_value_def!(MolarFlux, Value<-2, 0, -1, 0, 0, 1, 0, 0>, MOLE_PER_SQUARE_METER_SECOND, "mole per square meter second", "mol/(m²·s)", 1.0, 0.0);
implement_unit!(MolarFlux, {
    MILLIMOLE_PER_SQUARE_METER_SECOND, "millimole per square meter second", "mmol/(m²·s)", 1e-3, 0.0;
    MICROMOLE_PER_SQUARE_METER_SECOND, "micromole per square meter second", "µmol/(m²·s)", 1e-6, 0.0;
    MOLE_PER_SQUARE_CENTIMETER_SECOND, "mole per square centimeter second", "mol/(cm²·s)", 1e4, 0.0;
});

// [-2, 0, 0, 0, 0, 0, 0, 0]
implement_value_def!(ReciprocalArea, Value<-2, 0, 0, 0, 0, 0, 0, 0>, RECIPROCAL_SQUARE_METER, "reciprocal square meter", "m⁻²", 1.0, 0.0);
implement_unit!(ReciprocalArea, RECIPROCAL_SQUARE_CENTIMETER, "reciprocal square centimeter", "cm⁻²", 1e4, 0.0);
implement_value_def!(FuelEfficiency, Value<-2, 0, 0, 0, 0, 0, 0, 0, 1>, KILOMETER_PER_LITER, "kilometer per liter", "km/L", 1e6, 0.0);
implement_unit!(FuelEfficiency, {
    MILE_PER_US_GALLON, "mile per US gallon", "mpg (US)", 1_609.344 / 0.003_785_411_784, 0.0;
    MILE_PER_IMPERIAL_GALLON, "mile per imperial gallon", "mpg (UK)", 1_609.344 / 0.004_546_09, 0.0;
});

// [-2, 0, 0, 0, 0, 0, 1, 0]
implement_value_def!(Luminance, Value<-2, 0, 0, 0, 0, 0, 1, 0>, CANDELA_PER_SQUARE_METER, "candela per square meter", "cd/m²", 1.0, 0.0);
implement_unit!(Luminance, {
    NIT, "nit", "nt", 1.0, 0.0;
    STILB, "stilb", "sb", 1e4, 0.0;
    LAMBERT, "lambert", "L", 1e4 / PI, 0.0;
    APOSTILB, "apostilb", "asb", 1.0 / PI, 0.0;
    FOOT_LAMBERT, "foot-lambert", "fL", 1.0 / (PI * 0.3048 * 0.3048), 0.0;
});

// [-2, 0, 0, 0, 0, 0, 1, 2]
implement_value_def!(Illuminance, Value<-2, 0, 0, 0, 0, 0, 1, 2>, LUX, "lux", "lx", 1.0, 0.0);
implement_unit!(Illuminance, {
    MILLILUX, "millilux", "mlx", 1e-3, 0.0;
    KILOLUX, "kilolux", "klx", 1e3, 0.0;
    PHOT, "phot", "ph", 1e4, 0.0;
    FOOT_CANDLE, "foot-candle", "fc", 1.0 / (0.3048 * 0.3048), 0.0;
});

// [-2, 0, 0, 1, 0, 0, 0, 0]
implement_value_def!(ElectricCurrentDensity, Value<-2, 0, 0, 1, 0, 0, 0, 0>, AMPERE_PER_SQUARE_METER, "ampere per square meter", "A/m²", 1.0, 0.0);
implement_unit!(ElectricCurrentDensity, {
    AMPERE_PER_SQUARE_CENTIMETER, "ampere per square centimeter", "A/cm²", 1e4, 0.0;
    AMPERE_PER_SQUARE_MILLIMETER, "ampere per square millimeter", "A/mm²", 1e6, 0.0;
    MILLIAMPERE_PER_SQUARE_CENTIMETER, "milliampere per square centimeter", "mA/cm²", 1e1, 0.0;
    AMPERE_PER_SQUARE_INCH, "ampere per square inch", "A/in²", 1.0 / (0.0254 * 0.0254), 0.0;
});

// [-2, 0, 1, 0, 0, 0, 1, 2]
implement_value_def!(LuminousExposure, Value<-2, 0, 1, 0, 0, 0, 1, 2>, LUX_SECOND, "lux second", "lx·s", 1.0, 0.0);
implement_unit!(LuminousExposure, PHOT_SECOND, "phot second", "ph·s", 1e4, 0.0);

// [-2, 0, 1, 1, 0, 0, 0, 0]
implement_value_def!(SurfaceChargeDensity, Value<-2, 0, 1, 1, 0, 0, 0, 0>, COULOMB_PER_SQUARE_METER, "coulomb per square meter", "C/m²", 1.0, 0.0);
pub type ElectricDisplacementField = SurfaceChargeDensity;
implement_unit!(SurfaceChargeDensity, {
    MICROCOULOMB_PER_SQUARE_METER, "microcoulomb per square meter", "µC/m²", 1e-6, 0.0;
    COULOMB_PER_SQUARE_CENTIMETER, "coulomb per square centimeter", "C/cm²", 1e4, 0.0;
    MICROCOULOMB_PER_SQUARE_CENTIMETER, "microcoulomb per square centimeter", "µC/cm²", 1e-2, 0.0;
});

// [-2, 1, -2, 0, 0, 0, 0, 0]
implement_value_def!(SpecificWeight, Value<-2, 1, -2, 0, 0, 0, 0, 0>, NEWTON_PER_CUBIC_METER, "newton per cubic meter", "N/m³", 1.0, 0.0);
implement_unit!(SpecificWeight, {
    KILONEWTON_PER_CUBIC_METER, "kilonewton per cubic meter", "kN/m³", 1e3, 0.0;
    KILOGRAM_FORCE_PER_CUBIC_METER, "kilogram-force per cubic meter", "kgf/m³", 9.806_65, 0.0;
    POUND_FORCE_PER_CUBIC_FOOT, "pound-force per cubic foot", "lbf/ft³", 4.448_221_615_260_5 / 0.028_316_846_592, 0.0;
    POUND_FORCE_PER_CUBIC_INCH, "pound-force per cubic inch", "lbf/in³", 4.448_221_615_260_5 / 1.638_706_4e-5, 0.0;
});
implement_value_def!(PressureGradient, Value<-2, 1, -2, 0, 0, 0, 0, 0, 1>, PASCAL_PER_METER, "pascal per meter", "Pa/m", 1.0, 0.0);
implement_unit!(PressureGradient, {
    BAR_PER_METER, "bar per meter", "bar/m", 1e5, 0.0;
    PSI_PER_FOOT, "psi per foot", "psi/ft", 6_894.757_293_168_361 / 0.3048, 0.0;
});

// [-2, 1, -1, 0, 0, 0, 0, 0]
implement_value_def!(MassFlux, Value<-2, 1, -1, 0, 0, 0, 0, 0>, KILOGRAM_PER_SQUARE_METER_SECOND, "kilogram per square meter second", "kg/(m²·s)", 1.0, 0.0);
implement_unit!(MassFlux, GRAM_PER_SQUARE_CENTIMETER_SECOND, "gram per square centimeter second", "g/(cm²·s)", 10.0, 0.0);
implement_value_def!(SpecificAcousticImpedance, Value<-2, 1, -1, 0, 0, 0, 0, 0, 1>, RAYL, "rayl", "Rayl", 1.0, 0.0);
implement_unit!(SpecificAcousticImpedance, CGS_RAYL, "CGS rayl", "dyn·s/cm³", 10.0, 0.0);

// [-2, 1, 0, 0, 0, 0, 0, 0]
implement_value_def!(AreaDensity, Value<-2, 1, 0, 0, 0, 0, 0, 0>, KILOGRAM_PER_SQUARE_METER, "kilogram per square meter", "kg/m²", 1.0, 0.0);
implement_unit!(AreaDensity, {
    GRAM_PER_SQUARE_METER, "gram per square meter", "g/m²", 1e-3, 0.0;
    GRAM_PER_SQUARE_CENTIMETER, "gram per square centimeter", "g/cm²", 10.0, 0.0;
    OUNCE_PER_SQUARE_YARD, "ounce per square yard", "oz/yd²", 0.028_349_523_125 / 0.836_127_36, 0.0;
    OUNCE_PER_SQUARE_FOOT, "ounce per square foot", "oz/ft²", 0.028_349_523_125 / 0.092_903_04, 0.0;
    POUND_PER_SQUARE_FOOT, "pound per square foot", "lb/ft²", 0.453_592_37 / 0.092_903_04, 0.0;
    POUND_PER_ACRE, "pound per acre", "lb/ac", 0.453_592_37 / 4_046.856_422_4, 0.0;
});

// [-1, 0, 0, 0, 0, 0, 0, 0]
implement_value_def!(Wavenumber, Value<-1, 0, 0, 0, 0, 0, 0, 0>, RECIPROCAL_METER, "reciprocal meter", "m⁻¹", 1.0, 0.0);
implement_unit!(Wavenumber, {
    RECIPROCAL_CENTIMETER, "reciprocal centimeter", "cm⁻¹", 1e2, 0.0;
    RECIPROCAL_MILLIMETER, "reciprocal millimeter", "mm⁻¹", 1e3, 0.0;
    RECIPROCAL_NANOMETER, "reciprocal nanometer", "nm⁻¹", 1e9, 0.0;
    KAYSER, "kayser", "K", 1e2, 0.0;
});
implement_value_def!(OpticalPower, Value<-1, 0, 0, 0, 0, 0, 0, 0, 1>, DIOPTER, "diopter", "dpt", 1.0, 0.0);

// [-1, 0, 0, 0, 0, 0, 0, 1]
implement_value_def!(AngularWavenumber, Value<-1, 0, 0, 0, 0, 0, 0, 1>, RADIAN_PER_METER, "radian per meter", "rad/m", 1.0, 0.0);
implement_unit!(AngularWavenumber, RADIAN_PER_CENTIMETER, "radian per centimeter", "rad/cm", 1e2, 0.0);
pub type Curvature = AngularWavenumber;
implement_unit!(Curvature, {
    DEGREE_PER_METER, "degree per meter", "°/m", PI / 180.0, 0.0;
    DEGREE_PER_CENTIMETER, "degree per centimeter", "°/cm", 100.0 * PI / 180.0, 0.0;
});

// [-1, 0, 0, 0, 1, 0, 0, 0]
implement_value_def!(TemperatureGradient, Value<-1, 0, 0, 0, 1, 0, 0, 0>, KELVIN_PER_METER, "kelvin per meter", "K/m", 1.0, 0.0);
implement_unit!(TemperatureGradient, {
    KELVIN_PER_CENTIMETER, "kelvin per centimeter", "K/cm", 1e2, 0.0;
    KELVIN_PER_KILOMETER, "kelvin per kilometer", "K/km", 1e-3, 0.0;
    CELSIUS_PER_KILOMETER, "degree Celsius per kilometer", "°C/km", 1e-3, 0.0;
    FAHRENHEIT_PER_FOOT, "degree Fahrenheit per foot", "°F/ft", 5.0 / (9.0 * 0.3048), 0.0;
});

// [-1, 0, 0, 1, 0, 0, 0, 0]
implement_value_def!(MagneticFieldStrength, Value<-1, 0, 0, 1, 0, 0, 0, 0>, AMPERE_PER_METER, "ampere per meter", "A/m", 1.0, 0.0);
implement_unit!(MagneticFieldStrength, {
    KILOAMPERE_PER_METER, "kiloampere per meter", "kA/m", 1e3, 0.0;
    AMPERE_PER_CENTIMETER, "ampere per centimeter", "A/cm", 1e2, 0.0;
    OERSTED, "oersted", "Oe", 250.0 / PI, 0.0;
});

// [-1, 0, 1, 0, 0, 0, 0, 0]
implement_value_def!(Pace, Value<-1, 0, 1, 0, 0, 0, 0, 0>, SECOND_PER_METER, "second per meter", "s/m", 1.0, 0.0);
implement_unit!(Pace, {
    SECOND_PER_KILOMETER, "second per kilometer", "s/km", 1e-3, 0.0;
    MINUTE_PER_KILOMETER, "minute per kilometer", "min/km", 0.06, 0.0;
    MINUTE_PER_MILE, "minute per mile", "min/mi", 60.0 / 1_609.344, 0.0;
    SECOND_PER_FOOT, "second per foot", "s/ft", 1.0 / 0.3048, 0.0;
});

// [-1, 0, 1, 1, 0, 0, 0, 0]
implement_value_def!(LinearChargeDensity, Value<-1, 0, 1, 1, 0, 0, 0, 0>, COULOMB_PER_METER, "coulomb per meter", "C/m", 1.0, 0.0);
implement_unit!(LinearChargeDensity, {
    MILLICOULOMB_PER_METER, "millicoulomb per meter", "mC/m", 1e-3, 0.0;
    MICROCOULOMB_PER_METER, "microcoulomb per meter", "µC/m", 1e-6, 0.0;
    NANOCOULOMB_PER_METER, "nanocoulomb per meter", "nC/m", 1e-9, 0.0;
    COULOMB_PER_CENTIMETER, "coulomb per centimeter", "C/cm", 1e2, 0.0;
});

// [-1, 1, -3, 0, 0, 0, 0, -2]
implement_value_def!(SpectralRadiance, Value<-1, 1, -3, 0, 0, 0, 0, -2>, WATT_PER_CUBIC_METER_STERADIAN, "watt per cubic meter steradian", "W/(m³·sr)", 1.0, 0.0);
implement_unit!(SpectralRadiance, {
    WATT_PER_SQUARE_METER_STERADIAN_NANOMETER, "watt per square meter steradian nanometer", "W/(m²·sr·nm)", 1e9, 0.0;
    WATT_PER_SQUARE_METER_STERADIAN_MICROMETER, "watt per square meter steradian micrometer", "W/(m²·sr·µm)", 1e6, 0.0;
});

// [-1, 1, -3, 0, 0, 0, 0, 0]
implement_value_def!(VolumetricPowerDensity, Value<-1, 1, -3, 0, 0, 0, 0, 0>, WATT_PER_CUBIC_METER, "watt per cubic meter", "W/m³", 1.0, 0.0);
implement_unit!(VolumetricPowerDensity, {
    KILOWATT_PER_CUBIC_METER, "kilowatt per cubic meter", "kW/m³", 1e3, 0.0;
    MEGAWATT_PER_CUBIC_METER, "megawatt per cubic meter", "MW/m³", 1e6, 0.0;
    WATT_PER_LITER, "watt per liter", "W/L", 1e3, 0.0;
    WATT_PER_CUBIC_CENTIMETER, "watt per cubic centimeter", "W/cm³", 1e6, 0.0;
});
implement_value_def!(PressureRate, Value<-1, 1, -3, 0, 0, 0, 0, 0, 1>, PASCAL_PER_SECOND, "pascal per second", "Pa/s", 1.0, 0.0);
implement_unit!(PressureRate, BAR_PER_SECOND, "bar per second", "bar/s", 1e5, 0.0);

// [-1, 1, -2, 0, -1, 0, 0, 0]
implement_value_def!(VolumetricHeatCapacity, Value<-1, 1, -2, 0, -1, 0, 0, 0>, JOULE_PER_CUBIC_METER_KELVIN, "joule per cubic meter kelvin", "J/(m³·K)", 1.0, 0.0);
implement_unit!(VolumetricHeatCapacity, {
    KILOJOULE_PER_CUBIC_METER_KELVIN, "kilojoule per cubic meter kelvin", "kJ/(m³·K)", 1e3, 0.0;
    MEGAJOULE_PER_CUBIC_METER_KELVIN, "megajoule per cubic meter kelvin", "MJ/(m³·K)", 1e6, 0.0;
    JOULE_PER_CUBIC_CENTIMETER_KELVIN, "joule per cubic centimeter kelvin", "J/(cm³·K)", 1e6, 0.0;
});

// [-1, 1, -2, 0, 0, 0, 0, 0]
implement_value_def!(Pressure, Value<-1, 1, -2, 0, 0, 0, 0, 0>, PASCAL, "pascal", "Pa", 1.0, 0.0);
pub type Stress = Pressure;
implement_unit!(Pressure, {
    MILLIPASCAL, "millipascal", "mPa", 1e-3, 0.0;
    MICROPASCAL, "micropascal", "µPa", 1e-6, 0.0;
    HECTOPASCAL, "hectopascal", "hPa", 1e2, 0.0;
    KILOPASCAL, "kilopascal", "kPa", 1e3, 0.0;
    MEGAPASCAL, "megapascal", "MPa", 1e6, 0.0;
    GIGAPASCAL, "gigapascal", "GPa", 1e9, 0.0;
    BAR, "bar", "bar", 1e5, 0.0;
    MILLIBAR, "millibar", "mbar", 1e2, 0.0;
    MICROBAR, "microbar", "µbar", 1e-1, 0.0;
    BARYE, "barye", "Ba", 1e-1, 0.0;
    ATMOSPHERE, "standard atmosphere", "atm", 101_325.0, 0.0;
    TECHNICAL_ATMOSPHERE, "technical atmosphere", "at", 98_066.5, 0.0;
    TORR, "torr", "Torr", 101_325.0 / 760.0, 0.0;
    MMHG, "millimeter of mercury", "mmHg", 133.322_387_415, 0.0;
    INHG, "inch of mercury", "inHg", 3_386.388_640_341, 0.0;
    CMH2O, "centimeter of water", "cmH₂O", 98.066_5, 0.0;
    INH2O, "inch of water", "inH₂O", 249.088_91, 0.0;
    PSI, "pound-force per square inch", "psi", 6_894.757_293_168_361, 0.0;
    KSI, "kilopound-force per square inch", "ksi", 6_894_757.293_168_361, 0.0;
    PSF, "pound-force per square foot", "psf", 47.880_258_980_335_84, 0.0;
});
implement_value_def!(EnergyDensity, Value<-1, 1, -2, 0, 0, 0, 0, 0, 1>, JOULE_PER_CUBIC_METER, "joule per cubic meter", "J/m³", 1.0, 0.0);
implement_unit!(EnergyDensity, {
    MEGAJOULE_PER_LITER, "megajoule per liter", "MJ/L", 1e9, 0.0;
    WATT_HOUR_PER_LITER, "watt-hour per liter", "Wh/L", 3.6e6, 0.0;
});

// [-1, 1, -1, 0, 0, 0, 0, 0]
implement_value_def!(DynamicViscosity, Value<-1, 1, -1, 0, 0, 0, 0, 0>, PASCAL_SECOND, "pascal second", "Pa·s", 1.0, 0.0);
implement_unit!(DynamicViscosity, {
    MILLIPASCAL_SECOND, "millipascal second", "mPa·s", 1e-3, 0.0;
    MICROPASCAL_SECOND, "micropascal second", "µPa·s", 1e-6, 0.0;
    POISE, "poise", "P", 0.1, 0.0;
    CENTIPOISE, "centipoise", "cP", 1e-3, 0.0;
    REYN, "reyn", "reyn", 6_894.757_293_168_361, 0.0;
    POUND_FORCE_SECOND_PER_SQUARE_FOOT, "pound-force second per square foot", "lbf·s/ft²", 47.880_258_980_335_84, 0.0;
});

// [-1, 1, 0, 0, 0, 0, 0, 0]
implement_value_def!(LinearMassDensity, Value<-1, 1, 0, 0, 0, 0, 0, 0>, KILOGRAM_PER_METER, "kilogram per meter", "kg/m", 1.0, 0.0);
implement_unit!(LinearMassDensity, {
    GRAM_PER_METER, "gram per meter", "g/m", 1e-3, 0.0;
    TEX, "tex", "tex", 1e-6, 0.0;
    DECITEX, "decitex", "dtex", 1e-7, 0.0;
    DENIER, "denier", "den", 1.0 / 9e6, 0.0;
    POUND_PER_FOOT, "pound per foot", "lb/ft", 0.453_592_37 / 0.3048, 0.0;
    POUND_PER_YARD, "pound per yard", "lb/yd", 0.453_592_37 / 0.9144, 0.0;
    POUND_PER_INCH, "pound per inch", "lb/in", 0.453_592_37 / 0.0254, 0.0;
});

// [0, -1, -1, 0, 0, 0, 0, 0]
implement_value_def!(SpecificActivity, Value<0, -1, -1, 0, 0, 0, 0, 0>, BECQUEREL_PER_KILOGRAM, "becquerel per kilogram", "Bq/kg", 1.0, 0.0);
implement_unit!(SpecificActivity, {
    BECQUEREL_PER_GRAM, "becquerel per gram", "Bq/g", 1e3, 0.0;
    CURIE_PER_GRAM, "curie per gram", "Ci/g", 3.7e13, 0.0;
});

// [0, -1, 0, 0, 0, 1, 0, 0]
implement_value_def!(Molality, Value<0, -1, 0, 0, 0, 1, 0, 0>, MOLE_PER_KILOGRAM, "mole per kilogram", "mol/kg", 1.0, 0.0);
implement_unit!(Molality, {
    MILLIMOLE_PER_KILOGRAM, "millimole per kilogram", "mmol/kg", 1e-3, 0.0;
    MICROMOLE_PER_KILOGRAM, "micromole per kilogram", "µmol/kg", 1e-6, 0.0;
});

// [0, -1, 1, 1, 0, 0, 0, 0]
implement_value_def!(RadiationExposure, Value<0, -1, 1, 1, 0, 0, 0, 0>, COULOMB_PER_KILOGRAM, "coulomb per kilogram", "C/kg", 1.0, 0.0);
implement_unit!(RadiationExposure, {
    MILLICOULOMB_PER_KILOGRAM, "millicoulomb per kilogram", "mC/kg", 1e-3, 0.0;
    ROENTGEN, "roentgen", "R", 2.58e-4, 0.0;
});
pub type SpecificCharge = RadiationExposure;
implement_unit!(SpecificCharge, COULOMB_PER_GRAM, "coulomb per gram", "C/g", 1e3, 0.0);

// [0, -1, 1, 1, 0, 0, 0, 1]
implement_value_def!(GyromagneticRatio, Value<0, -1, 1, 1, 0, 0, 0, 1>, RADIAN_PER_SECOND_TESLA, "radian per second tesla", "rad/(s·T)", 1.0, 0.0);
implement_unit!(GyromagneticRatio, MEGAHERTZ_PER_TESLA, "megahertz per tesla", "MHz/T", TAU * 1e6, 0.0);

// [0, -1, 2, 0, 0, 0, 0, 0]
implement_value_def!(Compliance, Value<0, -1, 2, 0, 0, 0, 0, 0>, METER_PER_NEWTON, "meter per newton", "m/N", 1.0, 0.0);
implement_unit!(Compliance, {
    MILLIMETER_PER_NEWTON, "millimeter per newton", "mm/N", 1e-3, 0.0;
    INCH_PER_POUND_FORCE, "inch per pound-force", "in/lbf", 0.0254 / 4.448_221_615_260_5, 0.0;
});

// [0, -1, 2, 1, 0, 0, 0, 0]
implement_value_def!(ElectricMobility, Value<0, -1, 2, 1, 0, 0, 0, 0>, SQUARE_METER_PER_VOLT_SECOND, "square meter per volt second", "m²/(V·s)", 1.0, 0.0);
implement_unit!(ElectricMobility, SQUARE_CENTIMETER_PER_VOLT_SECOND, "square centimeter per volt second", "cm²/(V·s)", 1e-4, 0.0);

// [0, -1, 3, 0, 1, 0, 0, 0]
implement_value_def!(ThermalInsulance, Value<0, -1, 3, 0, 1, 0, 0, 0>, SQUARE_METER_KELVIN_PER_WATT, "square meter kelvin per watt", "m²·K/W", 1.0, 0.0);
implement_unit!(ThermalInsulance, {
    R_VALUE_US, "US R-value", "ft²·°F·h/BTU", 0.092_903_04 * 2_000.0 / 1_055.055_852_62, 0.0;
    CLO, "clo", "clo", 0.155, 0.0;
    TOG, "tog", "tog", 0.1, 0.0;
});

// [0, -1, 3, 2, 0, -1, 0, 0]
implement_value_def!(MolarConductivity, Value<0, -1, 3, 2, 0, -1, 0, 0>, SIEMENS_SQUARE_METER_PER_MOLE, "siemens square meter per mole", "S·m²/mol", 1.0, 0.0);
implement_unit!(MolarConductivity, SIEMENS_SQUARE_CENTIMETER_PER_MOLE, "siemens square centimeter per mole", "S·cm²/mol", 1e-4, 0.0);

// [0, 0, -3, 0, 0, 0, 0, 1]
implement_value_def!(AngularJerk, Value<0, 0, -3, 0, 0, 0, 0, 1>, RADIAN_PER_SECOND_CUBED, "radian per second cubed", "rad/s³", 1.0, 0.0);
implement_unit!(AngularJerk, {
    DEGREE_PER_SECOND_CUBED, "degree per second cubed", "°/s³", PI / 180.0, 0.0;
    REVOLUTION_PER_SECOND_CUBED, "revolution per second cubed", "rev/s³", TAU, 0.0;
});

// [0, 0, -2, 0, 0, 0, 0, 1]
implement_value_def!(AngularAcceleration, Value<0, 0, -2, 0, 0, 0, 0, 1>, RADIAN_PER_SECOND_SQUARED, "radian per second squared", "rad/s²", 1.0, 0.0);
implement_unit!(AngularAcceleration, {
    DEGREE_PER_SECOND_SQUARED, "degree per second squared", "°/s²", PI / 180.0, 0.0;
    REVOLUTION_PER_SECOND_SQUARED, "revolution per second squared", "rev/s²", TAU, 0.0;
    RPM_PER_SECOND, "rpm per second", "rpm/s", TAU / 60.0, 0.0;
});

// [0, 0, -1, 0, 0, 0, 0, 0]
implement_value_def!(Frequency, Value<0, 0, -1, 0, 0, 0, 0, 0>, HERTZ, "hertz", "Hz", 1.0, 0.0);
implement_unit!(Frequency, {
    MILLIHERTZ, "millihertz", "mHz", 1e-3, 0.0;
    KILOHERTZ, "kilohertz", "kHz", 1e3, 0.0;
    MEGAHERTZ, "megahertz", "MHz", 1e6, 0.0;
    GIGAHERTZ, "gigahertz", "GHz", 1e9, 0.0;
    TERAHERTZ, "terahertz", "THz", 1e12, 0.0;
    PETAHERTZ, "petahertz", "PHz", 1e15, 0.0;
    CYCLES_PER_MINUTE, "cycles per minute", "cpm", 1.0 / 60.0, 0.0;
    BEATS_PER_MINUTE, "beats per minute", "bpm", 1.0 / 60.0, 0.0;
});
implement_value_def!(Radioactivity, Value<0, 0, -1, 0, 0, 0, 0, 0, 1>, BECQUEREL, "becquerel", "Bq", 1.0, 0.0);
implement_unit!(Radioactivity, {
    KILOBECQUEREL, "kilobecquerel", "kBq", 1e3, 0.0;
    MEGABECQUEREL, "megabecquerel", "MBq", 1e6, 0.0;
    GIGABECQUEREL, "gigabecquerel", "GBq", 1e9, 0.0;
    CURIE, "curie", "Ci", 3.7e10, 0.0;
    MILLICURIE, "millicurie", "mCi", 3.7e7, 0.0;
    MICROCURIE, "microcurie", "µCi", 3.7e4, 0.0;
    RUTHERFORD, "rutherford", "Rd", 1e6, 0.0;
});

// [0, 0, -1, 0, 0, 0, 0, 1]
implement_value_def!(AngularVelocity, Value<0, 0, -1, 0, 0, 0, 0, 1>, RADIAN_PER_SECOND, "radian per second", "rad/s", 1.0, 0.0);
implement_unit!(AngularVelocity, {
    RADIAN_PER_MINUTE, "radian per minute", "rad/min", 1.0 / 60.0, 0.0;
    DEGREE_PER_SECOND, "degree per second", "°/s", PI / 180.0, 0.0;
    DEGREE_PER_MINUTE, "degree per minute", "°/min", PI / 10_800.0, 0.0;
    REVOLUTION_PER_SECOND, "revolution per second", "rps", TAU, 0.0;
    REVOLUTION_PER_MINUTE, "revolution per minute", "rpm", TAU / 60.0, 0.0;
});

// [0, 0, -1, 0, 0, 1, 0, 0]
implement_value_def!(CatalyticActivity, Value<0, 0, -1, 0, 0, 1, 0, 0>, KATAL, "katal", "kat", 1.0, 0.0);
implement_unit!(CatalyticActivity, {
    MILLIKATAL, "millikatal", "mkat", 1e-3, 0.0;
    MICROKATAL, "microkatal", "µkat", 1e-6, 0.0;
    NANOKATAL, "nanokatal", "nkat", 1e-9, 0.0;
    ENZYME_UNIT, "enzyme unit", "U", 1.0 / 6e7, 0.0;
});
implement_value_def!(MolarFlowRate, Value<0, 0, -1, 0, 0, 1, 0, 0, 1>, MOLE_PER_SECOND, "mole per second", "mol/s", 1.0, 0.0);
implement_unit!(MolarFlowRate, {
    MOLE_PER_MINUTE, "mole per minute", "mol/min", 1.0 / 60.0, 0.0;
    MOLE_PER_HOUR, "mole per hour", "mol/h", 1.0 / 3_600.0, 0.0;
    KILOMOLE_PER_SECOND, "kilomole per second", "kmol/s", 1e3, 0.0;
});

// [0, 0, -1, 0, 1, 0, 0, 0]
implement_value_def!(TemperatureRate, Value<0, 0, -1, 0, 1, 0, 0, 0>, KELVIN_PER_SECOND, "kelvin per second", "K/s", 1.0, 0.0);
implement_unit!(TemperatureRate, {
    KELVIN_PER_MINUTE, "kelvin per minute", "K/min", 1.0 / 60.0, 0.0;
    KELVIN_PER_HOUR, "kelvin per hour", "K/h", 1.0 / 3_600.0, 0.0;
    CELSIUS_PER_MINUTE, "degree Celsius per minute", "°C/min", 1.0 / 60.0, 0.0;
    FAHRENHEIT_PER_MINUTE, "degree Fahrenheit per minute", "°F/min", 1.0 / 108.0, 0.0;
});

// [0, 0, -1, 1, 0, 0, 0, 0]
implement_value_def!(CurrentRate, Value<0, 0, -1, 1, 0, 0, 0, 0>, AMPERE_PER_SECOND, "ampere per second", "A/s", 1.0, 0.0);
implement_unit!(CurrentRate, {
    MILLIAMPERE_PER_SECOND, "milliampere per second", "mA/s", 1e-3, 0.0;
    AMPERE_PER_MILLISECOND, "ampere per millisecond", "A/ms", 1e3, 0.0;
    AMPERE_PER_MICROSECOND, "ampere per microsecond", "A/µs", 1e6, 0.0;
});

// [0, 0, 0, 0, -1, 0, 0, 0]
implement_value_def!(ThermalExpansionCoefficient, Value<0, 0, 0, 0, -1, 0, 0, 0>, RECIPROCAL_KELVIN, "reciprocal kelvin", "K⁻¹", 1.0, 0.0);
implement_unit!(ThermalExpansionCoefficient, {
    RECIPROCAL_CELSIUS, "reciprocal degree Celsius", "°C⁻¹", 1.0, 0.0;
    RECIPROCAL_FAHRENHEIT, "reciprocal degree Fahrenheit", "°F⁻¹", 1.8, 0.0;
    PPM_PER_KELVIN, "parts per million per kelvin", "ppm/K", 1e-6, 0.0;
});

// [0, 0, 0, 0, 0, 0, 0, 0]
implement_value_def!(Dimensionless, Value<0, 0, 0, 0, 0, 0, 0, 0>, ONE, "one", "", 1.0, 0.0);
pub type DimLess = Dimensionless;
implement_unit!(Dimensionless, {
    PERCENT, "percent", "%", 1e-2, 0.0;
    PERMILLE, "permille", "‰", 1e-3, 0.0;
    BASIS_POINT, "basis point", "‱", 1e-4, 0.0;
    PPM, "parts per million", "ppm", 1e-6, 0.0;
    PPB, "parts per billion", "ppb", 1e-9, 0.0;
    PPT, "parts per trillion", "ppt", 1e-12, 0.0;
    PPQ, "parts per quadrillion", "ppq", 1e-15, 0.0;
    DOZEN, "dozen", "doz", 12.0, 0.0;
    GROSS, "gross", "gr", 144.0, 0.0;
});

// [0, 0, 0, 0, 0, 0, 0, 1]
implement_value_def!(Angle, Value<0, 0, 0, 0, 0, 0, 0, 1>, RADIAN, "radian", "rad", 1.0, 0.0);
implement_unit!(Angle, {
    MILLIRADIAN, "milliradian", "mrad", 1e-3, 0.0;
    MICRORADIAN, "microradian", "µrad", 1e-6, 0.0;
    DEGREE, "degree", "°", PI / 180.0, 0.0;
    ARCMINUTE, "arcminute", "′", PI / 10_800.0, 0.0;
    ARCSECOND, "arcsecond", "″", PI / 648_000.0, 0.0;
    MILLIARCSECOND, "milliarcsecond", "mas", PI / 648_000_000.0, 0.0;
    GRADIAN, "gradian", "gon", PI / 200.0, 0.0;
    REVOLUTION, "revolution", "rev", TAU, 0.0;
    TURN, "turn", "tr", TAU, 0.0;
    QUADRANT, "quadrant", "quad", PI / 2.0, 0.0;
    NATO_MIL, "NATO mil", "mil", TAU / 6_400.0, 0.0;
});

// [0, 0, 0, 0, 0, 0, 0, 2]
implement_value_def!(SolidAngle, Value<0, 0, 0, 0, 0, 0, 0, 2>, STERADIAN, "steradian", "sr", 1.0, 0.0);
implement_unit!(SolidAngle, {
    MILLISTERADIAN, "millisteradian", "msr", 1e-3, 0.0;
    SQUARE_DEGREE, "square degree", "deg²", (PI / 180.0) * (PI / 180.0), 0.0;
    SQUARE_ARCMINUTE, "square arcminute", "arcmin²", (PI / 10_800.0) * (PI / 10_800.0), 0.0;
    SQUARE_ARCSECOND, "square arcsecond", "arcsec²", (PI / 648_000.0) * (PI / 648_000.0), 0.0;
    SPAT, "spat", "sp", 4.0 * PI, 0.0;
});

// [0, 0, 0, 0, 0, 0, 1, 0]
implement_value_def!(LuminousIntensity, Value<0, 0, 0, 0, 0, 0, 1, 0>, CANDELA, "candela", "cd", 1.0, 0.0);
implement_unit!(LuminousIntensity, {
    MILLICANDELA, "millicandela", "mcd", 1e-3, 0.0;
    KILOCANDELA, "kilocandela", "kcd", 1e3, 0.0;
    HEFNERKERZE, "Hefnerkerze", "HK", 0.903_3, 0.0;
    CANDLEPOWER, "candlepower", "cp", 0.981, 0.0;
});

// [0, 0, 0, 0, 0, 0, 1, 2]
implement_value_def!(LuminousFlux, Value<0, 0, 0, 0, 0, 0, 1, 2>, LUMEN, "lumen", "lm", 1.0, 0.0);
implement_unit!(LuminousFlux, {
    MILLILUMEN, "millilumen", "mlm", 1e-3, 0.0;
    KILOLUMEN, "kilolumen", "klm", 1e3, 0.0;
});

// [0, 0, 0, 0, 0, 1, 0, 0]
implement_value_def!(AmountOfSubstance, Value<0, 0, 0, 0, 0, 1, 0, 0>, MOLE, "mole", "mol", 1.0, 0.0);
implement_unit!(AmountOfSubstance, {
    KILOMOLE, "kilomole", "kmol", 1e3, 0.0;
    MILLIMOLE, "millimole", "mmol", 1e-3, 0.0;
    MICROMOLE, "micromole", "µmol", 1e-6, 0.0;
    NANOMOLE, "nanomole", "nmol", 1e-9, 0.0;
    PICOMOLE, "picomole", "pmol", 1e-12, 0.0;
    FEMTOMOLE, "femtomole", "fmol", 1e-15, 0.0;
    POUND_MOLE, "pound-mole", "lbmol", 453.592_37, 0.0;
    PARTICLE, "particle", "entity", 1.0 / 6.022_140_76e23, 0.0;
});

// [0, 0, 0, 0, 1, 0, 0, 0]
implement_value_def!(Temperature, Value<0, 0, 0, 0, 1, 0, 0, 0>, KELVIN, "kelvin", "K", 1.0, 0.0);
implement_unit!(Temperature, {
    MILLIKELVIN, "millikelvin", "mK", 1e-3, 0.0;
    MICROKELVIN, "microkelvin", "µK", 1e-6, 0.0;
    CELSIUS, "degree Celsius", "°C", 1.0, 273.15;
    FAHRENHEIT, "degree Fahrenheit", "°F", 5.0 / 9.0, 459.67 * (5.0 / 9.0);
    RANKINE, "degree Rankine", "°R", 5.0 / 9.0, 0.0;
    REAUMUR, "degree Réaumur", "°Ré", 1.25, 273.15;
});
implement_value_def!(TemperatureDelta, Value<0, 0, 0, 0, 1, 0, 0, 0, 1>, KELVIN, "kelvin", "K", 1.0, 0.0);
impl Temperature {
    pub const fn as_delta(self) -> TemperatureDelta {
        TemperatureDelta::new_def(self.get_base_value())
    }
}

// [0, 0, 0, 1, 0, 0, 0, 0]
implement_value_def!(ElectricCurrent, Value<0, 0, 0, 1, 0, 0, 0, 0>, AMPERE, "ampere", "A", 1.0, 0.0);
implement_unit!(ElectricCurrent, {
    MEGAAMPERE, "megaampere", "MA", 1e6, 0.0;
    KILOAMPERE, "kiloampere", "kA", 1e3, 0.0;
    MILLIAMPERE, "milliampere", "mA", 1e-3, 0.0;
    MICROAMPERE, "microampere", "µA", 1e-6, 0.0;
    NANOAMPERE, "nanoampere", "nA", 1e-9, 0.0;
    PICOAMPERE, "picoampere", "pA", 1e-12, 0.0;
    ABAMPERE, "abampere", "abA", 10.0, 0.0;
    BIOT, "biot", "Bi", 10.0, 0.0;
    STATAMPERE, "statampere", "statA", 1.0 / 2.997_924_58e9, 0.0;
});

// [0, 0, 1, 0, 0, 0, 0, 0]
implement_value_def!(Time, Value<0, 0, 1, 0, 0, 0, 0, 0>, SECOND, "second", "s", 1.0, 0.0);
implement_unit!(Time, {
    ATTOSECOND, "attosecond", "as", 1e-18, 0.0;
    FEMTOSECOND, "femtosecond", "fs", 1e-15, 0.0;
    PICOSECOND, "picosecond", "ps", 1e-12, 0.0;
    NANOSECOND, "nanosecond", "ns", 1e-9, 0.0;
    MICROSECOND, "microsecond", "µs", 1e-6, 0.0;
    MILLISECOND, "millisecond", "ms", 1e-3, 0.0;
    SVEDBERG, "svedberg", "S", 1e-13, 0.0;
    SHAKE, "shake", "shake", 1e-8, 0.0;
    MINUTE, "minute", "min", 60.0, 0.0;
    HOUR, "hour", "h", 3_600.0, 0.0;
    DAY, "day", "d", 86_400.0, 0.0;
    SIDEREAL_DAY, "sidereal day", "d_sid", 86_164.090_5, 0.0;
    WEEK, "week", "wk", 604_800.0, 0.0;
    FORTNIGHT, "fortnight", "fn", 1_209_600.0, 0.0;
    JULIAN_YEAR, "Julian year", "a", 31_557_600.0, 0.0;
    TROPICAL_YEAR, "tropical year", "yr_trop", 31_556_925.2, 0.0;
    SIDEREAL_YEAR, "sidereal year", "yr_sid", 31_558_149.763_5, 0.0;
    PLANCK_TIME, "Planck time", "t_P", 5.391_247e-44, 0.0;
});

// [0, 0, 1, 0, 0, 0, 1, 2]
implement_value_def!(LuminousEnergy, Value<0, 0, 1, 0, 0, 0, 1, 2>, LUMEN_SECOND, "lumen second", "lm·s", 1.0, 0.0);
implement_unit!(LuminousEnergy, {
    TALBOT, "talbot", "T", 1.0, 0.0;
    LUMEN_HOUR, "lumen hour", "lm·h", 3_600.0, 0.0;
});

// [0, 0, 1, 1, 0, -1, 0, 0]
implement_value_def!(MolarElectricCharge, Value<0, 0, 1, 1, 0, -1, 0, 0>, COULOMB_PER_MOLE, "coulomb per mole", "C/mol", 1.0, 0.0);
implement_unit!(MolarElectricCharge, FARADAY_CONSTANT, "Faraday constant", "F", 96_485.332_123_310_02, 0.0);

// [0, 0, 1, 1, 0, 0, 0, 0]
implement_value_def!(ElectricCharge, Value<0, 0, 1, 1, 0, 0, 0, 0>, COULOMB, "coulomb", "C", 1.0, 0.0);
implement_unit!(ElectricCharge, {
    KILOCOULOMB, "kilocoulomb", "kC", 1e3, 0.0;
    MILLICOULOMB, "millicoulomb", "mC", 1e-3, 0.0;
    MICROCOULOMB, "microcoulomb", "µC", 1e-6, 0.0;
    NANOCOULOMB, "nanocoulomb", "nC", 1e-9, 0.0;
    PICOCOULOMB, "picocoulomb", "pC", 1e-12, 0.0;
    AMPERE_HOUR, "ampere-hour", "Ah", 3_600.0, 0.0;
    MILLIAMPERE_HOUR, "milliampere-hour", "mAh", 3.6, 0.0;
    AMPERE_MINUTE, "ampere-minute", "Amin", 60.0, 0.0;
    ELEMENTARY_CHARGE, "elementary charge", "e", 1.602_176_634e-19, 0.0;
    FARADAY, "faraday", "Fd", 96_485.332_123_310_02, 0.0;
    ABCOULOMB, "abcoulomb", "abC", 10.0, 0.0;
    STATCOULOMB, "statcoulomb", "statC", 1.0 / 2.997_924_58e9, 0.0;
    FRANKLIN, "franklin", "Fr", 1.0 / 2.997_924_58e9, 0.0;
});

// [0, 1, -3, 0, -4, 0, 0, 0]
implement_value_def!(StefanBoltzmann, Value<0, 1, -3, 0, -4, 0, 0, 0>, WATT_PER_SQUARE_METER_KELVIN_FOURTH, "watt per square meter kelvin to the fourth", "W/(m²·K⁴)", 1.0, 0.0);
implement_unit!(StefanBoltzmann, STEFAN_BOLTZMANN_CONSTANT, "Stefan-Boltzmann constant", "σ", 5.670_374_419e-8, 0.0);

// [0, 1, -3, 0, -1, 0, 0, 0]
implement_value_def!(HeatTransferCoefficient, Value<0, 1, -3, 0, -1, 0, 0, 0>, WATT_PER_SQUARE_METER_KELVIN, "watt per square meter kelvin", "W/(m²·K)", 1.0, 0.0);
pub type ThermalTransmittance = HeatTransferCoefficient;
implement_unit!(HeatTransferCoefficient, {
    WATT_PER_SQUARE_METER_CELSIUS, "watt per square meter degree Celsius", "W/(m²·°C)", 1.0, 0.0;
    BTU_PER_HOUR_SQUARE_FOOT_FAHRENHEIT, "BTU per hour square foot degree Fahrenheit", "BTU/(h·ft²·°F)", 1_055.055_852_62 / (2_000.0 * 0.092_903_04), 0.0;
    CALORIE_PER_SECOND_SQUARE_CENTIMETER_CELSIUS, "calorie per second square centimeter degree Celsius", "cal/(s·cm²·°C)", 41_840.0, 0.0;
});

// [0, 1, -3, 0, 0, 0, 0, -2]
implement_value_def!(Radiance, Value<0, 1, -3, 0, 0, 0, 0, -2>, WATT_PER_SQUARE_METER_STERADIAN, "watt per square meter steradian", "W/(m²·sr)", 1.0, 0.0);
implement_unit!(Radiance, {
    MILLIWATT_PER_SQUARE_METER_STERADIAN, "milliwatt per square meter steradian", "mW/(m²·sr)", 1e-3, 0.0;
    WATT_PER_SQUARE_CENTIMETER_STERADIAN, "watt per square centimeter steradian", "W/(cm²·sr)", 1e4, 0.0;
});

// [0, 1, -3, 0, 0, 0, 0, 0]
implement_value_def!(Irradiance, Value<0, 1, -3, 0, 0, 0, 0, 0>, WATT_PER_SQUARE_METER, "watt per square meter", "W/m²", 1.0, 0.0);
pub type SoundIntensity = Irradiance;
implement_unit!(Irradiance, {
    MILLIWATT_PER_SQUARE_METER, "milliwatt per square meter", "mW/m²", 1e-3, 0.0;
    KILOWATT_PER_SQUARE_METER, "kilowatt per square meter", "kW/m²", 1e3, 0.0;
    MEGAWATT_PER_SQUARE_METER, "megawatt per square meter", "MW/m²", 1e6, 0.0;
    WATT_PER_SQUARE_CENTIMETER, "watt per square centimeter", "W/cm²", 1e4, 0.0;
    MILLIWATT_PER_SQUARE_CENTIMETER, "milliwatt per square centimeter", "mW/cm²", 10.0, 0.0;
    ERG_PER_SECOND_SQUARE_CENTIMETER, "erg per second square centimeter", "erg/(s·cm²)", 1e-3, 0.0;
    LANGLEY_PER_MINUTE, "langley per minute", "Ly/min", 41_840.0 / 60.0, 0.0;
});
pub type HeatFluxDensity = Irradiance;
implement_unit!(HeatFluxDensity, BTU_PER_HOUR_SQUARE_FOOT, "BTU per hour square foot", "BTU/(h·ft²)", 1_055.055_852_62 / (3_600.0 * 0.092_903_04), 0.0);

// [0, 1, -2, -1, 0, 0, 0, 0]
implement_value_def!(MagneticFluxDensity, Value<0, 1, -2, -1, 0, 0, 0, 0>, TESLA, "tesla", "T", 1.0, 0.0);
implement_unit!(MagneticFluxDensity, {
    KILOTESLA, "kilotesla", "kT", 1e3, 0.0;
    MILLITESLA, "millitesla", "mT", 1e-3, 0.0;
    MICROTESLA, "microtesla", "µT", 1e-6, 0.0;
    NANOTESLA, "nanotesla", "nT", 1e-9, 0.0;
    PICOTESLA, "picotesla", "pT", 1e-12, 0.0;
    GAUSS, "gauss", "G", 1e-4, 0.0;
    MILLIGAUSS, "milligauss", "mG", 1e-7, 0.0;
    GAMMA, "gamma", "γ", 1e-9, 0.0;
});

// [0, 1, -2, 0, 0, 0, 0, 0]
implement_value_def!(SurfaceTension, Value<0, 1, -2, 0, 0, 0, 0, 0>, NEWTON_PER_METER, "newton per meter", "N/m", 1.0, 0.0);
implement_unit!(SurfaceTension, {
    MILLINEWTON_PER_METER, "millinewton per meter", "mN/m", 1e-3, 0.0;
    DYNE_PER_CENTIMETER, "dyne per centimeter", "dyn/cm", 1e-3, 0.0;
});
pub type Stiffness = SurfaceTension;
implement_unit!(Stiffness, {
    KILONEWTON_PER_METER, "kilonewton per meter", "kN/m", 1e3, 0.0;
    NEWTON_PER_MILLIMETER, "newton per millimeter", "N/mm", 1e3, 0.0;
    POUND_FORCE_PER_INCH, "pound-force per inch", "lbf/in", 4.448_221_615_260_5 / 0.0254, 0.0;
    POUND_FORCE_PER_FOOT, "pound-force per foot", "lbf/ft", 4.448_221_615_260_5 / 0.3048, 0.0;
});
implement_value_def!(RadiantExposure, Value<0, 1, -2, 0, 0, 0, 0, 0, 1>, JOULE_PER_SQUARE_METER, "joule per square meter", "J/m²", 1.0, 0.0);
implement_unit!(RadiantExposure, {
    KILOJOULE_PER_SQUARE_METER, "kilojoule per square meter", "kJ/m²", 1e3, 0.0;
    ERG_PER_SQUARE_CENTIMETER, "erg per square centimeter", "erg/cm²", 1e-3, 0.0;
    LANGLEY, "langley", "Ly", 41_840.0, 0.0;
});
implement_value_def!(SpectralFluxDensity, Value<0, 1, -2, 0, 0, 0, 0, 0, 2>, JANSKY, "jansky", "Jy", 1e-26, 0.0);

// [0, 1, -1, 0, 0, 0, 0, 0]
implement_value_def!(MassFlowRate, Value<0, 1, -1, 0, 0, 0, 0, 0>, KILOGRAM_PER_SECOND, "kilogram per second", "kg/s", 1.0, 0.0);
implement_unit!(MassFlowRate, {
    GRAM_PER_SECOND, "gram per second", "g/s", 1e-3, 0.0;
    MILLIGRAM_PER_SECOND, "milligram per second", "mg/s", 1e-6, 0.0;
    KILOGRAM_PER_MINUTE, "kilogram per minute", "kg/min", 1.0 / 60.0, 0.0;
    KILOGRAM_PER_HOUR, "kilogram per hour", "kg/h", 1.0 / 3_600.0, 0.0;
    TONNE_PER_HOUR, "tonne per hour", "t/h", 1_000.0 / 3_600.0, 0.0;
    TONNE_PER_DAY, "tonne per day", "t/d", 1_000.0 / 86_400.0, 0.0;
    POUND_PER_SECOND, "pound per second", "lb/s", 0.453_592_37, 0.0;
    POUND_PER_MINUTE, "pound per minute", "lb/min", 0.453_592_37 / 60.0, 0.0;
    POUND_PER_HOUR, "pound per hour", "lb/h", 0.453_592_37 / 3_600.0, 0.0;
    SLUG_PER_SECOND, "slug per second", "slug/s", 14.593_902_937_206_364, 0.0;
});

// [0, 1, 0, 0, 0, -1, 0, 0]
implement_value_def!(MolarMass, Value<0, 1, 0, 0, 0, -1, 0, 0>, KILOGRAM_PER_MOLE, "kilogram per mole", "kg/mol", 1.0, 0.0);
implement_unit!(MolarMass, {
    GRAM_PER_MOLE, "gram per mole", "g/mol", 1e-3, 0.0;
    MILLIGRAM_PER_MOLE, "milligram per mole", "mg/mol", 1e-6, 0.0;
    KILOGRAM_PER_KILOMOLE, "kilogram per kilomole", "kg/kmol", 1e-3, 0.0;
    POUND_PER_POUND_MOLE, "pound per pound-mole", "lb/lbmol", 1e-3, 0.0;
});

// [0, 1, 0, 0, 0, 0, 0, 0]
implement_value_def!(Mass, Value<0, 1, 0, 0, 0, 0, 0, 0>, KILOGRAM, "kilogram", "kg", 1.0, 0.0);
implement_unit!(Mass, {
    PICOMASS_GRAM, "picogram", "pg", 1e-15, 0.0;
    NANOGRAM, "nanogram", "ng", 1e-12, 0.0;
    MICROGRAM, "microgram", "µg", 1e-9, 0.0;
    MILLIGRAM, "milligram", "mg", 1e-6, 0.0;
    GRAM, "gram", "g", 1e-3, 0.0;
    TONNE, "tonne", "t", 1e3, 0.0;
    KILOTONNE, "kilotonne", "kt", 1e6, 0.0;
    MEGATONNE, "megatonne", "Mt", 1e9, 0.0;
    CARAT, "carat", "ct", 2e-4, 0.0;
    GRAIN, "grain", "gr", 64.798_91e-6, 0.0;
    DRAM, "dram", "dr", 0.001_771_845_195_312_5, 0.0;
    OUNCE, "ounce", "oz", 0.028_349_523_125, 0.0;
    TROY_OUNCE, "troy ounce", "ozt", 0.031_103_476_8, 0.0;
    POUND, "pound", "lb", 0.453_592_37, 0.0;
    STONE, "stone", "st", 6.350_293_18, 0.0;
    SHORT_HUNDREDWEIGHT, "short hundredweight", "cwt (US)", 45.359_237, 0.0;
    LONG_HUNDREDWEIGHT, "long hundredweight", "cwt (UK)", 50.802_345_44, 0.0;
    SHORT_TON, "short ton", "ton (US)", 907.184_74, 0.0;
    LONG_TON, "long ton", "ton (UK)", 1_016.046_908_8, 0.0;
    SLUG, "slug", "slug", 14.593_902_937_206_364, 0.0;
    DALTON, "dalton", "Da", 1.660_539_066_60e-27, 0.0;
    ATOMIC_MASS_UNIT, "unified atomic mass unit", "u", 1.660_539_066_60e-27, 0.0;
    PLANCK_MASS, "Planck mass", "m_P", 2.176_434e-8, 0.0;
    EARTH_MASS, "Earth mass", "M⊕", 5.972_2e24, 0.0;
    SOLAR_MASS, "solar mass", "M☉", 1.988_47e30, 0.0;
});

// [1, -1, 0, 0, 0, 0, 0, 0]
implement_value_def!(SpecificLength, Value<1, -1, 0, 0, 0, 0, 0, 0>, METER_PER_KILOGRAM, "meter per kilogram", "m/kg", 1.0, 0.0);
implement_unit!(SpecificLength, {
    METER_PER_GRAM, "meter per gram", "m/g", 1e3, 0.0;
    YARD_PER_POUND, "yard per pound", "yd/lb", 0.9144 / 0.453_592_37, 0.0;
});

// [1, -1, 1, 0, 0, 0, 0, 0]
implement_value_def!(Fluidity, Value<1, -1, 1, 0, 0, 0, 0, 0>, RECIPROCAL_PASCAL_SECOND, "reciprocal pascal second", "(Pa·s)⁻¹", 1.0, 0.0);
implement_unit!(Fluidity, RHE, "rhe", "rhe", 10.0, 0.0);

// [1, -1, 2, 0, 0, 0, 0, 0]
implement_value_def!(Compressibility, Value<1, -1, 2, 0, 0, 0, 0, 0>, RECIPROCAL_PASCAL, "reciprocal pascal", "Pa⁻¹", 1.0, 0.0);
implement_unit!(Compressibility, {
    RECIPROCAL_BAR, "reciprocal bar", "bar⁻¹", 1e-5, 0.0;
    RECIPROCAL_ATMOSPHERE, "reciprocal atmosphere", "atm⁻¹", 1.0 / 101_325.0, 0.0;
    RECIPROCAL_PSI, "reciprocal psi", "psi⁻¹", 1.0 / 6_894.757_293_168_361, 0.0;
});

// [1, -1, 2, 0, 1, 0, 0, 0]
implement_value_def!(JouleThomsonCoefficient, Value<1, -1, 2, 0, 1, 0, 0, 0>, KELVIN_PER_PASCAL, "kelvin per pascal", "K/Pa", 1.0, 0.0);
implement_unit!(JouleThomsonCoefficient, {
    KELVIN_PER_BAR, "kelvin per bar", "K/bar", 1e-5, 0.0;
    KELVIN_PER_MEGAPASCAL, "kelvin per megapascal", "K/MPa", 1e-6, 0.0;
});

// [1, 0, -4, 0, 0, 0, 0, 0]
implement_value_def!(Snap, Value<1, 0, -4, 0, 0, 0, 0, 0>, METER_PER_SECOND_FOURTH, "meter per second to the fourth", "m/s⁴", 1.0, 0.0);
implement_unit!(Snap, FOOT_PER_SECOND_FOURTH, "foot per second to the fourth", "ft/s⁴", 0.3048, 0.0);

// [1, 0, -3, 0, 0, 0, 0, 0]
implement_value_def!(Jerk, Value<1, 0, -3, 0, 0, 0, 0, 0>, METER_PER_SECOND_CUBED, "meter per second cubed", "m/s³", 1.0, 0.0);
implement_unit!(Jerk, {
    CENTIMETER_PER_SECOND_CUBED, "centimeter per second cubed", "cm/s³", 1e-2, 0.0;
    FOOT_PER_SECOND_CUBED, "foot per second cubed", "ft/s³", 0.3048, 0.0;
    STANDARD_GRAVITY_PER_SECOND, "standard gravity per second", "g₀/s", 9.806_65, 0.0;
});

// [1, 0, -2, 0, 0, 0, 0, 0]
implement_value_def!(Acceleration, Value<1, 0, -2, 0, 0, 0, 0, 0>, METER_PER_SECOND_SQUARED, "meter per second squared", "m/s²", 1.0, 0.0);
implement_unit!(Acceleration, {
    KILOMETER_PER_SECOND_SQUARED, "kilometer per second squared", "km/s²", 1e3, 0.0;
    CENTIMETER_PER_SECOND_SQUARED, "centimeter per second squared", "cm/s²", 1e-2, 0.0;
    MILLIMETER_PER_SECOND_SQUARED, "millimeter per second squared", "mm/s²", 1e-3, 0.0;
    GAL, "gal", "Gal", 1e-2, 0.0;
    MILLIGAL, "milligal", "mGal", 1e-5, 0.0;
    STANDARD_GRAVITY, "standard gravity", "g₀", 9.806_65, 0.0;
    FOOT_PER_SECOND_SQUARED, "foot per second squared", "ft/s²", 0.3048, 0.0;
    INCH_PER_SECOND_SQUARED, "inch per second squared", "in/s²", 0.0254, 0.0;
    KILOMETER_PER_HOUR_SECOND, "kilometer per hour second", "km/(h·s)", 1.0 / 3.6, 0.0;
    MILE_PER_HOUR_SECOND, "mile per hour second", "mph/s", 1_609.344 / 3_600.0, 0.0;
    KNOT_PER_SECOND, "knot per second", "kn/s", 1_852.0 / 3_600.0, 0.0;
});

// [1, 0, -1, 0, 0, 0, 0, 0]
implement_value_def!(Velocity, Value<1, 0, -1, 0, 0, 0, 0, 0>, METER_PER_SECOND, "meter per second", "m/s", 1.0, 0.0);
pub type Speed = Velocity;
implement_unit!(Velocity, {
    KILOMETER_PER_HOUR, "kilometer per hour", "km/h", 1.0 / 3.6, 0.0;
    KILOMETER_PER_SECOND, "kilometer per second", "km/s", 1e3, 0.0;
    CENTIMETER_PER_SECOND, "centimeter per second", "cm/s", 1e-2, 0.0;
    MILLIMETER_PER_SECOND, "millimeter per second", "mm/s", 1e-3, 0.0;
    MILE_PER_HOUR, "mile per hour", "mph", 1_609.344 / 3_600.0, 0.0;
    FOOT_PER_SECOND, "foot per second", "ft/s", 0.3048, 0.0;
    FOOT_PER_MINUTE, "foot per minute", "ft/min", 0.3048 / 60.0, 0.0;
    INCH_PER_SECOND, "inch per second", "in/s", 0.0254, 0.0;
    KNOT, "knot", "kn", 1_852.0 / 3_600.0, 0.0;
    SPEED_OF_LIGHT, "speed of light", "c", 299_792_458.0, 0.0;
});

// [1, 0, 0, 0, 0, 0, 0, 0]
implement_value_def!(Length, Value<1, 0, 0, 0, 0, 0, 0, 0>, METER, "meter", "m", 1.0, 0.0);
implement_unit!(Length, {
    ATTOMETER, "attometer", "am", 1e-18, 0.0;
    FEMTOMETER, "femtometer", "fm", 1e-15, 0.0;
    PICOMETER, "picometer", "pm", 1e-12, 0.0;
    ANGSTROM, "angstrom", "Å", 1e-10, 0.0;
    NANOMETER, "nanometer", "nm", 1e-9, 0.0;
    MICROMETER, "micrometer", "µm", 1e-6, 0.0;
    MILLIMETER, "millimeter", "mm", 1e-3, 0.0;
    CENTIMETER, "centimeter", "cm", 1e-2, 0.0;
    DECIMETER, "decimeter", "dm", 1e-1, 0.0;
    DECAMETER, "decameter", "dam", 1e1, 0.0;
    HECTOMETER, "hectometer", "hm", 1e2, 0.0;
    KILOMETER, "kilometer", "km", 1e3, 0.0;
    MEGAMETER, "megameter", "Mm", 1e6, 0.0;
    GIGAMETER, "gigameter", "Gm", 1e9, 0.0;
    TERAMETER, "terameter", "Tm", 1e12, 0.0;
    THOU, "thou", "mil", 2.54e-5, 0.0;
    POINT, "DTP point", "pt", 0.0254 / 72.0, 0.0;
    PICA, "DTP pica", "pc", 0.0254 / 6.0, 0.0;
    INCH, "inch", "in", 0.0254, 0.0;
    FOOT, "foot", "ft", 0.3048, 0.0;
    YARD, "yard", "yd", 0.9144, 0.0;
    FATHOM, "fathom", "ftm", 1.8288, 0.0;
    ROD, "rod", "rd", 5.0292, 0.0;
    CHAIN, "chain", "ch", 20.1168, 0.0;
    FURLONG, "furlong", "fur", 201.168, 0.0;
    MILE, "mile", "mi", 1_609.344, 0.0;
    NAUTICAL_MILE, "nautical mile", "nmi", 1_852.0, 0.0;
    BOHR_RADIUS, "Bohr radius", "a₀", 5.291_772_109_03e-11, 0.0;
    PLANCK_LENGTH, "Planck length", "ℓ_P", 1.616_255e-35, 0.0;
    ASTRONOMICAL_UNIT, "astronomical unit", "au", 149_597_870_700.0, 0.0;
    LIGHT_YEAR, "light-year", "ly", 9_460_730_472_580_800.0, 0.0;
    PARSEC, "parsec", "pc", 3.085_677_581_491_367e16, 0.0;
    KILOPARSEC, "kiloparsec", "kpc", 3.085_677_581_491_367e19, 0.0;
    MEGAPARSEC, "megaparsec", "Mpc", 3.085_677_581_491_367e22, 0.0;
});

// [1, 0, 1, 0, 0, 0, 0, 0]
implement_value_def!(Absement, Value<1, 0, 1, 0, 0, 0, 0, 0>, METER_SECOND, "meter second", "m·s", 1.0, 0.0);
implement_unit!(Absement, {
    KILOMETER_HOUR, "kilometer hour", "km·h", 3.6e6, 0.0;
    FOOT_SECOND, "foot second", "ft·s", 0.3048, 0.0;
});

// [1, 0, 1, 1, 0, 0, 0, 0]
implement_value_def!(ElectricDipoleMoment, Value<1, 0, 1, 1, 0, 0, 0, 0>, COULOMB_METER, "coulomb meter", "C·m", 1.0, 0.0);
implement_unit!(ElectricDipoleMoment, {
    DEBYE, "debye", "D", 1e-21 / 299_792_458.0, 0.0;
    ATOMIC_UNIT_DIPOLE, "atomic unit of electric dipole moment", "e·a₀", 8.478_353_625_5e-30, 0.0;
});

// [1, 1, -3, -1, 0, 0, 0, 0]
implement_value_def!(ElectricFieldStrength, Value<1, 1, -3, -1, 0, 0, 0, 0>, VOLT_PER_METER, "volt per meter", "V/m", 1.0, 0.0);
implement_unit!(ElectricFieldStrength, {
    NEWTON_PER_COULOMB, "newton per coulomb", "N/C", 1.0, 0.0;
    MILLIVOLT_PER_METER, "millivolt per meter", "mV/m", 1e-3, 0.0;
    KILOVOLT_PER_METER, "kilovolt per meter", "kV/m", 1e3, 0.0;
    MEGAVOLT_PER_METER, "megavolt per meter", "MV/m", 1e6, 0.0;
    VOLT_PER_CENTIMETER, "volt per centimeter", "V/cm", 1e2, 0.0;
    VOLT_PER_MILLIMETER, "volt per millimeter", "V/mm", 1e3, 0.0;
    KILOVOLT_PER_MILLIMETER, "kilovolt per millimeter", "kV/mm", 1e6, 0.0;
    STATVOLT_PER_CENTIMETER, "statvolt per centimeter", "statV/cm", 29_979.245_8, 0.0;
});

// [1, 1, -3, 0, -1, 0, 0, 0]
implement_value_def!(ThermalConductivity, Value<1, 1, -3, 0, -1, 0, 0, 0>, WATT_PER_METER_KELVIN, "watt per meter kelvin", "W/(m·K)", 1.0, 0.0);
implement_unit!(ThermalConductivity, {
    MILLIWATT_PER_METER_KELVIN, "milliwatt per meter kelvin", "mW/(m·K)", 1e-3, 0.0;
    WATT_PER_CENTIMETER_KELVIN, "watt per centimeter kelvin", "W/(cm·K)", 1e2, 0.0;
    CALORIE_PER_SECOND_CENTIMETER_CELSIUS, "calorie per second centimeter degree Celsius", "cal/(s·cm·°C)", 418.4, 0.0;
    BTU_PER_HOUR_FOOT_FAHRENHEIT, "BTU per hour foot degree Fahrenheit", "BTU/(h·ft·°F)", 1_055.055_852_62 / (2_000.0 * 0.3048), 0.0;
    BTU_INCH_PER_HOUR_SQUARE_FOOT_FAHRENHEIT, "BTU inch per hour square foot degree Fahrenheit", "BTU·in/(h·ft²·°F)", 1_055.055_852_62 / (24_000.0 * 0.3048), 0.0;
});

// [1, 1, -3, 0, 0, 0, 0, 0]
implement_value_def!(LinearPowerDensity, Value<1, 1, -3, 0, 0, 0, 0, 0>, WATT_PER_METER, "watt per meter", "W/m", 1.0, 0.0);
implement_unit!(LinearPowerDensity, KILOWATT_PER_METER, "kilowatt per meter", "kW/m", 1e3, 0.0);
implement_value_def!(Yank, Value<1, 1, -3, 0, 0, 0, 0, 0, 1>, NEWTON_PER_SECOND, "newton per second", "N/s", 1.0, 0.0);
implement_unit!(Yank, POUND_FORCE_PER_SECOND, "pound-force per second", "lbf/s", 4.448_221_615_260_5, 0.0);

// [1, 1, -2, -2, 0, 0, 0, 0]
implement_value_def!(MagneticPermeability, Value<1, 1, -2, -2, 0, 0, 0, 0>, HENRY_PER_METER, "henry per meter", "H/m", 1.0, 0.0);
implement_unit!(MagneticPermeability, {
    NEWTON_PER_AMPERE_SQUARED, "newton per ampere squared", "N/A²", 1.0, 0.0;
    MICROHENRY_PER_METER, "microhenry per meter", "µH/m", 1e-6, 0.0;
    NANOHENRY_PER_METER, "nanohenry per meter", "nH/m", 1e-9, 0.0;
    VACUUM_PERMEABILITY, "vacuum magnetic permeability", "µ₀", 1.256_637_062_12e-6, 0.0;
});

// [1, 1, -2, -1, 0, 0, 0, 0]
implement_value_def!(MagneticVectorPotential, Value<1, 1, -2, -1, 0, 0, 0, 0>, WEBER_PER_METER, "weber per meter", "Wb/m", 1.0, 0.0);
implement_unit!(MagneticVectorPotential, {
    TESLA_METER, "tesla meter", "T·m", 1.0, 0.0;
    GAUSS_CENTIMETER, "gauss centimeter", "G·cm", 1e-6, 0.0;
});

// [1, 1, -2, 0, 0, 0, 0, 0]
implement_value_def!(Force, Value<1, 1, -2, 0, 0, 0, 0, 0>, NEWTON, "newton", "N", 1.0, 0.0);
implement_unit!(Force, {
    NANONEWTON, "nanonewton", "nN", 1e-9, 0.0;
    MICRONEWTON, "micronewton", "µN", 1e-6, 0.0;
    MILLINEWTON, "millinewton", "mN", 1e-3, 0.0;
    KILONEWTON, "kilonewton", "kN", 1e3, 0.0;
    MEGANEWTON, "meganewton", "MN", 1e6, 0.0;
    GIGANEWTON, "giganewton", "GN", 1e9, 0.0;
    DYNE, "dyne", "dyn", 1e-5, 0.0;
    STHENE, "sthène", "sn", 1e3, 0.0;
    GRAM_FORCE, "gram-force", "gf", 9.806_65e-3, 0.0;
    KILOGRAM_FORCE, "kilogram-force", "kgf", 9.806_65, 0.0;
    TONNE_FORCE, "tonne-force", "tf", 9_806.65, 0.0;
    OUNCE_FORCE, "ounce-force", "ozf", 4.448_221_615_260_5 / 16.0, 0.0;
    POUND_FORCE, "pound-force", "lbf", 4.448_221_615_260_5, 0.0;
    KIP, "kip", "kip", 4_448.221_615_260_5, 0.0;
    POUNDAL, "poundal", "pdl", 0.138_254_954_376, 0.0;
});

// [1, 1, -1, 0, 0, 0, 0, 0]
implement_value_def!(Momentum, Value<1, 1, -1, 0, 0, 0, 0, 0>, KILOGRAM_METER_PER_SECOND, "kilogram meter per second", "kg·m/s", 1.0, 0.0);
implement_unit!(Momentum, {
    GRAM_CENTIMETER_PER_SECOND, "gram centimeter per second", "g·cm/s", 1e-5, 0.0;
    SLUG_FOOT_PER_SECOND, "slug foot per second", "slug·ft/s", 4.448_221_615_260_5, 0.0;
    POUND_FOOT_PER_SECOND, "pound foot per second", "lb·ft/s", 0.138_254_954_376, 0.0;
});
implement_value_def!(Impulse, Value<1, 1, -1, 0, 0, 0, 0, 0, 1>, NEWTON_SECOND, "newton second", "N·s", 1.0, 0.0);
implement_unit!(Impulse, {
    KILONEWTON_SECOND, "kilonewton second", "kN·s", 1e3, 0.0;
    DYNE_SECOND, "dyne second", "dyn·s", 1e-5, 0.0;
    POUND_FORCE_SECOND, "pound-force second", "lbf·s", 4.448_221_615_260_5, 0.0;
});

// [2, -1, 0, 0, 0, 0, 0, 0]
implement_value_def!(MassAttenuationCoefficient, Value<2, -1, 0, 0, 0, 0, 0, 0>, SQUARE_METER_PER_KILOGRAM, "square meter per kilogram", "m²/kg", 1.0, 0.0);
implement_unit!(MassAttenuationCoefficient, SQUARE_CENTIMETER_PER_GRAM, "square centimeter per gram", "cm²/g", 0.1, 0.0);

// [2, 0, -3, 0, 0, 0, 0, 0]
implement_value_def!(SpecificPower, Value<2, 0, -3, 0, 0, 0, 0, 0>, WATT_PER_KILOGRAM, "watt per kilogram", "W/kg", 1.0, 0.0);
implement_unit!(SpecificPower, {
    MILLIWATT_PER_KILOGRAM, "milliwatt per kilogram", "mW/kg", 1e-3, 0.0;
    KILOWATT_PER_KILOGRAM, "kilowatt per kilogram", "kW/kg", 1e3, 0.0;
    WATT_PER_POUND, "watt per pound", "W/lb", 1.0 / 0.453_592_37, 0.0;
    HORSEPOWER_PER_POUND, "mechanical horsepower per pound", "hp/lb", 745.699_871_582_270_2 / 0.453_592_37, 0.0;
});
implement_value_def!(AbsorbedDoseRate, Value<2, 0, -3, 0, 0, 0, 0, 0, 1>, GRAY_PER_SECOND, "gray per second", "Gy/s", 1.0, 0.0);
implement_unit!(AbsorbedDoseRate, {
    MILLIGRAY_PER_HOUR, "milligray per hour", "mGy/h", 1e-3 / 3_600.0, 0.0;
    MICROSIEVERT_PER_HOUR, "microsievert per hour", "µSv/h", 1e-6 / 3_600.0, 0.0;
});

// [2, 0, -2, 0, -1, 0, 0, 0]
implement_value_def!(SpecificHeatCapacity, Value<2, 0, -2, 0, -1, 0, 0, 0>, JOULE_PER_KILOGRAM_KELVIN, "joule per kilogram kelvin", "J/(kg·K)", 1.0, 0.0);
pub type SpecificEntropy = SpecificHeatCapacity;
implement_unit!(SpecificHeatCapacity, {
    KILOJOULE_PER_KILOGRAM_KELVIN, "kilojoule per kilogram kelvin", "kJ/(kg·K)", 1e3, 0.0;
    JOULE_PER_GRAM_KELVIN, "joule per gram kelvin", "J/(g·K)", 1e3, 0.0;
    CALORIE_PER_GRAM_CELSIUS, "calorie per gram degree Celsius", "cal/(g·°C)", 4_184.0, 0.0;
    BTU_PER_POUND_FAHRENHEIT, "BTU per pound degree Fahrenheit", "BTU/(lb·°F)", 4_186.8, 0.0;
});

// [2, 0, -2, 0, 0, 0, 0, 0]
implement_value_def!(SpecificEnergy, Value<2, 0, -2, 0, 0, 0, 0, 0>, JOULE_PER_KILOGRAM, "joule per kilogram", "J/kg", 1.0, 0.0);
implement_unit!(SpecificEnergy, {
    KILOJOULE_PER_KILOGRAM, "kilojoule per kilogram", "kJ/kg", 1e3, 0.0;
    MEGAJOULE_PER_KILOGRAM, "megajoule per kilogram", "MJ/kg", 1e6, 0.0;
    WATT_HOUR_PER_KILOGRAM, "watt-hour per kilogram", "Wh/kg", 3_600.0, 0.0;
    KILOWATT_HOUR_PER_KILOGRAM, "kilowatt-hour per kilogram", "kWh/kg", 3.6e6, 0.0;
    CALORIE_PER_GRAM, "calorie per gram", "cal/g", 4_184.0, 0.0;
    BTU_PER_POUND, "BTU per pound", "BTU/lb", 1_055.055_852_62 / 0.453_592_37, 0.0;
});
implement_value_def!(AbsorbedDose, Value<2, 0, -2, 0, 0, 0, 0, 0, 1>, GRAY, "gray", "Gy", 1.0, 0.0);
implement_unit!(AbsorbedDose, {
    MILLIGRAY, "milligray", "mGy", 1e-3, 0.0;
    MICROGRAY, "microgray", "µGy", 1e-6, 0.0;
    RAD, "rad", "rad", 1e-2, 0.0;
});
implement_value_def!(EquivalentDose, Value<2, 0, -2, 0, 0, 0, 0, 0, 2>, SIEVERT, "sievert", "Sv", 1.0, 0.0);
implement_unit!(EquivalentDose, {
    MILLISIEVERT, "millisievert", "mSv", 1e-3, 0.0;
    MICROSIEVERT, "microsievert", "µSv", 1e-6, 0.0;
    REM, "rem", "rem", 1e-2, 0.0;
    MILLIREM, "millirem", "mrem", 1e-5, 0.0;
});

// [2, 0, -1, 0, 0, 0, 0, -1]
implement_value_def!(SpecificAngularMomentum, Value<2, 0, -1, 0, 0, 0, 0, -1>, SQUARE_METER_PER_SECOND_RADIAN, "square meter per second radian", "m²/(s·rad)", 1.0, 0.0);
implement_unit!(SpecificAngularMomentum, SQUARE_KILOMETER_PER_SECOND_RADIAN, "square kilometer per second radian", "km²/(s·rad)", 1e6, 0.0);

// [2, 0, -1, 0, 0, 0, 0, 0]
implement_value_def!(KinematicViscosity, Value<2, 0, -1, 0, 0, 0, 0, 0>, SQUARE_METER_PER_SECOND, "square meter per second", "m²/s", 1.0, 0.0);
pub type ThermalDiffusivity = KinematicViscosity;
pub type DiffusionCoefficient = KinematicViscosity;
implement_unit!(KinematicViscosity, {
    SQUARE_CENTIMETER_PER_SECOND, "square centimeter per second", "cm²/s", 1e-4, 0.0;
    SQUARE_MILLIMETER_PER_SECOND, "square millimeter per second", "mm²/s", 1e-6, 0.0;
    STOKES, "stokes", "St", 1e-4, 0.0;
    CENTISTOKES, "centistokes", "cSt", 1e-6, 0.0;
    SQUARE_FOOT_PER_SECOND, "square foot per second", "ft²/s", 0.092_903_04, 0.0;
    SQUARE_INCH_PER_SECOND, "square inch per second", "in²/s", 6.451_6e-4, 0.0;
});

// [2, 0, 0, 0, 0, -1, 0, 0]
implement_value_def!(MolarAttenuationCoefficient, Value<2, 0, 0, 0, 0, -1, 0, 0>, SQUARE_METER_PER_MOLE, "square meter per mole", "m²/mol", 1.0, 0.0);
implement_unit!(MolarAttenuationCoefficient, LITER_PER_MOLE_CENTIMETER, "liter per mole centimeter", "L/(mol·cm)", 0.1, 0.0);

// [2, 0, 0, 0, 0, 0, 0, 0]
implement_value_def!(Area, Value<2, 0, 0, 0, 0, 0, 0, 0>, SQUARE_METER, "square meter", "m²", 1.0, 0.0);
implement_unit!(Area, {
    SQUARE_NANOMETER, "square nanometer", "nm²", 1e-18, 0.0;
    SQUARE_MICROMETER, "square micrometer", "µm²", 1e-12, 0.0;
    SQUARE_MILLIMETER, "square millimeter", "mm²", 1e-6, 0.0;
    SQUARE_CENTIMETER, "square centimeter", "cm²", 1e-4, 0.0;
    SQUARE_DECIMETER, "square decimeter", "dm²", 1e-2, 0.0;
    ARE, "are", "a", 1e2, 0.0;
    DECARE, "decare", "daa", 1e3, 0.0;
    HECTARE, "hectare", "ha", 1e4, 0.0;
    SQUARE_KILOMETER, "square kilometer", "km²", 1e6, 0.0;
    BARN, "barn", "b", 1e-28, 0.0;
    MILLIBARN, "millibarn", "mb", 1e-31, 0.0;
    MICROBARN, "microbarn", "µb", 1e-34, 0.0;
    CIRCULAR_MIL, "circular mil", "cmil", PI * 2.54e-5 * 2.54e-5 / 4.0, 0.0;
    SQUARE_INCH, "square inch", "in²", 6.451_6e-4, 0.0;
    SQUARE_FOOT, "square foot", "ft²", 0.092_903_04, 0.0;
    SQUARE_YARD, "square yard", "yd²", 0.836_127_36, 0.0;
    ACRE, "acre", "ac", 4_046.856_422_4, 0.0;
    SQUARE_MILE, "square mile", "mi²", 2_589_988.110_336, 0.0;
});
implement_value_def!(FuelConsumption, Value<2, 0, 0, 0, 0, 0, 0, 0, 1>, LITER_PER_100_KILOMETERS, "liter per 100 kilometers", "L/100km", 1e-8, 0.0);
implement_unit!(FuelConsumption, US_GALLON_PER_100_MILES, "US gallon per 100 miles", "gal/100mi", 0.003_785_411_784 / 160_934.4, 0.0);

// [2, 0, 0, 1, 0, 0, 0, 0]
implement_value_def!(MagneticDipoleMoment, Value<2, 0, 0, 1, 0, 0, 0, 0>, AMPERE_SQUARE_METER, "ampere square meter", "A·m²", 1.0, 0.0);
implement_unit!(MagneticDipoleMoment, {
    JOULE_PER_TESLA, "joule per tesla", "J/T", 1.0, 0.0;
    ERG_PER_GAUSS, "erg per gauss", "erg/G", 1e-3, 0.0;
    BOHR_MAGNETON, "Bohr magneton", "µ_B", 9.274_010_078_3e-24, 0.0;
    NUCLEAR_MAGNETON, "nuclear magneton", "µ_N", 5.050_783_746_1e-27, 0.0;
});

// [2, 0, 1, 1, 0, 0, 0, 0]
implement_value_def!(ElectricQuadrupoleMoment, Value<2, 0, 1, 1, 0, 0, 0, 0>, COULOMB_SQUARE_METER, "coulomb square meter", "C·m²", 1.0, 0.0);
implement_unit!(ElectricQuadrupoleMoment, {
    BUCKINGHAM, "buckingham", "B", 1e-31 / 299_792_458.0, 0.0;
    ELEMENTARY_CHARGE_BARN, "elementary charge barn", "e·b", 1.602_176_634e-47, 0.0;
});

// [2, 1, -4, -2, 0, 0, 0, 0]
implement_value_def!(ElectricalElastance, Value<2, 1, -4, -2, 0, 0, 0, 0>, RECIPROCAL_FARAD, "reciprocal farad", "F⁻¹", 1.0, 0.0);
implement_unit!(ElectricalElastance, DARAF, "daraf", "daraf", 1.0, 0.0);

// [2, 1, -3, -2, 0, 0, 0, 0]
implement_value_def!(ElectricalResistance, Value<2, 1, -3, -2, 0, 0, 0, 0>, OHM, "ohm", "Ω", 1.0, 0.0);
pub type ElectricalImpedance = ElectricalResistance;
pub type ElectricalReactance = ElectricalResistance;
implement_unit!(ElectricalResistance, {
    MICROOHM, "microohm", "µΩ", 1e-6, 0.0;
    MILLIOHM, "milliohm", "mΩ", 1e-3, 0.0;
    KILOOHM, "kiloohm", "kΩ", 1e3, 0.0;
    MEGAOHM, "megaohm", "MΩ", 1e6, 0.0;
    GIGAOHM, "gigaohm", "GΩ", 1e9, 0.0;
    ABOHM, "abohm", "abΩ", 1e-9, 0.0;
    STATOHM, "statohm", "statΩ", 8.987_551_787_368_176e11, 0.0;
});

// [2, 1, -3, -1, -1, 0, 0, 0]
implement_value_def!(SeebeckCoefficient, Value<2, 1, -3, -1, -1, 0, 0, 0>, VOLT_PER_KELVIN, "volt per kelvin", "V/K", 1.0, 0.0);
implement_unit!(SeebeckCoefficient, {
    MILLIVOLT_PER_KELVIN, "millivolt per kelvin", "mV/K", 1e-3, 0.0;
    MICROVOLT_PER_KELVIN, "microvolt per kelvin", "µV/K", 1e-6, 0.0;
});

// [2, 1, -3, -1, 0, 0, 0, 0]
implement_value_def!(ElectricPotential, Value<2, 1, -3, -1, 0, 0, 0, 0>, VOLT, "volt", "V", 1.0, 0.0);
pub type Voltage = ElectricPotential;
pub type ElectromotiveForce = ElectricPotential;
implement_unit!(ElectricPotential, {
    NANOVOLT, "nanovolt", "nV", 1e-9, 0.0;
    MICROVOLT, "microvolt", "µV", 1e-6, 0.0;
    MILLIVOLT, "millivolt", "mV", 1e-3, 0.0;
    KILOVOLT, "kilovolt", "kV", 1e3, 0.0;
    MEGAVOLT, "megavolt", "MV", 1e6, 0.0;
    GIGAVOLT, "gigavolt", "GV", 1e9, 0.0;
    ABVOLT, "abvolt", "abV", 1e-8, 0.0;
    STATVOLT, "statvolt", "statV", 299.792_458, 0.0;
});

// [2, 1, -3, 0, -1, 0, 0, 0]
implement_value_def!(ThermalConductance, Value<2, 1, -3, 0, -1, 0, 0, 0>, WATT_PER_KELVIN, "watt per kelvin", "W/K", 1.0, 0.0);
implement_unit!(ThermalConductance, {
    MILLIWATT_PER_KELVIN, "milliwatt per kelvin", "mW/K", 1e-3, 0.0;
    KILOWATT_PER_KELVIN, "kilowatt per kelvin", "kW/K", 1e3, 0.0;
    BTU_PER_HOUR_FAHRENHEIT, "BTU per hour degree Fahrenheit", "BTU/(h·°F)", 1_055.055_852_62 / 2_000.0, 0.0;
});

// [2, 1, -3, 0, 0, 0, 0, -2]
implement_value_def!(RadiantIntensity, Value<2, 1, -3, 0, 0, 0, 0, -2>, WATT_PER_STERADIAN, "watt per steradian", "W/sr", 1.0, 0.0);
implement_unit!(RadiantIntensity, {
    MILLIWATT_PER_STERADIAN, "milliwatt per steradian", "mW/sr", 1e-3, 0.0;
    KILOWATT_PER_STERADIAN, "kilowatt per steradian", "kW/sr", 1e3, 0.0;
});

// [2, 1, -3, 0, 0, 0, 0, 0]
implement_value_def!(Power, Value<2, 1, -3, 0, 0, 0, 0, 0>, WATT, "watt", "W", 1.0, 0.0);
pub type RadiantFlux = Power;
implement_unit!(Power, {
    NANOWATT, "nanowatt", "nW", 1e-9, 0.0;
    MICROWATT, "microwatt", "µW", 1e-6, 0.0;
    MILLIWATT, "milliwatt", "mW", 1e-3, 0.0;
    KILOWATT, "kilowatt", "kW", 1e3, 0.0;
    MEGAWATT, "megawatt", "MW", 1e6, 0.0;
    GIGAWATT, "gigawatt", "GW", 1e9, 0.0;
    TERAWATT, "terawatt", "TW", 1e12, 0.0;
    PETAWATT, "petawatt", "PW", 1e15, 0.0;
    VOLT_AMPERE, "volt-ampere", "VA", 1.0, 0.0;
    VAR, "volt-ampere reactive", "var", 1.0, 0.0;
    ERG_PER_SECOND, "erg per second", "erg/s", 1e-7, 0.0;
    METRIC_HORSEPOWER, "metric horsepower", "PS", 735.498_75, 0.0;
    MECHANICAL_HORSEPOWER, "mechanical horsepower", "hp", 745.699_871_582_270_2, 0.0;
    ELECTRICAL_HORSEPOWER, "electrical horsepower", "hp(E)", 746.0, 0.0;
    BOILER_HORSEPOWER, "boiler horsepower", "hp(S)", 9_809.5, 0.0;
    FOOT_POUND_PER_SECOND, "foot-pound per second", "ft·lbf/s", 1.355_817_948_331_400_4, 0.0;
    FOOT_POUND_PER_MINUTE, "foot-pound per minute", "ft·lbf/min", 1.355_817_948_331_400_4 / 60.0, 0.0;
    BTU_PER_HOUR, "BTU per hour", "BTU/h", 1_055.055_852_62 / 3_600.0, 0.0;
    BTU_PER_SECOND, "BTU per second", "BTU/s", 1_055.055_852_62, 0.0;
    TON_OF_REFRIGERATION, "ton of refrigeration", "TR", 3_516.852_842_066_666_5, 0.0;
    CALORIE_PER_SECOND, "calorie per second", "cal/s", 4.184, 0.0;
    KILOCALORIE_PER_HOUR, "kilocalorie per hour", "kcal/h", 4_184.0 / 3_600.0, 0.0;
});

// [2, 1, -2, -2, 0, 0, 0, 0]
implement_value_def!(Inductance, Value<2, 1, -2, -2, 0, 0, 0, 0>, HENRY, "henry", "H", 1.0, 0.0);
implement_unit!(Inductance, {
    PICOHENRY, "picohenry", "pH", 1e-12, 0.0;
    NANOHENRY, "nanohenry", "nH", 1e-9, 0.0;
    MICROHENRY, "microhenry", "µH", 1e-6, 0.0;
    MILLIHENRY, "millihenry", "mH", 1e-3, 0.0;
    KILOHENRY, "kilohenry", "kH", 1e3, 0.0;
    ABHENRY, "abhenry", "abH", 1e-9, 0.0;
    STATHENRY, "stathenry", "statH", 8.987_551_787_368_176e11, 0.0;
});

// [2, 1, -2, -1, 0, 0, 0, 0]
implement_value_def!(MagneticFlux, Value<2, 1, -2, -1, 0, 0, 0, 0>, WEBER, "weber", "Wb", 1.0, 0.0);
implement_unit!(MagneticFlux, {
    VOLT_SECOND, "volt second", "V·s", 1.0, 0.0;
    MILLIWEBER, "milliweber", "mWb", 1e-3, 0.0;
    MICROWEBER, "microweber", "µWb", 1e-6, 0.0;
    NANOWEBER, "nanoweber", "nWb", 1e-9, 0.0;
    MAXWELL, "maxwell", "Mx", 1e-8, 0.0;
    MAGNETIC_FLUX_QUANTUM, "magnetic flux quantum", "Φ₀", 2.067_833_848e-15, 0.0;
});

// [2, 1, -2, 0, -1, -1, 0, 0]
implement_value_def!(MolarHeatCapacity, Value<2, 1, -2, 0, -1, -1, 0, 0>, JOULE_PER_MOLE_KELVIN, "joule per mole kelvin", "J/(mol·K)", 1.0, 0.0);
pub type MolarEntropy = MolarHeatCapacity;
implement_unit!(MolarHeatCapacity, {
    KILOJOULE_PER_MOLE_KELVIN, "kilojoule per mole kelvin", "kJ/(mol·K)", 1e3, 0.0;
    CALORIE_PER_MOLE_KELVIN, "calorie per mole kelvin", "cal/(mol·K)", 4.184, 0.0;
    MOLAR_GAS_CONSTANT, "molar gas constant", "R", 8.314_462_618_153_24, 0.0;
});

// [2, 1, -2, 0, -1, 0, 0, 0]
implement_value_def!(HeatCapacity, Value<2, 1, -2, 0, -1, 0, 0, 0>, JOULE_PER_KELVIN, "joule per kelvin", "J/K", 1.0, 0.0);
implement_unit!(HeatCapacity, {
    KILOJOULE_PER_KELVIN, "kilojoule per kelvin", "kJ/K", 1e3, 0.0;
    MEGAJOULE_PER_KELVIN, "megajoule per kelvin", "MJ/K", 1e6, 0.0;
    CALORIE_PER_KELVIN, "calorie per kelvin", "cal/K", 4.184, 0.0;
    KILOCALORIE_PER_KELVIN, "kilocalorie per kelvin", "kcal/K", 4_184.0, 0.0;
    BTU_PER_FAHRENHEIT, "BTU per degree Fahrenheit", "BTU/°F", 1_055.055_852_62 * 1.8, 0.0;
});
pub type Entropy = HeatCapacity;
implement_unit!(Entropy, {
    CLAUSIUS, "clausius", "Cl", 4_184.0, 0.0;
    BOLTZMANN_CONSTANT, "Boltzmann constant", "k_B", 1.380_649e-23, 0.0;
});

// [2, 1, -2, 0, 0, -1, 0, 0]
implement_value_def!(MolarEnergy, Value<2, 1, -2, 0, 0, -1, 0, 0>, JOULE_PER_MOLE, "joule per mole", "J/mol", 1.0, 0.0);
pub type ChemicalPotential = MolarEnergy;
implement_unit!(MolarEnergy, {
    KILOJOULE_PER_MOLE, "kilojoule per mole", "kJ/mol", 1e3, 0.0;
    MEGAJOULE_PER_MOLE, "megajoule per mole", "MJ/mol", 1e6, 0.0;
    CALORIE_PER_MOLE, "calorie per mole", "cal/mol", 4.184, 0.0;
    KILOCALORIE_PER_MOLE, "kilocalorie per mole", "kcal/mol", 4_184.0, 0.0;
});

// [2, 1, -2, 0, 0, 0, 0, -2]
implement_value_def!(TorsionalStiffness, Value<2, 1, -2, 0, 0, 0, 0, -2>, NEWTON_METER_PER_RADIAN, "newton meter per radian", "N·m/rad", 1.0, 0.0);
implement_unit!(TorsionalStiffness, {
    NEWTON_METER_PER_DEGREE, "newton meter per degree", "N·m/°", 180.0 / PI, 0.0;
    FOOT_POUND_PER_RADIAN, "foot-pound per radian", "ft·lbf/rad", 1.355_817_948_331_400_4, 0.0;
    INCH_POUND_PER_DEGREE, "inch-pound per degree", "in·lbf/°", 0.112_984_829_027_616_7 * 180.0 / PI, 0.0;
});

// [2, 1, -2, 0, 0, 0, 0, -1]
implement_value_def!(Torque, Value<2, 1, -2, 0, 0, 0, 0, -1>, NEWTON_METER, "newton meter", "N·m", 1.0, 0.0);
pub type MomentOfForce = Torque;
implement_unit!(Torque, {
    MILLINEWTON_METER, "millinewton meter", "mN·m", 1e-3, 0.0;
    KILONEWTON_METER, "kilonewton meter", "kN·m", 1e3, 0.0;
    NEWTON_CENTIMETER, "newton centimeter", "N·cm", 1e-2, 0.0;
    DYNE_CENTIMETER, "dyne centimeter", "dyn·cm", 1e-7, 0.0;
    KILOGRAM_FORCE_METER, "kilogram-force meter", "kgf·m", 9.806_65, 0.0;
    POUND_FORCE_FOOT, "pound-force foot", "lbf·ft", 1.355_817_948_331_400_4, 0.0;
    POUND_FORCE_INCH, "pound-force inch", "lbf·in", 0.112_984_829_027_616_7, 0.0;
    OUNCE_FORCE_INCH, "ounce-force inch", "ozf·in", 0.112_984_829_027_616_7 / 16.0, 0.0;
});

// [2, 1, -2, 0, 0, 0, 0, 0]
implement_value_def!(Energy, Value<2, 1, -2, 0, 0, 0, 0, 0>, JOULE, "joule", "J", 1.0, 0.0);
pub type Work = Energy;
pub type Heat = Energy;
implement_unit!(Energy, {
    NANOJOULE, "nanojoule", "nJ", 1e-9, 0.0;
    MICROJOULE, "microjoule", "µJ", 1e-6, 0.0;
    MILLIJOULE, "millijoule", "mJ", 1e-3, 0.0;
    KILOJOULE, "kilojoule", "kJ", 1e3, 0.0;
    MEGAJOULE, "megajoule", "MJ", 1e6, 0.0;
    GIGAJOULE, "gigajoule", "GJ", 1e9, 0.0;
    TERAJOULE, "terajoule", "TJ", 1e12, 0.0;
    PETAJOULE, "petajoule", "PJ", 1e15, 0.0;
    ERG, "erg", "erg", 1e-7, 0.0;
    WATT_SECOND, "watt-second", "W·s", 1.0, 0.0;
    WATT_HOUR, "watt-hour", "Wh", 3_600.0, 0.0;
    KILOWATT_HOUR, "kilowatt-hour", "kWh", 3.6e6, 0.0;
    MEGAWATT_HOUR, "megawatt-hour", "MWh", 3.6e9, 0.0;
    GIGAWATT_HOUR, "gigawatt-hour", "GWh", 3.6e12, 0.0;
    ELECTRONVOLT, "electronvolt", "eV", 1.602_176_634e-19, 0.0;
    MILLIELECTRONVOLT, "millielectronvolt", "meV", 1.602_176_634e-22, 0.0;
    KILOELECTRONVOLT, "kiloelectronvolt", "keV", 1.602_176_634e-16, 0.0;
    MEGAELECTRONVOLT, "megaelectronvolt", "MeV", 1.602_176_634e-13, 0.0;
    GIGAELECTRONVOLT, "gigaelectronvolt", "GeV", 1.602_176_634e-10, 0.0;
    TERAELECTRONVOLT, "teraelectronvolt", "TeV", 1.602_176_634e-7, 0.0;
    CALORIE, "thermochemical calorie", "cal", 4.184, 0.0;
    CALORIE_IT, "IT calorie", "cal_IT", 4.186_8, 0.0;
    KILOCALORIE, "kilocalorie", "kcal", 4_184.0, 0.0;
    BTU, "British thermal unit (IT)", "BTU", 1_055.055_852_62, 0.0;
    THERM_US, "US therm", "thm", 1.054_804e8, 0.0;
    QUAD, "quad", "quad", 1.055_055_852_62e18, 0.0;
    FOOT_POUND, "foot-pound", "ft·lbf", 1.355_817_948_331_400_4, 0.0;
    INCH_POUND, "inch-pound", "in·lbf", 0.112_984_829_027_616_7, 0.0;
    HARTREE, "hartree", "E_h", 4.359_744_722_207_1e-18, 0.0;
    RYDBERG, "rydberg", "Ry", 2.179_872_361_103_5e-18, 0.0;
    TONNE_OF_TNT, "tonne of TNT", "tTNT", 4.184e9, 0.0;
    KILOTONNE_OF_TNT, "kilotonne of TNT", "ktTNT", 4.184e12, 0.0;
    MEGATONNE_OF_TNT, "megatonne of TNT", "MtTNT", 4.184e15, 0.0;
    BARREL_OF_OIL_EQUIVALENT, "barrel of oil equivalent", "BOE", 6.117_863_2e9, 0.0;
});

// [2, 1, -1, 0, 0, 0, 0, -1]
implement_value_def!(AngularMomentum, Value<2, 1, -1, 0, 0, 0, 0, -1>, JOULE_SECOND_PER_RADIAN, "joule second per radian", "J·s/rad", 1.0, 0.0);
implement_unit!(AngularMomentum, {
    ERG_SECOND_PER_RADIAN, "erg second per radian", "erg·s/rad", 1e-7, 0.0;
    REDUCED_PLANCK_CONSTANT, "reduced Planck constant", "ħ", 6.626_070_15e-34 / TAU, 0.0;
    FOOT_POUND_SECOND_PER_RADIAN, "foot-pound second per radian", "ft·lbf·s/rad", 1.355_817_948_331_400_4, 0.0;
});

// [2, 1, -1, 0, 0, 0, 0, 0]
implement_value_def!(Action, Value<2, 1, -1, 0, 0, 0, 0, 0>, JOULE_SECOND, "joule second", "J·s", 1.0, 0.0);
implement_unit!(Action, {
    ERG_SECOND, "erg second", "erg·s", 1e-7, 0.0;
    ELECTRONVOLT_SECOND, "electronvolt second", "eV·s", 1.602_176_634e-19, 0.0;
    PLANCK_CONSTANT, "Planck constant", "h", 6.626_070_15e-34, 0.0;
});

// [2, 1, 0, 0, 0, 0, 0, -2]
implement_value_def!(MomentOfInertia, Value<2, 1, 0, 0, 0, 0, 0, -2>, KILOGRAM_SQUARE_METER, "kilogram square meter", "kg·m²", 1.0, 0.0);
implement_unit!(MomentOfInertia, {
    KILOGRAM_SQUARE_CENTIMETER, "kilogram square centimeter", "kg·cm²", 1e-4, 0.0;
    GRAM_SQUARE_CENTIMETER, "gram square centimeter", "g·cm²", 1e-7, 0.0;
    POUND_SQUARE_FOOT, "pound square foot", "lb·ft²", 0.453_592_37 * 0.092_903_04, 0.0;
    POUND_SQUARE_INCH, "pound square inch", "lb·in²", 0.453_592_37 * 6.451_6e-4, 0.0;
    SLUG_SQUARE_FOOT, "slug square foot", "slug·ft²", 14.593_902_937_206_364 * 0.092_903_04, 0.0;
});

// [3, -1, -2, 0, 0, 0, 0, 0]
implement_value_def!(GravitationalConstantDimension, Value<3, -1, -2, 0, 0, 0, 0, 0>, CUBIC_METER_PER_KILOGRAM_SECOND_SQUARED, "cubic meter per kilogram second squared", "m³/(kg·s²)", 1.0, 0.0);
implement_unit!(GravitationalConstantDimension, GRAVITATIONAL_CONSTANT, "Newtonian constant of gravitation", "G", 6.674_30e-11, 0.0);

// [3, -1, 0, 0, 0, 0, 0, 0]
implement_value_def!(SpecificVolume, Value<3, -1, 0, 0, 0, 0, 0, 0>, CUBIC_METER_PER_KILOGRAM, "cubic meter per kilogram", "m³/kg", 1.0, 0.0);
implement_unit!(SpecificVolume, {
    LITER_PER_KILOGRAM, "liter per kilogram", "L/kg", 1e-3, 0.0;
    CUBIC_CENTIMETER_PER_GRAM, "cubic centimeter per gram", "cm³/g", 1e-3, 0.0;
    CUBIC_FOOT_PER_POUND, "cubic foot per pound", "ft³/lb", 0.028_316_846_592 / 0.453_592_37, 0.0;
    CUBIC_INCH_PER_POUND, "cubic inch per pound", "in³/lb", 1.638_706_4e-5 / 0.453_592_37, 0.0;
});

// [3, 0, -2, 0, 0, 0, 0, 0]
implement_value_def!(StandardGravitationalParameter, Value<3, 0, -2, 0, 0, 0, 0, 0>, CUBIC_METER_PER_SECOND_SQUARED, "cubic meter per second squared", "m³/s²", 1.0, 0.0);
implement_unit!(StandardGravitationalParameter, CUBIC_KILOMETER_PER_SECOND_SQUARED, "cubic kilometer per second squared", "km³/s²", 1e9, 0.0);

// [3, 0, -1, -1, 0, 0, 0, 0]
implement_value_def!(HallCoefficient, Value<3, 0, -1, -1, 0, 0, 0, 0>, CUBIC_METER_PER_COULOMB, "cubic meter per coulomb", "m³/C", 1.0, 0.0);
implement_unit!(HallCoefficient, CUBIC_CENTIMETER_PER_COULOMB, "cubic centimeter per coulomb", "cm³/C", 1e-6, 0.0);

// [3, 0, -1, 0, 0, 0, 0, 0]
implement_value_def!(VolumetricFlowRate, Value<3, 0, -1, 0, 0, 0, 0, 0>, CUBIC_METER_PER_SECOND, "cubic meter per second", "m³/s", 1.0, 0.0);
implement_unit!(VolumetricFlowRate, {
    CUBIC_METER_PER_MINUTE, "cubic meter per minute", "m³/min", 1.0 / 60.0, 0.0;
    CUBIC_METER_PER_HOUR, "cubic meter per hour", "m³/h", 1.0 / 3_600.0, 0.0;
    LITER_PER_SECOND, "liter per second", "L/s", 1e-3, 0.0;
    LITER_PER_MINUTE, "liter per minute", "L/min", 1e-3 / 60.0, 0.0;
    LITER_PER_HOUR, "liter per hour", "L/h", 1e-3 / 3_600.0, 0.0;
    MILLILITER_PER_SECOND, "milliliter per second", "mL/s", 1e-6, 0.0;
    MILLILITER_PER_MINUTE, "milliliter per minute", "mL/min", 1e-6 / 60.0, 0.0;
    CUBIC_CENTIMETER_PER_SECOND, "cubic centimeter per second", "cm³/s", 1e-6, 0.0;
    CUBIC_FOOT_PER_SECOND, "cubic foot per second", "ft³/s", 0.028_316_846_592, 0.0;
    CUBIC_FOOT_PER_MINUTE, "cubic foot per minute", "cfm", 0.028_316_846_592 / 60.0, 0.0;
    US_GALLON_PER_SECOND, "US gallon per second", "gal/s", 0.003_785_411_784, 0.0;
    US_GALLON_PER_MINUTE, "US gallon per minute", "gpm", 0.003_785_411_784 / 60.0, 0.0;
    US_GALLON_PER_HOUR, "US gallon per hour", "gph", 0.003_785_411_784 / 3_600.0, 0.0;
    IMPERIAL_GALLON_PER_MINUTE, "imperial gallon per minute", "imp gpm", 0.004_546_09 / 60.0, 0.0;
    OIL_BARREL_PER_DAY, "oil barrel per day", "bbl/d", 0.158_987_294_928 / 86_400.0, 0.0;
    SVERDRUP, "sverdrup", "Sv", 1e6, 0.0;
});

// [3, 0, 0, 0, 0, -1, 0, 0]
implement_value_def!(MolarVolume, Value<3, 0, 0, 0, 0, -1, 0, 0>, CUBIC_METER_PER_MOLE, "cubic meter per mole", "m³/mol", 1.0, 0.0);
implement_unit!(MolarVolume, {
    LITER_PER_MOLE, "liter per mole", "L/mol", 1e-3, 0.0;
    CUBIC_CENTIMETER_PER_MOLE, "cubic centimeter per mole", "cm³/mol", 1e-6, 0.0;
});

// [3, 0, 0, 0, 0, 0, 0, 0]
implement_value_def!(Volume, Value<3, 0, 0, 0, 0, 0, 0, 0>, CUBIC_METER, "cubic meter", "m³", 1.0, 0.0);
implement_unit!(Volume, {
    CUBIC_MICROMETER, "cubic micrometer", "µm³", 1e-18, 0.0;
    CUBIC_MILLIMETER, "cubic millimeter", "mm³", 1e-9, 0.0;
    CUBIC_CENTIMETER, "cubic centimeter", "cm³", 1e-6, 0.0;
    CUBIC_DECIMETER, "cubic decimeter", "dm³", 1e-3, 0.0;
    CUBIC_KILOMETER, "cubic kilometer", "km³", 1e9, 0.0;
    NANOLITER, "nanoliter", "nL", 1e-12, 0.0;
    MICROLITER, "microliter", "µL", 1e-9, 0.0;
    MILLILITER, "milliliter", "mL", 1e-6, 0.0;
    CENTILITER, "centiliter", "cL", 1e-5, 0.0;
    DECILITER, "deciliter", "dL", 1e-4, 0.0;
    LITER, "liter", "L", 1e-3, 0.0;
    HECTOLITER, "hectoliter", "hL", 1e-1, 0.0;
    KILOLITER, "kiloliter", "kL", 1.0, 0.0;
    MEGALITER, "megaliter", "ML", 1e3, 0.0;
    CUBIC_INCH, "cubic inch", "in³", 1.638_706_4e-5, 0.0;
    CUBIC_FOOT, "cubic foot", "ft³", 0.028_316_846_592, 0.0;
    CUBIC_YARD, "cubic yard", "yd³", 0.764_554_857_984, 0.0;
    CUBIC_MILE, "cubic mile", "mi³", 4_168_181_825.440_579_6, 0.0;
    ACRE_FOOT, "acre-foot", "ac·ft", 1_233.481_837_547_52, 0.0;
    US_TEASPOON, "US teaspoon", "tsp", 0.003_785_411_784 / 768.0, 0.0;
    US_TABLESPOON, "US tablespoon", "tbsp", 0.003_785_411_784 / 256.0, 0.0;
    US_FLUID_OUNCE, "US fluid ounce", "fl oz (US)", 0.003_785_411_784 / 128.0, 0.0;
    US_CUP, "US cup", "cup (US)", 0.003_785_411_784 / 16.0, 0.0;
    US_PINT, "US liquid pint", "pt (US)", 0.003_785_411_784 / 8.0, 0.0;
    US_QUART, "US liquid quart", "qt (US)", 0.003_785_411_784 / 4.0, 0.0;
    US_GALLON, "US liquid gallon", "gal (US)", 0.003_785_411_784, 0.0;
    US_BUSHEL, "US bushel", "bu (US)", 0.035_239_070_166_88, 0.0;
    IMPERIAL_FLUID_OUNCE, "imperial fluid ounce", "fl oz (UK)", 0.004_546_09 / 160.0, 0.0;
    IMPERIAL_PINT, "imperial pint", "pt (UK)", 0.004_546_09 / 8.0, 0.0;
    IMPERIAL_QUART, "imperial quart", "qt (UK)", 0.004_546_09 / 4.0, 0.0;
    IMPERIAL_GALLON, "imperial gallon", "gal (UK)", 0.004_546_09, 0.0;
    OIL_BARREL, "oil barrel", "bbl", 0.158_987_294_928, 0.0;
    BOARD_FOOT, "board foot", "FBM", 0.002_359_737_216, 0.0;
    CORD, "cord", "cord", 3.624_556_363_776, 0.0;
});

// [3, 1, -3, -2, 0, 0, 0, 0]
implement_value_def!(ElectricalResistivity, Value<3, 1, -3, -2, 0, 0, 0, 0>, OHM_METER, "ohm meter", "Ω·m", 1.0, 0.0);
implement_unit!(ElectricalResistivity, {
    OHM_CENTIMETER, "ohm centimeter", "Ω·cm", 1e-2, 0.0;
    OHM_MILLIMETER, "ohm millimeter", "Ω·mm", 1e-3, 0.0;
    MICROOHM_CENTIMETER, "microohm centimeter", "µΩ·cm", 1e-8, 0.0;
    NANOOHM_METER, "nanoohm meter", "nΩ·m", 1e-9, 0.0;
    OHM_SQUARE_MILLIMETER_PER_METER, "ohm square millimeter per meter", "Ω·mm²/m", 1e-6, 0.0;
});

// [3, 1, -3, -1, 0, 0, 0, 0]
implement_value_def!(ElectricFlux, Value<3, 1, -3, -1, 0, 0, 0, 0>, VOLT_METER, "volt meter", "V·m", 1.0, 0.0);
implement_unit!(ElectricFlux, NEWTON_SQUARE_METER_PER_COULOMB, "newton square meter per coulomb", "N·m²/C", 1.0, 0.0);

// [3, 1, -2, -1, 0, 0, 0, 0]
implement_value_def!(MagneticPoleMoment, Value<3, 1, -2, -1, 0, 0, 0, 0>, WEBER_METER, "weber meter", "Wb·m", 1.0, 0.0);

// [3, 1, -2, 0, 0, 0, 0, 0]
implement_value_def!(FlexuralRigidity, Value<3, 1, -2, 0, 0, 0, 0, 0>, NEWTON_SQUARE_METER, "newton square meter", "N·m²", 1.0, 0.0);
implement_unit!(FlexuralRigidity, {
    KILONEWTON_SQUARE_METER, "kilonewton square meter", "kN·m²", 1e3, 0.0;
    POUND_FORCE_SQUARE_INCH, "pound-force square inch", "lbf·in²", 4.448_221_615_260_5 * 6.451_6e-4, 0.0;
});

// [4, 0, 0, 0, 0, 0, 0, 0]
implement_value_def!(SecondMomentOfArea, Value<4, 0, 0, 0, 0, 0, 0, 0>, METER_TO_THE_FOURTH, "meter to the fourth", "m⁴", 1.0, 0.0);
implement_unit!(SecondMomentOfArea, {
    CENTIMETER_TO_THE_FOURTH, "centimeter to the fourth", "cm⁴", 1e-8, 0.0;
    MILLIMETER_TO_THE_FOURTH, "millimeter to the fourth", "mm⁴", 1e-12, 0.0;
    INCH_TO_THE_FOURTH, "inch to the fourth", "in⁴", 4.162_314_256e-7, 0.0;
    FOOT_TO_THE_FOURTH, "foot to the fourth", "ft⁴", 0.008_630_974_841_241_6, 0.0;
});

// [6, 0, 0, 0, 0, 0, 0, 0]
implement_value_def!(WarpingConstant, Value<6, 0, 0, 0, 0, 0, 0, 0>, METER_TO_THE_SIXTH, "meter to the sixth", "m⁶", 1.0, 0.0);
implement_unit!(WarpingConstant, {
    MILLIMETER_TO_THE_SIXTH, "millimeter to the sixth", "mm⁶", 1e-18, 0.0;
    INCH_TO_THE_SIXTH, "inch to the sixth", "in⁶", 2.685_358_665_400_96e-10, 0.0;
});
