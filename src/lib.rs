use ::core::f64::consts::{PI, TAU};

use crate::core::{ Unit, Value };
use crate::utils::{ implement_unit };

pub mod core;
pub mod utils;

// █▀▄ █ █▀▄▀█ █▀▀ █▄░█ █▀ █ █▀█ █▄░█ █▀  ▄▀█ █▄░█ █▀▄  █░█ █▄░█ █ ▀█▀ █▀ 
// █▄▀ █ █░▀░█ ██▄ █░▀█ ▄█ █ █▄█ █░▀█ ▄█  █▀█ █░▀█ █▄▀  █▄█ █░▀█ █ ░█░ ▄█

pub type ConcentrationGradient = Value<-4, 0, 0, 0, 0, 1, 0, 0>;
pub type HydraulicResistance = Value<-4, 1, -1, 0, 0, 0, 0, 0>;
pub type AcousticImpedance = Value<-4, 1, -1, 0, 0, 0, 0, 0>;
pub type ElectricalConductivity = Value<-3, -1, 3, 2, 0, 0, 0, 0>;
pub type Permittivity = Value<-3, -1, 4, 2, 0, 0, 0, 0>;
pub type VolumetricReactionRate = Value<-3, 0, -1, 0, 0, 0, 0, 0>;
pub type CatalyticActivityConcentration = Value<-3, 0, -1, 0, 0, 1, 0, 0>;
pub type NumberDensity = Value<-3, 0, 0, 0, 0, 0, 0, 0>;
pub type MolarConcentration = Value<-3, 0, 0, 0, 0, 1, 0, 0>;
pub type ElectricChargeDensity = Value<-3, 0, 1, 1, 0, 0, 0, 0>;
pub type MassDensity = Value<-3, 1, 0, 0, 0, 0, 0, 0>;
pub type ThermodynamicBeta = Value<-2, -1, 2, 0, 0, 0, 0, 0>;
pub type MagneticReluctance = Value<-2, -1, 2, 2, 0, 0, 0, 0>;
pub type LuminousEfficacy = Value<-2, -1, 3, 0, 0, 0, 1, 2>;
pub type ThermalResistance = Value<-2, -1, 3, 0, 1, 0, 0, 0>;
pub type ElectricalConductance = Value<-2, -1, 3, 2, 0, 0, 0, 0>;
pub type Capacitance = Value<-2, -1, 4, 2, 0, 0, 0, 0>;
pub type ParticleFlux = Value<-2, 0, -1, 0, 0, 0, 0, 0>;
pub type MolarFlux = Value<-2, 0, -1, 0, 0, 1, 0, 0>;
pub type ReciprocalArea = Value<-2, 0, 0, 0, 0, 0, 0, 0>;
pub type FuelEfficiency = Value<-2, 0, 0, 0, 0, 0, 0, 0>;
pub type Luminance = Value<-2, 0, 0, 0, 0, 0, 1, 0>;
pub type Illuminance = Value<-2, 0, 0, 0, 0, 0, 1, 2>;
pub type ElectricCurrentDensity = Value<-2, 0, 0, 1, 0, 0, 0, 0>;
pub type LuminousExposure = Value<-2, 0, 1, 0, 0, 0, 1, 2>;
pub type SurfaceChargeDensity = Value<-2, 0, 1, 1, 0, 0, 0, 0>;
pub type ElectricDisplacementField = Value<-2, 0, 1, 1, 0, 0, 0, 0>;
pub type SpecificWeight = Value<-2, 1, -2, 0, 0, 0, 0, 0>;
pub type PressureGradient = Value<-2, 1, -2, 0, 0, 0, 0, 0>;
pub type MassFlux = Value<-2, 1, -1, 0, 0, 0, 0, 0>;
pub type SpecificAcousticImpedance = Value<-2, 1, -1, 0, 0, 0, 0, 0>;
pub type AreaDensity = Value<-2, 1, 0, 0, 0, 0, 0, 0>;
pub type Wavenumber = Value<-1, 0, 0, 0, 0, 0, 0, 0>;
pub type OpticalPower = Value<-1, 0, 0, 0, 0, 0, 0, 0>;
pub type AngularWavenumber = Value<-1, 0, 0, 0, 0, 0, 0, 1>;
pub type Curvature = Value<-1, 0, 0, 0, 0, 0, 0, 1>;
pub type TemperatureGradient = Value<-1, 0, 0, 0, 1, 0, 0, 0>;
pub type MagneticFieldStrength = Value<-1, 0, 0, 1, 0, 0, 0, 0>;
pub type Pace = Value<-1, 0, 1, 0, 0, 0, 0, 0>;
pub type LinearChargeDensity = Value<-1, 0, 1, 1, 0, 0, 0, 0>;
pub type SpectralRadiance = Value<-1, 1, -3, 0, 0, 0, 0, -2>;
pub type VolumetricPowerDensity = Value<-1, 1, -3, 0, 0, 0, 0, 0>;
pub type PressureRate = Value<-1, 1, -3, 0, 0, 0, 0, 0>;
pub type VolumetricHeatCapacity = Value<-1, 1, -2, 0, -1, 0, 0, 0>;
pub type Pressure = Value<-1, 1, -2, 0, 0, 0, 0, 0>;
pub type Stress = Value<-1, 1, -2, 0, 0, 0, 0, 0>;
pub type EnergyDensity = Value<-1, 1, -2, 0, 0, 0, 0, 0>;
pub type DynamicViscosity = Value<-1, 1, -1, 0, 0, 0, 0, 0>;
pub type LinearMassDensity = Value<-1, 1, 0, 0, 0, 0, 0, 0>;
pub type SpecificActivity = Value<0, -1, -1, 0, 0, 0, 0, 0>;
pub type Molality = Value<0, -1, 0, 0, 0, 1, 0, 0>;
pub type RadiationExposure = Value<0, -1, 1, 1, 0, 0, 0, 0>;
pub type SpecificCharge = Value<0, -1, 1, 1, 0, 0, 0, 0>;
pub type GyromagneticRatio = Value<0, -1, 1, 1, 0, 0, 0, 1>;
pub type Compliance = Value<0, -1, 2, 0, 0, 0, 0, 0>;
pub type ElectricMobility = Value<0, -1, 2, 1, 0, 0, 0, 0>;
pub type ThermalInsulance = Value<0, -1, 3, 0, 1, 0, 0, 0>;
pub type MolarConductivity = Value<0, -1, 3, 2, 0, -1, 0, 0>;
pub type AngularJerk = Value<0, 0, -3, 0, 0, 0, 0, 1>;
pub type AngularAcceleration = Value<0, 0, -2, 0, 0, 0, 0, 1>;
pub type Frequency = Value<0, 0, -1, 0, 0, 0, 0, 0>;
pub type Radioactivity = Value<0, 0, -1, 0, 0, 0, 0, 0>;
pub type AngularVelocity = Value<0, 0, -1, 0, 0, 0, 0, 1>;
pub type CatalyticActivity = Value<0, 0, -1, 0, 0, 1, 0, 0>;
pub type MolarFlowRate = Value<0, 0, -1, 0, 0, 1, 0, 0>;
pub type TemperatureRate = Value<0, 0, -1, 0, 1, 0, 0, 0>;
pub type CurrentRate = Value<0, 0, -1, 1, 0, 0, 0, 0>;
pub type ThermalExpansionCoefficient = Value<0, 0, 0, 0, -1, 0, 0, 0>;
pub type Dimensionless = Value<0, 0, 0, 0, 0, 0, 0, 0>;
pub type Angle = Value<0, 0, 0, 0, 0, 0, 0, 1>;
pub type SolidAngle = Value<0, 0, 0, 0, 0, 0, 0, 2>;
pub type LuminousIntensity = Value<0, 0, 0, 0, 0, 0, 1, 0>;
pub type LuminousFlux = Value<0, 0, 0, 0, 0, 0, 1, 2>;
pub type AmountOfSubstance = Value<0, 0, 0, 0, 0, 1, 0, 0>;
pub type Temperature = Value<0, 0, 0, 0, 1, 0, 0, 0>;
pub type ElectricCurrent = Value<0, 0, 0, 1, 0, 0, 0, 0>;
pub type Time = Value<0, 0, 1, 0, 0, 0, 0, 0>;
pub type LuminousEnergy = Value<0, 0, 1, 0, 0, 0, 1, 2>;
pub type MolarElectricCharge = Value<0, 0, 1, 1, 0, -1, 0, 0>;
pub type ElectricCharge = Value<0, 0, 1, 1, 0, 0, 0, 0>;
pub type StefanBoltzmann = Value<0, 1, -3, 0, -4, 0, 0, 0>;
pub type HeatTransferCoefficient = Value<0, 1, -3, 0, -1, 0, 0, 0>;
pub type ThermalTransmittance = Value<0, 1, -3, 0, -1, 0, 0, 0>;
pub type Radiance = Value<0, 1, -3, 0, 0, 0, 0, -2>;
pub type Irradiance = Value<0, 1, -3, 0, 0, 0, 0, 0>;
pub type HeatFluxDensity = Value<0, 1, -3, 0, 0, 0, 0, 0>;
pub type SoundIntensity = Value<0, 1, -3, 0, 0, 0, 0, 0>;
pub type MagneticFluxDensity = Value<0, 1, -2, -1, 0, 0, 0, 0>;
pub type SurfaceTension = Value<0, 1, -2, 0, 0, 0, 0, 0>;
pub type Stiffness = Value<0, 1, -2, 0, 0, 0, 0, 0>;
pub type RadiantExposure = Value<0, 1, -2, 0, 0, 0, 0, 0>;
pub type SpectralFluxDensity = Value<0, 1, -2, 0, 0, 0, 0, 0>;
pub type MassFlowRate = Value<0, 1, -1, 0, 0, 0, 0, 0>;
pub type MolarMass = Value<0, 1, 0, 0, 0, -1, 0, 0>;
pub type Mass = Value<0, 1, 0, 0, 0, 0, 0, 0>;
pub type SpecificLength = Value<1, -1, 0, 0, 0, 0, 0, 0>;
pub type Fluidity = Value<1, -1, 1, 0, 0, 0, 0, 0>;
pub type Compressibility = Value<1, -1, 2, 0, 0, 0, 0, 0>;
pub type JouleThomsonCoefficient = Value<1, -1, 2, 0, 1, 0, 0, 0>;
pub type Snap = Value<1, 0, -4, 0, 0, 0, 0, 0>;
pub type Jerk = Value<1, 0, -3, 0, 0, 0, 0, 0>;
pub type Acceleration = Value<1, 0, -2, 0, 0, 0, 0, 0>;
pub type Velocity = Value<1, 0, -1, 0, 0, 0, 0, 0>;
pub type Speed = Value<1, 0, -1, 0, 0, 0, 0, 0>;
pub type Length = Value<1, 0, 0, 0, 0, 0, 0, 0>;
pub type Absement = Value<1, 0, 1, 0, 0, 0, 0, 0>;
pub type ElectricDipoleMoment = Value<1, 0, 1, 1, 0, 0, 0, 0>;
pub type ElectricFieldStrength = Value<1, 1, -3, -1, 0, 0, 0, 0>;
pub type ThermalConductivity = Value<1, 1, -3, 0, -1, 0, 0, 0>;
pub type LinearPowerDensity = Value<1, 1, -3, 0, 0, 0, 0, 0>;
pub type Yank = Value<1, 1, -3, 0, 0, 0, 0, 0>;
pub type MagneticPermeability = Value<1, 1, -2, -2, 0, 0, 0, 0>;
pub type MagneticVectorPotential = Value<1, 1, -2, -1, 0, 0, 0, 0>;
pub type Force = Value<1, 1, -2, 0, 0, 0, 0, 0>;
pub type Momentum = Value<1, 1, -1, 0, 0, 0, 0, 0>;
pub type Impulse = Value<1, 1, -1, 0, 0, 0, 0, 0>;
pub type MassAttenuationCoefficient = Value<2, -1, 0, 0, 0, 0, 0, 0>;
pub type SpecificPower = Value<2, 0, -3, 0, 0, 0, 0, 0>;
pub type AbsorbedDoseRate = Value<2, 0, -3, 0, 0, 0, 0, 0>;
pub type SpecificHeatCapacity = Value<2, 0, -2, 0, -1, 0, 0, 0>;
pub type SpecificEntropy = Value<2, 0, -2, 0, -1, 0, 0, 0>;
pub type SpecificEnergy = Value<2, 0, -2, 0, 0, 0, 0, 0>;
pub type AbsorbedDose = Value<2, 0, -2, 0, 0, 0, 0, 0>;
pub type EquivalentDose = Value<2, 0, -2, 0, 0, 0, 0, 0>;
pub type SpecificAngularMomentum = Value<2, 0, -1, 0, 0, 0, 0, -1>;
pub type KinematicViscosity = Value<2, 0, -1, 0, 0, 0, 0, 0>;
pub type ThermalDiffusivity = Value<2, 0, -1, 0, 0, 0, 0, 0>;
pub type DiffusionCoefficient = Value<2, 0, -1, 0, 0, 0, 0, 0>;
pub type MolarAttenuationCoefficient = Value<2, 0, 0, 0, 0, -1, 0, 0>;
pub type Area = Value<2, 0, 0, 0, 0, 0, 0, 0>;
pub type FuelConsumption = Value<2, 0, 0, 0, 0, 0, 0, 0>;
pub type MagneticDipoleMoment = Value<2, 0, 0, 1, 0, 0, 0, 0>;
pub type ElectricQuadrupoleMoment = Value<2, 0, 1, 1, 0, 0, 0, 0>;
pub type ElectricalElastance = Value<2, 1, -4, -2, 0, 0, 0, 0>;
pub type ElectricalResistance = Value<2, 1, -3, -2, 0, 0, 0, 0>;
pub type ElectricalImpedance = Value<2, 1, -3, -2, 0, 0, 0, 0>;
pub type ElectricalReactance = Value<2, 1, -3, -2, 0, 0, 0, 0>;
pub type SeebeckCoefficient = Value<2, 1, -3, -1, -1, 0, 0, 0>;
pub type ElectricPotential = Value<2, 1, -3, -1, 0, 0, 0, 0>;
pub type Voltage = Value<2, 1, -3, -1, 0, 0, 0, 0>;
pub type ElectromotiveForce = Value<2, 1, -3, -1, 0, 0, 0, 0>;
pub type ThermalConductance = Value<2, 1, -3, 0, -1, 0, 0, 0>;
pub type RadiantIntensity = Value<2, 1, -3, 0, 0, 0, 0, -2>;
pub type Power = Value<2, 1, -3, 0, 0, 0, 0, 0>;
pub type RadiantFlux = Value<2, 1, -3, 0, 0, 0, 0, 0>;
pub type Inductance = Value<2, 1, -2, -2, 0, 0, 0, 0>;
pub type MagneticFlux = Value<2, 1, -2, -1, 0, 0, 0, 0>;
pub type MolarHeatCapacity = Value<2, 1, -2, 0, -1, -1, 0, 0>;
pub type MolarEntropy = Value<2, 1, -2, 0, -1, -1, 0, 0>;
pub type HeatCapacity = Value<2, 1, -2, 0, -1, 0, 0, 0>;
pub type Entropy = Value<2, 1, -2, 0, -1, 0, 0, 0>;
pub type MolarEnergy = Value<2, 1, -2, 0, 0, -1, 0, 0>;
pub type ChemicalPotential = Value<2, 1, -2, 0, 0, -1, 0, 0>;
pub type TorsionalStiffness = Value<2, 1, -2, 0, 0, 0, 0, -2>;
pub type Torque = Value<2, 1, -2, 0, 0, 0, 0, -1>;
pub type MomentOfForce = Value<2, 1, -2, 0, 0, 0, 0, -1>;
pub type Energy = Value<2, 1, -2, 0, 0, 0, 0, 0>;
pub type Work = Value<2, 1, -2, 0, 0, 0, 0, 0>;
pub type Heat = Value<2, 1, -2, 0, 0, 0, 0, 0>;
pub type AngularMomentum = Value<2, 1, -1, 0, 0, 0, 0, -1>;
pub type Action = Value<2, 1, -1, 0, 0, 0, 0, 0>;
pub type MomentOfInertia = Value<2, 1, 0, 0, 0, 0, 0, -2>;
pub type GravitationalConstantDimension = Value<3, -1, -2, 0, 0, 0, 0, 0>;
pub type SpecificVolume = Value<3, -1, 0, 0, 0, 0, 0, 0>;
pub type StandardGravitationalParameter = Value<3, 0, -2, 0, 0, 0, 0, 0>;
pub type HallCoefficient = Value<3, 0, -1, -1, 0, 0, 0, 0>;
pub type VolumetricFlowRate = Value<3, 0, -1, 0, 0, 0, 0, 0>;
pub type MolarVolume = Value<3, 0, 0, 0, 0, -1, 0, 0>;
pub type Volume = Value<3, 0, 0, 0, 0, 0, 0, 0>;
pub type ElectricalResistivity = Value<3, 1, -3, -2, 0, 0, 0, 0>;
pub type ElectricFlux = Value<3, 1, -3, -1, 0, 0, 0, 0>;
pub type MagneticPoleMoment = Value<3, 1, -2, -1, 0, 0, 0, 0>;
pub type FlexuralRigidity = Value<3, 1, -2, 0, 0, 0, 0, 0>;
pub type SecondMomentOfArea = Value<4, 0, 0, 0, 0, 0, 0, 0>;
pub type WarpingConstant = Value<6, 0, 0, 0, 0, 0, 0, 0>;

// [-4, 0, 0, 0, 0, 1, 0, 0]
implement_unit!(MOLE_PER_METER_TO_THE_FOURTH, ConcentrationGradient, "mole per meter to the fourth", "mol/m⁴", 1.0, 0.0);
implement_unit!(MOLE_PER_LITER_METER, ConcentrationGradient, "mole per liter meter", "mol/(L·m)", 1e3, 0.0);
implement_unit!(MOLE_PER_CENTIMETER_TO_THE_FOURTH, ConcentrationGradient, "mole per centimeter to the fourth", "mol/cm⁴", 1e8, 0.0);

// [-4, 1, -1, 0, 0, 0, 0, 0]
implement_unit!(PASCAL_SECOND_PER_CUBIC_METER, HydraulicResistance, "pascal second per cubic meter", "Pa·s/m³", 1.0, 0.0);
implement_unit!(ACOUSTIC_OHM_SI, AcousticImpedance, "SI acoustic ohm", "N·s/m⁵", 1.0, 0.0);
implement_unit!(ACOUSTIC_OHM_CGS, AcousticImpedance, "CGS acoustic ohm", "dyn·s/cm⁵", 1e5, 0.0);

// [-3, -1, 3, 2, 0, 0, 0, 0]
implement_unit!(SIEMENS_PER_METER, ElectricalConductivity, "siemens per meter", "S/m", 1.0, 0.0);
implement_unit!(MILLISIEMENS_PER_METER, ElectricalConductivity, "millisiemens per meter", "mS/m", 1e-3, 0.0);
implement_unit!(MICROSIEMENS_PER_METER, ElectricalConductivity, "microsiemens per meter", "µS/m", 1e-6, 0.0);
implement_unit!(SIEMENS_PER_CENTIMETER, ElectricalConductivity, "siemens per centimeter", "S/cm", 1e2, 0.0);
implement_unit!(MILLISIEMENS_PER_CENTIMETER, ElectricalConductivity, "millisiemens per centimeter", "mS/cm", 1e-1, 0.0);
implement_unit!(MICROSIEMENS_PER_CENTIMETER, ElectricalConductivity, "microsiemens per centimeter", "µS/cm", 1e-4, 0.0);
implement_unit!(MEGASIEMENS_PER_METER, ElectricalConductivity, "megasiemens per meter", "MS/m", 1e6, 0.0);

// [-3, -1, 4, 2, 0, 0, 0, 0]
implement_unit!(FARAD_PER_METER, Permittivity, "farad per meter", "F/m", 1.0, 0.0);
implement_unit!(PICOFARAD_PER_METER, Permittivity, "picofarad per meter", "pF/m", 1e-12, 0.0);
implement_unit!(NANOFARAD_PER_METER, Permittivity, "nanofarad per meter", "nF/m", 1e-9, 0.0);
implement_unit!(MICROFARAD_PER_METER, Permittivity, "microfarad per meter", "µF/m", 1e-6, 0.0);
implement_unit!(VACUUM_PERMITTIVITY, Permittivity, "vacuum permittivity", "ε₀", 8.854_187_812_8e-12, 0.0);

// [-3, 0, -1, 0, 0, 0, 0, 0]
implement_unit!(PER_CUBIC_METER_SECOND, VolumetricReactionRate, "per cubic meter second", "1/(m³·s)", 1.0, 0.0);
implement_unit!(PER_CUBIC_CENTIMETER_SECOND, VolumetricReactionRate, "per cubic centimeter second", "1/(cm³·s)", 1e6, 0.0);
implement_unit!(PER_LITER_SECOND, VolumetricReactionRate, "per liter second", "1/(L·s)", 1e3, 0.0);

// [-3, 0, -1, 0, 0, 1, 0, 0]
implement_unit!(KATAL_PER_CUBIC_METER, CatalyticActivityConcentration, "katal per cubic meter", "kat/m³", 1.0, 0.0);
implement_unit!(KATAL_PER_LITER, CatalyticActivityConcentration, "katal per liter", "kat/L", 1e3, 0.0);
implement_unit!(MICROKATAL_PER_LITER, CatalyticActivityConcentration, "microkatal per liter", "µkat/L", 1e-3, 0.0);
implement_unit!(NANOKATAL_PER_LITER, CatalyticActivityConcentration, "nanokatal per liter", "nkat/L", 1e-6, 0.0);
implement_unit!(ENZYME_UNIT_PER_LITER, CatalyticActivityConcentration, "enzyme unit per liter", "U/L", 1.0 / 6e4, 0.0);

// [-3, 0, 0, 0, 0, 0, 0, 0]
implement_unit!(PER_CUBIC_METER, NumberDensity, "per cubic meter", "m⁻³", 1.0, 0.0);
implement_unit!(PER_CUBIC_CENTIMETER, NumberDensity, "per cubic centimeter", "cm⁻³", 1e6, 0.0);
implement_unit!(PER_CUBIC_MILLIMETER, NumberDensity, "per cubic millimeter", "mm⁻³", 1e9, 0.0);
implement_unit!(PER_LITER, NumberDensity, "per liter", "L⁻¹", 1e3, 0.0);
implement_unit!(PER_CUBIC_FOOT, NumberDensity, "per cubic foot", "ft⁻³", 1.0 / 0.028_316_846_592, 0.0);

// [-3, 0, 0, 0, 0, 1, 0, 0]
implement_unit!(MOLE_PER_CUBIC_METER, MolarConcentration, "mole per cubic meter", "mol/m³", 1.0, 0.0);
implement_unit!(MOLAR, MolarConcentration, "molar", "M", 1e3, 0.0);
implement_unit!(MILLIMOLAR, MolarConcentration, "millimolar", "mM", 1.0, 0.0);
implement_unit!(MICROMOLAR, MolarConcentration, "micromolar", "µM", 1e-3, 0.0);
implement_unit!(NANOMOLAR, MolarConcentration, "nanomolar", "nM", 1e-6, 0.0);
implement_unit!(PICOMOLAR, MolarConcentration, "picomolar", "pM", 1e-9, 0.0);
implement_unit!(MOLE_PER_CUBIC_CENTIMETER, MolarConcentration, "mole per cubic centimeter", "mol/cm³", 1e6, 0.0);

// [-3, 0, 1, 1, 0, 0, 0, 0]
implement_unit!(COULOMB_PER_CUBIC_METER, ElectricChargeDensity, "coulomb per cubic meter", "C/m³", 1.0, 0.0);
implement_unit!(MILLICOULOMB_PER_CUBIC_METER, ElectricChargeDensity, "millicoulomb per cubic meter", "mC/m³", 1e-3, 0.0);
implement_unit!(MICROCOULOMB_PER_CUBIC_METER, ElectricChargeDensity, "microcoulomb per cubic meter", "µC/m³", 1e-6, 0.0);
implement_unit!(COULOMB_PER_CUBIC_CENTIMETER, ElectricChargeDensity, "coulomb per cubic centimeter", "C/cm³", 1e6, 0.0);
implement_unit!(COULOMB_PER_CUBIC_MILLIMETER, ElectricChargeDensity, "coulomb per cubic millimeter", "C/mm³", 1e9, 0.0);

// [-3, 1, 0, 0, 0, 0, 0, 0]
implement_unit!(KILOGRAM_PER_CUBIC_METER, MassDensity, "kilogram per cubic meter", "kg/m³", 1.0, 0.0);
implement_unit!(GRAM_PER_CUBIC_CENTIMETER, MassDensity, "gram per cubic centimeter", "g/cm³", 1e3, 0.0);
implement_unit!(GRAM_PER_MILLILITER, MassDensity, "gram per milliliter", "g/mL", 1e3, 0.0);
implement_unit!(KILOGRAM_PER_LITER, MassDensity, "kilogram per liter", "kg/L", 1e3, 0.0);
implement_unit!(GRAM_PER_LITER, MassDensity, "gram per liter", "g/L", 1.0, 0.0);
implement_unit!(MILLIGRAM_PER_LITER, MassDensity, "milligram per liter", "mg/L", 1e-3, 0.0);
implement_unit!(MICROGRAM_PER_LITER, MassDensity, "microgram per liter", "µg/L", 1e-6, 0.0);
implement_unit!(TONNE_PER_CUBIC_METER, MassDensity, "tonne per cubic meter", "t/m³", 1e3, 0.0);
implement_unit!(POUND_PER_CUBIC_FOOT, MassDensity, "pound per cubic foot", "lb/ft³", 0.453_592_37 / 0.028_316_846_592, 0.0);
implement_unit!(POUND_PER_CUBIC_INCH, MassDensity, "pound per cubic inch", "lb/in³", 0.453_592_37 / 1.638_706_4e-5, 0.0);
implement_unit!(POUND_PER_US_GALLON, MassDensity, "pound per US gallon", "lb/gal", 0.453_592_37 / 0.003_785_411_784, 0.0);
implement_unit!(OUNCE_PER_CUBIC_INCH, MassDensity, "ounce per cubic inch", "oz/in³", 0.028_349_523_125 / 1.638_706_4e-5, 0.0);
implement_unit!(SLUG_PER_CUBIC_FOOT, MassDensity, "slug per cubic foot", "slug/ft³", 14.593_902_937_206_364 / 0.028_316_846_592, 0.0);

// [-2, -1, 2, 0, 0, 0, 0, 0]
implement_unit!(RECIPROCAL_JOULE, ThermodynamicBeta, "reciprocal joule", "J⁻¹", 1.0, 0.0);
implement_unit!(RECIPROCAL_ELECTRONVOLT, ThermodynamicBeta, "reciprocal electronvolt", "eV⁻¹", 1.0 / 1.602_176_634e-19, 0.0);

// [-2, -1, 2, 2, 0, 0, 0, 0]
implement_unit!(RECIPROCAL_HENRY, MagneticReluctance, "reciprocal henry", "H⁻¹", 1.0, 0.0);
implement_unit!(AMPERE_PER_WEBER, MagneticReluctance, "ampere per weber", "A/Wb", 1.0, 0.0);
implement_unit!(GILBERT_PER_MAXWELL, MagneticReluctance, "gilbert per maxwell", "Gb/Mx", 2.5e8 / PI, 0.0);

// [-2, -1, 3, 0, 0, 0, 1, 2]
implement_unit!(LUMEN_PER_WATT, LuminousEfficacy, "lumen per watt", "lm/W", 1.0, 0.0);

// [-2, -1, 3, 0, 1, 0, 0, 0]
implement_unit!(KELVIN_PER_WATT, ThermalResistance, "kelvin per watt", "K/W", 1.0, 0.0);
implement_unit!(CELSIUS_PER_WATT, ThermalResistance, "degree Celsius per watt", "°C/W", 1.0, 0.0);
implement_unit!(FAHRENHEIT_HOUR_PER_BTU, ThermalResistance, "degree Fahrenheit hour per BTU", "°F·h/BTU", 2_000.0 / 1_055.055_852_62, 0.0);

// [-2, -1, 3, 2, 0, 0, 0, 0]
implement_unit!(SIEMENS, ElectricalConductance, "siemens", "S", 1.0, 0.0);
implement_unit!(KILOSIEMENS, ElectricalConductance, "kilosiemens", "kS", 1e3, 0.0);
implement_unit!(MILLISIEMENS, ElectricalConductance, "millisiemens", "mS", 1e-3, 0.0);
implement_unit!(MICROSIEMENS, ElectricalConductance, "microsiemens", "µS", 1e-6, 0.0);
implement_unit!(NANOSIEMENS, ElectricalConductance, "nanosiemens", "nS", 1e-9, 0.0);
implement_unit!(MHO, ElectricalConductance, "mho", "℧", 1.0, 0.0);

