//! DisplayPort Alt Mode objects carried in structured VDMs with the [`DPTC_SID`](super::DPTC_SID).
//!
//! The DisplayPort Alt Mode is defined by VESA, not by USB PD. The field
//! positions here follow the Linux kernel's `include/linux/usb/typec_dp.h`.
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

wire_enum! {
    /// Port Capability field of [`DisplayPortCapabilities`].
    pub enum DisplayPortCapability {
        /// UFP_D capable (a sink, such as a monitor or an adapter).
        UfpD = 0b01,
        /// DFP_D capable (a source, such as a laptop).
        DfpD = 0b10,
        /// Both UFP_D and DFP_D capable.
        UfpDAndDfpD = 0b11,
    }
}

wire_enum! {
    /// Cable type reported in [`DisplayPortCapabilities`] and [`DisplayPortConfigure`] (DPAM 2.1).
    pub enum DisplayPortCableType {
        /// A passive cable.
        Passive = 0b00,
        /// An active cable with re-timers.
        Retimer = 0b01,
        /// An active cable with re-drivers.
        Redriver = 0b10,
        /// An optical cable.
        Optical = 0b11,
    }
}

/// A DisplayPort pin assignment mask: bit 0 is assignment A, bit 5 is F.
///
/// Assignments A, B and F were deprecated by DisplayPort Alt Mode 1.0b.
pub fn pin_assignments(mask: u8) -> impl Iterator<Item = char> {
    (0..6u8)
        .filter(move |bit| mask & 1 << bit != 0)
        .map(|bit| char::from(b'A' + bit))
}

bitfield! {
    /// DisplayPort Capabilities, the mode VDO of the DisplayPort Alt Mode in a Discover Modes ACK.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct DisplayPortCapabilities(pub u32): Debug, FromStorage, IntoStorage {
        /// DPAM version 2.1 or later when set.
        pub dpam_2_1: bool @ 30,
        /// Active cable type (DPAM 2.1).
        pub cable_type: u8 [DisplayPortCableType] @ 28..=29,
        /// UHBR13.5 supported (DPAM 2.1).
        pub uhbr13_5: bool @ 26,
        /// UFP_D pin assignments supported; see [`pin_assignments`].
        pub ufp_d_pin_assignments: u8 @ 16..=23,
        /// DFP_D pin assignments supported; see [`pin_assignments`].
        pub dfp_d_pin_assignments: u8 @ 8..=15,
        /// USB 2.0 signalling not used.
        pub usb20_signalling_not_used: bool @ 7,
        /// The port is a receptacle (otherwise a captive plug).
        pub receptacle_indication: bool @ 6,
        /// Signalling for transport of the DisplayPort protocol, a bit mask
        /// (bit 0: DP 1.3 rates up to HBR3).
        pub signaling_rate: u8 @ 2..=5,
        /// Port Capability.
        pub capability: u8 [DisplayPortCapability] @ 0..=1,
    }
}

wire_enum! {
    /// Connected field of [`DisplayPortStatus`]: which DisplayPort role is connected.
    pub enum DisplayPortConnection {
        /// Neither adapter nor receptacle connected, or the mode is disabled.
        Disabled = 0b00,
        /// A DFP_D is connected.
        DfpD = 0b01,
        /// A UFP_D is connected.
        UfpD = 0b10,
        /// Both are connected.
        Both = 0b11,
    }
}

bitfield! {
    /// DisplayPort Status, the VDO of Status Update and Attention.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct DisplayPortStatus(pub u32): Debug, FromStorage, IntoStorage {
        /// An IRQ_HPD event.
        pub irq_hpd: bool @ 8,
        /// The HPD state is high.
        pub hpd_high: bool @ 7,
        /// A request to exit DisplayPort mode.
        pub exit_dp_mode_request: bool @ 6,
        /// A request to switch to USB configuration.
        pub usb_configuration_request: bool @ 5,
        /// Multi-function (DisplayPort and USB) preferred.
        pub multi_function_preferred: bool @ 4,
        /// The DisplayPort functionality is enabled.
        pub enabled: bool @ 3,
        /// The adapter is in a low-power state.
        pub power_low: bool @ 2,
        /// The connected DisplayPort role.
        pub connection: u8 [DisplayPortConnection] @ 0..=1,
    }
}

wire_enum! {
    /// Select Configuration field of [`DisplayPortConfigure`].
    pub enum DisplayPortConfiguration {
        /// Set the configuration for USB.
        Usb = 0b00,
        /// Set the UFP_U as a DFP_D.
        UfpUAsDfpD = 0b01,
        /// Set the UFP_U as a UFP_D.
        UfpUAsUfpD = 0b10,
    }
}

bitfield! {
    /// DisplayPort Configure, the VDO of the Configure command.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct DisplayPortConfigure(pub u32): Debug, FromStorage, IntoStorage {
        /// DPAM version 2.1 or later when set.
        pub dpam_2_1: bool @ 30,
        /// Cable type (DPAM 2.1).
        pub cable_type: u8 [DisplayPortCableType] @ 28..=29,
        /// UHBR13.5 used (DPAM 2.1).
        pub uhbr13_5: bool @ 26,
        /// The pin assignment to configure; see [`pin_assignments`].
        pub pin_assignment: u8 @ 8..=15,
        /// Signalling for transport of the DisplayPort protocol.
        pub signaling_rate: u8 @ 2..=5,
        /// Select Configuration.
        pub configuration: u8 [DisplayPortConfiguration] @ 0..=1,
    }
}

impl DisplayPortCapabilities {
    /// The pin assignments the port supports as a UFP_D. A receptacle lists
    /// them in the UFP_D field, a captive plug (such as an adapter) in the
    /// DFP_D field, as the Linux kernel's `DP_CAP_PIN_ASSIGN_UFP_D` reads them.
    pub fn effective_ufp_d_pins(&self) -> u8 {
        if self.receptacle_indication() {
            self.ufp_d_pin_assignments()
        } else {
            self.dfp_d_pin_assignments()
        }
    }

    /// The pin assignments the port supports as a DFP_D, with the same
    /// receptacle rule as [`effective_ufp_d_pins`](Self::effective_ufp_d_pins).
    pub fn effective_dfp_d_pins(&self) -> u8 {
        if self.receptacle_indication() {
            self.dfp_d_pin_assignments()
        } else {
            self.ufp_d_pin_assignments()
        }
    }
}

vdo_to_bytes!(DisplayPortCapabilities, DisplayPortStatus, DisplayPortConfigure);
