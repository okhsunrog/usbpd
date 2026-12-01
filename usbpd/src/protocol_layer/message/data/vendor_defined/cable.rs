//! Cable plug and VPD product type VDOs of a Discover Identity ACK, per PD 3.2
//! Sec. 6.4.4.3.1.6, 6.4.4.3.1.7 and 6.4.4.3.1.9.
use proc_bitfield::bitfield;
use uom::si::electric_current::ampere;
use uom::si::electric_potential::volt;

use super::UsbHighestSpeed;
use crate::units::{ElectricCurrent, ElectricPotential};

wire_enum! {
    /// USB Type-C plug to USB Type-C/Captive field of the cable VDOs.
    ///
    /// Tells what is at the other end of the cable from the USB Type-C plug.
    pub enum CableAssembly {
        /// Another USB Type-C plug: a detachable cable.
        TypeCToTypeC = 0b10,
        /// A captive cable.
        Captive = 0b11,
    }
}

/// Cable Latency field of the cable VDOs, an approximation of the cable length.
///
/// The passive and active cable VDOs assign code 1000b differently, so the
/// field is decoded with [`from_passive_code`](Self::from_passive_code) or
/// [`from_active_code`](Self::from_active_code).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CableLatency {
    /// Under 10 ns, about 1 m.
    Under10ns,
    /// 10 ns to 20 ns, about 2 m.
    From10To20ns,
    /// 20 ns to 30 ns, about 3 m.
    From20To30ns,
    /// 30 ns to 40 ns, about 4 m.
    From30To40ns,
    /// 40 ns to 50 ns, about 5 m.
    From40To50ns,
    /// 50 ns to 60 ns, about 6 m.
    From50To60ns,
    /// 60 ns to 70 ns, about 7 m.
    From60To70ns,
    /// Over 70 ns, over about 7 m (passive cables only).
    Over70ns,
    /// 1000 ns, about 100 m (active cables only, e.g. optical).
    Ns1000,
    /// 2000 ns, about 200 m (active cables only).
    Ns2000,
    /// 3000 ns, about 300 m (active cables only).
    Ns3000,
    /// A code the specification reserves; the raw value is kept.
    Reserved(u8),
}

impl CableLatency {
    /// Decode the field of a [`PassiveCableVdo`], per PD 3.2 Table 6.41.
    pub fn from_passive_code(code: u8) -> Self {
        match code {
            0b1000 => Self::Over70ns,
            code => Self::from_common_code(code),
        }
    }

    /// Decode the field of an [`ActiveCableVdo1`], per PD 3.2 Table 6.42.
    ///
    /// The latency includes that of the cable's electronics.
    pub fn from_active_code(code: u8) -> Self {
        match code {
            0b1000 => Self::Ns1000,
            0b1001 => Self::Ns2000,
            0b1010 => Self::Ns3000,
            code => Self::from_common_code(code),
        }
    }

    fn from_common_code(code: u8) -> Self {
        match code {
            0b0001 => Self::Under10ns,
            0b0010 => Self::From10To20ns,
            0b0011 => Self::From20To30ns,
            0b0100 => Self::From30To40ns,
            0b0101 => Self::From40To50ns,
            0b0110 => Self::From50To60ns,
            0b0111 => Self::From60To70ns,
            code => Self::Reserved(code),
        }
    }

    /// The four-bit code.
    pub fn code(self) -> u8 {
        match self {
            Self::Under10ns => 0b0001,
            Self::From10To20ns => 0b0010,
            Self::From20To30ns => 0b0011,
            Self::From30To40ns => 0b0100,
            Self::From40To50ns => 0b0101,
            Self::From50To60ns => 0b0110,
            Self::From60To70ns => 0b0111,
            Self::Over70ns | Self::Ns1000 => 0b1000,
            Self::Ns2000 => 0b1001,
            Self::Ns3000 => 0b1010,
            Self::Reserved(code) => code,
        }
    }
}