// [-2, -1, 4, 2, 0, 0, 0, 0]
implement_unit!(FARAD, Capacitance, "farad", "F", 1.0, 0.0);
implement_unit!(MILLIFARAD, Capacitance, "millifarad", "mF", 1e-3, 0.0);
implement_unit!(MICROFARAD, Capacitance, "microfarad", "µF", 1e-6, 0.0);
implement_unit!(NANOFARAD, Capacitance, "nanofarad", "nF", 1e-9, 0.0);
implement_unit!(PICOFARAD, Capacitance, "picofarad", "pF", 1e-12, 0.0);
implement_unit!(FEMTOFARAD, Capacitance, "femtofarad", "fF", 1e-15, 0.0);
implement_unit!(ABFARAD, Capacitance, "abfarad", "abF", 1e9, 0.0);
implement_unit!(STATFARAD, Capacitance, "statfarad", "statF", 1.0 / 8.987_551_787_368_176e11, 0.0);

// [-2, 0, -1, 0, 0, 0, 0, 0]
implement_unit!(PER_SQUARE_METER_SECOND, ParticleFlux, "per square meter second", "1/(m²·s)", 1.0, 0.0);
implement_unit!(PER_SQUARE_CENTIMETER_SECOND, ParticleFlux, "per square centimeter second", "1/(cm²·s)", 1e4, 0.0);

// [-2, 0, -1, 0, 0, 1, 0, 0]
implement_unit!(MOLE_PER_SQUARE_METER_SECOND, MolarFlux, "mole per square meter second", "mol/(m²·s)", 1.0, 0.0);
implement_unit!(MILLIMOLE_PER_SQUARE_METER_SECOND, MolarFlux, "millimole per square meter second", "mmol/(m²·s)", 1e-3, 0.0);
implement_unit!(MICROMOLE_PER_SQUARE_METER_SECOND, MolarFlux, "micromole per square meter second", "µmol/(m²·s)", 1e-6, 0.0);
implement_unit!(MOLE_PER_SQUARE_CENTIMETER_SECOND, MolarFlux, "mole per square centimeter second", "mol/(cm²·s)", 1e4, 0.0);

// [-2, 0, 0, 0, 0, 0, 0, 0]
implement_unit!(RECIPROCAL_SQUARE_METER, ReciprocalArea, "reciprocal square meter", "m⁻²", 1.0, 0.0);
implement_unit!(RECIPROCAL_SQUARE_CENTIMETER, ReciprocalArea, "reciprocal square centimeter", "cm⁻²", 1e4, 0.0);
implement_unit!(KILOMETER_PER_LITER, FuelEfficiency, "kilometer per liter", "km/L", 1e6, 0.0);
implement_unit!(MILE_PER_US_GALLON, FuelEfficiency, "mile per US gallon", "mpg (US)", 1_609.344 / 0.003_785_411_784, 0.0);
implement_unit!(MILE_PER_IMPERIAL_GALLON, FuelEfficiency, "mile per imperial gallon", "mpg (UK)", 1_609.344 / 0.004_546_09, 0.0);

// [-2, 0, 0, 0, 0, 0, 1, 0]
implement_unit!(CANDELA_PER_SQUARE_METER, Luminance, "candela per square meter", "cd/m²", 1.0, 0.0);
implement_unit!(NIT, Luminance, "nit", "nt", 1.0, 0.0);
implement_unit!(STILB, Luminance, "stilb", "sb", 1e4, 0.0);
implement_unit!(LAMBERT, Luminance, "lambert", "L", 1e4 / PI, 0.0);
implement_unit!(APOSTILB, Luminance, "apostilb", "asb", 1.0 / PI, 0.0);
implement_unit!(FOOT_LAMBERT, Luminance, "foot-lambert", "fL", 1.0 / (PI * 0.3048 * 0.3048), 0.0);

// [-2, 0, 0, 0, 0, 0, 1, 2]
implement_unit!(LUX, Illuminance, "lux", "lx", 1.0, 0.0);
implement_unit!(MILLILUX, Illuminance, "millilux", "mlx", 1e-3, 0.0);
implement_unit!(KILOLUX, Illuminance, "kilolux", "klx", 1e3, 0.0);
implement_unit!(PHOT, Illuminance, "phot", "ph", 1e4, 0.0);
implement_unit!(FOOT_CANDLE, Illuminance, "foot-candle", "fc", 1.0 / (0.3048 * 0.3048), 0.0);

// [-2, 0, 0, 1, 0, 0, 0, 0]
implement_unit!(AMPERE_PER_SQUARE_METER, ElectricCurrentDensity, "ampere per square meter", "A/m²", 1.0, 0.0);
implement_unit!(AMPERE_PER_SQUARE_CENTIMETER, ElectricCurrentDensity, "ampere per square centimeter", "A/cm²", 1e4, 0.0);
implement_unit!(AMPERE_PER_SQUARE_MILLIMETER, ElectricCurrentDensity, "ampere per square millimeter", "A/mm²", 1e6, 0.0);
implement_unit!(MILLIAMPERE_PER_SQUARE_CENTIMETER, ElectricCurrentDensity, "milliampere per square centimeter", "mA/cm²", 1e1, 0.0);
implement_unit!(AMPERE_PER_SQUARE_INCH, ElectricCurrentDensity, "ampere per square inch", "A/in²", 1.0 / (0.0254 * 0.0254), 0.0);

// [-2, 0, 1, 0, 0, 0, 1, 2]
implement_unit!(LUX_SECOND, LuminousExposure, "lux second", "lx·s", 1.0, 0.0);
implement_unit!(PHOT_SECOND, LuminousExposure, "phot second", "ph·s", 1e4, 0.0);

// [-2, 0, 1, 1, 0, 0, 0, 0]
implement_unit!(COULOMB_PER_SQUARE_METER, SurfaceChargeDensity, "coulomb per square meter", "C/m²", 1.0, 0.0);
implement_unit!(MICROCOULOMB_PER_SQUARE_METER, SurfaceChargeDensity, "microcoulomb per square meter", "µC/m²", 1e-6, 0.0);
implement_unit!(COULOMB_PER_SQUARE_CENTIMETER, SurfaceChargeDensity, "coulomb per square centimeter", "C/cm²", 1e4, 0.0);
implement_unit!(MICROCOULOMB_PER_SQUARE_CENTIMETER, SurfaceChargeDensity, "microcoulomb per square centimeter", "µC/cm²", 1e-2, 0.0);

// [-2, 1, -2, 0, 0, 0, 0, 0]
implement_unit!(NEWTON_PER_CUBIC_METER, SpecificWeight, "newton per cubic meter", "N/m³", 1.0, 0.0);
implement_unit!(KILONEWTON_PER_CUBIC_METER, SpecificWeight, "kilonewton per cubic meter", "kN/m³", 1e3, 0.0);
implement_unit!(KILOGRAM_FORCE_PER_CUBIC_METER, SpecificWeight, "kilogram-force per cubic meter", "kgf/m³", 9.806_65, 0.0);
implement_unit!(POUND_FORCE_PER_CUBIC_FOOT, SpecificWeight, "pound-force per cubic foot", "lbf/ft³", 4.448_221_615_260_5 / 0.028_316_846_592, 0.0);
implement_unit!(POUND_FORCE_PER_CUBIC_INCH, SpecificWeight, "pound-force per cubic inch", "lbf/in³", 4.448_221_615_260_5 / 1.638_706_4e-5, 0.0);
implement_unit!(PASCAL_PER_METER, PressureGradient, "pascal per meter", "Pa/m", 1.0, 0.0);
implement_unit!(BAR_PER_METER, PressureGradient, "bar per meter", "bar/m", 1e5, 0.0);
implement_unit!(PSI_PER_FOOT, PressureGradient, "psi per foot", "psi/ft", 6_894.757_293_168_361 / 0.3048, 0.0);

// [-2, 1, -1, 0, 0, 0, 0, 0]
implement_unit!(KILOGRAM_PER_SQUARE_METER_SECOND, MassFlux, "kilogram per square meter second", "kg/(m²·s)", 1.0, 0.0);
implement_unit!(GRAM_PER_SQUARE_CENTIMETER_SECOND, MassFlux, "gram per square centimeter second", "g/(cm²·s)", 10.0, 0.0);
implement_unit!(RAYL, SpecificAcousticImpedance, "rayl", "Rayl", 1.0, 0.0);
implement_unit!(CGS_RAYL, SpecificAcousticImpedance, "CGS rayl", "dyn·s/cm³", 10.0, 0.0);

// [-2, 1, 0, 0, 0, 0, 0, 0]
implement_unit!(KILOGRAM_PER_SQUARE_METER, AreaDensity, "kilogram per square meter", "kg/m²", 1.0, 0.0);
implement_unit!(GRAM_PER_SQUARE_METER, AreaDensity, "gram per square meter", "g/m²", 1e-3, 0.0);
implement_unit!(GRAM_PER_SQUARE_CENTIMETER, AreaDensity, "gram per square centimeter", "g/cm²", 10.0, 0.0);
implement_unit!(OUNCE_PER_SQUARE_YARD, AreaDensity, "ounce per square yard", "oz/yd²", 0.028_349_523_125 / 0.836_127_36, 0.0);
implement_unit!(OUNCE_PER_SQUARE_FOOT, AreaDensity, "ounce per square foot", "oz/ft²", 0.028_349_523_125 / 0.092_903_04, 0.0);
implement_unit!(POUND_PER_SQUARE_FOOT, AreaDensity, "pound per square foot", "lb/ft²", 0.453_592_37 / 0.092_903_04, 0.0);
implement_unit!(POUND_PER_ACRE, AreaDensity, "pound per acre", "lb/ac", 0.453_592_37 / 4_046.856_422_4, 0.0);

// [-1, 0, 0, 0, 0, 0, 0, 0]
implement_unit!(RECIPROCAL_METER, Wavenumber, "reciprocal meter", "m⁻¹", 1.0, 0.0);
implement_unit!(RECIPROCAL_CENTIMETER, Wavenumber, "reciprocal centimeter", "cm⁻¹", 1e2, 0.0);
implement_unit!(RECIPROCAL_MILLIMETER, Wavenumber, "reciprocal millimeter", "mm⁻¹", 1e3, 0.0);
implement_unit!(RECIPROCAL_NANOMETER, Wavenumber, "reciprocal nanometer", "nm⁻¹", 1e9, 0.0);
implement_unit!(KAYSER, Wavenumber, "kayser", "K", 1e2, 0.0);
implement_unit!(DIOPTER, OpticalPower, "diopter", "dpt", 1.0, 0.0);

// [-1, 0, 0, 0, 0, 0, 0, 1]
implement_unit!(RADIAN_PER_METER, AngularWavenumber, "radian per meter", "rad/m", 1.0, 0.0);
implement_unit!(RADIAN_PER_CENTIMETER, AngularWavenumber, "radian per centimeter", "rad/cm", 1e2, 0.0);
implement_unit!(DEGREE_PER_METER, Curvature, "degree per meter", "°/m", PI / 180.0, 0.0);
implement_unit!(DEGREE_PER_CENTIMETER, Curvature, "degree per centimeter", "°/cm", 100.0 * PI / 180.0, 0.0);

// [-1, 0, 0, 0, 1, 0, 0, 0]
implement_unit!(KELVIN_PER_METER, TemperatureGradient, "kelvin per meter", "K/m", 1.0, 0.0);
implement_unit!(KELVIN_PER_CENTIMETER, TemperatureGradient, "kelvin per centimeter", "K/cm", 1e2, 0.0);
implement_unit!(KELVIN_PER_KILOMETER, TemperatureGradient, "kelvin per kilometer", "K/km", 1e-3, 0.0);
implement_unit!(CELSIUS_PER_KILOMETER, TemperatureGradient, "degree Celsius per kilometer", "°C/km", 1e-3, 0.0);
implement_unit!(FAHRENHEIT_PER_FOOT, TemperatureGradient, "degree Fahrenheit per foot", "°F/ft", 5.0 / (9.0 * 0.3048), 0.0);

// [-1, 0, 0, 1, 0, 0, 0, 0]
implement_unit!(AMPERE_PER_METER, MagneticFieldStrength, "ampere per meter", "A/m", 1.0, 0.0);
implement_unit!(KILOAMPERE_PER_METER, MagneticFieldStrength, "kiloampere per meter", "kA/m", 1e3, 0.0);
implement_unit!(AMPERE_PER_CENTIMETER, MagneticFieldStrength, "ampere per centimeter", "A/cm", 1e2, 0.0);
implement_unit!(OERSTED, MagneticFieldStrength, "oersted", "Oe", 250.0 / PI, 0.0);

// [-1, 0, 1, 0, 0, 0, 0, 0]
implement_unit!(SECOND_PER_METER, Pace, "second per meter", "s/m", 1.0, 0.0);
implement_unit!(SECOND_PER_KILOMETER, Pace, "second per kilometer", "s/km", 1e-3, 0.0);
implement_unit!(MINUTE_PER_KILOMETER, Pace, "minute per kilometer", "min/km", 0.06, 0.0);
implement_unit!(MINUTE_PER_MILE, Pace, "minute per mile", "min/mi", 60.0 / 1_609.344, 0.0);
implement_unit!(SECOND_PER_FOOT, Pace, "second per foot", "s/ft", 1.0 / 0.3048, 0.0);

// [-1, 0, 1, 1, 0, 0, 0, 0]
implement_unit!(COULOMB_PER_METER, LinearChargeDensity, "coulomb per meter", "C/m", 1.0, 0.0);
implement_unit!(MILLICOULOMB_PER_METER, LinearChargeDensity, "millicoulomb per meter", "mC/m", 1e-3, 0.0);
implement_unit!(MICROCOULOMB_PER_METER, LinearChargeDensity, "microcoulomb per meter", "µC/m", 1e-6, 0.0);
implement_unit!(NANOCOULOMB_PER_METER, LinearChargeDensity, "nanocoulomb per meter", "nC/m", 1e-9, 0.0);
implement_unit!(COULOMB_PER_CENTIMETER, LinearChargeDensity, "coulomb per centimeter", "C/cm", 1e2, 0.0);

// [-1, 1, -3, 0, 0, 0, 0, -2]
implement_unit!(WATT_PER_CUBIC_METER_STERADIAN, SpectralRadiance, "watt per cubic meter steradian", "W/(m³·sr)", 1.0, 0.0);
implement_unit!(WATT_PER_SQUARE_METER_STERADIAN_NANOMETER, SpectralRadiance, "watt per square meter steradian nanometer", "W/(m²·sr·nm)", 1e9, 0.0);
implement_unit!(WATT_PER_SQUARE_METER_STERADIAN_MICROMETER, SpectralRadiance, "watt per square meter steradian micrometer", "W/(m²·sr·µm)", 1e6, 0.0);

// [-1, 1, -3, 0, 0, 0, 0, 0]
implement_unit!(WATT_PER_CUBIC_METER, VolumetricPowerDensity, "watt per cubic meter", "W/m³", 1.0, 0.0);
implement_unit!(KILOWATT_PER_CUBIC_METER, VolumetricPowerDensity, "kilowatt per cubic meter", "kW/m³", 1e3, 0.0);
implement_unit!(MEGAWATT_PER_CUBIC_METER, VolumetricPowerDensity, "megawatt per cubic meter", "MW/m³", 1e6, 0.0);
implement_unit!(WATT_PER_LITER, VolumetricPowerDensity, "watt per liter", "W/L", 1e3, 0.0);
implement_unit!(WATT_PER_CUBIC_CENTIMETER, VolumetricPowerDensity, "watt per cubic centimeter", "W/cm³", 1e6, 0.0);
implement_unit!(PASCAL_PER_SECOND, PressureRate, "pascal per second", "Pa/s", 1.0, 0.0);
implement_unit!(BAR_PER_SECOND, PressureRate, "bar per second", "bar/s", 1e5, 0.0);

// [-1, 1, -2, 0, -1, 0, 0, 0]
implement_unit!(JOULE_PER_CUBIC_METER_KELVIN, VolumetricHeatCapacity, "joule per cubic meter kelvin", "J/(m³·K)", 1.0, 0.0);
implement_unit!(KILOJOULE_PER_CUBIC_METER_KELVIN, VolumetricHeatCapacity, "kilojoule per cubic meter kelvin", "kJ/(m³·K)", 1e3, 0.0);
implement_unit!(MEGAJOULE_PER_CUBIC_METER_KELVIN, VolumetricHeatCapacity, "megajoule per cubic meter kelvin", "MJ/(m³·K)", 1e6, 0.0);
implement_unit!(JOULE_PER_CUBIC_CENTIMETER_KELVIN, VolumetricHeatCapacity, "joule per cubic centimeter kelvin", "J/(cm³·K)", 1e6, 0.0);

// [-1, 1, -2, 0, 0, 0, 0, 0]
implement_unit!(PASCAL, Pressure, "pascal", "Pa", 1.0, 0.0);
implement_unit!(MILLIPASCAL, Pressure, "millipascal", "mPa", 1e-3, 0.0);
implement_unit!(MICROPASCAL, Pressure, "micropascal", "µPa", 1e-6, 0.0);
implement_unit!(HECTOPASCAL, Pressure, "hectopascal", "hPa", 1e2, 0.0);
implement_unit!(KILOPASCAL, Pressure, "kilopascal", "kPa", 1e3, 0.0);
implement_unit!(MEGAPASCAL, Pressure, "megapascal", "MPa", 1e6, 0.0);
implement_unit!(GIGAPASCAL, Pressure, "gigapascal", "GPa", 1e9, 0.0);
implement_unit!(BAR, Pressure, "bar", "bar", 1e5, 0.0);
implement_unit!(MILLIBAR, Pressure, "millibar", "mbar", 1e2, 0.0);
implement_unit!(MICROBAR, Pressure, "microbar", "µbar", 1e-1, 0.0);
implement_unit!(BARYE, Pressure, "barye", "Ba", 1e-1, 0.0);
implement_unit!(ATMOSPHERE, Pressure, "standard atmosphere", "atm", 101_325.0, 0.0);
implement_unit!(TECHNICAL_ATMOSPHERE, Pressure, "technical atmosphere", "at", 98_066.5, 0.0);
implement_unit!(TORR, Pressure, "torr", "Torr", 101_325.0 / 760.0, 0.0);
implement_unit!(MMHG, Pressure, "millimeter of mercury", "mmHg", 133.322_387_415, 0.0);
implement_unit!(INHG, Pressure, "inch of mercury", "inHg", 3_386.388_640_341, 0.0);
implement_unit!(CMH2O, Pressure, "centimeter of water", "cmH₂O", 98.066_5, 0.0);
implement_unit!(INH2O, Pressure, "inch of water", "inH₂O", 249.088_91, 0.0);
implement_unit!(PSI, Pressure, "pound-force per square inch", "psi", 6_894.757_293_168_361, 0.0);
implement_unit!(KSI, Pressure, "kilopound-force per square inch", "ksi", 6_894_757.293_168_361, 0.0);
implement_unit!(PSF, Pressure, "pound-force per square foot", "psf", 47.880_258_980_335_84, 0.0);
implement_unit!(JOULE_PER_CUBIC_METER, EnergyDensity, "joule per cubic meter", "J/m³", 1.0, 0.0);
implement_unit!(MEGAJOULE_PER_LITER, EnergyDensity, "megajoule per liter", "MJ/L", 1e9, 0.0);
implement_unit!(WATT_HOUR_PER_LITER, EnergyDensity, "watt-hour per liter", "Wh/L", 3.6e6, 0.0);

// [-1, 1, -1, 0, 0, 0, 0, 0]
implement_unit!(PASCAL_SECOND, DynamicViscosity, "pascal second", "Pa·s", 1.0, 0.0);
implement_unit!(MILLIPASCAL_SECOND, DynamicViscosity, "millipascal second", "mPa·s", 1e-3, 0.0);
implement_unit!(MICROPASCAL_SECOND, DynamicViscosity, "micropascal second", "µPa·s", 1e-6, 0.0);
implement_unit!(POISE, DynamicViscosity, "poise", "P", 0.1, 0.0);
implement_unit!(CENTIPOISE, DynamicViscosity, "centipoise", "cP", 1e-3, 0.0);
implement_unit!(REYN, DynamicViscosity, "reyn", "reyn", 6_894.757_293_168_361, 0.0);
implement_unit!(POUND_FORCE_SECOND_PER_SQUARE_FOOT, DynamicViscosity, "pound-force second per square foot", "lbf·s/ft²", 47.880_258_980_335_84, 0.0);

// [-1, 1, 0, 0, 0, 0, 0, 0]
implement_unit!(KILOGRAM_PER_METER, LinearMassDensity, "kilogram per meter", "kg/m", 1.0, 0.0);
implement_unit!(GRAM_PER_METER, LinearMassDensity, "gram per meter", "g/m", 1e-3, 0.0);
implement_unit!(TEX, LinearMassDensity, "tex", "tex", 1e-6, 0.0);
implement_unit!(DECITEX, LinearMassDensity, "decitex", "dtex", 1e-7, 0.0);
implement_unit!(DENIER, LinearMassDensity, "denier", "den", 1.0 / 9e6, 0.0);
implement_unit!(POUND_PER_FOOT, LinearMassDensity, "pound per foot", "lb/ft", 0.453_592_37 / 0.3048, 0.0);
implement_unit!(POUND_PER_YARD, LinearMassDensity, "pound per yard", "lb/yd", 0.453_592_37 / 0.9144, 0.0);
implement_unit!(POUND_PER_INCH, LinearMassDensity, "pound per inch", "lb/in", 0.453_592_37 / 0.0254, 0.0);

// [0, -1, -1, 0, 0, 0, 0, 0]
implement_unit!(BECQUEREL_PER_KILOGRAM, SpecificActivity, "becquerel per kilogram", "Bq/kg", 1.0, 0.0);
implement_unit!(BECQUEREL_PER_GRAM, SpecificActivity, "becquerel per gram", "Bq/g", 1e3, 0.0);
implement_unit!(CURIE_PER_GRAM, SpecificActivity, "curie per gram", "Ci/g", 3.7e13, 0.0);

// [0, -1, 0, 0, 0, 1, 0, 0]
implement_unit!(MOLE_PER_KILOGRAM, Molality, "mole per kilogram", "mol/kg", 1.0, 0.0);
implement_unit!(MILLIMOLE_PER_KILOGRAM, Molality, "millimole per kilogram", "mmol/kg", 1e-3, 0.0);
implement_unit!(MICROMOLE_PER_KILOGRAM, Molality, "micromole per kilogram", "µmol/kg", 1e-6, 0.0);

// [0, -1, 1, 1, 0, 0, 0, 0]
implement_unit!(COULOMB_PER_KILOGRAM, RadiationExposure, "coulomb per kilogram", "C/kg", 1.0, 0.0);
implement_unit!(MILLICOULOMB_PER_KILOGRAM, RadiationExposure, "millicoulomb per kilogram", "mC/kg", 1e-3, 0.0);
implement_unit!(ROENTGEN, RadiationExposure, "roentgen", "R", 2.58e-4, 0.0);
implement_unit!(COULOMB_PER_GRAM, SpecificCharge, "coulomb per gram", "C/g", 1e3, 0.0);

// [0, -1, 1, 1, 0, 0, 0, 1]
implement_unit!(RADIAN_PER_SECOND_TESLA, GyromagneticRatio, "radian per second tesla", "rad/(s·T)", 1.0, 0.0);
implement_unit!(MEGAHERTZ_PER_TESLA, GyromagneticRatio, "megahertz per tesla", "MHz/T", TAU * 1e6, 0.0);

// [0, -1, 2, 0, 0, 0, 0, 0]
implement_unit!(METER_PER_NEWTON, Compliance, "meter per newton", "m/N", 1.0, 0.0);
implement_unit!(MILLIMETER_PER_NEWTON, Compliance, "millimeter per newton", "mm/N", 1e-3, 0.0);
implement_unit!(INCH_PER_POUND_FORCE, Compliance, "inch per pound-force", "in/lbf", 0.0254 / 4.448_221_615_260_5, 0.0);

// [0, -1, 2, 1, 0, 0, 0, 0]
implement_unit!(SQUARE_METER_PER_VOLT_SECOND, ElectricMobility, "square meter per volt second", "m²/(V·s)", 1.0, 0.0);
implement_unit!(SQUARE_CENTIMETER_PER_VOLT_SECOND, ElectricMobility, "square centimeter per volt second", "cm²/(V·s)", 1e-4, 0.0);

// [0, -1, 3, 0, 1, 0, 0, 0]
implement_unit!(SQUARE_METER_KELVIN_PER_WATT, ThermalInsulance, "square meter kelvin per watt", "m²·K/W", 1.0, 0.0);
implement_unit!(R_VALUE_US, ThermalInsulance, "US R-value", "ft²·°F·h/BTU", 0.092_903_04 * 2_000.0 / 1_055.055_852_62, 0.0);
implement_unit!(CLO, ThermalInsulance, "clo", "clo", 0.155, 0.0);
implement_unit!(TOG, ThermalInsulance, "tog", "tog", 0.1, 0.0);

// [0, -1, 3, 2, 0, -1, 0, 0]
implement_unit!(SIEMENS_SQUARE_METER_PER_MOLE, MolarConductivity, "siemens square meter per mole", "S·m²/mol", 1.0, 0.0);
implement_unit!(SIEMENS_SQUARE_CENTIMETER_PER_MOLE, MolarConductivity, "siemens square centimeter per mole", "S·cm²/mol", 1e-4, 0.0);

// [0, 0, -3, 0, 0, 0, 0, 1]
implement_unit!(RADIAN_PER_SECOND_CUBED, AngularJerk, "radian per second cubed", "rad/s³", 1.0, 0.0);
implement_unit!(DEGREE_PER_SECOND_CUBED, AngularJerk, "degree per second cubed", "°/s³", PI / 180.0, 0.0);
implement_unit!(REVOLUTION_PER_SECOND_CUBED, AngularJerk, "revolution per second cubed", "rev/s³", TAU, 0.0);

// [0, 0, -2, 0, 0, 0, 0, 1]
implement_unit!(RADIAN_PER_SECOND_SQUARED, AngularAcceleration, "radian per second squared", "rad/s²", 1.0, 0.0);
implement_unit!(DEGREE_PER_SECOND_SQUARED, AngularAcceleration, "degree per second squared", "°/s²", PI / 180.0, 0.0);
implement_unit!(REVOLUTION_PER_SECOND_SQUARED, AngularAcceleration, "revolution per second squared", "rev/s²", TAU, 0.0);
implement_unit!(RPM_PER_SECOND, AngularAcceleration, "rpm per second", "rpm/s", TAU / 60.0, 0.0);

// [0, 0, -1, 0, 0, 0, 0, 0]
implement_unit!(HERTZ, Frequency, "hertz", "Hz", 1.0, 0.0);
implement_unit!(MILLIHERTZ, Frequency, "millihertz", "mHz", 1e-3, 0.0);
implement_unit!(KILOHERTZ, Frequency, "kilohertz", "kHz", 1e3, 0.0);
implement_unit!(MEGAHERTZ, Frequency, "megahertz", "MHz", 1e6, 0.0);
implement_unit!(GIGAHERTZ, Frequency, "gigahertz", "GHz", 1e9, 0.0);
implement_unit!(TERAHERTZ, Frequency, "terahertz", "THz", 1e12, 0.0);
implement_unit!(PETAHERTZ, Frequency, "petahertz", "PHz", 1e15, 0.0);
implement_unit!(CYCLES_PER_MINUTE, Frequency, "cycles per minute", "cpm", 1.0 / 60.0, 0.0);
implement_unit!(BEATS_PER_MINUTE, Frequency, "beats per minute", "bpm", 1.0 / 60.0, 0.0);
implement_unit!(BECQUEREL, Radioactivity, "becquerel", "Bq", 1.0, 0.0);
implement_unit!(KILOBECQUEREL, Radioactivity, "kilobecquerel", "kBq", 1e3, 0.0);
implement_unit!(MEGABECQUEREL, Radioactivity, "megabecquerel", "MBq", 1e6, 0.0);
implement_unit!(GIGABECQUEREL, Radioactivity, "gigabecquerel", "GBq", 1e9, 0.0);
implement_unit!(CURIE, Radioactivity, "curie", "Ci", 3.7e10, 0.0);
implement_unit!(MILLICURIE, Radioactivity, "millicurie", "mCi", 3.7e7, 0.0);
implement_unit!(MICROCURIE, Radioactivity, "microcurie", "µCi", 3.7e4, 0.0);
implement_unit!(RUTHERFORD, Radioactivity, "rutherford", "Rd", 1e6, 0.0);

// [0, 0, -1, 0, 0, 0, 0, 1]
implement_unit!(RADIAN_PER_SECOND, AngularVelocity, "radian per second", "rad/s", 1.0, 0.0);
implement_unit!(RADIAN_PER_MINUTE, AngularVelocity, "radian per minute", "rad/min", 1.0 / 60.0, 0.0);
implement_unit!(DEGREE_PER_SECOND, AngularVelocity, "degree per second", "°/s", PI / 180.0, 0.0);
implement_unit!(DEGREE_PER_MINUTE, AngularVelocity, "degree per minute", "°/min", PI / 10_800.0, 0.0);
implement_unit!(REVOLUTION_PER_SECOND, AngularVelocity, "revolution per second", "rps", TAU, 0.0);
implement_unit!(REVOLUTION_PER_MINUTE, AngularVelocity, "revolution per minute", "rpm", TAU / 60.0, 0.0);

