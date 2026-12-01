//! Thunderbolt 3 Alt Mode discovery objects, carried with the Intel SVID [`TBT_SVID`].
//!
//! The Thunderbolt 3 compatibility modes are defined by the USB4
//! specification, not by USB PD. The field positions here follow the Linux
//! kernel's `include/linux/usb/typec_tbt.h`.
use proc_bitfield::bitfield;

/// Intel's USB vendor ID, the SVID of the Thunderbolt 3 Alt Mode.
pub const TBT_SVID: u16 = 0x8087;

/// The value of the low 16 bits of a Thunderbolt 3 mode VDO.
pub const TBT_MODE: u16 = 0x0001;

wire_enum! {
    /// Cable Speed field of the [`ThunderboltCableModeVdo`].
    pub enum ThunderboltCableSpeed {
        /// A USB 3.2 Gen 1 cable.
        Usb32Gen1 = 0b001,
        /// A passive USB 3.2 Gen 2 cable: Thunderbolt at 10 Gb/s.
        Usb32Gen2Passive = 0b010,
        /// Thunderbolt at 10 and 20 Gb/s.
        Gbps10And20 = 0b011,
    }
}

wire_enum! {
    /// TBT Rounded Support field of the [`ThunderboltCableModeVdo`].
    pub enum ThunderboltRoundedSupport {
        /// Thunderbolt 3 Gen 3, non-rounded frequencies only.
        Gen3NonRounded = 0b00,
        /// Thunderbolt 3 Gen 3 and Gen 4, rounded and non-rounded frequencies.
        Gen3Gen4RoundedAndNonRounded = 0b01,
    }
}

bitfield! {
    /// The Thunderbolt 3 mode VDO a cable plug returns to Discover Modes (SOP').
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct ThunderboltCableModeVdo(pub u32): Debug, FromStorage, IntoStorage {
        /// [`TBT_MODE`] for the Thunderbolt 3 mode.
        pub tbt_mode: u16 @ 0..=15,
        /// Cable Speed.
        pub cable_speed: u8 [ThunderboltCableSpeed] @ 16..=18,
        /// TBT Rounded Support.
        pub rounded_support: u8 [ThunderboltRoundedSupport] @ 19..=20,
        /// An optical cable.
        pub optical: bool @ 21,
        /// The active cable contains re-timers (otherwise re-drivers).
        pub retimer: bool @ 22,
        /// The cable's link training is unidirectional (otherwise bidirectional).
        pub unidirectional_link_training: bool @ 23,
        /// An active cable (otherwise passive).
        pub active: bool @ 25,
    }
}

bitfield! {
    /// The Thunderbolt 3 mode VDO a port partner returns to Discover Modes (SOP).
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct ThunderboltDeviceModeVdo(pub u32): Debug, FromStorage, IntoStorage {
        /// [`TBT_MODE`] for the Thunderbolt 3 mode.
        pub tbt_mode: u16 @ 0..=15,
        /// A Thunderbolt 3 adapter (otherwise a legacy Thunderbolt adapter).
        pub tbt3_adapter: bool @ 16,
        /// Intel-specific bit 0.
        pub intel_specific_b0: bool @ 26,
        /// Vendor-specific bit 0.
        pub vendor_specific_b0: bool @ 30,
        /// Vendor-specific bit 1.
        pub vendor_specific_b1: bool @ 31,
    }
}

vdo_to_bytes!(ThunderboltCableModeVdo, ThunderboltDeviceModeVdo);