/// Maximum VBUS Voltage field of the cable and VPD VDOs, as encoded.
///
/// The 30 V and 40 V codes are deprecated and, like every value in a
/// [`VpdVdo`] other than 20 V, Shall be interpreted as 20 V; the VDOs'
/// `effective_max_vbus_voltage` methods apply that rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MaxVbusVoltage {
    /// 20 V.
    V20,
    /// 30 V, deprecated.
    V30,
    /// 40 V, deprecated.
    V40,
    /// 50 V.
    V50,
}

impl From<u8> for MaxVbusVoltage {
    /// Decode the two-bit field; higher bits are ignored.
    fn from(code: u8) -> Self {
        match code & 0b11 {
            0b00 => Self::V20,
            0b01 => Self::V30,
            0b10 => Self::V40,
            _ => Self::V50,
        }
    }
}

impl From<MaxVbusVoltage> for u8 {
    fn from(value: MaxVbusVoltage) -> Self {
        match value {
            MaxVbusVoltage::V20 => 0b00,
            MaxVbusVoltage::V30 => 0b01,
            MaxVbusVoltage::V40 => 0b10,
            MaxVbusVoltage::V50 => 0b11,
        }
    }
}

impl MaxVbusVoltage {
    /// The voltage the code names, including the deprecated ones.
    pub fn nominal(self) -> ElectricPotential {
        let volts = match self {
            Self::V20 => 20,
            Self::V30 => 30,
            Self::V40 => 40,
            Self::V50 => 50,
        };
        ElectricPotential::new::<volt>(volts)
    }

    /// The voltage a cable VDO's field means: the deprecated 30 V and 40 V
    /// codes count as 20 V, per PD 3.2 Sec. 6.4.4.3.1.6.8 and 6.4.4.3.1.7.8.
    pub fn for_cable(self) -> ElectricPotential {
        match self {
            Self::V50 => Self::V50.nominal(),
            _ => Self::V20.nominal(),
        }
    }
}

wire_enum! {
    /// VBUS Current Handling Capability field of the cable VDOs.
    pub enum VbusCurrentHandling {
        /// 3 A.
        A3 = 0b01,
        /// 5 A.
        A5 = 0b10,
    }
}

impl VbusCurrentHandling {
    /// The current, or `None` for a reserved code.
    pub fn current(self) -> Option<ElectricCurrent> {
        match self {
            Self::A3 => Some(ElectricCurrent::new::<ampere>(3)),
            Self::A5 => Some(ElectricCurrent::new::<ampere>(5)),
            Self::Reserved(_) => None,
        }
    }
}

wire_enum! {
    /// Cable Termination Type field of the [`PassiveCableVdo`].
    pub enum PassiveCableTermination {
        /// VCONN is only needed for the e-marker to answer Discover Identity.
        VconnNotRequired = 0b00,
        /// VCONN must stay applied to power a feature of the cable plug.
        VconnRequired = 0b01,
    }
}

wire_enum! {
    /// Cable Termination Type field of the [`ActiveCableVdo1`].
    pub enum ActiveCableTermination {
        /// One end active, one end passive, VCONN required.
        OneEndActive = 0b10,
        /// Both ends active, VCONN required.
        BothEndsActive = 0b11,
    }
}

bitfield! {
    /// Passive Cable VDO, per PD 3.2 Table 6.41.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct PassiveCableVdo(pub u32): Debug, FromStorage, IntoStorage {
        /// HW version assigned by the VID owner.
        pub hw_version: u8 @ 28..=31,
        /// Firmware version assigned by the VID owner.
        pub fw_version: u8 @ 24..=27,
        /// VDO Version; [`PassiveCableVdo::VERSION_1_0`] in PD 3.2.
        pub vdo_version: u8 @ 21..=23,
        /// What is at the other end of the cable.
        pub cable_assembly: u8 [CableAssembly] @ 18..=19,
        /// The cable is designed to carry 48 V at 5 A (EPR).
        pub epr_capable: bool @ 17,
        /// Raw Cable Latency code; see [`cable_latency`](Self::cable_latency).
        pub cable_latency_code: u8 @ 13..=16,
        /// Cable Termination Type.
        pub termination: u8 [PassiveCableTermination] @ 11..=12,
        /// Maximum VBUS Voltage as encoded; see
        /// [`effective_max_vbus_voltage`](Self::effective_max_vbus_voltage).
        pub max_vbus_voltage: u8 [MaxVbusVoltage] @ 9..=10,
        /// VBUS Current Handling Capability.
        pub vbus_current: u8 [VbusCurrentHandling] @ 5..=6,
        /// USB Highest Speed.
        pub usb_highest_speed: u8 [UsbHighestSpeed] @ 0..=2,
    }
}