// [0, 0, -1, 0, 0, 1, 0, 0]
implement_unit!(KATAL, CatalyticActivity, "katal", "kat", 1.0, 0.0);
implement_unit!(MILLIKATAL, CatalyticActivity, "millikatal", "mkat", 1e-3, 0.0);
implement_unit!(MICROKATAL, CatalyticActivity, "microkatal", "µkat", 1e-6, 0.0);
implement_unit!(NANOKATAL, CatalyticActivity, "nanokatal", "nkat", 1e-9, 0.0);
implement_unit!(ENZYME_UNIT, CatalyticActivity, "enzyme unit", "U", 1.0 / 6e7, 0.0);
implement_unit!(MOLE_PER_SECOND, MolarFlowRate, "mole per second", "mol/s", 1.0, 0.0);
implement_unit!(MOLE_PER_MINUTE, MolarFlowRate, "mole per minute", "mol/min", 1.0 / 60.0, 0.0);
implement_unit!(MOLE_PER_HOUR, MolarFlowRate, "mole per hour", "mol/h", 1.0 / 3_600.0, 0.0);
implement_unit!(KILOMOLE_PER_SECOND, MolarFlowRate, "kilomole per second", "kmol/s", 1e3, 0.0);

// [0, 0, -1, 0, 1, 0, 0, 0]
implement_unit!(KELVIN_PER_SECOND, TemperatureRate, "kelvin per second", "K/s", 1.0, 0.0);
implement_unit!(KELVIN_PER_MINUTE, TemperatureRate, "kelvin per minute", "K/min", 1.0 / 60.0, 0.0);
implement_unit!(KELVIN_PER_HOUR, TemperatureRate, "kelvin per hour", "K/h", 1.0 / 3_600.0, 0.0);
implement_unit!(CELSIUS_PER_MINUTE, TemperatureRate, "degree Celsius per minute", "°C/min", 1.0 / 60.0, 0.0);
implement_unit!(FAHRENHEIT_PER_MINUTE, TemperatureRate, "degree Fahrenheit per minute", "°F/min", 1.0 / 108.0, 0.0);

// [0, 0, -1, 1, 0, 0, 0, 0]
implement_unit!(AMPERE_PER_SECOND, CurrentRate, "ampere per second", "A/s", 1.0, 0.0);
implement_unit!(MILLIAMPERE_PER_SECOND, CurrentRate, "milliampere per second", "mA/s", 1e-3, 0.0);
implement_unit!(AMPERE_PER_MILLISECOND, CurrentRate, "ampere per millisecond", "A/ms", 1e3, 0.0);
implement_unit!(AMPERE_PER_MICROSECOND, CurrentRate, "ampere per microsecond", "A/µs", 1e6, 0.0);

// [0, 0, 0, 0, -1, 0, 0, 0]
implement_unit!(RECIPROCAL_KELVIN, ThermalExpansionCoefficient, "reciprocal kelvin", "K⁻¹", 1.0, 0.0);
implement_unit!(RECIPROCAL_CELSIUS, ThermalExpansionCoefficient, "reciprocal degree Celsius", "°C⁻¹", 1.0, 0.0);
implement_unit!(RECIPROCAL_FAHRENHEIT, ThermalExpansionCoefficient, "reciprocal degree Fahrenheit", "°F⁻¹", 1.8, 0.0);
implement_unit!(PPM_PER_KELVIN, ThermalExpansionCoefficient, "parts per million per kelvin", "ppm/K", 1e-6, 0.0);

// [0, 0, 0, 0, 0, 0, 0, 0]
implement_unit!(ONE, Dimensionless, "one", "", 1.0, 0.0);
implement_unit!(PERCENT, Dimensionless, "percent", "%", 1e-2, 0.0);
implement_unit!(PERMILLE, Dimensionless, "permille", "‰", 1e-3, 0.0);
implement_unit!(BASIS_POINT, Dimensionless, "basis point", "‱", 1e-4, 0.0);
implement_unit!(PPM, Dimensionless, "parts per million", "ppm", 1e-6, 0.0);
implement_unit!(PPB, Dimensionless, "parts per billion", "ppb", 1e-9, 0.0);
implement_unit!(PPT, Dimensionless, "parts per trillion", "ppt", 1e-12, 0.0);
implement_unit!(PPQ, Dimensionless, "parts per quadrillion", "ppq", 1e-15, 0.0);
implement_unit!(DOZEN, Dimensionless, "dozen", "doz", 12.0, 0.0);
implement_unit!(GROSS, Dimensionless, "gross", "gr", 144.0, 0.0);

// [0, 0, 0, 0, 0, 0, 0, 1]
implement_unit!(RADIAN, Angle, "radian", "rad", 1.0, 0.0);
implement_unit!(MILLIRADIAN, Angle, "milliradian", "mrad", 1e-3, 0.0);
implement_unit!(MICRORADIAN, Angle, "microradian", "µrad", 1e-6, 0.0);
implement_unit!(DEGREE, Angle, "degree", "°", PI / 180.0, 0.0);
implement_unit!(ARCMINUTE, Angle, "arcminute", "′", PI / 10_800.0, 0.0);
implement_unit!(ARCSECOND, Angle, "arcsecond", "″", PI / 648_000.0, 0.0);
implement_unit!(MILLIARCSECOND, Angle, "milliarcsecond", "mas", PI / 648_000_000.0, 0.0);
implement_unit!(GRADIAN, Angle, "gradian", "gon", PI / 200.0, 0.0);
implement_unit!(REVOLUTION, Angle, "revolution", "rev", TAU, 0.0);
implement_unit!(TURN, Angle, "turn", "tr", TAU, 0.0);
implement_unit!(QUADRANT, Angle, "quadrant", "quad", PI / 2.0, 0.0);
implement_unit!(NATO_MIL, Angle, "NATO mil", "mil", TAU / 6_400.0, 0.0);

// [0, 0, 0, 0, 0, 0, 0, 2]
implement_unit!(STERADIAN, SolidAngle, "steradian", "sr", 1.0, 0.0);
implement_unit!(MILLISTERADIAN, SolidAngle, "millisteradian", "msr", 1e-3, 0.0);
implement_unit!(SQUARE_DEGREE, SolidAngle, "square degree", "deg²", (PI / 180.0) * (PI / 180.0), 0.0);
implement_unit!(SQUARE_ARCMINUTE, SolidAngle, "square arcminute", "arcmin²", (PI / 10_800.0) * (PI / 10_800.0), 0.0);
implement_unit!(SQUARE_ARCSECOND, SolidAngle, "square arcsecond", "arcsec²", (PI / 648_000.0) * (PI / 648_000.0), 0.0);
implement_unit!(SPAT, SolidAngle, "spat", "sp", 4.0 * PI, 0.0);

// [0, 0, 0, 0, 0, 0, 1, 0]
implement_unit!(CANDELA, LuminousIntensity, "candela", "cd", 1.0, 0.0);
implement_unit!(MILLICANDELA, LuminousIntensity, "millicandela", "mcd", 1e-3, 0.0);
implement_unit!(KILOCANDELA, LuminousIntensity, "kilocandela", "kcd", 1e3, 0.0);
implement_unit!(HEFNERKERZE, LuminousIntensity, "Hefnerkerze", "HK", 0.903_3, 0.0);
implement_unit!(CANDLEPOWER, LuminousIntensity, "candlepower", "cp", 0.981, 0.0);

// [0, 0, 0, 0, 0, 0, 1, 2]
implement_unit!(LUMEN, LuminousFlux, "lumen", "lm", 1.0, 0.0);
implement_unit!(MILLILUMEN, LuminousFlux, "millilumen", "mlm", 1e-3, 0.0);
implement_unit!(KILOLUMEN, LuminousFlux, "kilolumen", "klm", 1e3, 0.0);

// [0, 0, 0, 0, 0, 1, 0, 0]
implement_unit!(MOLE, AmountOfSubstance, "mole", "mol", 1.0, 0.0);
implement_unit!(KILOMOLE, AmountOfSubstance, "kilomole", "kmol", 1e3, 0.0);
implement_unit!(MILLIMOLE, AmountOfSubstance, "millimole", "mmol", 1e-3, 0.0);
implement_unit!(MICROMOLE, AmountOfSubstance, "micromole", "µmol", 1e-6, 0.0);
implement_unit!(NANOMOLE, AmountOfSubstance, "nanomole", "nmol", 1e-9, 0.0);
implement_unit!(PICOMOLE, AmountOfSubstance, "picomole", "pmol", 1e-12, 0.0);
implement_unit!(FEMTOMOLE, AmountOfSubstance, "femtomole", "fmol", 1e-15, 0.0);
implement_unit!(POUND_MOLE, AmountOfSubstance, "pound-mole", "lbmol", 453.592_37, 0.0);
implement_unit!(PARTICLE, AmountOfSubstance, "particle", "entity", 1.0 / 6.022_140_76e23, 0.0);

// [0, 0, 0, 0, 1, 0, 0, 0]
implement_unit!(KELVIN, Temperature, "kelvin", "K", 1.0, 0.0);
implement_unit!(MILLIKELVIN, Temperature, "millikelvin", "mK", 1e-3, 0.0);
implement_unit!(MICROKELVIN, Temperature, "microkelvin", "µK", 1e-6, 0.0);
implement_unit!(CELSIUS, Temperature, "degree Celsius", "°C", 1.0, 273.15);
implement_unit!(FAHRENHEIT, Temperature, "degree Fahrenheit", "°F", 5.0 / 9.0, 459.67 * (5.0 / 9.0));
implement_unit!(RANKINE, Temperature, "degree Rankine", "°R", 5.0 / 9.0, 0.0);
implement_unit!(REAUMUR, Temperature, "degree Réaumur", "°Ré", 1.25, 273.15);

// [0, 0, 0, 1, 0, 0, 0, 0]
implement_unit!(AMPERE, ElectricCurrent, "ampere", "A", 1.0, 0.0);
implement_unit!(MEGAAMPERE, ElectricCurrent, "megaampere", "MA", 1e6, 0.0);
implement_unit!(KILOAMPERE, ElectricCurrent, "kiloampere", "kA", 1e3, 0.0);
implement_unit!(MILLIAMPERE, ElectricCurrent, "milliampere", "mA", 1e-3, 0.0);
implement_unit!(MICROAMPERE, ElectricCurrent, "microampere", "µA", 1e-6, 0.0);
implement_unit!(NANOAMPERE, ElectricCurrent, "nanoampere", "nA", 1e-9, 0.0);
implement_unit!(PICOAMPERE, ElectricCurrent, "picoampere", "pA", 1e-12, 0.0);
implement_unit!(ABAMPERE, ElectricCurrent, "abampere", "abA", 10.0, 0.0);
implement_unit!(BIOT, ElectricCurrent, "biot", "Bi", 10.0, 0.0);
implement_unit!(STATAMPERE, ElectricCurrent, "statampere", "statA", 1.0 / 2.997_924_58e9, 0.0);

// [0, 0, 1, 0, 0, 0, 0, 0]
implement_unit!(SECOND, Time, "second", "s", 1.0, 0.0);
implement_unit!(ATTOSECOND, Time, "attosecond", "as", 1e-18, 0.0);
implement_unit!(FEMTOSECOND, Time, "femtosecond", "fs", 1e-15, 0.0);
implement_unit!(PICOSECOND, Time, "picosecond", "ps", 1e-12, 0.0);
implement_unit!(NANOSECOND, Time, "nanosecond", "ns", 1e-9, 0.0);
implement_unit!(MICROSECOND, Time, "microsecond", "µs", 1e-6, 0.0);
implement_unit!(MILLISECOND, Time, "millisecond", "ms", 1e-3, 0.0);
implement_unit!(SVEDBERG, Time, "svedberg", "S", 1e-13, 0.0);
implement_unit!(SHAKE, Time, "shake", "shake", 1e-8, 0.0);
implement_unit!(MINUTE, Time, "minute", "min", 60.0, 0.0);
implement_unit!(HOUR, Time, "hour", "h", 3_600.0, 0.0);
implement_unit!(DAY, Time, "day", "d", 86_400.0, 0.0);
implement_unit!(SIDEREAL_DAY, Time, "sidereal day", "d_sid", 86_164.090_5, 0.0);
implement_unit!(WEEK, Time, "week", "wk", 604_800.0, 0.0);
implement_unit!(FORTNIGHT, Time, "fortnight", "fn", 1_209_600.0, 0.0);
implement_unit!(JULIAN_YEAR, Time, "Julian year", "a", 31_557_600.0, 0.0);
implement_unit!(TROPICAL_YEAR, Time, "tropical year", "yr_trop", 31_556_925.2, 0.0);
implement_unit!(SIDEREAL_YEAR, Time, "sidereal year", "yr_sid", 31_558_149.763_5, 0.0);
implement_unit!(PLANCK_TIME, Time, "Planck time", "t_P", 5.391_247e-44, 0.0);

// [0, 0, 1, 0, 0, 0, 1, 2]
implement_unit!(LUMEN_SECOND, LuminousEnergy, "lumen second", "lm·s", 1.0, 0.0);
implement_unit!(TALBOT, LuminousEnergy, "talbot", "T", 1.0, 0.0);
implement_unit!(LUMEN_HOUR, LuminousEnergy, "lumen hour", "lm·h", 3_600.0, 0.0);

// [0, 0, 1, 1, 0, -1, 0, 0]
implement_unit!(COULOMB_PER_MOLE, MolarElectricCharge, "coulomb per mole", "C/mol", 1.0, 0.0);
implement_unit!(FARADAY_CONSTANT, MolarElectricCharge, "Faraday constant", "F", 96_485.332_123_310_02, 0.0);

// [0, 0, 1, 1, 0, 0, 0, 0]
implement_unit!(COULOMB, ElectricCharge, "coulomb", "C", 1.0, 0.0);
implement_unit!(KILOCOULOMB, ElectricCharge, "kilocoulomb", "kC", 1e3, 0.0);
implement_unit!(MILLICOULOMB, ElectricCharge, "millicoulomb", "mC", 1e-3, 0.0);
implement_unit!(MICROCOULOMB, ElectricCharge, "microcoulomb", "µC", 1e-6, 0.0);
implement_unit!(NANOCOULOMB, ElectricCharge, "nanocoulomb", "nC", 1e-9, 0.0);
implement_unit!(PICOCOULOMB, ElectricCharge, "picocoulomb", "pC", 1e-12, 0.0);
implement_unit!(AMPERE_HOUR, ElectricCharge, "ampere-hour", "Ah", 3_600.0, 0.0);
implement_unit!(MILLIAMPERE_HOUR, ElectricCharge, "milliampere-hour", "mAh", 3.6, 0.0);
implement_unit!(AMPERE_MINUTE, ElectricCharge, "ampere-minute", "Amin", 60.0, 0.0);
implement_unit!(ELEMENTARY_CHARGE, ElectricCharge, "elementary charge", "e", 1.602_176_634e-19, 0.0);
implement_unit!(FARADAY, ElectricCharge, "faraday", "Fd", 96_485.332_123_310_02, 0.0);
implement_unit!(ABCOULOMB, ElectricCharge, "abcoulomb", "abC", 10.0, 0.0);
implement_unit!(STATCOULOMB, ElectricCharge, "statcoulomb", "statC", 1.0 / 2.997_924_58e9, 0.0);
implement_unit!(FRANKLIN, ElectricCharge, "franklin", "Fr", 1.0 / 2.997_924_58e9, 0.0);

// [0, 1, -3, 0, -4, 0, 0, 0]
implement_unit!(WATT_PER_SQUARE_METER_KELVIN_FOURTH, StefanBoltzmann, "watt per square meter kelvin to the fourth", "W/(m²·K⁴)", 1.0, 0.0);
implement_unit!(STEFAN_BOLTZMANN_CONSTANT, StefanBoltzmann, "Stefan-Boltzmann constant", "σ", 5.670_374_419e-8, 0.0);

// [0, 1, -3, 0, -1, 0, 0, 0]
implement_unit!(WATT_PER_SQUARE_METER_KELVIN, HeatTransferCoefficient, "watt per square meter kelvin", "W/(m²·K)", 1.0, 0.0);
implement_unit!(WATT_PER_SQUARE_METER_CELSIUS, HeatTransferCoefficient, "watt per square meter degree Celsius", "W/(m²·°C)", 1.0, 0.0);
implement_unit!(BTU_PER_HOUR_SQUARE_FOOT_FAHRENHEIT, HeatTransferCoefficient, "BTU per hour square foot degree Fahrenheit", "BTU/(h·ft²·°F)", 1_055.055_852_62 / (2_000.0 * 0.092_903_04), 0.0);
implement_unit!(CALORIE_PER_SECOND_SQUARE_CENTIMETER_CELSIUS, HeatTransferCoefficient, "calorie per second square centimeter degree Celsius", "cal/(s·cm²·°C)", 41_840.0, 0.0);

// [0, 1, -3, 0, 0, 0, 0, -2]
implement_unit!(WATT_PER_SQUARE_METER_STERADIAN, Radiance, "watt per square meter steradian", "W/(m²·sr)", 1.0, 0.0);
implement_unit!(MILLIWATT_PER_SQUARE_METER_STERADIAN, Radiance, "milliwatt per square meter steradian", "mW/(m²·sr)", 1e-3, 0.0);
implement_unit!(WATT_PER_SQUARE_CENTIMETER_STERADIAN, Radiance, "watt per square centimeter steradian", "W/(cm²·sr)", 1e4, 0.0);

// [0, 1, -3, 0, 0, 0, 0, 0]
implement_unit!(WATT_PER_SQUARE_METER, Irradiance, "watt per square meter", "W/m²", 1.0, 0.0);
implement_unit!(MILLIWATT_PER_SQUARE_METER, Irradiance, "milliwatt per square meter", "mW/m²", 1e-3, 0.0);
implement_unit!(KILOWATT_PER_SQUARE_METER, Irradiance, "kilowatt per square meter", "kW/m²", 1e3, 0.0);
implement_unit!(MEGAWATT_PER_SQUARE_METER, Irradiance, "megawatt per square meter", "MW/m²", 1e6, 0.0);
implement_unit!(WATT_PER_SQUARE_CENTIMETER, Irradiance, "watt per square centimeter", "W/cm²", 1e4, 0.0);
implement_unit!(MILLIWATT_PER_SQUARE_CENTIMETER, Irradiance, "milliwatt per square centimeter", "mW/cm²", 10.0, 0.0);
implement_unit!(ERG_PER_SECOND_SQUARE_CENTIMETER, Irradiance, "erg per second square centimeter", "erg/(s·cm²)", 1e-3, 0.0);
implement_unit!(BTU_PER_HOUR_SQUARE_FOOT, HeatFluxDensity, "BTU per hour square foot", "BTU/(h·ft²)", 1_055.055_852_62 / (3_600.0 * 0.092_903_04), 0.0);
implement_unit!(LANGLEY_PER_MINUTE, Irradiance, "langley per minute", "Ly/min", 41_840.0 / 60.0, 0.0);

// [0, 1, -2, -1, 0, 0, 0, 0]
implement_unit!(TESLA, MagneticFluxDensity, "tesla", "T", 1.0, 0.0);
implement_unit!(KILOTESLA, MagneticFluxDensity, "kilotesla", "kT", 1e3, 0.0);
implement_unit!(MILLITESLA, MagneticFluxDensity, "millitesla", "mT", 1e-3, 0.0);
implement_unit!(MICROTESLA, MagneticFluxDensity, "microtesla", "µT", 1e-6, 0.0);
implement_unit!(NANOTESLA, MagneticFluxDensity, "nanotesla", "nT", 1e-9, 0.0);
implement_unit!(PICOTESLA, MagneticFluxDensity, "picotesla", "pT", 1e-12, 0.0);
implement_unit!(GAUSS, MagneticFluxDensity, "gauss", "G", 1e-4, 0.0);
implement_unit!(MILLIGAUSS, MagneticFluxDensity, "milligauss", "mG", 1e-7, 0.0);
implement_unit!(GAMMA, MagneticFluxDensity, "gamma", "γ", 1e-9, 0.0);

// [0, 1, -2, 0, 0, 0, 0, 0]
implement_unit!(NEWTON_PER_METER, SurfaceTension, "newton per meter", "N/m", 1.0, 0.0);
implement_unit!(MILLINEWTON_PER_METER, SurfaceTension, "millinewton per meter", "mN/m", 1e-3, 0.0);
implement_unit!(KILONEWTON_PER_METER, Stiffness, "kilonewton per meter", "kN/m", 1e3, 0.0);
implement_unit!(NEWTON_PER_MILLIMETER, Stiffness, "newton per millimeter", "N/mm", 1e3, 0.0);
implement_unit!(DYNE_PER_CENTIMETER, SurfaceTension, "dyne per centimeter", "dyn/cm", 1e-3, 0.0);
implement_unit!(POUND_FORCE_PER_INCH, Stiffness, "pound-force per inch", "lbf/in", 4.448_221_615_260_5 / 0.0254, 0.0);
implement_unit!(POUND_FORCE_PER_FOOT, Stiffness, "pound-force per foot", "lbf/ft", 4.448_221_615_260_5 / 0.3048, 0.0);
implement_unit!(JOULE_PER_SQUARE_METER, RadiantExposure, "joule per square meter", "J/m²", 1.0, 0.0);
implement_unit!(KILOJOULE_PER_SQUARE_METER, RadiantExposure, "kilojoule per square meter", "kJ/m²", 1e3, 0.0);
implement_unit!(ERG_PER_SQUARE_CENTIMETER, RadiantExposure, "erg per square centimeter", "erg/cm²", 1e-3, 0.0);
implement_unit!(LANGLEY, RadiantExposure, "langley", "Ly", 41_840.0, 0.0);
implement_unit!(JANSKY, SpectralFluxDensity, "jansky", "Jy", 1e-26, 0.0);

// [0, 1, -1, 0, 0, 0, 0, 0]
implement_unit!(KILOGRAM_PER_SECOND, MassFlowRate, "kilogram per second", "kg/s", 1.0, 0.0);
implement_unit!(GRAM_PER_SECOND, MassFlowRate, "gram per second", "g/s", 1e-3, 0.0);
implement_unit!(MILLIGRAM_PER_SECOND, MassFlowRate, "milligram per second", "mg/s", 1e-6, 0.0);
implement_unit!(KILOGRAM_PER_MINUTE, MassFlowRate, "kilogram per minute", "kg/min", 1.0 / 60.0, 0.0);
implement_unit!(KILOGRAM_PER_HOUR, MassFlowRate, "kilogram per hour", "kg/h", 1.0 / 3_600.0, 0.0);
implement_unit!(TONNE_PER_HOUR, MassFlowRate, "tonne per hour", "t/h", 1_000.0 / 3_600.0, 0.0);
implement_unit!(TONNE_PER_DAY, MassFlowRate, "tonne per day", "t/d", 1_000.0 / 86_400.0, 0.0);
implement_unit!(POUND_PER_SECOND, MassFlowRate, "pound per second", "lb/s", 0.453_592_37, 0.0);
implement_unit!(POUND_PER_MINUTE, MassFlowRate, "pound per minute", "lb/min", 0.453_592_37 / 60.0, 0.0);
implement_unit!(POUND_PER_HOUR, MassFlowRate, "pound per hour", "lb/h", 0.453_592_37 / 3_600.0, 0.0);
implement_unit!(SLUG_PER_SECOND, MassFlowRate, "slug per second", "slug/s", 14.593_902_937_206_364, 0.0);

// [0, 1, 0, 0, 0, -1, 0, 0]
implement_unit!(KILOGRAM_PER_MOLE, MolarMass, "kilogram per mole", "kg/mol", 1.0, 0.0);
implement_unit!(GRAM_PER_MOLE, MolarMass, "gram per mole", "g/mol", 1e-3, 0.0);
implement_unit!(MILLIGRAM_PER_MOLE, MolarMass, "milligram per mole", "mg/mol", 1e-6, 0.0);
implement_unit!(KILOGRAM_PER_KILOMOLE, MolarMass, "kilogram per kilomole", "kg/kmol", 1e-3, 0.0);
implement_unit!(POUND_PER_POUND_MOLE, MolarMass, "pound per pound-mole", "lb/lbmol", 1e-3, 0.0);

// [0, 1, 0, 0, 0, 0, 0, 0]
implement_unit!(KILOGRAM, Mass, "kilogram", "kg", 1.0, 0.0);
implement_unit!(PICOMASS_GRAM, Mass, "picogram", "pg", 1e-15, 0.0);
implement_unit!(NANOGRAM, Mass, "nanogram", "ng", 1e-12, 0.0);
implement_unit!(MICROGRAM, Mass, "microgram", "µg", 1e-9, 0.0);
implement_unit!(MILLIGRAM, Mass, "milligram", "mg", 1e-6, 0.0);
implement_unit!(GRAM, Mass, "gram", "g", 1e-3, 0.0);
implement_unit!(TONNE, Mass, "tonne", "t", 1e3, 0.0);
implement_unit!(KILOTONNE, Mass, "kilotonne", "kt", 1e6, 0.0);
implement_unit!(MEGATONNE, Mass, "megatonne", "Mt", 1e9, 0.0);
implement_unit!(CARAT, Mass, "carat", "ct", 2e-4, 0.0);
implement_unit!(GRAIN, Mass, "grain", "gr", 64.798_91e-6, 0.0);
implement_unit!(DRAM, Mass, "dram", "dr", 0.001_771_845_195_312_5, 0.0);
implement_unit!(OUNCE, Mass, "ounce", "oz", 0.028_349_523_125, 0.0);
implement_unit!(TROY_OUNCE, Mass, "troy ounce", "ozt", 0.031_103_476_8, 0.0);
implement_unit!(POUND, Mass, "pound", "lb", 0.453_592_37, 0.0);
implement_unit!(STONE, Mass, "stone", "st", 6.350_293_18, 0.0);
implement_unit!(SHORT_HUNDREDWEIGHT, Mass, "short hundredweight", "cwt (US)", 45.359_237, 0.0);
implement_unit!(LONG_HUNDREDWEIGHT, Mass, "long hundredweight", "cwt (UK)", 50.802_345_44, 0.0);
implement_unit!(SHORT_TON, Mass, "short ton", "ton (US)", 907.184_74, 0.0);
implement_unit!(LONG_TON, Mass, "long ton", "ton (UK)", 1_016.046_908_8, 0.0);
implement_unit!(SLUG, Mass, "slug", "slug", 14.593_902_937_206_364, 0.0);
implement_unit!(DALTON, Mass, "dalton", "Da", 1.660_539_066_60e-27, 0.0);
implement_unit!(ATOMIC_MASS_UNIT, Mass, "unified atomic mass unit", "u", 1.660_539_066_60e-27, 0.0);
implement_unit!(PLANCK_MASS, Mass, "Planck mass", "m_P", 2.176_434e-8, 0.0);
implement_unit!(EARTH_MASS, Mass, "Earth mass", "M⊕", 5.972_2e24, 0.0);
implement_unit!(SOLAR_MASS, Mass, "solar mass", "M☉", 1.988_47e30, 0.0);

// [1, -1, 0, 0, 0, 0, 0, 0]
implement_unit!(METER_PER_KILOGRAM, SpecificLength, "meter per kilogram", "m/kg", 1.0, 0.0);
implement_unit!(METER_PER_GRAM, SpecificLength, "meter per gram", "m/g", 1e3, 0.0);
implement_unit!(YARD_PER_POUND, SpecificLength, "yard per pound", "yd/lb", 0.9144 / 0.453_592_37, 0.0);

// [1, -1, 1, 0, 0, 0, 0, 0]
implement_unit!(RECIPROCAL_PASCAL_SECOND, Fluidity, "reciprocal pascal second", "(Pa·s)⁻¹", 1.0, 0.0);
implement_unit!(RHE, Fluidity, "rhe", "rhe", 10.0, 0.0);

// [1, -1, 2, 0, 0, 0, 0, 0]
implement_unit!(RECIPROCAL_PASCAL, Compressibility, "reciprocal pascal", "Pa⁻¹", 1.0, 0.0);
implement_unit!(RECIPROCAL_BAR, Compressibility, "reciprocal bar", "bar⁻¹", 1e-5, 0.0);
implement_unit!(RECIPROCAL_ATMOSPHERE, Compressibility, "reciprocal atmosphere", "atm⁻¹", 1.0 / 101_325.0, 0.0);
implement_unit!(RECIPROCAL_PSI, Compressibility, "reciprocal psi", "psi⁻¹", 1.0 / 6_894.757_293_168_361, 0.0);

// [1, -1, 2, 0, 1, 0, 0, 0]
implement_unit!(KELVIN_PER_PASCAL, JouleThomsonCoefficient, "kelvin per pascal", "K/Pa", 1.0, 0.0);
implement_unit!(KELVIN_PER_BAR, JouleThomsonCoefficient, "kelvin per bar", "K/bar", 1e-5, 0.0);
implement_unit!(KELVIN_PER_MEGAPASCAL, JouleThomsonCoefficient, "kelvin per megapascal", "K/MPa", 1e-6, 0.0);

// [1, 0, -4, 0, 0, 0, 0, 0]
implement_unit!(METER_PER_SECOND_FOURTH, Snap, "meter per second to the fourth", "m/s⁴", 1.0, 0.0);
implement_unit!(FOOT_PER_SECOND_FOURTH, Snap, "foot per second to the fourth", "ft/s⁴", 0.3048, 0.0);

// [1, 0, -3, 0, 0, 0, 0, 0]
implement_unit!(METER_PER_SECOND_CUBED, Jerk, "meter per second cubed", "m/s³", 1.0, 0.0);
implement_unit!(CENTIMETER_PER_SECOND_CUBED, Jerk, "centimeter per second cubed", "cm/s³", 1e-2, 0.0);
implement_unit!(FOOT_PER_SECOND_CUBED, Jerk, "foot per second cubed", "ft/s³", 0.3048, 0.0);
implement_unit!(STANDARD_GRAVITY_PER_SECOND, Jerk, "standard gravity per second", "g₀/s", 9.806_65, 0.0);

