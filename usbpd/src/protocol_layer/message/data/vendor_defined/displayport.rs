//! DisplayPort Alt Mode objects carried in structured VDMs with the [`DPTC_SID`](super::DPTC_SID).
use proc_bitfield::bitfield;

wire_enum! {
    /// DisplayPort SVID-specific commands, carried as
    /// [`VdmCommand::SvidSpecific`](super::VdmCommand::SvidSpecific) with the
    /// [`DPTC_SID`](super::DPTC_SID).
    pub enum DisplayPortCommand {
        /// DisplayPort Status Update.
        StatusUpdate = 0x10,
        /// DisplayPort Configure.
        Configure = 0x11,
    }
}

bitfield! {
    /// DisplayPort Capabilities, the mode VDO of the DisplayPort Alt Mode.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct DisplayPortCapabilities(pub u32): Debug, FromStorage, IntoStorage {
        /// UFP_D Pin Assignments Supported
        pub ufp_d_pin_assignments: u8 @ 16..=23,
        /// DFP_D Pin Assignments Supported
        pub dfp_d_pin_assignments: u8 @ 8..=15,
        /// USB r2.0 Signalling Not Used
        pub usb20_signalling_not_used: bool @ 7,
        /// Receptacle Indication
        pub receptacle_indication: bool @ 6,
        /// Signalling for Transport of DisplayPort Protocol
        pub signaling_rate: u8 @ 2..=5,
        /// Port Capability
        pub capability: u8 @ 0..=1,
    }
}

vdo_to_bytes!(DisplayPortCapabilities);