impl PassiveCableVdo {
    /// Passive Cable VDO Version 1.0, defined by PD 3.2.
    pub const VERSION_1_0: u8 = 0b000;
    /// The versions [`DiscoverIdentityAck::parse`](super::DiscoverIdentityAck::parse) decodes with this layout.
    pub const SUPPORTED_VERSIONS: &'static [u8] = &[Self::VERSION_1_0];

    /// Cable Latency.
    pub fn cable_latency(&self) -> CableLatency {
        CableLatency::from_passive_code(self.cable_latency_code())
    }

    /// Set the Cable Latency.
    pub fn with_cable_latency(self, latency: CableLatency) -> Self {
        self.with_cable_latency_code(latency.code())
    }

    /// The highest Fixed Supply voltage that may be negotiated over the
    /// cable: 20 V or 50 V, counting the deprecated codes as 20 V.
    pub fn effective_max_vbus_voltage(&self) -> ElectricPotential {
        self.max_vbus_voltage().for_cable()
    }

    /// The VBUS current the cable carries, or `None` for a reserved code.
    pub fn max_vbus_current(&self) -> Option<ElectricCurrent> {
        self.vbus_current().current()
    }

    /// The VBUS current to assume: the rated current, or 3 A, the default
    /// current carrying capability of a USB Type-C cable (PD 3.2
    /// Sec. 2.5.1), for a reserved code.
    pub fn assumed_max_vbus_current(&self) -> ElectricCurrent {
        self.max_vbus_current()
            .unwrap_or_else(|| ElectricCurrent::new::<ampere>(3))
    }
}

bit_enum! {
    /// SBU Type field of the [`ActiveCableVdo1`].
    pub enum SbuType {
        /// The SBU wires are passive.
        Passive = 0,
        /// The SBU wires are active (e.g. digital).
        Active = 1,
    }
}

bitfield! {
    /// Active Cable VDO 1, per PD 3.2 Table 6.42.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct ActiveCableVdo1(pub u32): Debug, FromStorage, IntoStorage {
        /// HW version assigned by the VID owner.
        pub hw_version: u8 @ 28..=31,
        /// Firmware version assigned by the VID owner.
        pub fw_version: u8 @ 24..=27,
        /// VDO Version; [`ActiveCableVdo1::VERSION_1_0`] in PD 3.2.
        pub vdo_version: u8 @ 21..=23,
        /// What is at the other end of the cable.
        pub cable_assembly: u8 [CableAssembly] @ 18..=19,
        /// The cable is designed to carry 48 V at 5 A (EPR).
        pub epr_capable: bool @ 17,
        /// Raw Cable Latency code; see [`cable_latency`](Self::cable_latency).
        pub cable_latency_code: u8 @ 13..=16,
        /// Cable Termination Type.
        pub termination: u8 [ActiveCableTermination] @ 11..=12,
        /// Maximum VBUS Voltage as encoded; see
        /// [`effective_max_vbus_voltage`](Self::effective_max_vbus_voltage).
        pub max_vbus_voltage: u8 [MaxVbusVoltage] @ 9..=10,
        /// The SBU connections are *not* supported (the bit is inverted:
        /// 0 means supported).
        pub sbu_not_supported: bool @ 8,
        /// SBU Type; ignored when the SBUs are not supported.
        pub sbu_type: bool [SbuType] @ 7,
        /// VBUS Current Handling Capability; valid only when
        /// [`vbus_through_cable`](Self::vbus_through_cable).
        pub vbus_current: u8 [VbusCurrentHandling] @ 5..=6,
        /// The cable has an end-to-end VBUS wire.
        pub vbus_through_cable: bool @ 4,
        /// One of the plugs also answers SOP''.
        pub sop_double_prime_controller_present: bool @ 3,
        /// USB Highest Speed.
        pub usb_highest_speed: u8 [UsbHighestSpeed] @ 0..=2,
    }
}