// [1, 0, -2, 0, 0, 0, 0, 0]
implement_unit!(METER_PER_SECOND_SQUARED, Acceleration, "meter per second squared", "m/s²", 1.0, 0.0);
implement_unit!(KILOMETER_PER_SECOND_SQUARED, Acceleration, "kilometer per second squared", "km/s²", 1e3, 0.0);
implement_unit!(CENTIMETER_PER_SECOND_SQUARED, Acceleration, "centimeter per second squared", "cm/s²", 1e-2, 0.0);
implement_unit!(MILLIMETER_PER_SECOND_SQUARED, Acceleration, "millimeter per second squared", "mm/s²", 1e-3, 0.0);
implement_unit!(GAL, Acceleration, "gal", "Gal", 1e-2, 0.0);
implement_unit!(MILLIGAL, Acceleration, "milligal", "mGal", 1e-5, 0.0);
implement_unit!(STANDARD_GRAVITY, Acceleration, "standard gravity", "g₀", 9.806_65, 0.0);
implement_unit!(FOOT_PER_SECOND_SQUARED, Acceleration, "foot per second squared", "ft/s²", 0.3048, 0.0);
implement_unit!(INCH_PER_SECOND_SQUARED, Acceleration, "inch per second squared", "in/s²", 0.0254, 0.0);
implement_unit!(KILOMETER_PER_HOUR_SECOND, Acceleration, "kilometer per hour second", "km/(h·s)", 1.0 / 3.6, 0.0);
implement_unit!(MILE_PER_HOUR_SECOND, Acceleration, "mile per hour second", "mph/s", 1_609.344 / 3_600.0, 0.0);
implement_unit!(KNOT_PER_SECOND, Acceleration, "knot per second", "kn/s", 1_852.0 / 3_600.0, 0.0);

// [1, 0, -1, 0, 0, 0, 0, 0]
implement_unit!(METER_PER_SECOND, Velocity, "meter per second", "m/s", 1.0, 0.0);
implement_unit!(KILOMETER_PER_HOUR, Velocity, "kilometer per hour", "km/h", 1.0 / 3.6, 0.0);
implement_unit!(KILOMETER_PER_SECOND, Velocity, "kilometer per second", "km/s", 1e3, 0.0);
implement_unit!(CENTIMETER_PER_SECOND, Velocity, "centimeter per second", "cm/s", 1e-2, 0.0);
implement_unit!(MILLIMETER_PER_SECOND, Velocity, "millimeter per second", "mm/s", 1e-3, 0.0);
implement_unit!(MILE_PER_HOUR, Velocity, "mile per hour", "mph", 1_609.344 / 3_600.0, 0.0);
implement_unit!(FOOT_PER_SECOND, Velocity, "foot per second", "ft/s", 0.3048, 0.0);
implement_unit!(FOOT_PER_MINUTE, Velocity, "foot per minute", "ft/min", 0.3048 / 60.0, 0.0);
implement_unit!(INCH_PER_SECOND, Velocity, "inch per second", "in/s", 0.0254, 0.0);
implement_unit!(KNOT, Velocity, "knot", "kn", 1_852.0 / 3_600.0, 0.0);
implement_unit!(SPEED_OF_LIGHT, Velocity, "speed of light", "c", 299_792_458.0, 0.0);

// [1, 0, 0, 0, 0, 0, 0, 0]
implement_unit!(METER, Length, "meter", "m", 1.0, 0.0);
implement_unit!(ATTOMETER, Length, "attometer", "am", 1e-18, 0.0);
implement_unit!(FEMTOMETER, Length, "femtometer", "fm", 1e-15, 0.0);
implement_unit!(PICOMETER, Length, "picometer", "pm", 1e-12, 0.0);
implement_unit!(ANGSTROM, Length, "angstrom", "Å", 1e-10, 0.0);
implement_unit!(NANOMETER, Length, "nanometer", "nm", 1e-9, 0.0);
implement_unit!(MICROMETER, Length, "micrometer", "µm", 1e-6, 0.0);
implement_unit!(MILLIMETER, Length, "millimeter", "mm", 1e-3, 0.0);
implement_unit!(CENTIMETER, Length, "centimeter", "cm", 1e-2, 0.0);
implement_unit!(DECIMETER, Length, "decimeter", "dm", 1e-1, 0.0);
implement_unit!(DECAMETER, Length, "decameter", "dam", 1e1, 0.0);
implement_unit!(HECTOMETER, Length, "hectometer", "hm", 1e2, 0.0);
implement_unit!(KILOMETER, Length, "kilometer", "km", 1e3, 0.0);
implement_unit!(MEGAMETER, Length, "megameter", "Mm", 1e6, 0.0);
implement_unit!(GIGAMETER, Length, "gigameter", "Gm", 1e9, 0.0);
implement_unit!(TERAMETER, Length, "terameter", "Tm", 1e12, 0.0);
implement_unit!(THOU, Length, "thou", "mil", 2.54e-5, 0.0);
implement_unit!(POINT, Length, "DTP point", "pt", 0.0254 / 72.0, 0.0);
implement_unit!(PICA, Length, "DTP pica", "pc", 0.0254 / 6.0, 0.0);
implement_unit!(INCH, Length, "inch", "in", 0.0254, 0.0);
implement_unit!(FOOT, Length, "foot", "ft", 0.3048, 0.0);
implement_unit!(YARD, Length, "yard", "yd", 0.9144, 0.0);
implement_unit!(FATHOM, Length, "fathom", "ftm", 1.8288, 0.0);
implement_unit!(ROD, Length, "rod", "rd", 5.0292, 0.0);
implement_unit!(CHAIN, Length, "chain", "ch", 20.1168, 0.0);
implement_unit!(FURLONG, Length, "furlong", "fur", 201.168, 0.0);
implement_unit!(MILE, Length, "mile", "mi", 1_609.344, 0.0);
implement_unit!(NAUTICAL_MILE, Length, "nautical mile", "nmi", 1_852.0, 0.0);
implement_unit!(BOHR_RADIUS, Length, "Bohr radius", "a₀", 5.291_772_109_03e-11, 0.0);
implement_unit!(PLANCK_LENGTH, Length, "Planck length", "ℓ_P", 1.616_255e-35, 0.0);
implement_unit!(ASTRONOMICAL_UNIT, Length, "astronomical unit", "au", 149_597_870_700.0, 0.0);
implement_unit!(LIGHT_YEAR, Length, "light-year", "ly", 9_460_730_472_580_800.0, 0.0);
implement_unit!(PARSEC, Length, "parsec", "pc", 3.085_677_581_491_367e16, 0.0);
implement_unit!(KILOPARSEC, Length, "kiloparsec", "kpc", 3.085_677_581_491_367e19, 0.0);
implement_unit!(MEGAPARSEC, Length, "megaparsec", "Mpc", 3.085_677_581_491_367e22, 0.0);

// [1, 0, 1, 0, 0, 0, 0, 0]
implement_unit!(METER_SECOND, Absement, "meter second", "m·s", 1.0, 0.0);
implement_unit!(KILOMETER_HOUR, Absement, "kilometer hour", "km·h", 3.6e6, 0.0);
implement_unit!(FOOT_SECOND, Absement, "foot second", "ft·s", 0.3048, 0.0);

// [1, 0, 1, 1, 0, 0, 0, 0]
implement_unit!(COULOMB_METER, ElectricDipoleMoment, "coulomb meter", "C·m", 1.0, 0.0);
implement_unit!(DEBYE, ElectricDipoleMoment, "debye", "D", 1e-21 / 299_792_458.0, 0.0);
implement_unit!(ATOMIC_UNIT_DIPOLE, ElectricDipoleMoment, "atomic unit of electric dipole moment", "e·a₀", 8.478_353_625_5e-30, 0.0);

// [1, 1, -3, -1, 0, 0, 0, 0]
implement_unit!(VOLT_PER_METER, ElectricFieldStrength, "volt per meter", "V/m", 1.0, 0.0);
implement_unit!(NEWTON_PER_COULOMB, ElectricFieldStrength, "newton per coulomb", "N/C", 1.0, 0.0);
implement_unit!(MILLIVOLT_PER_METER, ElectricFieldStrength, "millivolt per meter", "mV/m", 1e-3, 0.0);
implement_unit!(KILOVOLT_PER_METER, ElectricFieldStrength, "kilovolt per meter", "kV/m", 1e3, 0.0);
implement_unit!(MEGAVOLT_PER_METER, ElectricFieldStrength, "megavolt per meter", "MV/m", 1e6, 0.0);
implement_unit!(VOLT_PER_CENTIMETER, ElectricFieldStrength, "volt per centimeter", "V/cm", 1e2, 0.0);
implement_unit!(VOLT_PER_MILLIMETER, ElectricFieldStrength, "volt per millimeter", "V/mm", 1e3, 0.0);
implement_unit!(KILOVOLT_PER_MILLIMETER, ElectricFieldStrength, "kilovolt per millimeter", "kV/mm", 1e6, 0.0);
implement_unit!(STATVOLT_PER_CENTIMETER, ElectricFieldStrength, "statvolt per centimeter", "statV/cm", 29_979.245_8, 0.0);

// [1, 1, -3, 0, -1, 0, 0, 0]
implement_unit!(WATT_PER_METER_KELVIN, ThermalConductivity, "watt per meter kelvin", "W/(m·K)", 1.0, 0.0);
implement_unit!(MILLIWATT_PER_METER_KELVIN, ThermalConductivity, "milliwatt per meter kelvin", "mW/(m·K)", 1e-3, 0.0);
implement_unit!(WATT_PER_CENTIMETER_KELVIN, ThermalConductivity, "watt per centimeter kelvin", "W/(cm·K)", 1e2, 0.0);
implement_unit!(CALORIE_PER_SECOND_CENTIMETER_CELSIUS, ThermalConductivity, "calorie per second centimeter degree Celsius", "cal/(s·cm·°C)", 418.4, 0.0);
implement_unit!(BTU_PER_HOUR_FOOT_FAHRENHEIT, ThermalConductivity, "BTU per hour foot degree Fahrenheit", "BTU/(h·ft·°F)", 1_055.055_852_62 / (2_000.0 * 0.3048), 0.0);
implement_unit!(BTU_INCH_PER_HOUR_SQUARE_FOOT_FAHRENHEIT, ThermalConductivity, "BTU inch per hour square foot degree Fahrenheit", "BTU·in/(h·ft²·°F)", 1_055.055_852_62 / (24_000.0 * 0.3048), 0.0);

// [1, 1, -3, 0, 0, 0, 0, 0]
implement_unit!(WATT_PER_METER, LinearPowerDensity, "watt per meter", "W/m", 1.0, 0.0);
implement_unit!(KILOWATT_PER_METER, LinearPowerDensity, "kilowatt per meter", "kW/m", 1e3, 0.0);
implement_unit!(NEWTON_PER_SECOND, Yank, "newton per second", "N/s", 1.0, 0.0);
implement_unit!(POUND_FORCE_PER_SECOND, Yank, "pound-force per second", "lbf/s", 4.448_221_615_260_5, 0.0);

// [1, 1, -2, -2, 0, 0, 0, 0]
implement_unit!(HENRY_PER_METER, MagneticPermeability, "henry per meter", "H/m", 1.0, 0.0);
implement_unit!(NEWTON_PER_AMPERE_SQUARED, MagneticPermeability, "newton per ampere squared", "N/A²", 1.0, 0.0);
implement_unit!(MICROHENRY_PER_METER, MagneticPermeability, "microhenry per meter", "µH/m", 1e-6, 0.0);
implement_unit!(NANOHENRY_PER_METER, MagneticPermeability, "nanohenry per meter", "nH/m", 1e-9, 0.0);
implement_unit!(VACUUM_PERMEABILITY, MagneticPermeability, "vacuum magnetic permeability", "µ₀", 1.256_637_062_12e-6, 0.0);

// [1, 1, -2, -1, 0, 0, 0, 0]
implement_unit!(WEBER_PER_METER, MagneticVectorPotential, "weber per meter", "Wb/m", 1.0, 0.0);
implement_unit!(TESLA_METER, MagneticVectorPotential, "tesla meter", "T·m", 1.0, 0.0);
implement_unit!(GAUSS_CENTIMETER, MagneticVectorPotential, "gauss centimeter", "G·cm", 1e-6, 0.0);

// [1, 1, -2, 0, 0, 0, 0, 0]
implement_unit!(NEWTON, Force, "newton", "N", 1.0, 0.0);
implement_unit!(NANONEWTON, Force, "nanonewton", "nN", 1e-9, 0.0);
implement_unit!(MICRONEWTON, Force, "micronewton", "µN", 1e-6, 0.0);
implement_unit!(MILLINEWTON, Force, "millinewton", "mN", 1e-3, 0.0);
implement_unit!(KILONEWTON, Force, "kilonewton", "kN", 1e3, 0.0);
implement_unit!(MEGANEWTON, Force, "meganewton", "MN", 1e6, 0.0);
implement_unit!(GIGANEWTON, Force, "giganewton", "GN", 1e9, 0.0);
implement_unit!(DYNE, Force, "dyne", "dyn", 1e-5, 0.0);
implement_unit!(STHENE, Force, "sthène", "sn", 1e3, 0.0);
implement_unit!(GRAM_FORCE, Force, "gram-force", "gf", 9.806_65e-3, 0.0);
implement_unit!(KILOGRAM_FORCE, Force, "kilogram-force", "kgf", 9.806_65, 0.0);
implement_unit!(TONNE_FORCE, Force, "tonne-force", "tf", 9_806.65, 0.0);
implement_unit!(OUNCE_FORCE, Force, "ounce-force", "ozf", 4.448_221_615_260_5 / 16.0, 0.0);
implement_unit!(POUND_FORCE, Force, "pound-force", "lbf", 4.448_221_615_260_5, 0.0);
implement_unit!(KIP, Force, "kip", "kip", 4_448.221_615_260_5, 0.0);
implement_unit!(POUNDAL, Force, "poundal", "pdl", 0.138_254_954_376, 0.0);

// [1, 1, -1, 0, 0, 0, 0, 0]
implement_unit!(KILOGRAM_METER_PER_SECOND, Momentum, "kilogram meter per second", "kg·m/s", 1.0, 0.0);
implement_unit!(NEWTON_SECOND, Impulse, "newton second", "N·s", 1.0, 0.0);
implement_unit!(KILONEWTON_SECOND, Impulse, "kilonewton second", "kN·s", 1e3, 0.0);
implement_unit!(DYNE_SECOND, Impulse, "dyne second", "dyn·s", 1e-5, 0.0);
implement_unit!(GRAM_CENTIMETER_PER_SECOND, Momentum, "gram centimeter per second", "g·cm/s", 1e-5, 0.0);
implement_unit!(POUND_FORCE_SECOND, Impulse, "pound-force second", "lbf·s", 4.448_221_615_260_5, 0.0);
implement_unit!(SLUG_FOOT_PER_SECOND, Momentum, "slug foot per second", "slug·ft/s", 4.448_221_615_260_5, 0.0);
implement_unit!(POUND_FOOT_PER_SECOND, Momentum, "pound foot per second", "lb·ft/s", 0.138_254_954_376, 0.0);

// [2, -1, 0, 0, 0, 0, 0, 0]
implement_unit!(SQUARE_METER_PER_KILOGRAM, MassAttenuationCoefficient, "square meter per kilogram", "m²/kg", 1.0, 0.0);
implement_unit!(SQUARE_CENTIMETER_PER_GRAM, MassAttenuationCoefficient, "square centimeter per gram", "cm²/g", 0.1, 0.0);

// [2, 0, -3, 0, 0, 0, 0, 0]
implement_unit!(WATT_PER_KILOGRAM, SpecificPower, "watt per kilogram", "W/kg", 1.0, 0.0);
implement_unit!(MILLIWATT_PER_KILOGRAM, SpecificPower, "milliwatt per kilogram", "mW/kg", 1e-3, 0.0);
implement_unit!(KILOWATT_PER_KILOGRAM, SpecificPower, "kilowatt per kilogram", "kW/kg", 1e3, 0.0);
implement_unit!(WATT_PER_POUND, SpecificPower, "watt per pound", "W/lb", 1.0 / 0.453_592_37, 0.0);
implement_unit!(HORSEPOWER_PER_POUND, SpecificPower, "mechanical horsepower per pound", "hp/lb", 745.699_871_582_270_2 / 0.453_592_37, 0.0);
implement_unit!(GRAY_PER_SECOND, AbsorbedDoseRate, "gray per second", "Gy/s", 1.0, 0.0);
implement_unit!(MILLIGRAY_PER_HOUR, AbsorbedDoseRate, "milligray per hour", "mGy/h", 1e-3 / 3_600.0, 0.0);
implement_unit!(MICROSIEVERT_PER_HOUR, AbsorbedDoseRate, "microsievert per hour", "µSv/h", 1e-6 / 3_600.0, 0.0);

// [2, 0, -2, 0, -1, 0, 0, 0]
implement_unit!(JOULE_PER_KILOGRAM_KELVIN, SpecificHeatCapacity, "joule per kilogram kelvin", "J/(kg·K)", 1.0, 0.0);
implement_unit!(KILOJOULE_PER_KILOGRAM_KELVIN, SpecificHeatCapacity, "kilojoule per kilogram kelvin", "kJ/(kg·K)", 1e3, 0.0);
implement_unit!(JOULE_PER_GRAM_KELVIN, SpecificHeatCapacity, "joule per gram kelvin", "J/(g·K)", 1e3, 0.0);
implement_unit!(CALORIE_PER_GRAM_CELSIUS, SpecificHeatCapacity, "calorie per gram degree Celsius", "cal/(g·°C)", 4_184.0, 0.0);
implement_unit!(BTU_PER_POUND_FAHRENHEIT, SpecificHeatCapacity, "BTU per pound degree Fahrenheit", "BTU/(lb·°F)", 4_186.8, 0.0);

// [2, 0, -2, 0, 0, 0, 0, 0]
implement_unit!(JOULE_PER_KILOGRAM, SpecificEnergy, "joule per kilogram", "J/kg", 1.0, 0.0);
implement_unit!(KILOJOULE_PER_KILOGRAM, SpecificEnergy, "kilojoule per kilogram", "kJ/kg", 1e3, 0.0);
implement_unit!(MEGAJOULE_PER_KILOGRAM, SpecificEnergy, "megajoule per kilogram", "MJ/kg", 1e6, 0.0);
implement_unit!(WATT_HOUR_PER_KILOGRAM, SpecificEnergy, "watt-hour per kilogram", "Wh/kg", 3_600.0, 0.0);
implement_unit!(KILOWATT_HOUR_PER_KILOGRAM, SpecificEnergy, "kilowatt-hour per kilogram", "kWh/kg", 3.6e6, 0.0);
implement_unit!(CALORIE_PER_GRAM, SpecificEnergy, "calorie per gram", "cal/g", 4_184.0, 0.0);
implement_unit!(BTU_PER_POUND, SpecificEnergy, "BTU per pound", "BTU/lb", 1_055.055_852_62 / 0.453_592_37, 0.0);
implement_unit!(GRAY, AbsorbedDose, "gray", "Gy", 1.0, 0.0);
implement_unit!(MILLIGRAY, AbsorbedDose, "milligray", "mGy", 1e-3, 0.0);
implement_unit!(MICROGRAY, AbsorbedDose, "microgray", "µGy", 1e-6, 0.0);
implement_unit!(RAD, AbsorbedDose, "rad", "rad", 1e-2, 0.0);
implement_unit!(SIEVERT, EquivalentDose, "sievert", "Sv", 1.0, 0.0);
implement_unit!(MILLISIEVERT, EquivalentDose, "millisievert", "mSv", 1e-3, 0.0);
implement_unit!(MICROSIEVERT, EquivalentDose, "microsievert", "µSv", 1e-6, 0.0);
implement_unit!(REM, EquivalentDose, "rem", "rem", 1e-2, 0.0);
implement_unit!(MILLIREM, EquivalentDose, "millirem", "mrem", 1e-5, 0.0);

// [2, 0, -1, 0, 0, 0, 0, -1]
implement_unit!(SQUARE_METER_PER_SECOND_RADIAN, SpecificAngularMomentum, "square meter per second radian", "m²/(s·rad)", 1.0, 0.0);
implement_unit!(SQUARE_KILOMETER_PER_SECOND_RADIAN, SpecificAngularMomentum, "square kilometer per second radian", "km²/(s·rad)", 1e6, 0.0);

// [2, 0, -1, 0, 0, 0, 0, 0]
implement_unit!(SQUARE_METER_PER_SECOND, KinematicViscosity, "square meter per second", "m²/s", 1.0, 0.0);
implement_unit!(SQUARE_CENTIMETER_PER_SECOND, KinematicViscosity, "square centimeter per second", "cm²/s", 1e-4, 0.0);
implement_unit!(SQUARE_MILLIMETER_PER_SECOND, KinematicViscosity, "square millimeter per second", "mm²/s", 1e-6, 0.0);
implement_unit!(STOKES, KinematicViscosity, "stokes", "St", 1e-4, 0.0);
implement_unit!(CENTISTOKES, KinematicViscosity, "centistokes", "cSt", 1e-6, 0.0);
implement_unit!(SQUARE_FOOT_PER_SECOND, KinematicViscosity, "square foot per second", "ft²/s", 0.092_903_04, 0.0);
implement_unit!(SQUARE_INCH_PER_SECOND, KinematicViscosity, "square inch per second", "in²/s", 6.451_6e-4, 0.0);

// [2, 0, 0, 0, 0, -1, 0, 0]
implement_unit!(SQUARE_METER_PER_MOLE, MolarAttenuationCoefficient, "square meter per mole", "m²/mol", 1.0, 0.0);
implement_unit!(LITER_PER_MOLE_CENTIMETER, MolarAttenuationCoefficient, "liter per mole centimeter", "L/(mol·cm)", 0.1, 0.0);

// [2, 0, 0, 0, 0, 0, 0, 0]
implement_unit!(SQUARE_METER, Area, "square meter", "m²", 1.0, 0.0);
implement_unit!(SQUARE_NANOMETER, Area, "square nanometer", "nm²", 1e-18, 0.0);
implement_unit!(SQUARE_MICROMETER, Area, "square micrometer", "µm²", 1e-12, 0.0);
implement_unit!(SQUARE_MILLIMETER, Area, "square millimeter", "mm²", 1e-6, 0.0);
implement_unit!(SQUARE_CENTIMETER, Area, "square centimeter", "cm²", 1e-4, 0.0);
implement_unit!(SQUARE_DECIMETER, Area, "square decimeter", "dm²", 1e-2, 0.0);
implement_unit!(ARE, Area, "are", "a", 1e2, 0.0);
implement_unit!(DECARE, Area, "decare", "daa", 1e3, 0.0);
implement_unit!(HECTARE, Area, "hectare", "ha", 1e4, 0.0);
implement_unit!(SQUARE_KILOMETER, Area, "square kilometer", "km²", 1e6, 0.0);
implement_unit!(BARN, Area, "barn", "b", 1e-28, 0.0);
implement_unit!(MILLIBARN, Area, "millibarn", "mb", 1e-31, 0.0);
implement_unit!(MICROBARN, Area, "microbarn", "µb", 1e-34, 0.0);
implement_unit!(CIRCULAR_MIL, Area, "circular mil", "cmil", PI * 2.54e-5 * 2.54e-5 / 4.0, 0.0);
implement_unit!(SQUARE_INCH, Area, "square inch", "in²", 6.451_6e-4, 0.0);
implement_unit!(SQUARE_FOOT, Area, "square foot", "ft²", 0.092_903_04, 0.0);
implement_unit!(SQUARE_YARD, Area, "square yard", "yd²", 0.836_127_36, 0.0);
implement_unit!(ACRE, Area, "acre", "ac", 4_046.856_422_4, 0.0);
implement_unit!(SQUARE_MILE, Area, "square mile", "mi²", 2_589_988.110_336, 0.0);
implement_unit!(LITER_PER_100_KILOMETERS, FuelConsumption, "liter per 100 kilometers", "L/100km", 1e-8, 0.0);
implement_unit!(US_GALLON_PER_100_MILES, FuelConsumption, "US gallon per 100 miles", "gal/100mi", 0.003_785_411_784 / 160_934.4, 0.0);

// [2, 0, 0, 1, 0, 0, 0, 0]
implement_unit!(AMPERE_SQUARE_METER, MagneticDipoleMoment, "ampere square meter", "A·m²", 1.0, 0.0);
implement_unit!(JOULE_PER_TESLA, MagneticDipoleMoment, "joule per tesla", "J/T", 1.0, 0.0);
implement_unit!(ERG_PER_GAUSS, MagneticDipoleMoment, "erg per gauss", "erg/G", 1e-3, 0.0);
implement_unit!(BOHR_MAGNETON, MagneticDipoleMoment, "Bohr magneton", "µ_B", 9.274_010_078_3e-24, 0.0);
implement_unit!(NUCLEAR_MAGNETON, MagneticDipoleMoment, "nuclear magneton", "µ_N", 5.050_783_746_1e-27, 0.0);

// [2, 0, 1, 1, 0, 0, 0, 0]
implement_unit!(COULOMB_SQUARE_METER, ElectricQuadrupoleMoment, "coulomb square meter", "C·m²", 1.0, 0.0);
implement_unit!(BUCKINGHAM, ElectricQuadrupoleMoment, "buckingham", "B", 1e-31 / 299_792_458.0, 0.0);
implement_unit!(ELEMENTARY_CHARGE_BARN, ElectricQuadrupoleMoment, "elementary charge barn", "e·b", 1.602_176_634e-47, 0.0);

// [2, 1, -4, -2, 0, 0, 0, 0]
implement_unit!(RECIPROCAL_FARAD, ElectricalElastance, "reciprocal farad", "F⁻¹", 1.0, 0.0);
implement_unit!(DARAF, ElectricalElastance, "daraf", "daraf", 1.0, 0.0);

// [2, 1, -3, -2, 0, 0, 0, 0]
implement_unit!(OHM, ElectricalResistance, "ohm", "Ω", 1.0, 0.0);
implement_unit!(MICROOHM, ElectricalResistance, "microohm", "µΩ", 1e-6, 0.0);
implement_unit!(MILLIOHM, ElectricalResistance, "milliohm", "mΩ", 1e-3, 0.0);
implement_unit!(KILOOHM, ElectricalResistance, "kiloohm", "kΩ", 1e3, 0.0);
implement_unit!(MEGAOHM, ElectricalResistance, "megaohm", "MΩ", 1e6, 0.0);
implement_unit!(GIGAOHM, ElectricalResistance, "gigaohm", "GΩ", 1e9, 0.0);
implement_unit!(ABOHM, ElectricalResistance, "abohm", "abΩ", 1e-9, 0.0);
implement_unit!(STATOHM, ElectricalResistance, "statohm", "statΩ", 8.987_551_787_368_176e11, 0.0);

// [2, 1, -3, -1, -1, 0, 0, 0]
implement_unit!(VOLT_PER_KELVIN, SeebeckCoefficient, "volt per kelvin", "V/K", 1.0, 0.0);
implement_unit!(MILLIVOLT_PER_KELVIN, SeebeckCoefficient, "millivolt per kelvin", "mV/K", 1e-3, 0.0);
implement_unit!(MICROVOLT_PER_KELVIN, SeebeckCoefficient, "microvolt per kelvin", "µV/K", 1e-6, 0.0);

// [2, 1, -3, -1, 0, 0, 0, 0]
implement_unit!(VOLT, ElectricPotential, "volt", "V", 1.0, 0.0);
implement_unit!(NANOVOLT, ElectricPotential, "nanovolt", "nV", 1e-9, 0.0);
implement_unit!(MICROVOLT, ElectricPotential, "microvolt", "µV", 1e-6, 0.0);
implement_unit!(MILLIVOLT, ElectricPotential, "millivolt", "mV", 1e-3, 0.0);
implement_unit!(KILOVOLT, ElectricPotential, "kilovolt", "kV", 1e3, 0.0);
implement_unit!(MEGAVOLT, ElectricPotential, "megavolt", "MV", 1e6, 0.0);
implement_unit!(GIGAVOLT, ElectricPotential, "gigavolt", "GV", 1e9, 0.0);
implement_unit!(ABVOLT, ElectricPotential, "abvolt", "abV", 1e-8, 0.0);
implement_unit!(STATVOLT, ElectricPotential, "statvolt", "statV", 299.792_458, 0.0);

// [2, 1, -3, 0, -1, 0, 0, 0]
implement_unit!(WATT_PER_KELVIN, ThermalConductance, "watt per kelvin", "W/K", 1.0, 0.0);
implement_unit!(MILLIWATT_PER_KELVIN, ThermalConductance, "milliwatt per kelvin", "mW/K", 1e-3, 0.0);
implement_unit!(KILOWATT_PER_KELVIN, ThermalConductance, "kilowatt per kelvin", "kW/K", 1e3, 0.0);
implement_unit!(BTU_PER_HOUR_FAHRENHEIT, ThermalConductance, "BTU per hour degree Fahrenheit", "BTU/(h·°F)", 1_055.055_852_62 / 2_000.0, 0.0);