impl ActiveCableVdo1 {
    /// Active Cable VDO 1 Version 1.0, as PD 3.2 V1.1 lists it.
    pub const VERSION_1_0: u8 = 0b000;
    /// Active Cable VDO 1 Version 1.3, which PD 3.0 and 3.1 cables send. It
    /// has the same layout and also requires Active Cable VDO 2.
    pub const VERSION_1_3: u8 = 0b011;
    /// The versions [`DiscoverIdentityAck::parse`](super::DiscoverIdentityAck::parse) decodes with this layout.
    pub const SUPPORTED_VERSIONS: &'static [u8] = &[Self::VERSION_1_0, Self::VERSION_1_3];

    /// Cable Latency, including the cable's electronics.
    pub fn cable_latency(&self) -> CableLatency {
        CableLatency::from_active_code(self.cable_latency_code())
    }

    /// Set the Cable Latency.
    pub fn with_cable_latency(self, latency: CableLatency) -> Self {
        self.with_cable_latency_code(latency.code())
    }

    /// The highest voltage that may be negotiated over the cable: 20 V or
    /// 50 V, counting the deprecated codes as 20 V.
    pub fn effective_max_vbus_voltage(&self) -> ElectricPotential {
        self.max_vbus_voltage().for_cable()
    }

    /// The VBUS current the cable carries: `None` when it has no VBUS wire
    /// or the code is reserved.
    pub fn max_vbus_current(&self) -> Option<ElectricCurrent> {
        if self.vbus_through_cable() {
            self.vbus_current().current()
        } else {
            None
        }
    }
}

wire_enum! {
    /// U3/CLd Power field of the [`ActiveCableVdo2`]: the cable's consumption
    /// in USB 3.2 U3 or USB4 CLd.
    pub enum U3CldPower {
        /// Over 10 mW.
        Over10mW = 0b000,
        /// 5 mW to 10 mW.
        From5To10mW = 0b001,
        /// 1 mW to 5 mW.
        From1To5mW = 0b010,
        /// 0.5 mW to 1 mW.
        From0_5To1mW = 0b011,
        /// 0.2 mW to 0.5 mW.
        From0_2To0_5mW = 0b100,
        /// 50 µW to 200 µW.
        From50To200uW = 0b101,
        /// Under 50 µW.
        Under50uW = 0b110,
    }
}

bit_enum! {
    /// Physical connection field of the [`ActiveCableVdo2`].
    pub enum PhysicalConnection {
        /// Copper between the active elements.
        Copper = 0,
        /// Optical between the active elements.
        Optical = 1,
    }
}

bit_enum! {
    /// Active element field of the [`ActiveCableVdo2`].
    pub enum ActiveElement {
        /// Active re-driver.
        Redriver = 0,
        /// Active re-timer.
        Retimer = 1,
    }
}