// [2, 1, -3, 0, 0, 0, 0, -2]
implement_unit!(WATT_PER_STERADIAN, RadiantIntensity, "watt per steradian", "W/sr", 1.0, 0.0);
implement_unit!(MILLIWATT_PER_STERADIAN, RadiantIntensity, "milliwatt per steradian", "mW/sr", 1e-3, 0.0);
implement_unit!(KILOWATT_PER_STERADIAN, RadiantIntensity, "kilowatt per steradian", "kW/sr", 1e3, 0.0);

// [2, 1, -3, 0, 0, 0, 0, 0]
implement_unit!(WATT, Power, "watt", "W", 1.0, 0.0);
implement_unit!(NANOWATT, Power, "nanowatt", "nW", 1e-9, 0.0);
implement_unit!(MICROWATT, Power, "microwatt", "µW", 1e-6, 0.0);
implement_unit!(MILLIWATT, Power, "milliwatt", "mW", 1e-3, 0.0);
implement_unit!(KILOWATT, Power, "kilowatt", "kW", 1e3, 0.0);
implement_unit!(MEGAWATT, Power, "megawatt", "MW", 1e6, 0.0);
implement_unit!(GIGAWATT, Power, "gigawatt", "GW", 1e9, 0.0);
implement_unit!(TERAWATT, Power, "terawatt", "TW", 1e12, 0.0);
implement_unit!(PETAWATT, Power, "petawatt", "PW", 1e15, 0.0);
implement_unit!(VOLT_AMPERE, Power, "volt-ampere", "VA", 1.0, 0.0);
implement_unit!(VAR, Power, "volt-ampere reactive", "var", 1.0, 0.0);
implement_unit!(ERG_PER_SECOND, Power, "erg per second", "erg/s", 1e-7, 0.0);
implement_unit!(METRIC_HORSEPOWER, Power, "metric horsepower", "PS", 735.498_75, 0.0);
implement_unit!(MECHANICAL_HORSEPOWER, Power, "mechanical horsepower", "hp", 745.699_871_582_270_2, 0.0);
implement_unit!(ELECTRICAL_HORSEPOWER, Power, "electrical horsepower", "hp(E)", 746.0, 0.0);
implement_unit!(BOILER_HORSEPOWER, Power, "boiler horsepower", "hp(S)", 9_809.5, 0.0);
implement_unit!(FOOT_POUND_PER_SECOND, Power, "foot-pound per second", "ft·lbf/s", 1.355_817_948_331_400_4, 0.0);
implement_unit!(FOOT_POUND_PER_MINUTE, Power, "foot-pound per minute", "ft·lbf/min", 1.355_817_948_331_400_4 / 60.0, 0.0);
implement_unit!(BTU_PER_HOUR, Power, "BTU per hour", "BTU/h", 1_055.055_852_62 / 3_600.0, 0.0);
implement_unit!(BTU_PER_SECOND, Power, "BTU per second", "BTU/s", 1_055.055_852_62, 0.0);
implement_unit!(TON_OF_REFRIGERATION, Power, "ton of refrigeration", "TR", 3_516.852_842_066_666_5, 0.0);
implement_unit!(CALORIE_PER_SECOND, Power, "calorie per second", "cal/s", 4.184, 0.0);
implement_unit!(KILOCALORIE_PER_HOUR, Power, "kilocalorie per hour", "kcal/h", 4_184.0 / 3_600.0, 0.0);

// [2, 1, -2, -2, 0, 0, 0, 0]
implement_unit!(HENRY, Inductance, "henry", "H", 1.0, 0.0);
implement_unit!(PICOHENRY, Inductance, "picohenry", "pH", 1e-12, 0.0);
implement_unit!(NANOHENRY, Inductance, "nanohenry", "nH", 1e-9, 0.0);
implement_unit!(MICROHENRY, Inductance, "microhenry", "µH", 1e-6, 0.0);
implement_unit!(MILLIHENRY, Inductance, "millihenry", "mH", 1e-3, 0.0);
implement_unit!(KILOHENRY, Inductance, "kilohenry", "kH", 1e3, 0.0);
implement_unit!(ABHENRY, Inductance, "abhenry", "abH", 1e-9, 0.0);
implement_unit!(STATHENRY, Inductance, "stathenry", "statH", 8.987_551_787_368_176e11, 0.0);

// [2, 1, -2, -1, 0, 0, 0, 0]
implement_unit!(WEBER, MagneticFlux, "weber", "Wb", 1.0, 0.0);
implement_unit!(VOLT_SECOND, MagneticFlux, "volt second", "V·s", 1.0, 0.0);
implement_unit!(MILLIWEBER, MagneticFlux, "milliweber", "mWb", 1e-3, 0.0);
implement_unit!(MICROWEBER, MagneticFlux, "microweber", "µWb", 1e-6, 0.0);
implement_unit!(NANOWEBER, MagneticFlux, "nanoweber", "nWb", 1e-9, 0.0);
implement_unit!(MAXWELL, MagneticFlux, "maxwell", "Mx", 1e-8, 0.0);
implement_unit!(MAGNETIC_FLUX_QUANTUM, MagneticFlux, "magnetic flux quantum", "Φ₀", 2.067_833_848e-15, 0.0);

// [2, 1, -2, 0, -1, -1, 0, 0]
implement_unit!(JOULE_PER_MOLE_KELVIN, MolarHeatCapacity, "joule per mole kelvin", "J/(mol·K)", 1.0, 0.0);
implement_unit!(KILOJOULE_PER_MOLE_KELVIN, MolarHeatCapacity, "kilojoule per mole kelvin", "kJ/(mol·K)", 1e3, 0.0);
implement_unit!(CALORIE_PER_MOLE_KELVIN, MolarHeatCapacity, "calorie per mole kelvin", "cal/(mol·K)", 4.184, 0.0);
implement_unit!(MOLAR_GAS_CONSTANT, MolarHeatCapacity, "molar gas constant", "R", 8.314_462_618_153_24, 0.0);

// [2, 1, -2, 0, -1, 0, 0, 0]
implement_unit!(JOULE_PER_KELVIN, HeatCapacity, "joule per kelvin", "J/K", 1.0, 0.0);
implement_unit!(KILOJOULE_PER_KELVIN, HeatCapacity, "kilojoule per kelvin", "kJ/K", 1e3, 0.0);
implement_unit!(MEGAJOULE_PER_KELVIN, HeatCapacity, "megajoule per kelvin", "MJ/K", 1e6, 0.0);
implement_unit!(CALORIE_PER_KELVIN, HeatCapacity, "calorie per kelvin", "cal/K", 4.184, 0.0);
implement_unit!(KILOCALORIE_PER_KELVIN, HeatCapacity, "kilocalorie per kelvin", "kcal/K", 4_184.0, 0.0);
implement_unit!(CLAUSIUS, Entropy, "clausius", "Cl", 4_184.0, 0.0);
implement_unit!(BTU_PER_FAHRENHEIT, HeatCapacity, "BTU per degree Fahrenheit", "BTU/°F", 1_055.055_852_62 * 1.8, 0.0);
implement_unit!(BOLTZMANN_CONSTANT, Entropy, "Boltzmann constant", "k_B", 1.380_649e-23, 0.0);

// [2, 1, -2, 0, 0, -1, 0, 0]
implement_unit!(JOULE_PER_MOLE, MolarEnergy, "joule per mole", "J/mol", 1.0, 0.0);
implement_unit!(KILOJOULE_PER_MOLE, MolarEnergy, "kilojoule per mole", "kJ/mol", 1e3, 0.0);
implement_unit!(MEGAJOULE_PER_MOLE, MolarEnergy, "megajoule per mole", "MJ/mol", 1e6, 0.0);
implement_unit!(CALORIE_PER_MOLE, MolarEnergy, "calorie per mole", "cal/mol", 4.184, 0.0);
implement_unit!(KILOCALORIE_PER_MOLE, MolarEnergy, "kilocalorie per mole", "kcal/mol", 4_184.0, 0.0);

// [2, 1, -2, 0, 0, 0, 0, -2]
implement_unit!(NEWTON_METER_PER_RADIAN, TorsionalStiffness, "newton meter per radian", "N·m/rad", 1.0, 0.0);
implement_unit!(NEWTON_METER_PER_DEGREE, TorsionalStiffness, "newton meter per degree", "N·m/°", 180.0 / PI, 0.0);
implement_unit!(FOOT_POUND_PER_RADIAN, TorsionalStiffness, "foot-pound per radian", "ft·lbf/rad", 1.355_817_948_331_400_4, 0.0);
implement_unit!(INCH_POUND_PER_DEGREE, TorsionalStiffness, "inch-pound per degree", "in·lbf/°", 0.112_984_829_027_616_7 * 180.0 / PI, 0.0);

// [2, 1, -2, 0, 0, 0, 0, -1]
implement_unit!(NEWTON_METER, Torque, "newton meter", "N·m", 1.0, 0.0);
implement_unit!(MILLINEWTON_METER, Torque, "millinewton meter", "mN·m", 1e-3, 0.0);
implement_unit!(KILONEWTON_METER, Torque, "kilonewton meter", "kN·m", 1e3, 0.0);
implement_unit!(NEWTON_CENTIMETER, Torque, "newton centimeter", "N·cm", 1e-2, 0.0);
implement_unit!(DYNE_CENTIMETER, Torque, "dyne centimeter", "dyn·cm", 1e-7, 0.0);
implement_unit!(KILOGRAM_FORCE_METER, Torque, "kilogram-force meter", "kgf·m", 9.806_65, 0.0);
implement_unit!(POUND_FORCE_FOOT, Torque, "pound-force foot", "lbf·ft", 1.355_817_948_331_400_4, 0.0);
implement_unit!(POUND_FORCE_INCH, Torque, "pound-force inch", "lbf·in", 0.112_984_829_027_616_7, 0.0);
implement_unit!(OUNCE_FORCE_INCH, Torque, "ounce-force inch", "ozf·in", 0.112_984_829_027_616_7 / 16.0, 0.0);

// [2, 1, -2, 0, 0, 0, 0, 0]
implement_unit!(JOULE, Energy, "joule", "J", 1.0, 0.0);
implement_unit!(NANOJOULE, Energy, "nanojoule", "nJ", 1e-9, 0.0);
implement_unit!(MICROJOULE, Energy, "microjoule", "µJ", 1e-6, 0.0);
implement_unit!(MILLIJOULE, Energy, "millijoule", "mJ", 1e-3, 0.0);
implement_unit!(KILOJOULE, Energy, "kilojoule", "kJ", 1e3, 0.0);
implement_unit!(MEGAJOULE, Energy, "megajoule", "MJ", 1e6, 0.0);
implement_unit!(GIGAJOULE, Energy, "gigajoule", "GJ", 1e9, 0.0);
implement_unit!(TERAJOULE, Energy, "terajoule", "TJ", 1e12, 0.0);
implement_unit!(PETAJOULE, Energy, "petajoule", "PJ", 1e15, 0.0);
implement_unit!(ERG, Energy, "erg", "erg", 1e-7, 0.0);
implement_unit!(WATT_SECOND, Energy, "watt-second", "W·s", 1.0, 0.0);
implement_unit!(WATT_HOUR, Energy, "watt-hour", "Wh", 3_600.0, 0.0);
implement_unit!(KILOWATT_HOUR, Energy, "kilowatt-hour", "kWh", 3.6e6, 0.0);
implement_unit!(MEGAWATT_HOUR, Energy, "megawatt-hour", "MWh", 3.6e9, 0.0);
implement_unit!(GIGAWATT_HOUR, Energy, "gigawatt-hour", "GWh", 3.6e12, 0.0);
implement_unit!(ELECTRONVOLT, Energy, "electronvolt", "eV", 1.602_176_634e-19, 0.0);
implement_unit!(MILLIELECTRONVOLT, Energy, "millielectronvolt", "meV", 1.602_176_634e-22, 0.0);
implement_unit!(KILOELECTRONVOLT, Energy, "kiloelectronvolt", "keV", 1.602_176_634e-16, 0.0);
implement_unit!(MEGAELECTRONVOLT, Energy, "megaelectronvolt", "MeV", 1.602_176_634e-13, 0.0);
implement_unit!(GIGAELECTRONVOLT, Energy, "gigaelectronvolt", "GeV", 1.602_176_634e-10, 0.0);
implement_unit!(TERAELECTRONVOLT, Energy, "teraelectronvolt", "TeV", 1.602_176_634e-7, 0.0);
implement_unit!(CALORIE, Energy, "thermochemical calorie", "cal", 4.184, 0.0);
implement_unit!(CALORIE_IT, Energy, "IT calorie", "cal_IT", 4.186_8, 0.0);
implement_unit!(KILOCALORIE, Energy, "kilocalorie", "kcal", 4_184.0, 0.0);
implement_unit!(BTU, Energy, "British thermal unit (IT)", "BTU", 1_055.055_852_62, 0.0);
implement_unit!(THERM_US, Energy, "US therm", "thm", 1.054_804e8, 0.0);
implement_unit!(QUAD, Energy, "quad", "quad", 1.055_055_852_62e18, 0.0);
implement_unit!(FOOT_POUND, Energy, "foot-pound", "ft·lbf", 1.355_817_948_331_400_4, 0.0);
implement_unit!(INCH_POUND, Energy, "inch-pound", "in·lbf", 0.112_984_829_027_616_7, 0.0);
implement_unit!(HARTREE, Energy, "hartree", "E_h", 4.359_744_722_207_1e-18, 0.0);
implement_unit!(RYDBERG, Energy, "rydberg", "Ry", 2.179_872_361_103_5e-18, 0.0);
implement_unit!(TONNE_OF_TNT, Energy, "tonne of TNT", "tTNT", 4.184e9, 0.0);
implement_unit!(KILOTONNE_OF_TNT, Energy, "kilotonne of TNT", "ktTNT", 4.184e12, 0.0);
implement_unit!(MEGATONNE_OF_TNT, Energy, "megatonne of TNT", "MtTNT", 4.184e15, 0.0);
implement_unit!(BARREL_OF_OIL_EQUIVALENT, Energy, "barrel of oil equivalent", "BOE", 6.117_863_2e9, 0.0);

// [2, 1, -1, 0, 0, 0, 0, -1]
implement_unit!(JOULE_SECOND_PER_RADIAN, AngularMomentum, "joule second per radian", "J·s/rad", 1.0, 0.0);
implement_unit!(ERG_SECOND_PER_RADIAN, AngularMomentum, "erg second per radian", "erg·s/rad", 1e-7, 0.0);
implement_unit!(REDUCED_PLANCK_CONSTANT, AngularMomentum, "reduced Planck constant", "ħ", 6.626_070_15e-34 / TAU, 0.0);
implement_unit!(FOOT_POUND_SECOND_PER_RADIAN, AngularMomentum, "foot-pound second per radian", "ft·lbf·s/rad", 1.355_817_948_331_400_4, 0.0);

// [2, 1, -1, 0, 0, 0, 0, 0]
implement_unit!(JOULE_SECOND, Action, "joule second", "J·s", 1.0, 0.0);
implement_unit!(ERG_SECOND, Action, "erg second", "erg·s", 1e-7, 0.0);
implement_unit!(ELECTRONVOLT_SECOND, Action, "electronvolt second", "eV·s", 1.602_176_634e-19, 0.0);
implement_unit!(PLANCK_CONSTANT, Action, "Planck constant", "h", 6.626_070_15e-34, 0.0);

// [2, 1, 0, 0, 0, 0, 0, -2]
implement_unit!(KILOGRAM_SQUARE_METER, MomentOfInertia, "kilogram square meter", "kg·m²", 1.0, 0.0);
implement_unit!(KILOGRAM_SQUARE_CENTIMETER, MomentOfInertia, "kilogram square centimeter", "kg·cm²", 1e-4, 0.0);
implement_unit!(GRAM_SQUARE_CENTIMETER, MomentOfInertia, "gram square centimeter", "g·cm²", 1e-7, 0.0);
implement_unit!(POUND_SQUARE_FOOT, MomentOfInertia, "pound square foot", "lb·ft²", 0.453_592_37 * 0.092_903_04, 0.0);
implement_unit!(POUND_SQUARE_INCH, MomentOfInertia, "pound square inch", "lb·in²", 0.453_592_37 * 6.451_6e-4, 0.0);
implement_unit!(SLUG_SQUARE_FOOT, MomentOfInertia, "slug square foot", "slug·ft²", 14.593_902_937_206_364 * 0.092_903_04, 0.0);

// [3, -1, -2, 0, 0, 0, 0, 0]
implement_unit!(CUBIC_METER_PER_KILOGRAM_SECOND_SQUARED, GravitationalConstantDimension, "cubic meter per kilogram second squared", "m³/(kg·s²)", 1.0, 0.0);
implement_unit!(GRAVITATIONAL_CONSTANT, GravitationalConstantDimension, "Newtonian constant of gravitation", "G", 6.674_30e-11, 0.0);

// [3, -1, 0, 0, 0, 0, 0, 0]
implement_unit!(CUBIC_METER_PER_KILOGRAM, SpecificVolume, "cubic meter per kilogram", "m³/kg", 1.0, 0.0);
implement_unit!(LITER_PER_KILOGRAM, SpecificVolume, "liter per kilogram", "L/kg", 1e-3, 0.0);
implement_unit!(CUBIC_CENTIMETER_PER_GRAM, SpecificVolume, "cubic centimeter per gram", "cm³/g", 1e-3, 0.0);
implement_unit!(CUBIC_FOOT_PER_POUND, SpecificVolume, "cubic foot per pound", "ft³/lb", 0.028_316_846_592 / 0.453_592_37, 0.0);
implement_unit!(CUBIC_INCH_PER_POUND, SpecificVolume, "cubic inch per pound", "in³/lb", 1.638_706_4e-5 / 0.453_592_37, 0.0);

// [3, 0, -2, 0, 0, 0, 0, 0]
implement_unit!(CUBIC_METER_PER_SECOND_SQUARED, StandardGravitationalParameter, "cubic meter per second squared", "m³/s²", 1.0, 0.0);
implement_unit!(CUBIC_KILOMETER_PER_SECOND_SQUARED, StandardGravitationalParameter, "cubic kilometer per second squared", "km³/s²", 1e9, 0.0);

// [3, 0, -1, -1, 0, 0, 0, 0]
implement_unit!(CUBIC_METER_PER_COULOMB, HallCoefficient, "cubic meter per coulomb", "m³/C", 1.0, 0.0);
implement_unit!(CUBIC_CENTIMETER_PER_COULOMB, HallCoefficient, "cubic centimeter per coulomb", "cm³/C", 1e-6, 0.0);

// [3, 0, -1, 0, 0, 0, 0, 0]
implement_unit!(CUBIC_METER_PER_SECOND, VolumetricFlowRate, "cubic meter per second", "m³/s", 1.0, 0.0);
implement_unit!(CUBIC_METER_PER_MINUTE, VolumetricFlowRate, "cubic meter per minute", "m³/min", 1.0 / 60.0, 0.0);
implement_unit!(CUBIC_METER_PER_HOUR, VolumetricFlowRate, "cubic meter per hour", "m³/h", 1.0 / 3_600.0, 0.0);
implement_unit!(LITER_PER_SECOND, VolumetricFlowRate, "liter per second", "L/s", 1e-3, 0.0);
implement_unit!(LITER_PER_MINUTE, VolumetricFlowRate, "liter per minute", "L/min", 1e-3 / 60.0, 0.0);
implement_unit!(LITER_PER_HOUR, VolumetricFlowRate, "liter per hour", "L/h", 1e-3 / 3_600.0, 0.0);
implement_unit!(MILLILITER_PER_SECOND, VolumetricFlowRate, "milliliter per second", "mL/s", 1e-6, 0.0);
implement_unit!(MILLILITER_PER_MINUTE, VolumetricFlowRate, "milliliter per minute", "mL/min", 1e-6 / 60.0, 0.0);
implement_unit!(CUBIC_CENTIMETER_PER_SECOND, VolumetricFlowRate, "cubic centimeter per second", "cm³/s", 1e-6, 0.0);
implement_unit!(CUBIC_FOOT_PER_SECOND, VolumetricFlowRate, "cubic foot per second", "ft³/s", 0.028_316_846_592, 0.0);
implement_unit!(CUBIC_FOOT_PER_MINUTE, VolumetricFlowRate, "cubic foot per minute", "cfm", 0.028_316_846_592 / 60.0, 0.0);
implement_unit!(US_GALLON_PER_SECOND, VolumetricFlowRate, "US gallon per second", "gal/s", 0.003_785_411_784, 0.0);
implement_unit!(US_GALLON_PER_MINUTE, VolumetricFlowRate, "US gallon per minute", "gpm", 0.003_785_411_784 / 60.0, 0.0);
implement_unit!(US_GALLON_PER_HOUR, VolumetricFlowRate, "US gallon per hour", "gph", 0.003_785_411_784 / 3_600.0, 0.0);
implement_unit!(IMPERIAL_GALLON_PER_MINUTE, VolumetricFlowRate, "imperial gallon per minute", "imp gpm", 0.004_546_09 / 60.0, 0.0);
implement_unit!(OIL_BARREL_PER_DAY, VolumetricFlowRate, "oil barrel per day", "bbl/d", 0.158_987_294_928 / 86_400.0, 0.0);
implement_unit!(SVERDRUP, VolumetricFlowRate, "sverdrup", "Sv", 1e6, 0.0);

// [3, 0, 0, 0, 0, -1, 0, 0]
implement_unit!(CUBIC_METER_PER_MOLE, MolarVolume, "cubic meter per mole", "m³/mol", 1.0, 0.0);
implement_unit!(LITER_PER_MOLE, MolarVolume, "liter per mole", "L/mol", 1e-3, 0.0);
implement_unit!(CUBIC_CENTIMETER_PER_MOLE, MolarVolume, "cubic centimeter per mole", "cm³/mol", 1e-6, 0.0);

// [3, 0, 0, 0, 0, 0, 0, 0]
implement_unit!(CUBIC_METER, Volume, "cubic meter", "m³", 1.0, 0.0);
implement_unit!(CUBIC_MICROMETER, Volume, "cubic micrometer", "µm³", 1e-18, 0.0);
implement_unit!(CUBIC_MILLIMETER, Volume, "cubic millimeter", "mm³", 1e-9, 0.0);
implement_unit!(CUBIC_CENTIMETER, Volume, "cubic centimeter", "cm³", 1e-6, 0.0);
implement_unit!(CUBIC_DECIMETER, Volume, "cubic decimeter", "dm³", 1e-3, 0.0);
implement_unit!(CUBIC_KILOMETER, Volume, "cubic kilometer", "km³", 1e9, 0.0);
implement_unit!(NANOLITER, Volume, "nanoliter", "nL", 1e-12, 0.0);
implement_unit!(MICROLITER, Volume, "microliter", "µL", 1e-9, 0.0);
implement_unit!(MILLILITER, Volume, "milliliter", "mL", 1e-6, 0.0);
implement_unit!(CENTILITER, Volume, "centiliter", "cL", 1e-5, 0.0);
implement_unit!(DECILITER, Volume, "deciliter", "dL", 1e-4, 0.0);
implement_unit!(LITER, Volume, "liter", "L", 1e-3, 0.0);
implement_unit!(HECTOLITER, Volume, "hectoliter", "hL", 1e-1, 0.0);
implement_unit!(KILOLITER, Volume, "kiloliter", "kL", 1.0, 0.0);
implement_unit!(MEGALITER, Volume, "megaliter", "ML", 1e3, 0.0);
implement_unit!(CUBIC_INCH, Volume, "cubic inch", "in³", 1.638_706_4e-5, 0.0);
implement_unit!(CUBIC_FOOT, Volume, "cubic foot", "ft³", 0.028_316_846_592, 0.0);
implement_unit!(CUBIC_YARD, Volume, "cubic yard", "yd³", 0.764_554_857_984, 0.0);
implement_unit!(CUBIC_MILE, Volume, "cubic mile", "mi³", 4_168_181_825.440_579_6, 0.0);
implement_unit!(ACRE_FOOT, Volume, "acre-foot", "ac·ft", 1_233.481_837_547_52, 0.0);
implement_unit!(US_TEASPOON, Volume, "US teaspoon", "tsp", 0.003_785_411_784 / 768.0, 0.0);
implement_unit!(US_TABLESPOON, Volume, "US tablespoon", "tbsp", 0.003_785_411_784 / 256.0, 0.0);
implement_unit!(US_FLUID_OUNCE, Volume, "US fluid ounce", "fl oz (US)", 0.003_785_411_784 / 128.0, 0.0);
implement_unit!(US_CUP, Volume, "US cup", "cup (US)", 0.003_785_411_784 / 16.0, 0.0);
implement_unit!(US_PINT, Volume, "US liquid pint", "pt (US)", 0.003_785_411_784 / 8.0, 0.0);
implement_unit!(US_QUART, Volume, "US liquid quart", "qt (US)", 0.003_785_411_784 / 4.0, 0.0);
implement_unit!(US_GALLON, Volume, "US liquid gallon", "gal (US)", 0.003_785_411_784, 0.0);
implement_unit!(US_BUSHEL, Volume, "US bushel", "bu (US)", 0.035_239_070_166_88, 0.0);
implement_unit!(IMPERIAL_FLUID_OUNCE, Volume, "imperial fluid ounce", "fl oz (UK)", 0.004_546_09 / 160.0, 0.0);
implement_unit!(IMPERIAL_PINT, Volume, "imperial pint", "pt (UK)", 0.004_546_09 / 8.0, 0.0);
implement_unit!(IMPERIAL_QUART, Volume, "imperial quart", "qt (UK)", 0.004_546_09 / 4.0, 0.0);
implement_unit!(IMPERIAL_GALLON, Volume, "imperial gallon", "gal (UK)", 0.004_546_09, 0.0);
implement_unit!(OIL_BARREL, Volume, "oil barrel", "bbl", 0.158_987_294_928, 0.0);
implement_unit!(BOARD_FOOT, Volume, "board foot", "FBM", 0.002_359_737_216, 0.0);
implement_unit!(CORD, Volume, "cord", "cord", 3.624_556_363_776, 0.0);

// [3, 1, -3, -2, 0, 0, 0, 0]
implement_unit!(OHM_METER, ElectricalResistivity, "ohm meter", "Ω·m", 1.0, 0.0);
implement_unit!(OHM_CENTIMETER, ElectricalResistivity, "ohm centimeter", "Ω·cm", 1e-2, 0.0);
implement_unit!(OHM_MILLIMETER, ElectricalResistivity, "ohm millimeter", "Ω·mm", 1e-3, 0.0);
implement_unit!(MICROOHM_CENTIMETER, ElectricalResistivity, "microohm centimeter", "µΩ·cm", 1e-8, 0.0);
implement_unit!(NANOOHM_METER, ElectricalResistivity, "nanoohm meter", "nΩ·m", 1e-9, 0.0);
implement_unit!(OHM_SQUARE_MILLIMETER_PER_METER, ElectricalResistivity, "ohm square millimeter per meter", "Ω·mm²/m", 1e-6, 0.0);

// [3, 1, -3, -1, 0, 0, 0, 0]
implement_unit!(VOLT_METER, ElectricFlux, "volt meter", "V·m", 1.0, 0.0);
implement_unit!(NEWTON_SQUARE_METER_PER_COULOMB, ElectricFlux, "newton square meter per coulomb", "N·m²/C", 1.0, 0.0);

// [3, 1, -2, -1, 0, 0, 0, 0]
implement_unit!(WEBER_METER, MagneticPoleMoment, "weber meter", "Wb·m", 1.0, 0.0);

// [3, 1, -2, 0, 0, 0, 0, 0]
implement_unit!(NEWTON_SQUARE_METER, FlexuralRigidity, "newton square meter", "N·m²", 1.0, 0.0);
implement_unit!(KILONEWTON_SQUARE_METER, FlexuralRigidity, "kilonewton square meter", "kN·m²", 1e3, 0.0);
implement_unit!(POUND_FORCE_SQUARE_INCH, FlexuralRigidity, "pound-force square inch", "lbf·in²", 4.448_221_615_260_5 * 6.451_6e-4, 0.0);

// [4, 0, 0, 0, 0, 0, 0, 0]
implement_unit!(METER_TO_THE_FOURTH, SecondMomentOfArea, "meter to the fourth", "m⁴", 1.0, 0.0);
implement_unit!(CENTIMETER_TO_THE_FOURTH, SecondMomentOfArea, "centimeter to the fourth", "cm⁴", 1e-8, 0.0);
implement_unit!(MILLIMETER_TO_THE_FOURTH, SecondMomentOfArea, "millimeter to the fourth", "mm⁴", 1e-12, 0.0);
implement_unit!(INCH_TO_THE_FOURTH, SecondMomentOfArea, "inch to the fourth", "in⁴", 4.162_314_256e-7, 0.0);
implement_unit!(FOOT_TO_THE_FOURTH, SecondMomentOfArea, "foot to the fourth", "ft⁴", 0.008_630_974_841_241_6, 0.0);

// [6, 0, 0, 0, 0, 0, 0, 0]
implement_unit!(METER_TO_THE_SIXTH, WarpingConstant, "meter to the sixth", "m⁶", 1.0, 0.0);
implement_unit!(MILLIMETER_TO_THE_SIXTH, WarpingConstant, "millimeter to the sixth", "mm⁶", 1e-18, 0.0);
implement_unit!(INCH_TO_THE_SIXTH, WarpingConstant, "inch to the sixth", "in⁶", 2.685_358_665_400_96e-10, 0.0);

// █▀▀ █▀█ █▀█ █▀ █▀  █▀▄▀█ █░█ █░░  █▀▄ █ █░█ 
// █▄▄ █▀▄ █▄█ ▄█ ▄█  █░▀░█ █▄█ █▄▄  █▄▀ █ ▀▄▀

// [-3, -1, 3, 2, 0, 0, 0, 0] ElectricalConductivity
implement_mul_div!(Permittivity, Permittivity::FARAD_PER_METER, Frequency, Frequency::HERTZ, ElectricalConductivity, ElectricalConductivity::SIEMENS_PER_METER);
implement_mul_div!(MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER, MolarConductivity, MolarConductivity::SIEMENS_SQUARE_METER_PER_MOLE, ElectricalConductivity, ElectricalConductivity::SIEMENS_PER_METER);
implement_mul_div!(ElectricChargeDensity, ElectricChargeDensity::COULOMB_PER_CUBIC_METER, ElectricMobility, ElectricMobility::SQUARE_METER_PER_VOLT_SECOND, ElectricalConductivity, ElectricalConductivity::SIEMENS_PER_METER);

// [-3, 0, -1, 0, 0, 0, 0, 0] VolumetricReactionRate
implement_mul_div!(NumberDensity, NumberDensity::PER_CUBIC_METER, Frequency, Frequency::HERTZ, VolumetricReactionRate, VolumetricReactionRate::PER_CUBIC_METER_SECOND);

// [-3, 0, -1, 0, 0, 1, 0, 0] CatalyticActivityConcentration
implement_mul_div!(NumberDensity, NumberDensity::PER_CUBIC_METER, CatalyticActivity, CatalyticActivity::KATAL, CatalyticActivityConcentration, CatalyticActivityConcentration::KATAL_PER_CUBIC_METER);
implement_mul_div!(MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER, Frequency, Frequency::HERTZ, CatalyticActivityConcentration, CatalyticActivityConcentration::KATAL_PER_CUBIC_METER);

// [-3, 0, 0, 0, 0, 0, 0, 0] NumberDensity
implement_mul_div!(VolumetricReactionRate, VolumetricReactionRate::PER_CUBIC_METER_SECOND, Time, Time::SECOND, NumberDensity, NumberDensity::PER_CUBIC_METER);
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, Wavenumber, Wavenumber::RECIPROCAL_METER, NumberDensity, NumberDensity::PER_CUBIC_METER);

// [-3, 0, 0, 0, 0, 1, 0, 0] MolarConcentration
implement_mul_div!(ConcentrationGradient, ConcentrationGradient::MOLE_PER_METER_TO_THE_FOURTH, Length, Length::METER, MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER);
implement_mul_div!(CatalyticActivityConcentration, CatalyticActivityConcentration::KATAL_PER_CUBIC_METER, Time, Time::SECOND, MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER);
implement_mul_div!(NumberDensity, NumberDensity::PER_CUBIC_METER, AmountOfSubstance, AmountOfSubstance::MOLE, MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER);
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, Molality, Molality::MOLE_PER_KILOGRAM, MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER);

// [-3, 0, 1, 1, 0, 0, 0, 0] ElectricChargeDensity
implement_mul_div!(NumberDensity, NumberDensity::PER_CUBIC_METER, ElectricCharge, ElectricCharge::COULOMB, ElectricChargeDensity, ElectricChargeDensity::COULOMB_PER_CUBIC_METER);
implement_mul_div!(MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER, MolarElectricCharge, MolarElectricCharge::COULOMB_PER_MOLE, ElectricChargeDensity, ElectricChargeDensity::COULOMB_PER_CUBIC_METER);
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, RadiationExposure, RadiationExposure::COULOMB_PER_KILOGRAM, ElectricChargeDensity, ElectricChargeDensity::COULOMB_PER_CUBIC_METER);

// [-3, 1, 0, 0, 0, 0, 0, 0] MassDensity
implement_mul_div!(NumberDensity, NumberDensity::PER_CUBIC_METER, Mass, Mass::KILOGRAM, MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER);
implement_mul_div!(MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER, MolarMass, MolarMass::KILOGRAM_PER_MOLE, MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER);

// [-2, -1, 3, 2, 0, 0, 0, 0] ElectricalConductance
implement_mul_div!(ElectricalConductivity, ElectricalConductivity::SIEMENS_PER_METER, Length, Length::METER, ElectricalConductance, ElectricalConductance::SIEMENS);
implement_mul_div!(Capacitance, Capacitance::FARAD, Frequency, Frequency::HERTZ, ElectricalConductance, ElectricalConductance::SIEMENS);

// [-2, -1, 4, 2, 0, 0, 0, 0] Capacitance
implement_mul_div!(Permittivity, Permittivity::FARAD_PER_METER, Length, Length::METER, Capacitance, Capacitance::FARAD);
implement_mul_div!(ElectricalConductance, ElectricalConductance::SIEMENS, Time, Time::SECOND, Capacitance, Capacitance::FARAD);

// [-2, 0, -1, 0, 0, 0, 0, 0] ParticleFlux
implement_mul_div!(VolumetricReactionRate, VolumetricReactionRate::PER_CUBIC_METER_SECOND, Length, Length::METER, ParticleFlux, ParticleFlux::PER_SQUARE_METER_SECOND);
implement_mul_div!(NumberDensity, NumberDensity::PER_CUBIC_METER, Velocity, Velocity::METER_PER_SECOND, ParticleFlux, ParticleFlux::PER_SQUARE_METER_SECOND);
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, Frequency, Frequency::HERTZ, ParticleFlux, ParticleFlux::PER_SQUARE_METER_SECOND);

// [-2, 0, -1, 0, 0, 1, 0, 0] MolarFlux
implement_mul_div!(ConcentrationGradient, ConcentrationGradient::MOLE_PER_METER_TO_THE_FOURTH, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND, MolarFlux, MolarFlux::MOLE_PER_SQUARE_METER_SECOND);
implement_mul_div!(CatalyticActivityConcentration, CatalyticActivityConcentration::KATAL_PER_CUBIC_METER, Length, Length::METER, MolarFlux, MolarFlux::MOLE_PER_SQUARE_METER_SECOND);
implement_mul_div!(MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER, Velocity, Velocity::METER_PER_SECOND, MolarFlux, MolarFlux::MOLE_PER_SQUARE_METER_SECOND);
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, CatalyticActivity, CatalyticActivity::KATAL, MolarFlux, MolarFlux::MOLE_PER_SQUARE_METER_SECOND);

// [-2, 0, 0, 0, 0, 0, 0, 0] ReciprocalArea
implement_mul_div!(NumberDensity, NumberDensity::PER_CUBIC_METER, Length, Length::METER, ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER);

// [-2, 0, 0, 0, 0, 0, 1, 0] Luminance
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, LuminousIntensity, LuminousIntensity::CANDELA, Luminance, Luminance::CANDELA_PER_SQUARE_METER);

// [-2, 0, 0, 0, 0, 0, 1, 2] Illuminance
implement_mul_div!(LuminousEfficacy, LuminousEfficacy::LUMEN_PER_WATT, Irradiance, Irradiance::WATT_PER_SQUARE_METER, Illuminance, Illuminance::LUX);
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, LuminousFlux, LuminousFlux::LUMEN, Illuminance, Illuminance::LUX);
implement_mul_div!(Luminance, Luminance::CANDELA_PER_SQUARE_METER, SolidAngle, SolidAngle::STERADIAN, Illuminance, Illuminance::LUX);

// [-2, 0, 0, 1, 0, 0, 0, 0] ElectricCurrentDensity
implement_mul_div!(ElectricalConductivity, ElectricalConductivity::SIEMENS_PER_METER, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, ElectricCurrentDensity, ElectricCurrentDensity::AMPERE_PER_SQUARE_METER);
implement_mul_div!(ElectricChargeDensity, ElectricChargeDensity::COULOMB_PER_CUBIC_METER, Velocity, Velocity::METER_PER_SECOND, ElectricCurrentDensity, ElectricCurrentDensity::AMPERE_PER_SQUARE_METER);
implement_mul_div!(SurfaceChargeDensity, SurfaceChargeDensity::COULOMB_PER_SQUARE_METER, Frequency, Frequency::HERTZ, ElectricCurrentDensity, ElectricCurrentDensity::AMPERE_PER_SQUARE_METER);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, MagneticFieldStrength, MagneticFieldStrength::AMPERE_PER_METER, ElectricCurrentDensity, ElectricCurrentDensity::AMPERE_PER_SQUARE_METER);

// [-2, 0, 1, 0, 0, 0, 1, 2] LuminousExposure
implement_mul_div!(Illuminance, Illuminance::LUX, Time, Time::SECOND, LuminousExposure, LuminousExposure::LUX_SECOND);

// [-2, 0, 1, 1, 0, 0, 0, 0] SurfaceChargeDensity / ElectricDisplacementField
implement_mul_div!(Permittivity, Permittivity::FARAD_PER_METER, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, SurfaceChargeDensity, SurfaceChargeDensity::COULOMB_PER_SQUARE_METER);
implement_mul_div!(ElectricChargeDensity, ElectricChargeDensity::COULOMB_PER_CUBIC_METER, Length, Length::METER, SurfaceChargeDensity, SurfaceChargeDensity::COULOMB_PER_SQUARE_METER);
implement_mul_div!(ElectricCurrentDensity, ElectricCurrentDensity::AMPERE_PER_SQUARE_METER, Time, Time::SECOND, SurfaceChargeDensity, SurfaceChargeDensity::COULOMB_PER_SQUARE_METER);

// [-2, 1, -2, 0, 0, 0, 0, 0] SpecificWeight / PressureGradient
implement_mul_div!(ElectricChargeDensity, ElectricChargeDensity::COULOMB_PER_CUBIC_METER, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, SpecificWeight, SpecificWeight::NEWTON_PER_CUBIC_METER);
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, Acceleration, Acceleration::METER_PER_SECOND_SQUARED, SpecificWeight, SpecificWeight::NEWTON_PER_CUBIC_METER);
implement_mul_div!(ElectricCurrentDensity, ElectricCurrentDensity::AMPERE_PER_SQUARE_METER, MagneticFluxDensity, MagneticFluxDensity::TESLA, SpecificWeight, SpecificWeight::NEWTON_PER_CUBIC_METER);

// [-2, 1, -1, 0, 0, 0, 0, 0] MassFlux / SpecificAcousticImpedance
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, Velocity, Velocity::METER_PER_SECOND, MassFlux, MassFlux::KILOGRAM_PER_SQUARE_METER_SECOND);
implement_mul_div!(MolarFlux, MolarFlux::MOLE_PER_SQUARE_METER_SECOND, MolarMass, MolarMass::KILOGRAM_PER_MOLE, MassFlux, MassFlux::KILOGRAM_PER_SQUARE_METER_SECOND);
implement_mul_div!(AreaDensity, AreaDensity::KILOGRAM_PER_SQUARE_METER, Frequency, Frequency::HERTZ, MassFlux, MassFlux::KILOGRAM_PER_SQUARE_METER_SECOND);

// [-2, 1, 0, 0, 0, 0, 0, 0] AreaDensity
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, Length, Length::METER, AreaDensity, AreaDensity::KILOGRAM_PER_SQUARE_METER);
implement_mul_div!(MassFlux, MassFlux::KILOGRAM_PER_SQUARE_METER_SECOND, Time, Time::SECOND, AreaDensity, AreaDensity::KILOGRAM_PER_SQUARE_METER);

// [-1, 0, 0, 0, 0, 0, 0, 0] Wavenumber / OpticalPower
implement_mul_div!(MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER, MolarAttenuationCoefficient, MolarAttenuationCoefficient::SQUARE_METER_PER_MOLE, Wavenumber, Wavenumber::RECIPROCAL_METER);
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, MassAttenuationCoefficient, MassAttenuationCoefficient::SQUARE_METER_PER_KILOGRAM, Wavenumber, Wavenumber::RECIPROCAL_METER);
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, Length, Length::METER, Wavenumber, Wavenumber::RECIPROCAL_METER);
implement_mul_div!(Pace, Pace::SECOND_PER_METER, Frequency, Frequency::HERTZ, Wavenumber, Wavenumber::RECIPROCAL_METER);

// [-1, 0, 0, 0, 0, 0, 0, 1] AngularWavenumber / Curvature
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, Angle, Angle::RADIAN, AngularWavenumber, AngularWavenumber::RADIAN_PER_METER);
implement_mul_div!(Pace, Pace::SECOND_PER_METER, AngularVelocity, AngularVelocity::RADIAN_PER_SECOND, AngularWavenumber, AngularWavenumber::RADIAN_PER_METER);

// [-1, 0, 0, 0, 1, 0, 0, 0] TemperatureGradient
implement_mul_div!(SpecificWeight, SpecificWeight::NEWTON_PER_CUBIC_METER, JouleThomsonCoefficient, JouleThomsonCoefficient::KELVIN_PER_PASCAL, TemperatureGradient, TemperatureGradient::KELVIN_PER_METER);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, Temperature, Temperature::KELVIN, TemperatureGradient, TemperatureGradient::KELVIN_PER_METER);

// [-1, 0, 0, 1, 0, 0, 0, 0] MagneticFieldStrength
implement_mul_div!(ElectricCurrentDensity, ElectricCurrentDensity::AMPERE_PER_SQUARE_METER, Length, Length::METER, MagneticFieldStrength, MagneticFieldStrength::AMPERE_PER_METER);
implement_mul_div!(SurfaceChargeDensity, SurfaceChargeDensity::COULOMB_PER_SQUARE_METER, Velocity, Velocity::METER_PER_SECOND, MagneticFieldStrength, MagneticFieldStrength::AMPERE_PER_METER);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, ElectricCurrent, ElectricCurrent::AMPERE, MagneticFieldStrength, MagneticFieldStrength::AMPERE_PER_METER);

// [-1, 0, 1, 1, 0, 0, 0, 0] LinearChargeDensity
implement_mul_div!(SurfaceChargeDensity, SurfaceChargeDensity::COULOMB_PER_SQUARE_METER, Length, Length::METER, LinearChargeDensity, LinearChargeDensity::COULOMB_PER_METER);
implement_mul_div!(MagneticFieldStrength, MagneticFieldStrength::AMPERE_PER_METER, Time, Time::SECOND, LinearChargeDensity, LinearChargeDensity::COULOMB_PER_METER);

// [-1, 1, -3, 0, 0, 0, 0, 0] VolumetricPowerDensity / PressureRate
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, SpecificPower, SpecificPower::WATT_PER_KILOGRAM, VolumetricPowerDensity, VolumetricPowerDensity::WATT_PER_CUBIC_METER);
implement_mul_div!(ElectricCurrentDensity, ElectricCurrentDensity::AMPERE_PER_SQUARE_METER, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, VolumetricPowerDensity, VolumetricPowerDensity::WATT_PER_CUBIC_METER);
implement_mul_div!(SpecificWeight, SpecificWeight::NEWTON_PER_CUBIC_METER, Velocity, Velocity::METER_PER_SECOND, VolumetricPowerDensity, VolumetricPowerDensity::WATT_PER_CUBIC_METER);
implement_mul_div!(Pressure, Pressure::PASCAL, Frequency, Frequency::HERTZ, VolumetricPowerDensity, VolumetricPowerDensity::WATT_PER_CUBIC_METER);

// [-1, 1, -2, 0, -1, 0, 0, 0] VolumetricHeatCapacity
implement_mul_div!(MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER, MolarHeatCapacity, MolarHeatCapacity::JOULE_PER_MOLE_KELVIN, VolumetricHeatCapacity, VolumetricHeatCapacity::JOULE_PER_CUBIC_METER_KELVIN);
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, SpecificHeatCapacity, SpecificHeatCapacity::JOULE_PER_KILOGRAM_KELVIN, VolumetricHeatCapacity, VolumetricHeatCapacity::JOULE_PER_CUBIC_METER_KELVIN);

// [-1, 1, -2, 0, 0, 0, 0, 0] Pressure / Stress / EnergyDensity
implement_mul_div!(HydraulicResistance, HydraulicResistance::PASCAL_SECOND_PER_CUBIC_METER, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND, Pressure, Pressure::PASCAL);
implement_mul_div!(MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER, MolarEnergy, MolarEnergy::JOULE_PER_MOLE, Pressure, Pressure::PASCAL);
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM, Pressure, Pressure::PASCAL);
implement_mul_div!(SurfaceChargeDensity, SurfaceChargeDensity::COULOMB_PER_SQUARE_METER, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, Pressure, Pressure::PASCAL);
implement_mul_div!(SpecificWeight, SpecificWeight::NEWTON_PER_CUBIC_METER, Length, Length::METER, Pressure, Pressure::PASCAL);
implement_mul_div!(MassFlux, MassFlux::KILOGRAM_PER_SQUARE_METER_SECOND, Velocity, Velocity::METER_PER_SECOND, Pressure, Pressure::PASCAL);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, SurfaceTension, SurfaceTension::NEWTON_PER_METER, Pressure, Pressure::PASCAL);
implement_mul_div!(MagneticFieldStrength, MagneticFieldStrength::AMPERE_PER_METER, MagneticFluxDensity, MagneticFluxDensity::TESLA, Pressure, Pressure::PASCAL);
implement_mul_div!(VolumetricPowerDensity, VolumetricPowerDensity::WATT_PER_CUBIC_METER, Time, Time::SECOND, Pressure, Pressure::PASCAL);
implement_mul_div!(VolumetricHeatCapacity, VolumetricHeatCapacity::JOULE_PER_CUBIC_METER_KELVIN, Temperature, Temperature::KELVIN, Pressure, Pressure::PASCAL);
implement_mul_div!(DynamicViscosity, DynamicViscosity::PASCAL_SECOND, Frequency, Frequency::HERTZ, Pressure, Pressure::PASCAL);

// [-1, 1, -1, 0, 0, 0, 0, 0] DynamicViscosity
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND, DynamicViscosity, DynamicViscosity::PASCAL_SECOND);
implement_mul_div!(MassFlux, MassFlux::KILOGRAM_PER_SQUARE_METER_SECOND, Length, Length::METER, DynamicViscosity, DynamicViscosity::PASCAL_SECOND);
implement_mul_div!(Pressure, Pressure::PASCAL, Time, Time::SECOND, DynamicViscosity, DynamicViscosity::PASCAL_SECOND);

// [-1, 1, 0, 0, 0, 0, 0, 0] LinearMassDensity
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, Area, Area::SQUARE_METER, LinearMassDensity, LinearMassDensity::KILOGRAM_PER_METER);
implement_mul_div!(AreaDensity, AreaDensity::KILOGRAM_PER_SQUARE_METER, Length, Length::METER, LinearMassDensity, LinearMassDensity::KILOGRAM_PER_METER);

// [0, -1, 1, 1, 0, 0, 0, 1] GyromagneticRatio
implement_mul_div!(RadiationExposure, RadiationExposure::COULOMB_PER_KILOGRAM, Angle, Angle::RADIAN, GyromagneticRatio, GyromagneticRatio::RADIAN_PER_SECOND_TESLA);

// [0, -1, 2, 1, 0, 0, 0, 0] ElectricMobility
implement_mul_div!(RadiationExposure, RadiationExposure::COULOMB_PER_KILOGRAM, Time, Time::SECOND, ElectricMobility, ElectricMobility::SQUARE_METER_PER_VOLT_SECOND);

// [0, -1, 3, 0, 1, 0, 0, 0] ThermalInsulance
implement_mul_div!(ThermalResistance, ThermalResistance::KELVIN_PER_WATT, Area, Area::SQUARE_METER, ThermalInsulance, ThermalInsulance::SQUARE_METER_KELVIN_PER_WATT);

// [0, 0, -2, 0, 0, 0, 0, 1] AngularAcceleration
implement_mul_div!(AngularJerk, AngularJerk::RADIAN_PER_SECOND_CUBED, Time, Time::SECOND, AngularAcceleration, AngularAcceleration::RADIAN_PER_SECOND_SQUARED);
implement_mul_div!(Frequency, Frequency::HERTZ, AngularVelocity, AngularVelocity::RADIAN_PER_SECOND, AngularAcceleration, AngularAcceleration::RADIAN_PER_SECOND_SQUARED);

// [0, 0, -1, 0, 0, 0, 0, 0] Frequency / Radioactivity
implement_mul_div!(VolumetricReactionRate, VolumetricReactionRate::PER_CUBIC_METER_SECOND, Volume, Volume::CUBIC_METER, Frequency, Frequency::HERTZ);
implement_mul_div!(ParticleFlux, ParticleFlux::PER_SQUARE_METER_SECOND, Area, Area::SQUARE_METER, Frequency, Frequency::HERTZ);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, Velocity, Velocity::METER_PER_SECOND, Frequency, Frequency::HERTZ);
implement_mul_div!(SpecificActivity, SpecificActivity::BECQUEREL_PER_KILOGRAM, Mass, Mass::KILOGRAM, Frequency, Frequency::HERTZ);

// [0, 0, -1, 0, 0, 0, 0, 1] AngularVelocity
implement_mul_div!(AngularWavenumber, AngularWavenumber::RADIAN_PER_METER, Velocity, Velocity::METER_PER_SECOND, AngularVelocity, AngularVelocity::RADIAN_PER_SECOND);
implement_mul_div!(GyromagneticRatio, GyromagneticRatio::RADIAN_PER_SECOND_TESLA, MagneticFluxDensity, MagneticFluxDensity::TESLA, AngularVelocity, AngularVelocity::RADIAN_PER_SECOND);
implement_mul_div!(AngularAcceleration, AngularAcceleration::RADIAN_PER_SECOND_SQUARED, Time, Time::SECOND, AngularVelocity, AngularVelocity::RADIAN_PER_SECOND);
implement_mul_div!(Frequency, Frequency::HERTZ, Angle, Angle::RADIAN, AngularVelocity, AngularVelocity::RADIAN_PER_SECOND);

// [0, 0, -1, 0, 0, 1, 0, 0] CatalyticActivity / MolarFlowRate
implement_mul_div!(CatalyticActivityConcentration, CatalyticActivityConcentration::KATAL_PER_CUBIC_METER, Volume, Volume::CUBIC_METER, CatalyticActivity, CatalyticActivity::KATAL);
implement_mul_div!(MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND, CatalyticActivity, CatalyticActivity::KATAL);
implement_mul_div!(MolarFlux, MolarFlux::MOLE_PER_SQUARE_METER_SECOND, Area, Area::SQUARE_METER, CatalyticActivity, CatalyticActivity::KATAL);
implement_mul_div!(Frequency, Frequency::HERTZ, AmountOfSubstance, AmountOfSubstance::MOLE, CatalyticActivity, CatalyticActivity::KATAL);

// [0, 0, -1, 0, 1, 0, 0, 0] TemperatureRate
implement_mul_div!(TemperatureGradient, TemperatureGradient::KELVIN_PER_METER, Velocity, Velocity::METER_PER_SECOND, TemperatureRate, TemperatureRate::KELVIN_PER_SECOND);
implement_mul_div!(VolumetricPowerDensity, VolumetricPowerDensity::WATT_PER_CUBIC_METER, JouleThomsonCoefficient, JouleThomsonCoefficient::KELVIN_PER_PASCAL, TemperatureRate, TemperatureRate::KELVIN_PER_SECOND);
implement_mul_div!(Frequency, Frequency::HERTZ, Temperature, Temperature::KELVIN, TemperatureRate, TemperatureRate::KELVIN_PER_SECOND);

// [0, 0, -1, 1, 0, 0, 0, 0] CurrentRate
implement_mul_div!(Frequency, Frequency::HERTZ, ElectricCurrent, ElectricCurrent::AMPERE, CurrentRate, CurrentRate::AMPERE_PER_SECOND);

// [0, 0, 0, 0, 0, 0, 0, 0] Dimensionless
implement_mul_div!(ElectricalConductivity, ElectricalConductivity::SIEMENS_PER_METER, ElectricalResistivity, ElectricalResistivity::OHM_METER, Dimensionless, Dimensionless::ONE);
implement_mul_div!(NumberDensity, NumberDensity::PER_CUBIC_METER, Volume, Volume::CUBIC_METER, Dimensionless, Dimensionless::ONE);
implement_mul_div!(MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER, MolarVolume, MolarVolume::CUBIC_METER_PER_MOLE, Dimensionless, Dimensionless::ONE);
implement_mul_div!(ElectricChargeDensity, ElectricChargeDensity::COULOMB_PER_CUBIC_METER, HallCoefficient, HallCoefficient::CUBIC_METER_PER_COULOMB, Dimensionless, Dimensionless::ONE);
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM, Dimensionless, Dimensionless::ONE);
implement_mul_div!(ThermodynamicBeta, ThermodynamicBeta::RECIPROCAL_JOULE, Energy, Energy::JOULE, Dimensionless, Dimensionless::ONE);
implement_mul_div!(MagneticReluctance, MagneticReluctance::RECIPROCAL_HENRY, Inductance, Inductance::HENRY, Dimensionless, Dimensionless::ONE);
implement_mul_div!(ThermalResistance, ThermalResistance::KELVIN_PER_WATT, ThermalConductance, ThermalConductance::WATT_PER_KELVIN, Dimensionless, Dimensionless::ONE);
implement_mul_div!(ElectricalConductance, ElectricalConductance::SIEMENS, ElectricalResistance, ElectricalResistance::OHM, Dimensionless, Dimensionless::ONE);
implement_mul_div!(Capacitance, Capacitance::FARAD, ElectricalElastance, ElectricalElastance::RECIPROCAL_FARAD, Dimensionless, Dimensionless::ONE);
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, Area, Area::SQUARE_METER, Dimensionless, Dimensionless::ONE);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, Length, Length::METER, Dimensionless, Dimensionless::ONE);
implement_mul_div!(Pace, Pace::SECOND_PER_METER, Velocity, Velocity::METER_PER_SECOND, Dimensionless, Dimensionless::ONE);
implement_mul_div!(Pressure, Pressure::PASCAL, Compressibility, Compressibility::RECIPROCAL_PASCAL, Dimensionless, Dimensionless::ONE);
implement_mul_div!(DynamicViscosity, DynamicViscosity::PASCAL_SECOND, Fluidity, Fluidity::RECIPROCAL_PASCAL_SECOND, Dimensionless, Dimensionless::ONE);
implement_mul_div!(LinearMassDensity, LinearMassDensity::KILOGRAM_PER_METER, SpecificLength, SpecificLength::METER_PER_KILOGRAM, Dimensionless, Dimensionless::ONE);
implement_mul_div!(Molality, Molality::MOLE_PER_KILOGRAM, MolarMass, MolarMass::KILOGRAM_PER_MOLE, Dimensionless, Dimensionless::ONE);
implement_mul_div!(Compliance, Compliance::METER_PER_NEWTON, SurfaceTension, SurfaceTension::NEWTON_PER_METER, Dimensionless, Dimensionless::ONE);
implement_mul_div!(ThermalInsulance, ThermalInsulance::SQUARE_METER_KELVIN_PER_WATT, HeatTransferCoefficient, HeatTransferCoefficient::WATT_PER_SQUARE_METER_KELVIN, Dimensionless, Dimensionless::ONE);
implement_mul_div!(Frequency, Frequency::HERTZ, Time, Time::SECOND, Dimensionless, Dimensionless::ONE);
implement_mul_div!(ThermalExpansionCoefficient, ThermalExpansionCoefficient::RECIPROCAL_KELVIN, Temperature, Temperature::KELVIN, Dimensionless, Dimensionless::ONE);

// [0, 0, 0, 0, 0, 0, 0, 1] Angle
implement_mul_div!(AngularWavenumber, AngularWavenumber::RADIAN_PER_METER, Length, Length::METER, Angle, Angle::RADIAN);
implement_mul_div!(AngularVelocity, AngularVelocity::RADIAN_PER_SECOND, Time, Time::SECOND, Angle, Angle::RADIAN);

// [0, 0, 0, 0, 0, 0, 0, 2] SolidAngle
implement_mul_div!(Angle, Angle::RADIAN, SolidAngle, SolidAngle::STERADIAN);

// [0, 0, 0, 0, 0, 0, 1, 0] LuminousIntensity
implement_mul_div!(Luminance, Luminance::CANDELA_PER_SQUARE_METER, Area, Area::SQUARE_METER, LuminousIntensity, LuminousIntensity::CANDELA);

// [0, 0, 0, 0, 0, 0, 1, 2] LuminousFlux
implement_mul_div!(LuminousEfficacy, LuminousEfficacy::LUMEN_PER_WATT, Power, Power::WATT, LuminousFlux, LuminousFlux::LUMEN);
implement_mul_div!(Illuminance, Illuminance::LUX, Area, Area::SQUARE_METER, LuminousFlux, LuminousFlux::LUMEN);
implement_mul_div!(LuminousIntensity, LuminousIntensity::CANDELA, SolidAngle, SolidAngle::STERADIAN, LuminousFlux, LuminousFlux::LUMEN);

// [0, 0, 0, 0, 0, 1, 0, 0] AmountOfSubstance
implement_mul_div!(MolarConcentration, MolarConcentration::MOLE_PER_CUBIC_METER, Volume, Volume::CUBIC_METER, AmountOfSubstance, AmountOfSubstance::MOLE);
implement_mul_div!(Molality, Molality::MOLE_PER_KILOGRAM, Mass, Mass::KILOGRAM, AmountOfSubstance, AmountOfSubstance::MOLE);
implement_mul_div!(CatalyticActivity, CatalyticActivity::KATAL, Time, Time::SECOND, AmountOfSubstance, AmountOfSubstance::MOLE);