bitfield! {
    /// Active Cable VDO 2, per PD 3.2 Table 6.43.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct ActiveCableVdo2(pub u32): Debug, FromStorage, IntoStorage {
        /// Maximum internal operating temperature in °C.
        pub max_operating_temperature_celsius: u8 @ 24..=31,
        /// Temperature in °C at which the plug shuts down its active signalling.
        pub shutdown_temperature_celsius: u8 @ 16..=23,
        /// Consumption in USB 3.2 U3 or USB4 CLd.
        pub u3_cld_power: u8 [U3CldPower] @ 12..=14,
        /// U3 to U0 goes through U3S (otherwise directly).
        pub u3_to_u0_through_u3s: bool @ 11,
        /// Copper or optical connection between the active elements.
        pub physical_connection: bool [PhysicalConnection] @ 10,
        /// Re-driver or re-timer.
        pub active_element: bool [ActiveElement] @ 9,
        /// USB4 is *not* supported (the bit is inverted: 0 means supported).
        pub usb4_not_supported: bool @ 8,
        /// USB 2.0 hub hops the cable consumes; zero without USB 2.0.
        pub usb2_hub_hops_consumed: u8 @ 6..=7,
        /// USB 2.0 is *not* supported (the bit is inverted: 0 means supported).
        pub usb2_not_supported: bool @ 5,
        /// USB 3.2 SuperSpeed is *not* supported (the bit is inverted: 0 means supported).
        pub usb32_not_supported: bool @ 4,
        /// Two USB lanes (otherwise one).
        pub two_lanes: bool @ 3,
        /// An optically isolated active cable.
        pub optically_isolated: bool @ 2,
        /// USB4 asymmetric mode supported.
        pub usb4_asymmetric_mode: bool @ 1,
        /// Gen 2 or higher signalling (otherwise Gen 1); the exact Gen is in
        /// [`ActiveCableVdo1::usb_highest_speed`].
        pub gen2_or_higher: bool @ 0,
    }
}

bitfield! {
    /// VCONN Powered USB Device VDO, per PD 3.2 Table 6.44.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct VpdVdo(pub u32): Debug, FromStorage, IntoStorage {
        /// HW version assigned by the VID owner.
        pub hw_version: u8 @ 28..=31,
        /// Firmware version assigned by the VID owner.
        pub fw_version: u8 @ 24..=27,
        /// VDO Version; [`VpdVdo::VERSION_1_0`] in PD 3.2.
        pub vdo_version: u8 @ 21..=23,
        /// Maximum VBUS Voltage as encoded; every value but 20 V is
        /// deprecated, see [`effective_max_vbus_voltage`](Self::effective_max_vbus_voltage).
        pub max_vbus_voltage: u8 [MaxVbusVoltage] @ 15..=16,
        /// Charge-through current is 5 A (otherwise 3 A); valid only with
        /// [`charge_through_support`](Self::charge_through_support).
        pub charge_through_5a: bool @ 14,
        /// Raw VBUS impedance in 2 mΩ steps; see [`vbus_impedance_milliohms`](Self::vbus_impedance_milliohms).
        pub vbus_impedance: u8 @ 7..=12,
        /// Raw ground impedance in 1 mΩ steps; see [`ground_impedance_milliohms`](Self::ground_impedance_milliohms).
        pub ground_impedance: u8 @ 1..=6,
        /// The VPD supports charge-through.
        pub charge_through_support: bool @ 0,
    }
}

impl VpdVdo {
    /// VPD VDO Version 1.0, defined by PD 3.2.
    pub const VERSION_1_0: u8 = 0b000;
    /// The versions [`DiscoverIdentityAck::parse`](super::DiscoverIdentityAck::parse) decodes with this layout.
    pub const SUPPORTED_VERSIONS: &'static [u8] = &[Self::VERSION_1_0];

    /// The highest voltage a sink may negotiate through the VPD: always
    /// 20 V, since PD 3.2 deprecates every other code.
    pub fn effective_max_vbus_voltage(&self) -> ElectricPotential {
        MaxVbusVoltage::V20.nominal()
    }

    /// The charge-through current, or `None` without charge-through support.
    pub fn charge_through_current(&self) -> Option<ElectricCurrent> {
        self.charge_through_support()
            .then(|| ElectricCurrent::new::<ampere>(if self.charge_through_5a() { 5 } else { 3 }))
    }

    /// The VBUS impedance the VPD adds in series, in mΩ, or `None` without
    /// charge-through support.
    pub fn vbus_impedance_milliohms(&self) -> Option<u16> {
        self.charge_through_support()
            .then(|| u16::from(self.vbus_impedance()) * 2)
    }

    /// The ground impedance the VPD adds in series, in mΩ, or `None` without
    /// charge-through support.
    pub fn ground_impedance_milliohms(&self) -> Option<u16> {
        self.charge_through_support()
            .then(|| u16::from(self.ground_impedance()))
    }
}

vdo_to_bytes!(PassiveCableVdo, ActiveCableVdo1, ActiveCableVdo2, VpdVdo);