// [0, 0, 0, 0, 1, 0, 0, 0] Temperature
implement_mul_div!(ThermalResistance, ThermalResistance::KELVIN_PER_WATT, Power, Power::WATT, Temperature, Temperature::KELVIN);
implement_mul_div!(TemperatureGradient, TemperatureGradient::KELVIN_PER_METER, Length, Length::METER, Temperature, Temperature::KELVIN);
implement_mul_div!(Pressure, Pressure::PASCAL, JouleThomsonCoefficient, JouleThomsonCoefficient::KELVIN_PER_PASCAL, Temperature, Temperature::KELVIN);
implement_mul_div!(ThermalInsulance, ThermalInsulance::SQUARE_METER_KELVIN_PER_WATT, Irradiance, Irradiance::WATT_PER_SQUARE_METER, Temperature, Temperature::KELVIN);
implement_mul_div!(TemperatureRate, TemperatureRate::KELVIN_PER_SECOND, Time, Time::SECOND, Temperature, Temperature::KELVIN);

// [0, 0, 0, 1, 0, 0, 0, 0] ElectricCurrent
implement_mul_div!(ElectricChargeDensity, ElectricChargeDensity::COULOMB_PER_CUBIC_METER, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND, ElectricCurrent, ElectricCurrent::AMPERE);
implement_mul_div!(MagneticReluctance, MagneticReluctance::RECIPROCAL_HENRY, MagneticFlux, MagneticFlux::WEBER, ElectricCurrent, ElectricCurrent::AMPERE);
implement_mul_div!(ElectricalConductance, ElectricalConductance::SIEMENS, ElectricPotential, ElectricPotential::VOLT, ElectricCurrent, ElectricCurrent::AMPERE);
implement_mul_div!(ElectricCurrentDensity, ElectricCurrentDensity::AMPERE_PER_SQUARE_METER, Area, Area::SQUARE_METER, ElectricCurrent, ElectricCurrent::AMPERE);
implement_mul_div!(MagneticFieldStrength, MagneticFieldStrength::AMPERE_PER_METER, Length, Length::METER, ElectricCurrent, ElectricCurrent::AMPERE);
implement_mul_div!(LinearChargeDensity, LinearChargeDensity::COULOMB_PER_METER, Velocity, Velocity::METER_PER_SECOND, ElectricCurrent, ElectricCurrent::AMPERE);
implement_mul_div!(Frequency, Frequency::HERTZ, ElectricCharge, ElectricCharge::COULOMB, ElectricCurrent, ElectricCurrent::AMPERE);
implement_mul_div!(CatalyticActivity, CatalyticActivity::KATAL, MolarElectricCharge, MolarElectricCharge::COULOMB_PER_MOLE, ElectricCurrent, ElectricCurrent::AMPERE);
implement_mul_div!(CurrentRate, CurrentRate::AMPERE_PER_SECOND, Time, Time::SECOND, ElectricCurrent, ElectricCurrent::AMPERE);

// [0, 0, 1, 0, 0, 0, 0, 0] Time
implement_mul_div!(Permittivity, Permittivity::FARAD_PER_METER, ElectricalResistivity, ElectricalResistivity::OHM_METER, Time, Time::SECOND);
implement_mul_div!(ThermalResistance, ThermalResistance::KELVIN_PER_WATT, HeatCapacity, HeatCapacity::JOULE_PER_KELVIN, Time, Time::SECOND);
implement_mul_div!(ElectricalConductance, ElectricalConductance::SIEMENS, Inductance, Inductance::HENRY, Time, Time::SECOND);
implement_mul_div!(Capacitance, Capacitance::FARAD, ElectricalResistance, ElectricalResistance::OHM, Time, Time::SECOND);
implement_mul_div!(Pace, Pace::SECOND_PER_METER, Length, Length::METER, Time, Time::SECOND);

// [0, 0, 1, 0, 0, 0, 1, 2] LuminousEnergy
implement_mul_div!(LuminousEfficacy, LuminousEfficacy::LUMEN_PER_WATT, Energy, Energy::JOULE, LuminousEnergy, LuminousEnergy::LUMEN_SECOND);
implement_mul_div!(LuminousExposure, LuminousExposure::LUX_SECOND, Area, Area::SQUARE_METER, LuminousEnergy, LuminousEnergy::LUMEN_SECOND);
implement_mul_div!(LuminousFlux, LuminousFlux::LUMEN, Time, Time::SECOND, LuminousEnergy, LuminousEnergy::LUMEN_SECOND);

// [0, 0, 1, 1, 0, -1, 0, 0] MolarElectricCharge
implement_mul_div!(RadiationExposure, RadiationExposure::COULOMB_PER_KILOGRAM, MolarMass, MolarMass::KILOGRAM_PER_MOLE, MolarElectricCharge, MolarElectricCharge::COULOMB_PER_MOLE);

// [0, 0, 1, 1, 0, 0, 0, 0] ElectricCharge
implement_mul_div!(Permittivity, Permittivity::FARAD_PER_METER, ElectricFlux, ElectricFlux::VOLT_METER, ElectricCharge, ElectricCharge::COULOMB);
implement_mul_div!(ElectricChargeDensity, ElectricChargeDensity::COULOMB_PER_CUBIC_METER, Volume, Volume::CUBIC_METER, ElectricCharge, ElectricCharge::COULOMB);
implement_mul_div!(ElectricalConductance, ElectricalConductance::SIEMENS, MagneticFlux, MagneticFlux::WEBER, ElectricCharge, ElectricCharge::COULOMB);
implement_mul_div!(Capacitance, Capacitance::FARAD, ElectricPotential, ElectricPotential::VOLT, ElectricCharge, ElectricCharge::COULOMB);
implement_mul_div!(SurfaceChargeDensity, SurfaceChargeDensity::COULOMB_PER_SQUARE_METER, Area, Area::SQUARE_METER, ElectricCharge, ElectricCharge::COULOMB);
implement_mul_div!(LinearChargeDensity, LinearChargeDensity::COULOMB_PER_METER, Length, Length::METER, ElectricCharge, ElectricCharge::COULOMB);
implement_mul_div!(RadiationExposure, RadiationExposure::COULOMB_PER_KILOGRAM, Mass, Mass::KILOGRAM, ElectricCharge, ElectricCharge::COULOMB);
implement_mul_div!(AmountOfSubstance, AmountOfSubstance::MOLE, MolarElectricCharge, MolarElectricCharge::COULOMB_PER_MOLE, ElectricCharge, ElectricCharge::COULOMB);
implement_mul_div!(ElectricCurrent, ElectricCurrent::AMPERE, Time, Time::SECOND, ElectricCharge, ElectricCharge::COULOMB);

// [0, 1, -3, 0, -1, 0, 0, 0] HeatTransferCoefficient / ThermalTransmittance
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, ThermalConductance, ThermalConductance::WATT_PER_KELVIN, HeatTransferCoefficient, HeatTransferCoefficient::WATT_PER_SQUARE_METER_KELVIN);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, ThermalConductivity, ThermalConductivity::WATT_PER_METER_KELVIN, HeatTransferCoefficient, HeatTransferCoefficient::WATT_PER_SQUARE_METER_KELVIN);

// [0, 1, -3, 0, 0, 0, 0, -2] Radiance
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, RadiantIntensity, RadiantIntensity::WATT_PER_STERADIAN, Radiance, Radiance::WATT_PER_SQUARE_METER_STERADIAN);
implement_mul_div!(SpectralRadiance, SpectralRadiance::WATT_PER_CUBIC_METER_STERADIAN, Length, Length::METER, Radiance, Radiance::WATT_PER_SQUARE_METER_STERADIAN);

// [0, 1, -3, 0, 0, 0, 0, 0] Irradiance / HeatFluxDensity / SoundIntensity
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, Power, Power::WATT, Irradiance, Irradiance::WATT_PER_SQUARE_METER);
implement_mul_div!(AreaDensity, AreaDensity::KILOGRAM_PER_SQUARE_METER, SpecificPower, SpecificPower::WATT_PER_KILOGRAM, Irradiance, Irradiance::WATT_PER_SQUARE_METER);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, LinearPowerDensity, LinearPowerDensity::WATT_PER_METER, Irradiance, Irradiance::WATT_PER_SQUARE_METER);
implement_mul_div!(TemperatureGradient, TemperatureGradient::KELVIN_PER_METER, ThermalConductivity, ThermalConductivity::WATT_PER_METER_KELVIN, Irradiance, Irradiance::WATT_PER_SQUARE_METER);
implement_mul_div!(MagneticFieldStrength, MagneticFieldStrength::AMPERE_PER_METER, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, Irradiance, Irradiance::WATT_PER_SQUARE_METER);
implement_mul_div!(VolumetricPowerDensity, VolumetricPowerDensity::WATT_PER_CUBIC_METER, Length, Length::METER, Irradiance, Irradiance::WATT_PER_SQUARE_METER);
implement_mul_div!(Pressure, Pressure::PASCAL, Velocity, Velocity::METER_PER_SECOND, Irradiance, Irradiance::WATT_PER_SQUARE_METER);
implement_mul_div!(Frequency, Frequency::HERTZ, SurfaceTension, SurfaceTension::NEWTON_PER_METER, Irradiance, Irradiance::WATT_PER_SQUARE_METER);
implement_mul_div!(SolidAngle, SolidAngle::STERADIAN, Radiance, Radiance::WATT_PER_SQUARE_METER_STERADIAN, Irradiance, Irradiance::WATT_PER_SQUARE_METER);
implement_mul_div!(Temperature, Temperature::KELVIN, HeatTransferCoefficient, HeatTransferCoefficient::WATT_PER_SQUARE_METER_KELVIN, Irradiance, Irradiance::WATT_PER_SQUARE_METER);

// [0, 1, -2, -1, 0, 0, 0, 0] MagneticFluxDensity
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, MagneticFlux, MagneticFlux::WEBER, MagneticFluxDensity, MagneticFluxDensity::TESLA);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, MagneticVectorPotential, MagneticVectorPotential::WEBER_PER_METER, MagneticFluxDensity, MagneticFluxDensity::TESLA);
implement_mul_div!(MagneticFieldStrength, MagneticFieldStrength::AMPERE_PER_METER, MagneticPermeability, MagneticPermeability::HENRY_PER_METER, MagneticFluxDensity, MagneticFluxDensity::TESLA);
implement_mul_div!(Pace, Pace::SECOND_PER_METER, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, MagneticFluxDensity, MagneticFluxDensity::TESLA);

// [0, 1, -2, 0, 0, 0, 0, 0] SurfaceTension / Stiffness / RadiantExposure
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, Energy, Energy::JOULE, SurfaceTension, SurfaceTension::NEWTON_PER_METER);
implement_mul_div!(AreaDensity, AreaDensity::KILOGRAM_PER_SQUARE_METER, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM, SurfaceTension, SurfaceTension::NEWTON_PER_METER);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, Force, Force::NEWTON, SurfaceTension, SurfaceTension::NEWTON_PER_METER);
implement_mul_div!(Pressure, Pressure::PASCAL, Length, Length::METER, SurfaceTension, SurfaceTension::NEWTON_PER_METER);
implement_mul_div!(Frequency, Frequency::HERTZ, MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND, SurfaceTension, SurfaceTension::NEWTON_PER_METER);
implement_mul_div!(Time, Time::SECOND, Irradiance, Irradiance::WATT_PER_SQUARE_METER, SurfaceTension, SurfaceTension::NEWTON_PER_METER);

// [0, 1, -1, 0, 0, 0, 0, 0] MassFlowRate
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND, MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND);
implement_mul_div!(MassFlux, MassFlux::KILOGRAM_PER_SQUARE_METER_SECOND, Area, Area::SQUARE_METER, MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND);
implement_mul_div!(DynamicViscosity, DynamicViscosity::PASCAL_SECOND, Length, Length::METER, MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND);
implement_mul_div!(LinearMassDensity, LinearMassDensity::KILOGRAM_PER_METER, Velocity, Velocity::METER_PER_SECOND, MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND);
implement_mul_div!(Frequency, Frequency::HERTZ, Mass, Mass::KILOGRAM, MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND);
implement_mul_div!(CatalyticActivity, CatalyticActivity::KATAL, MolarMass, MolarMass::KILOGRAM_PER_MOLE, MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND);
implement_mul_div!(Time, Time::SECOND, SurfaceTension, SurfaceTension::NEWTON_PER_METER, MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND);

// [0, 1, 0, 0, 0, -1, 0, 0] MolarMass
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, MolarVolume, MolarVolume::CUBIC_METER_PER_MOLE, MolarMass, MolarMass::KILOGRAM_PER_MOLE);

// [0, 1, 0, 0, 0, 0, 0, 0] Mass
implement_mul_div!(MassDensity, MassDensity::KILOGRAM_PER_CUBIC_METER, Volume, Volume::CUBIC_METER, Mass, Mass::KILOGRAM);
implement_mul_div!(AreaDensity, AreaDensity::KILOGRAM_PER_SQUARE_METER, Area, Area::SQUARE_METER, Mass, Mass::KILOGRAM);
implement_mul_div!(LinearMassDensity, LinearMassDensity::KILOGRAM_PER_METER, Length, Length::METER, Mass, Mass::KILOGRAM);
implement_mul_div!(AmountOfSubstance, AmountOfSubstance::MOLE, MolarMass, MolarMass::KILOGRAM_PER_MOLE, Mass, Mass::KILOGRAM);
implement_mul_div!(Time, Time::SECOND, MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND, Mass, Mass::KILOGRAM);

// [1, -1, 0, 0, 0, 0, 0, 0] SpecificLength
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM, SpecificLength, SpecificLength::METER_PER_KILOGRAM);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, MassAttenuationCoefficient, MassAttenuationCoefficient::SQUARE_METER_PER_KILOGRAM, SpecificLength, SpecificLength::METER_PER_KILOGRAM);

// [1, -1, 1, 0, 0, 0, 0, 0] Fluidity
implement_mul_div!(Frequency, Frequency::HERTZ, Compressibility, Compressibility::RECIPROCAL_PASCAL, Fluidity, Fluidity::RECIPROCAL_PASCAL_SECOND);

// [1, -1, 2, 0, 0, 0, 0, 0] Compressibility
implement_mul_div!(Compliance, Compliance::METER_PER_NEWTON, Length, Length::METER, Compressibility, Compressibility::RECIPROCAL_PASCAL);
implement_mul_div!(Time, Time::SECOND, Fluidity, Fluidity::RECIPROCAL_PASCAL_SECOND, Compressibility, Compressibility::RECIPROCAL_PASCAL);

// [1, -1, 2, 0, 1, 0, 0, 0] JouleThomsonCoefficient
implement_mul_div!(Temperature, Temperature::KELVIN, Compressibility, Compressibility::RECIPROCAL_PASCAL, JouleThomsonCoefficient, JouleThomsonCoefficient::KELVIN_PER_PASCAL);

// [1, 0, -3, 0, 0, 0, 0, 0] Jerk
implement_mul_div!(Frequency, Frequency::HERTZ, Acceleration, Acceleration::METER_PER_SECOND_SQUARED, Jerk, Jerk::METER_PER_SECOND_CUBED);
implement_mul_div!(Time, Time::SECOND, Snap, Snap::METER_PER_SECOND_FOURTH, Jerk, Jerk::METER_PER_SECOND_CUBED);

// [1, 0, -2, 0, 0, 0, 0, 0] Acceleration
implement_mul_div!(SpecificWeight, SpecificWeight::NEWTON_PER_CUBIC_METER, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM, Acceleration, Acceleration::METER_PER_SECOND_SQUARED);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM, Acceleration, Acceleration::METER_PER_SECOND_SQUARED);
implement_mul_div!(RadiationExposure, RadiationExposure::COULOMB_PER_KILOGRAM, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, Acceleration, Acceleration::METER_PER_SECOND_SQUARED);
implement_mul_div!(Frequency, Frequency::HERTZ, Velocity, Velocity::METER_PER_SECOND, Acceleration, Acceleration::METER_PER_SECOND_SQUARED);
implement_mul_div!(Time, Time::SECOND, Jerk, Jerk::METER_PER_SECOND_CUBED, Acceleration, Acceleration::METER_PER_SECOND_SQUARED);

// [1, 0, -1, 0, 0, 0, 0, 0] Velocity / Speed
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND, Velocity, Velocity::METER_PER_SECOND);
implement_mul_div!(MassFlux, MassFlux::KILOGRAM_PER_SQUARE_METER_SECOND, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM, Velocity, Velocity::METER_PER_SECOND);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND, Velocity, Velocity::METER_PER_SECOND);
implement_mul_div!(ElectricMobility, ElectricMobility::SQUARE_METER_PER_VOLT_SECOND, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, Velocity, Velocity::METER_PER_SECOND);
implement_mul_div!(Frequency, Frequency::HERTZ, Length, Length::METER, Velocity, Velocity::METER_PER_SECOND);
implement_mul_div!(Time, Time::SECOND, Acceleration, Acceleration::METER_PER_SECOND_SQUARED, Velocity, Velocity::METER_PER_SECOND);

// [1, 0, 0, 0, 0, 0, 0, 0] Length
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, Volume, Volume::CUBIC_METER, Length, Length::METER);
implement_mul_div!(AreaDensity, AreaDensity::KILOGRAM_PER_SQUARE_METER, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM, Length, Length::METER);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, Area, Area::SQUARE_METER, Length, Length::METER);
implement_mul_div!(Compliance, Compliance::METER_PER_NEWTON, Force, Force::NEWTON, Length, Length::METER);
implement_mul_div!(Frequency, Frequency::HERTZ, Absement, Absement::METER_SECOND, Length, Length::METER);
implement_mul_div!(Time, Time::SECOND, Velocity, Velocity::METER_PER_SECOND, Length, Length::METER);
implement_mul_div!(Mass, Mass::KILOGRAM, SpecificLength, SpecificLength::METER_PER_KILOGRAM, Length, Length::METER);

// [1, 0, 1, 0, 0, 0, 0, 0] Absement
implement_mul_div!(Time, Time::SECOND, Length, Length::METER, Absement, Absement::METER_SECOND);

// [1, 0, 1, 1, 0, 0, 0, 0] ElectricDipoleMoment
implement_mul_div!(SurfaceChargeDensity, SurfaceChargeDensity::COULOMB_PER_SQUARE_METER, Volume, Volume::CUBIC_METER, ElectricDipoleMoment, ElectricDipoleMoment::COULOMB_METER);
implement_mul_div!(LinearChargeDensity, LinearChargeDensity::COULOMB_PER_METER, Area, Area::SQUARE_METER, ElectricDipoleMoment, ElectricDipoleMoment::COULOMB_METER);
implement_mul_div!(ElectricCharge, ElectricCharge::COULOMB, Length, Length::METER, ElectricDipoleMoment, ElectricDipoleMoment::COULOMB_METER);

// [1, 1, -3, -1, 0, 0, 0, 0] ElectricFieldStrength
implement_mul_div!(ReciprocalArea, ReciprocalArea::RECIPROCAL_SQUARE_METER, ElectricFlux, ElectricFlux::VOLT_METER, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER);
implement_mul_div!(ElectricCurrentDensity, ElectricCurrentDensity::AMPERE_PER_SQUARE_METER, ElectricalResistivity, ElectricalResistivity::OHM_METER, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, ElectricPotential, ElectricPotential::VOLT, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER);
implement_mul_div!(TemperatureGradient, TemperatureGradient::KELVIN_PER_METER, SeebeckCoefficient, SeebeckCoefficient::VOLT_PER_KELVIN, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER);
implement_mul_div!(Frequency, Frequency::HERTZ, MagneticVectorPotential, MagneticVectorPotential::WEBER_PER_METER, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER);
implement_mul_div!(MagneticFluxDensity, MagneticFluxDensity::TESLA, Velocity, Velocity::METER_PER_SECOND, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER);

// [1, 1, -3, 0, -1, 0, 0, 0] ThermalConductivity
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, ThermalConductance, ThermalConductance::WATT_PER_KELVIN, ThermalConductivity, ThermalConductivity::WATT_PER_METER_KELVIN);
implement_mul_div!(VolumetricHeatCapacity, VolumetricHeatCapacity::JOULE_PER_CUBIC_METER_KELVIN, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND, ThermalConductivity, ThermalConductivity::WATT_PER_METER_KELVIN);
implement_mul_div!(HeatTransferCoefficient, HeatTransferCoefficient::WATT_PER_SQUARE_METER_KELVIN, Length, Length::METER, ThermalConductivity, ThermalConductivity::WATT_PER_METER_KELVIN);

// [1, 1, -3, 0, 0, 0, 0, 0] LinearPowerDensity / Yank
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, Power, Power::WATT, LinearPowerDensity, LinearPowerDensity::WATT_PER_METER);
implement_mul_div!(LinearMassDensity, LinearMassDensity::KILOGRAM_PER_METER, SpecificPower, SpecificPower::WATT_PER_KILOGRAM, LinearPowerDensity, LinearPowerDensity::WATT_PER_METER);
implement_mul_div!(Frequency, Frequency::HERTZ, Force, Force::NEWTON, LinearPowerDensity, LinearPowerDensity::WATT_PER_METER);
implement_mul_div!(Irradiance, Irradiance::WATT_PER_SQUARE_METER, Length, Length::METER, LinearPowerDensity, LinearPowerDensity::WATT_PER_METER);
implement_mul_div!(SurfaceTension, SurfaceTension::NEWTON_PER_METER, Velocity, Velocity::METER_PER_SECOND, LinearPowerDensity, LinearPowerDensity::WATT_PER_METER);
implement_mul_div!(MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND, Acceleration, Acceleration::METER_PER_SECOND_SQUARED, LinearPowerDensity, LinearPowerDensity::WATT_PER_METER);
implement_mul_div!(Mass, Mass::KILOGRAM, Jerk, Jerk::METER_PER_SECOND_CUBED, LinearPowerDensity, LinearPowerDensity::WATT_PER_METER);

// [1, 1, -2, -2, 0, 0, 0, 0] MagneticPermeability
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, Inductance, Inductance::HENRY, MagneticPermeability, MagneticPermeability::HENRY_PER_METER);

// [1, 1, -2, -1, 0, 0, 0, 0] MagneticVectorPotential
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, MagneticFlux, MagneticFlux::WEBER, MagneticVectorPotential, MagneticVectorPotential::WEBER_PER_METER);
implement_mul_div!(ElectricCurrent, ElectricCurrent::AMPERE, MagneticPermeability, MagneticPermeability::HENRY_PER_METER, MagneticVectorPotential, MagneticVectorPotential::WEBER_PER_METER);
implement_mul_div!(Time, Time::SECOND, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, MagneticVectorPotential, MagneticVectorPotential::WEBER_PER_METER);
implement_mul_div!(MagneticFluxDensity, MagneticFluxDensity::TESLA, Length, Length::METER, MagneticVectorPotential, MagneticVectorPotential::WEBER_PER_METER);

// [1, 1, -2, 0, 0, 0, 0, 0] Force
implement_mul_div!(SpecificWeight, SpecificWeight::NEWTON_PER_CUBIC_METER, Volume, Volume::CUBIC_METER, Force, Force::NEWTON);
implement_mul_div!(MassFlux, MassFlux::KILOGRAM_PER_SQUARE_METER_SECOND, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND, Force, Force::NEWTON);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, Energy, Energy::JOULE, Force, Force::NEWTON);
implement_mul_div!(Pace, Pace::SECOND_PER_METER, Power, Power::WATT, Force, Force::NEWTON);
implement_mul_div!(LinearChargeDensity, LinearChargeDensity::COULOMB_PER_METER, ElectricPotential, ElectricPotential::VOLT, Force, Force::NEWTON);
implement_mul_div!(Pressure, Pressure::PASCAL, Area, Area::SQUARE_METER, Force, Force::NEWTON);
implement_mul_div!(DynamicViscosity, DynamicViscosity::PASCAL_SECOND, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND, Force, Force::NEWTON);
implement_mul_div!(LinearMassDensity, LinearMassDensity::KILOGRAM_PER_METER, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM, Force, Force::NEWTON);
implement_mul_div!(Frequency, Frequency::HERTZ, Momentum, Momentum::KILOGRAM_METER_PER_SECOND, Force, Force::NEWTON);
implement_mul_div!(ElectricCurrent, ElectricCurrent::AMPERE, MagneticVectorPotential, MagneticVectorPotential::WEBER_PER_METER, Force, Force::NEWTON);
implement_mul_div!(Time, Time::SECOND, LinearPowerDensity, LinearPowerDensity::WATT_PER_METER, Force, Force::NEWTON);
implement_mul_div!(ElectricCharge, ElectricCharge::COULOMB, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, Force, Force::NEWTON);
implement_mul_div!(SurfaceTension, SurfaceTension::NEWTON_PER_METER, Length, Length::METER, Force, Force::NEWTON);
implement_mul_div!(MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND, Velocity, Velocity::METER_PER_SECOND, Force, Force::NEWTON);
implement_mul_div!(Mass, Mass::KILOGRAM, Acceleration, Acceleration::METER_PER_SECOND_SQUARED, Force, Force::NEWTON);

// [1, 1, -1, 0, 0, 0, 0, 0] Momentum / Impulse
implement_mul_div!(MassFlux, MassFlux::KILOGRAM_PER_SQUARE_METER_SECOND, Volume, Volume::CUBIC_METER, Momentum, Momentum::KILOGRAM_METER_PER_SECOND);
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, Action, Action::JOULE_SECOND, Momentum, Momentum::KILOGRAM_METER_PER_SECOND);
implement_mul_div!(Pace, Pace::SECOND_PER_METER, Energy, Energy::JOULE, Momentum, Momentum::KILOGRAM_METER_PER_SECOND);
implement_mul_div!(DynamicViscosity, DynamicViscosity::PASCAL_SECOND, Area, Area::SQUARE_METER, Momentum, Momentum::KILOGRAM_METER_PER_SECOND);
implement_mul_div!(Time, Time::SECOND, Force, Force::NEWTON, Momentum, Momentum::KILOGRAM_METER_PER_SECOND);
implement_mul_div!(ElectricCharge, ElectricCharge::COULOMB, MagneticVectorPotential, MagneticVectorPotential::WEBER_PER_METER, Momentum, Momentum::KILOGRAM_METER_PER_SECOND);
implement_mul_div!(MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND, Length, Length::METER, Momentum, Momentum::KILOGRAM_METER_PER_SECOND);
implement_mul_div!(Mass, Mass::KILOGRAM, Velocity, Velocity::METER_PER_SECOND, Momentum, Momentum::KILOGRAM_METER_PER_SECOND);

// [2, -1, 0, 0, 0, 0, 0, 0] MassAttenuationCoefficient
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM, MassAttenuationCoefficient, MassAttenuationCoefficient::SQUARE_METER_PER_KILOGRAM);
implement_mul_div!(Molality, Molality::MOLE_PER_KILOGRAM, MolarAttenuationCoefficient, MolarAttenuationCoefficient::SQUARE_METER_PER_MOLE, MassAttenuationCoefficient, MassAttenuationCoefficient::SQUARE_METER_PER_KILOGRAM);
implement_mul_div!(SpecificLength, SpecificLength::METER_PER_KILOGRAM, Length, Length::METER, MassAttenuationCoefficient, MassAttenuationCoefficient::SQUARE_METER_PER_KILOGRAM);

// [2, 0, -3, 0, 0, 0, 0, 0] SpecificPower / AbsorbedDoseRate
implement_mul_div!(VolumetricPowerDensity, VolumetricPowerDensity::WATT_PER_CUBIC_METER, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM, SpecificPower, SpecificPower::WATT_PER_KILOGRAM);
implement_mul_div!(Frequency, Frequency::HERTZ, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM, SpecificPower, SpecificPower::WATT_PER_KILOGRAM);
implement_mul_div!(Irradiance, Irradiance::WATT_PER_SQUARE_METER, MassAttenuationCoefficient, MassAttenuationCoefficient::SQUARE_METER_PER_KILOGRAM, SpecificPower, SpecificPower::WATT_PER_KILOGRAM);
implement_mul_div!(Acceleration, Acceleration::METER_PER_SECOND_SQUARED, Velocity, Velocity::METER_PER_SECOND, SpecificPower, SpecificPower::WATT_PER_KILOGRAM);

// [2, 0, -2, 0, -1, 0, 0, 0] SpecificHeatCapacity / SpecificEntropy
implement_mul_div!(VolumetricHeatCapacity, VolumetricHeatCapacity::JOULE_PER_CUBIC_METER_KELVIN, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM, SpecificHeatCapacity, SpecificHeatCapacity::JOULE_PER_KILOGRAM_KELVIN);
implement_mul_div!(Molality, Molality::MOLE_PER_KILOGRAM, MolarHeatCapacity, MolarHeatCapacity::JOULE_PER_MOLE_KELVIN, SpecificHeatCapacity, SpecificHeatCapacity::JOULE_PER_KILOGRAM_KELVIN);

// [2, 0, -2, 0, 0, 0, 0, 0] SpecificEnergy / AbsorbedDose / EquivalentDose
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, StandardGravitationalParameter, StandardGravitationalParameter::CUBIC_METER_PER_SECOND_SQUARED, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM);
implement_mul_div!(Pressure, Pressure::PASCAL, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM);
implement_mul_div!(Molality, Molality::MOLE_PER_KILOGRAM, MolarEnergy, MolarEnergy::JOULE_PER_MOLE, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM);
implement_mul_div!(RadiationExposure, RadiationExposure::COULOMB_PER_KILOGRAM, ElectricPotential, ElectricPotential::VOLT, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM);
implement_mul_div!(Temperature, Temperature::KELVIN, SpecificHeatCapacity, SpecificHeatCapacity::JOULE_PER_KILOGRAM_KELVIN, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM);
implement_mul_div!(Time, Time::SECOND, SpecificPower, SpecificPower::WATT_PER_KILOGRAM, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM);
implement_mul_div!(SurfaceTension, SurfaceTension::NEWTON_PER_METER, MassAttenuationCoefficient, MassAttenuationCoefficient::SQUARE_METER_PER_KILOGRAM, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM);
implement_mul_div!(Acceleration, Acceleration::METER_PER_SECOND_SQUARED, Length, Length::METER, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM);
implement_mul_div!(Velocity, Velocity::METER_PER_SECOND, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM);

// [2, 0, -1, 0, 0, 0, 0, 0] KinematicViscosity / ThermalDiffusivity / DiffusionCoefficient
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND);
implement_mul_div!(DynamicViscosity, DynamicViscosity::PASCAL_SECOND, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND);
implement_mul_div!(ElectricMobility, ElectricMobility::SQUARE_METER_PER_VOLT_SECOND, ElectricPotential, ElectricPotential::VOLT, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND);
implement_mul_div!(Frequency, Frequency::HERTZ, Area, Area::SQUARE_METER, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND);
implement_mul_div!(Angle, Angle::RADIAN, SpecificAngularMomentum, SpecificAngularMomentum::SQUARE_METER_PER_SECOND_RADIAN, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND);
implement_mul_div!(Velocity, Velocity::METER_PER_SECOND, Length, Length::METER, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND);

// [2, 0, 0, 0, 0, -1, 0, 0] MolarAttenuationCoefficient
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, MolarVolume, MolarVolume::CUBIC_METER_PER_MOLE, MolarAttenuationCoefficient, MolarAttenuationCoefficient::SQUARE_METER_PER_MOLE);
implement_mul_div!(MolarMass, MolarMass::KILOGRAM_PER_MOLE, MassAttenuationCoefficient, MassAttenuationCoefficient::SQUARE_METER_PER_KILOGRAM, MolarAttenuationCoefficient, MolarAttenuationCoefficient::SQUARE_METER_PER_MOLE);

// [2, 0, 0, 0, 0, 0, 0, 0] Area / FuelConsumption
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, Volume, Volume::CUBIC_METER, Area, Area::SQUARE_METER);
implement_mul_div!(Pace, Pace::SECOND_PER_METER, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND, Area, Area::SQUARE_METER);
implement_mul_div!(AmountOfSubstance, AmountOfSubstance::MOLE, MolarAttenuationCoefficient, MolarAttenuationCoefficient::SQUARE_METER_PER_MOLE, Area, Area::SQUARE_METER);
implement_mul_div!(Time, Time::SECOND, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND, Area, Area::SQUARE_METER);
implement_mul_div!(Mass, Mass::KILOGRAM, MassAttenuationCoefficient, MassAttenuationCoefficient::SQUARE_METER_PER_KILOGRAM, Area, Area::SQUARE_METER);
implement_mul_div!(Length, Length::METER, Area, Area::SQUARE_METER);

// [2, 0, 0, 1, 0, 0, 0, 0] MagneticDipoleMoment
implement_mul_div!(MagneticFieldStrength, MagneticFieldStrength::AMPERE_PER_METER, Volume, Volume::CUBIC_METER, MagneticDipoleMoment, MagneticDipoleMoment::AMPERE_SQUARE_METER);
implement_mul_div!(Frequency, Frequency::HERTZ, ElectricQuadrupoleMoment, ElectricQuadrupoleMoment::COULOMB_SQUARE_METER, MagneticDipoleMoment, MagneticDipoleMoment::AMPERE_SQUARE_METER);
implement_mul_div!(ElectricCurrent, ElectricCurrent::AMPERE, Area, Area::SQUARE_METER, MagneticDipoleMoment, MagneticDipoleMoment::AMPERE_SQUARE_METER);
implement_mul_div!(Velocity, Velocity::METER_PER_SECOND, ElectricDipoleMoment, ElectricDipoleMoment::COULOMB_METER, MagneticDipoleMoment, MagneticDipoleMoment::AMPERE_SQUARE_METER);

// [2, 0, 1, 1, 0, 0, 0, 0] ElectricQuadrupoleMoment
implement_mul_div!(Time, Time::SECOND, MagneticDipoleMoment, MagneticDipoleMoment::AMPERE_SQUARE_METER, ElectricQuadrupoleMoment, ElectricQuadrupoleMoment::COULOMB_SQUARE_METER);
implement_mul_div!(ElectricCharge, ElectricCharge::COULOMB, Area, Area::SQUARE_METER, ElectricQuadrupoleMoment, ElectricQuadrupoleMoment::COULOMB_SQUARE_METER);
implement_mul_div!(Length, Length::METER, ElectricDipoleMoment, ElectricDipoleMoment::COULOMB_METER, ElectricQuadrupoleMoment, ElectricQuadrupoleMoment::COULOMB_SQUARE_METER);

// [2, 1, -4, -2, 0, 0, 0, 0] ElectricalElastance
implement_mul_div!(Frequency, Frequency::HERTZ, ElectricalResistance, ElectricalResistance::OHM, ElectricalElastance, ElectricalElastance::RECIPROCAL_FARAD);

// [2, 1, -3, -2, 0, 0, 0, 0] ElectricalResistance / ElectricalImpedance / ElectricalReactance
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, ElectricalResistivity, ElectricalResistivity::OHM_METER, ElectricalResistance, ElectricalResistance::OHM);
implement_mul_div!(Frequency, Frequency::HERTZ, Inductance, Inductance::HENRY, ElectricalResistance, ElectricalResistance::OHM);
implement_mul_div!(Time, Time::SECOND, ElectricalElastance, ElectricalElastance::RECIPROCAL_FARAD, ElectricalResistance, ElectricalResistance::OHM);

// [2, 1, -3, -1, 0, 0, 0, 0] ElectricPotential / Voltage / ElectromotiveForce
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, ElectricFlux, ElectricFlux::VOLT_METER, ElectricPotential, ElectricPotential::VOLT);
implement_mul_div!(Frequency, Frequency::HERTZ, MagneticFlux, MagneticFlux::WEBER, ElectricPotential, ElectricPotential::VOLT);
implement_mul_div!(CurrentRate, CurrentRate::AMPERE_PER_SECOND, Inductance, Inductance::HENRY, ElectricPotential, ElectricPotential::VOLT);
implement_mul_div!(Temperature, Temperature::KELVIN, SeebeckCoefficient, SeebeckCoefficient::VOLT_PER_KELVIN, ElectricPotential, ElectricPotential::VOLT);
implement_mul_div!(ElectricCurrent, ElectricCurrent::AMPERE, ElectricalResistance, ElectricalResistance::OHM, ElectricPotential, ElectricPotential::VOLT);
implement_mul_div!(ElectricCharge, ElectricCharge::COULOMB, ElectricalElastance, ElectricalElastance::RECIPROCAL_FARAD, ElectricPotential, ElectricPotential::VOLT);
implement_mul_div!(Velocity, Velocity::METER_PER_SECOND, MagneticVectorPotential, MagneticVectorPotential::WEBER_PER_METER, ElectricPotential, ElectricPotential::VOLT);
implement_mul_div!(Length, Length::METER, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, ElectricPotential, ElectricPotential::VOLT);

// [2, 1, -3, 0, -1, 0, 0, 0] ThermalConductance
implement_mul_div!(Frequency, Frequency::HERTZ, HeatCapacity, HeatCapacity::JOULE_PER_KELVIN, ThermalConductance, ThermalConductance::WATT_PER_KELVIN);
implement_mul_div!(HeatTransferCoefficient, HeatTransferCoefficient::WATT_PER_SQUARE_METER_KELVIN, Area, Area::SQUARE_METER, ThermalConductance, ThermalConductance::WATT_PER_KELVIN);
implement_mul_div!(Length, Length::METER, ThermalConductivity, ThermalConductivity::WATT_PER_METER_KELVIN, ThermalConductance, ThermalConductance::WATT_PER_KELVIN);

// [2, 1, -3, 0, 0, 0, 0, -2] RadiantIntensity
implement_mul_div!(Radiance, Radiance::WATT_PER_SQUARE_METER_STERADIAN, Area, Area::SQUARE_METER, RadiantIntensity, RadiantIntensity::WATT_PER_STERADIAN);

// [2, 1, -3, 0, 0, 0, 0, 0] Power / RadiantFlux
implement_mul_div!(VolumetricPowerDensity, VolumetricPowerDensity::WATT_PER_CUBIC_METER, Volume, Volume::CUBIC_METER, Power, Power::WATT);
implement_mul_div!(Pressure, Pressure::PASCAL, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND, Power, Power::WATT);
implement_mul_div!(Frequency, Frequency::HERTZ, Energy, Energy::JOULE, Power, Power::WATT);
implement_mul_div!(AngularVelocity, AngularVelocity::RADIAN_PER_SECOND, Torque, Torque::NEWTON_METER, Power, Power::WATT);
implement_mul_div!(CatalyticActivity, CatalyticActivity::KATAL, MolarEnergy, MolarEnergy::JOULE_PER_MOLE, Power, Power::WATT);
implement_mul_div!(TemperatureRate, TemperatureRate::KELVIN_PER_SECOND, HeatCapacity, HeatCapacity::JOULE_PER_KELVIN, Power, Power::WATT);
implement_mul_div!(SolidAngle, SolidAngle::STERADIAN, RadiantIntensity, RadiantIntensity::WATT_PER_STERADIAN, Power, Power::WATT);
implement_mul_div!(Temperature, Temperature::KELVIN, ThermalConductance, ThermalConductance::WATT_PER_KELVIN, Power, Power::WATT);
implement_mul_div!(ElectricCurrent, ElectricCurrent::AMPERE, ElectricPotential, ElectricPotential::VOLT, Power, Power::WATT);
implement_mul_div!(Irradiance, Irradiance::WATT_PER_SQUARE_METER, Area, Area::SQUARE_METER, Power, Power::WATT);
implement_mul_div!(MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM, Power, Power::WATT);
implement_mul_div!(Mass, Mass::KILOGRAM, SpecificPower, SpecificPower::WATT_PER_KILOGRAM, Power, Power::WATT);
implement_mul_div!(Acceleration, Acceleration::METER_PER_SECOND_SQUARED, Momentum, Momentum::KILOGRAM_METER_PER_SECOND, Power, Power::WATT);
implement_mul_div!(Velocity, Velocity::METER_PER_SECOND, Force, Force::NEWTON, Power, Power::WATT);
implement_mul_div!(Length, Length::METER, LinearPowerDensity, LinearPowerDensity::WATT_PER_METER, Power, Power::WATT);

// [2, 1, -2, -2, 0, 0, 0, 0] Inductance
implement_mul_div!(Time, Time::SECOND, ElectricalResistance, ElectricalResistance::OHM, Inductance, Inductance::HENRY);
implement_mul_div!(Length, Length::METER, MagneticPermeability, MagneticPermeability::HENRY_PER_METER, Inductance, Inductance::HENRY);

// [2, 1, -2, -1, 0, 0, 0, 0] MagneticFlux
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, MagneticPoleMoment, MagneticPoleMoment::WEBER_METER, MagneticFlux, MagneticFlux::WEBER);
implement_mul_div!(ElectricCurrent, ElectricCurrent::AMPERE, Inductance, Inductance::HENRY, MagneticFlux, MagneticFlux::WEBER);
implement_mul_div!(Time, Time::SECOND, ElectricPotential, ElectricPotential::VOLT, MagneticFlux, MagneticFlux::WEBER);
implement_mul_div!(ElectricCharge, ElectricCharge::COULOMB, ElectricalResistance, ElectricalResistance::OHM, MagneticFlux, MagneticFlux::WEBER);
implement_mul_div!(MagneticFluxDensity, MagneticFluxDensity::TESLA, Area, Area::SQUARE_METER, MagneticFlux, MagneticFlux::WEBER);
implement_mul_div!(Length, Length::METER, MagneticVectorPotential, MagneticVectorPotential::WEBER_PER_METER, MagneticFlux, MagneticFlux::WEBER);

// [2, 1, -2, 0, -1, -1, 0, 0] MolarHeatCapacity / MolarEntropy
implement_mul_div!(VolumetricHeatCapacity, VolumetricHeatCapacity::JOULE_PER_CUBIC_METER_KELVIN, MolarVolume, MolarVolume::CUBIC_METER_PER_MOLE, MolarHeatCapacity, MolarHeatCapacity::JOULE_PER_MOLE_KELVIN);
implement_mul_div!(MolarMass, MolarMass::KILOGRAM_PER_MOLE, SpecificHeatCapacity, SpecificHeatCapacity::JOULE_PER_KILOGRAM_KELVIN, MolarHeatCapacity, MolarHeatCapacity::JOULE_PER_MOLE_KELVIN);

// [2, 1, -2, 0, -1, 0, 0, 0] HeatCapacity / Entropy
implement_mul_div!(VolumetricHeatCapacity, VolumetricHeatCapacity::JOULE_PER_CUBIC_METER_KELVIN, Volume, Volume::CUBIC_METER, HeatCapacity, HeatCapacity::JOULE_PER_KELVIN);
implement_mul_div!(ThermalExpansionCoefficient, ThermalExpansionCoefficient::RECIPROCAL_KELVIN, Energy, Energy::JOULE, HeatCapacity, HeatCapacity::JOULE_PER_KELVIN);
implement_mul_div!(AmountOfSubstance, AmountOfSubstance::MOLE, MolarHeatCapacity, MolarHeatCapacity::JOULE_PER_MOLE_KELVIN, HeatCapacity, HeatCapacity::JOULE_PER_KELVIN);
implement_mul_div!(Time, Time::SECOND, ThermalConductance, ThermalConductance::WATT_PER_KELVIN, HeatCapacity, HeatCapacity::JOULE_PER_KELVIN);
implement_mul_div!(Mass, Mass::KILOGRAM, SpecificHeatCapacity, SpecificHeatCapacity::JOULE_PER_KILOGRAM_KELVIN, HeatCapacity, HeatCapacity::JOULE_PER_KELVIN);

// [2, 1, -2, 0, 0, -1, 0, 0] MolarEnergy / ChemicalPotential
implement_mul_div!(Pressure, Pressure::PASCAL, MolarVolume, MolarVolume::CUBIC_METER_PER_MOLE, MolarEnergy, MolarEnergy::JOULE_PER_MOLE);
implement_mul_div!(Temperature, Temperature::KELVIN, MolarHeatCapacity, MolarHeatCapacity::JOULE_PER_MOLE_KELVIN, MolarEnergy, MolarEnergy::JOULE_PER_MOLE);
implement_mul_div!(MolarElectricCharge, MolarElectricCharge::COULOMB_PER_MOLE, ElectricPotential, ElectricPotential::VOLT, MolarEnergy, MolarEnergy::JOULE_PER_MOLE);
implement_mul_div!(MolarMass, MolarMass::KILOGRAM_PER_MOLE, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM, MolarEnergy, MolarEnergy::JOULE_PER_MOLE);

// [2, 1, -2, 0, 0, 0, 0, -1] Torque / MomentOfForce
implement_mul_div!(AngularAcceleration, AngularAcceleration::RADIAN_PER_SECOND_SQUARED, MomentOfInertia, MomentOfInertia::KILOGRAM_SQUARE_METER, Torque, Torque::NEWTON_METER);
implement_mul_div!(Frequency, Frequency::HERTZ, AngularMomentum, AngularMomentum::JOULE_SECOND_PER_RADIAN, Torque, Torque::NEWTON_METER);
implement_mul_div!(Angle, Angle::RADIAN, TorsionalStiffness, TorsionalStiffness::NEWTON_METER_PER_RADIAN, Torque, Torque::NEWTON_METER);

// [2, 1, -2, 0, 0, 0, 0, 0] Energy / Work / Heat
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, FlexuralRigidity, FlexuralRigidity::NEWTON_SQUARE_METER, Energy, Energy::JOULE);
implement_mul_div!(Pressure, Pressure::PASCAL, Volume, Volume::CUBIC_METER, Energy, Energy::JOULE);
implement_mul_div!(Frequency, Frequency::HERTZ, Action, Action::JOULE_SECOND, Energy, Energy::JOULE);
implement_mul_div!(AngularVelocity, AngularVelocity::RADIAN_PER_SECOND, AngularMomentum, AngularMomentum::JOULE_SECOND_PER_RADIAN, Energy, Energy::JOULE);
implement_mul_div!(Angle, Angle::RADIAN, Torque, Torque::NEWTON_METER, Energy, Energy::JOULE);
implement_mul_div!(SolidAngle, SolidAngle::STERADIAN, TorsionalStiffness, TorsionalStiffness::NEWTON_METER_PER_RADIAN, Energy, Energy::JOULE);
implement_mul_div!(AmountOfSubstance, AmountOfSubstance::MOLE, MolarEnergy, MolarEnergy::JOULE_PER_MOLE, Energy, Energy::JOULE);
implement_mul_div!(Temperature, Temperature::KELVIN, HeatCapacity, HeatCapacity::JOULE_PER_KELVIN, Energy, Energy::JOULE);
implement_mul_div!(ElectricCurrent, ElectricCurrent::AMPERE, MagneticFlux, MagneticFlux::WEBER, Energy, Energy::JOULE);
implement_mul_div!(Time, Time::SECOND, Power, Power::WATT, Energy, Energy::JOULE);
implement_mul_div!(ElectricCharge, ElectricCharge::COULOMB, ElectricPotential, ElectricPotential::VOLT, Energy, Energy::JOULE);
implement_mul_div!(MagneticFluxDensity, MagneticFluxDensity::TESLA, MagneticDipoleMoment, MagneticDipoleMoment::AMPERE_SQUARE_METER, Energy, Energy::JOULE);
implement_mul_div!(SurfaceTension, SurfaceTension::NEWTON_PER_METER, Area, Area::SQUARE_METER, Energy, Energy::JOULE);
implement_mul_div!(Mass, Mass::KILOGRAM, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM, Energy, Energy::JOULE);
implement_mul_div!(Velocity, Velocity::METER_PER_SECOND, Momentum, Momentum::KILOGRAM_METER_PER_SECOND, Energy, Energy::JOULE);
implement_mul_div!(Length, Length::METER, Force, Force::NEWTON, Energy, Energy::JOULE);
implement_mul_div!(ElectricDipoleMoment, ElectricDipoleMoment::COULOMB_METER, ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, Energy, Energy::JOULE);

// [2, 1, -1, 0, 0, 0, 0, -1] AngularMomentum
implement_mul_div!(AngularVelocity, AngularVelocity::RADIAN_PER_SECOND, MomentOfInertia, MomentOfInertia::KILOGRAM_SQUARE_METER, AngularMomentum, AngularMomentum::JOULE_SECOND_PER_RADIAN);
implement_mul_div!(Time, Time::SECOND, Torque, Torque::NEWTON_METER, AngularMomentum, AngularMomentum::JOULE_SECOND_PER_RADIAN);
implement_mul_div!(Mass, Mass::KILOGRAM, SpecificAngularMomentum, SpecificAngularMomentum::SQUARE_METER_PER_SECOND_RADIAN, AngularMomentum, AngularMomentum::JOULE_SECOND_PER_RADIAN);

// [2, 1, -1, 0, 0, 0, 0, 0] Action
implement_mul_div!(DynamicViscosity, DynamicViscosity::PASCAL_SECOND, Volume, Volume::CUBIC_METER, Action, Action::JOULE_SECOND);
implement_mul_div!(Angle, Angle::RADIAN, AngularMomentum, AngularMomentum::JOULE_SECOND_PER_RADIAN, Action, Action::JOULE_SECOND);
implement_mul_div!(Time, Time::SECOND, Energy, Energy::JOULE, Action, Action::JOULE_SECOND);
implement_mul_div!(ElectricCharge, ElectricCharge::COULOMB, MagneticFlux, MagneticFlux::WEBER, Action, Action::JOULE_SECOND);
implement_mul_div!(Mass, Mass::KILOGRAM, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND, Action, Action::JOULE_SECOND);
implement_mul_div!(Length, Length::METER, Momentum, Momentum::KILOGRAM_METER_PER_SECOND, Action, Action::JOULE_SECOND);

// [3, -1, 0, 0, 0, 0, 0, 0] SpecificVolume
implement_mul_div!(Molality, Molality::MOLE_PER_KILOGRAM, MolarVolume, MolarVolume::CUBIC_METER_PER_MOLE, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM);
implement_mul_div!(SpecificLength, SpecificLength::METER_PER_KILOGRAM, Area, Area::SQUARE_METER, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM);
implement_mul_div!(Length, Length::METER, MassAttenuationCoefficient, MassAttenuationCoefficient::SQUARE_METER_PER_KILOGRAM, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM);

// [3, 0, -2, 0, 0, 0, 0, 0] StandardGravitationalParameter
implement_mul_div!(Frequency, Frequency::HERTZ, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND, StandardGravitationalParameter, StandardGravitationalParameter::CUBIC_METER_PER_SECOND_SQUARED);
implement_mul_div!(Mass, Mass::KILOGRAM, GravitationalConstantDimension, GravitationalConstantDimension::CUBIC_METER_PER_KILOGRAM_SECOND_SQUARED, StandardGravitationalParameter, StandardGravitationalParameter::CUBIC_METER_PER_SECOND_SQUARED);
implement_mul_div!(Acceleration, Acceleration::METER_PER_SECOND_SQUARED, Area, Area::SQUARE_METER, StandardGravitationalParameter, StandardGravitationalParameter::CUBIC_METER_PER_SECOND_SQUARED);
implement_mul_div!(Length, Length::METER, SpecificEnergy, SpecificEnergy::JOULE_PER_KILOGRAM, StandardGravitationalParameter, StandardGravitationalParameter::CUBIC_METER_PER_SECOND_SQUARED);

// [3, 0, -1, 0, 0, 0, 0, 0] VolumetricFlowRate
implement_mul_div!(Frequency, Frequency::HERTZ, Volume, Volume::CUBIC_METER, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND);
implement_mul_div!(CatalyticActivity, CatalyticActivity::KATAL, MolarVolume, MolarVolume::CUBIC_METER_PER_MOLE, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND);
implement_mul_div!(ElectricCurrent, ElectricCurrent::AMPERE, HallCoefficient, HallCoefficient::CUBIC_METER_PER_COULOMB, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND);
implement_mul_div!(Time, Time::SECOND, StandardGravitationalParameter, StandardGravitationalParameter::CUBIC_METER_PER_SECOND_SQUARED, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND);
implement_mul_div!(MassFlowRate, MassFlowRate::KILOGRAM_PER_SECOND, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND);
implement_mul_div!(Velocity, Velocity::METER_PER_SECOND, Area, Area::SQUARE_METER, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND);
implement_mul_div!(Length, Length::METER, KinematicViscosity, KinematicViscosity::SQUARE_METER_PER_SECOND, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND);

// [3, 0, 0, 0, 0, -1, 0, 0] MolarVolume
implement_mul_div!(MolarMass, MolarMass::KILOGRAM_PER_MOLE, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM, MolarVolume, MolarVolume::CUBIC_METER_PER_MOLE);
implement_mul_div!(Length, Length::METER, MolarAttenuationCoefficient, MolarAttenuationCoefficient::SQUARE_METER_PER_MOLE, MolarVolume, MolarVolume::CUBIC_METER_PER_MOLE);

// [3, 0, 0, 0, 0, 0, 0, 0] Volume
implement_mul_div!(Wavenumber, Wavenumber::RECIPROCAL_METER, SecondMomentOfArea, SecondMomentOfArea::METER_TO_THE_FOURTH, Volume, Volume::CUBIC_METER);
implement_mul_div!(AmountOfSubstance, AmountOfSubstance::MOLE, MolarVolume, MolarVolume::CUBIC_METER_PER_MOLE, Volume, Volume::CUBIC_METER);
implement_mul_div!(Time, Time::SECOND, VolumetricFlowRate, VolumetricFlowRate::CUBIC_METER_PER_SECOND, Volume, Volume::CUBIC_METER);
implement_mul_div!(ElectricCharge, ElectricCharge::COULOMB, HallCoefficient, HallCoefficient::CUBIC_METER_PER_COULOMB, Volume, Volume::CUBIC_METER);
implement_mul_div!(Mass, Mass::KILOGRAM, SpecificVolume, SpecificVolume::CUBIC_METER_PER_KILOGRAM, Volume, Volume::CUBIC_METER);
implement_mul_div!(Length, Length::METER, Area, Area::SQUARE_METER, Volume, Volume::CUBIC_METER);

// [3, 1, -3, -2, 0, 0, 0, 0] ElectricalResistivity
implement_mul_div!(MagneticFluxDensity, MagneticFluxDensity::TESLA, HallCoefficient, HallCoefficient::CUBIC_METER_PER_COULOMB, ElectricalResistivity, ElectricalResistivity::OHM_METER);
implement_mul_div!(Length, Length::METER, ElectricalResistance, ElectricalResistance::OHM, ElectricalResistivity, ElectricalResistivity::OHM_METER);

// [3, 1, -3, -1, 0, 0, 0, 0] ElectricFlux
implement_mul_div!(Frequency, Frequency::HERTZ, MagneticPoleMoment, MagneticPoleMoment::WEBER_METER, ElectricFlux, ElectricFlux::VOLT_METER);
implement_mul_div!(ElectricCurrent, ElectricCurrent::AMPERE, ElectricalResistivity, ElectricalResistivity::OHM_METER, ElectricFlux, ElectricFlux::VOLT_METER);
implement_mul_div!(Length, Length::METER, ElectricPotential, ElectricPotential::VOLT, ElectricFlux, ElectricFlux::VOLT_METER);
implement_mul_div!(ElectricFieldStrength, ElectricFieldStrength::VOLT_PER_METER, Area, Area::SQUARE_METER, ElectricFlux, ElectricFlux::VOLT_METER);

// [3, 1, -2, -1, 0, 0, 0, 0] MagneticPoleMoment
implement_mul_div!(Time, Time::SECOND, ElectricFlux, ElectricFlux::VOLT_METER, MagneticPoleMoment, MagneticPoleMoment::WEBER_METER);
implement_mul_div!(MagneticFluxDensity, MagneticFluxDensity::TESLA, Volume, Volume::CUBIC_METER, MagneticPoleMoment, MagneticPoleMoment::WEBER_METER);
implement_mul_div!(Length, Length::METER, MagneticFlux, MagneticFlux::WEBER, MagneticPoleMoment, MagneticPoleMoment::WEBER_METER);
implement_mul_div!(MagneticPermeability, MagneticPermeability::HENRY_PER_METER, MagneticDipoleMoment, MagneticDipoleMoment::AMPERE_SQUARE_METER, MagneticPoleMoment, MagneticPoleMoment::WEBER_METER);
implement_mul_div!(MagneticVectorPotential, MagneticVectorPotential::WEBER_PER_METER, Area, Area::SQUARE_METER, MagneticPoleMoment, MagneticPoleMoment::WEBER_METER);

// [3, 1, -2, 0, 0, 0, 0, 0] FlexuralRigidity
implement_mul_div!(Pressure, Pressure::PASCAL, SecondMomentOfArea, SecondMomentOfArea::METER_TO_THE_FOURTH, FlexuralRigidity, FlexuralRigidity::NEWTON_SQUARE_METER);
implement_mul_div!(SurfaceTension, SurfaceTension::NEWTON_PER_METER, Volume, Volume::CUBIC_METER, FlexuralRigidity, FlexuralRigidity::NEWTON_SQUARE_METER);
implement_mul_div!(Length, Length::METER, Energy, Energy::JOULE, FlexuralRigidity, FlexuralRigidity::NEWTON_SQUARE_METER);
implement_mul_div!(Force, Force::NEWTON, Area, Area::SQUARE_METER, FlexuralRigidity, FlexuralRigidity::NEWTON_SQUARE_METER);

// [4, 0, 0, 0, 0, 0, 0, 0] SecondMomentOfArea
implement_mul_div!(Length, Length::METER, Volume, Volume::CUBIC_METER, SecondMomentOfArea, SecondMomentOfArea::METER_TO_THE_FOURTH);
implement_mul_div!(Area, Area::SQUARE_METER, SecondMomentOfArea, SecondMomentOfArea::METER_TO_THE_FOURTH);

// [6, 0, 0, 0, 0, 0, 0, 0] WarpingConstant
implement_mul_div!(Area, Area::SQUARE_METER, SecondMomentOfArea, SecondMomentOfArea::METER_TO_THE_FOURTH, WarpingConstant, WarpingConstant::METER_TO_THE_SIXTH);
implement_mul_div!(Volume, Volume::CUBIC_METER, WarpingConstant, WarpingConstant::METER_TO_THE_SIXTH);
