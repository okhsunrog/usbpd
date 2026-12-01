//! Vendor defined messages (VDM), per PD 3.2 Sec. 6.4.4.
//!
//! A `Vendor_Defined` message carries a [`VdmHeader`] followed by up to six
//! vendor data objects (VDOs). Structured VDMs use the header's command
//! fields; the USB PD standard commands with the [`PD_SID`] are described in
//! PD 3.2 Sec. 6.4.4.3.
//!
//! The answer to Discover Identity is decoded by [`DiscoverIdentityAck`], with
//! the identity VDOs in this module ([`IdHeaderVdo`], [`CertStatVdo`],
//! [`ProductVdo`]) and the product type VDOs ([`UfpVdo`], [`DfpVdo`],
//! [`PassiveCableVdo`], [`ActiveCableVdo1`], [`ActiveCableVdo2`], [`VpdVdo`]).
//!
//! Decoding never panics: a field value the specification reserves decodes to
//! a `Reserved` variant, so messages from non-compliant or newer partners can
//! be inspected safely.

use byteorder::{ByteOrder, LittleEndian};
use proc_bitfield::bitfield;

/// Declares an enum decoded from a bit field.
///
/// Every listed code maps to its variant and any other code to
/// `Reserved(code)`, so the conversion from `u8` is total and round-trips.
macro_rules! wire_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $( $(#[$variant_meta:meta])* $variant:ident = $code:literal, )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "defmt", derive(defmt::Format))]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub enum $name {
            $( $(#[$variant_meta])* $variant, )+
            /// A code the specification reserves; the raw value is kept.
            Reserved(u8),
        }

        impl From<u8> for $name {
            fn from(code: u8) -> Self {
                match code {
                    $( $code => Self::$variant, )+
                    other => Self::Reserved(other),
                }
            }
        }

        impl From<$name> for u8 {
            fn from(value: $name) -> Self {
                match value {
                    $( $name::$variant => $code, )+
                    $name::Reserved(code) => code,
                }
            }
        }
    };
}

/// Declares a two-variant enum stored in a single bit.
macro_rules! bit_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $(#[$clear_meta:meta])* $clear:ident = 0,
            $(#[$set_meta:meta])* $set:ident = 1,
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "defmt", derive(defmt::Format))]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub enum $name {
            $(#[$clear_meta])* $clear,
            $(#[$set_meta])* $set,
        }

        impl From<bool> for $name {
            fn from(bit: bool) -> Self {
                if bit { Self::$set } else { Self::$clear }
            }
        }

        impl From<$name> for bool {
            fn from(value: $name) -> Self {
                matches!(value, $name::$set)
            }
        }
    };
}

/// Adds `to_bytes` to VDO bitfield types.
macro_rules! vdo_to_bytes {
    ($($name:ident),+ $(,)?) => {
        $(
            impl $name {
                /// Write the object in wire order (little endian) to the first four bytes of `buf`.
                pub fn to_bytes(self, buf: &mut [u8]) {
                    <byteorder::LittleEndian as byteorder::ByteOrder>::write_u32(buf, self.0);
                }
            }
        )+
    };
}

mod cable;
mod discovery;
mod displayport;
mod identity;
#[cfg(test)]
mod tests;
mod thunderbolt;

pub use cable::*;
pub use discovery::*;
pub use displayport::*;
pub use identity::*;
pub use thunderbolt::*;

/// The Standard ID allocated to USB Power Delivery, per PD 3.2 Table 6.31.
///
/// Discover Identity and Discover SVIDs use it as their SVID.
pub const PD_SID: u16 = 0xFF00;

/// The Standard ID allocated to DisplayPort Alt Mode on USB Type-C
/// (`[DPTC2.1]`), per PD 3.2 Table 6.31.
pub const DPTC_SID: u16 = 0xFF01;

/// Any data object of a vendor defined message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum VendorDataObject {
    /// The VDM header, always the first object.
    VdmHeader(VdmHeader),
    /// ID Header VDO of a Discover Identity ACK.
    IdHeader(IdHeaderVdo),
    /// Cert Stat VDO of a Discover Identity ACK.
    CertStat(CertStatVdo),
    /// Product VDO of a Discover Identity ACK.
    Product(ProductVdo),
    /// UFP VDO of a Discover Identity ACK.
    Ufp(UfpVdo),
    /// DFP VDO of a Discover Identity ACK.
    Dfp(DfpVdo),
    /// Passive Cable VDO of a Discover Identity ACK.
    PassiveCable(PassiveCableVdo),
    /// Active Cable VDO 1 of a Discover Identity ACK.
    ActiveCable1(ActiveCableVdo1),
    /// Active Cable VDO 2 of a Discover Identity ACK.
    ActiveCable2(ActiveCableVdo2),
    /// VCONN Powered USB Device VDO of a Discover Identity ACK.
    Vpd(VpdVdo),
}

impl VendorDataObject {
    /// Write the object in wire order (little endian) to the first four bytes of `buf`.
    pub fn to_bytes(self, buf: &mut [u8]) {
        LittleEndian::write_u32(buf, self.into());
    }
}

impl From<VendorDataObject> for u32 {
    fn from(value: VendorDataObject) -> Self {
        match value {
            VendorDataObject::VdmHeader(object) => object.into(),
            VendorDataObject::IdHeader(object) => object.into(),
            VendorDataObject::CertStat(object) => object.into(),
            VendorDataObject::Product(object) => object.into(),
            VendorDataObject::Ufp(object) => object.into(),
            VendorDataObject::Dfp(object) => object.into(),
            VendorDataObject::PassiveCable(object) => object.into(),
            VendorDataObject::ActiveCable1(object) => object.into(),
            VendorDataObject::ActiveCable2(object) => object.into(),
            VendorDataObject::Vpd(object) => object.into(),
        }
    }
}

/// Command Type of a structured VDM, per PD 3.2 Table 6.29.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VdmCommandType {
    /// Request from the initiator.
    InitiatorREQ,
    /// Acknowledge response from the responder.
    ResponderACK,
    /// Negative acknowledge response from the responder.
    ResponderNAK,
    /// Busy response from the responder.
    ResponderBSY,
}

impl From<VdmCommandType> for u8 {
    fn from(value: VdmCommandType) -> Self {
        match value {
            VdmCommandType::InitiatorREQ => 0,
            VdmCommandType::ResponderACK => 1,
            VdmCommandType::ResponderNAK => 2,
            VdmCommandType::ResponderBSY => 3,
        }
    }
}

impl From<u8> for VdmCommandType {
    /// Decode the two-bit field; higher bits are ignored.
    fn from(value: u8) -> Self {
        match value & 0b11 {
            0 => VdmCommandType::InitiatorREQ,
            1 => VdmCommandType::ResponderACK,
            2 => VdmCommandType::ResponderNAK,
            _ => VdmCommandType::ResponderBSY,
        }
    }
}

/// Command of a structured VDM, per PD 3.2 Table 6.29.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VdmCommand {
    /// Discover Identity (1).
    DiscoverIdentity,
    /// Discover SVIDs (2).
    DiscoverSVIDS,
    /// Discover Modes (3).
    DiscoverModes,
    /// Enter Mode (4).
    EnterMode,
    /// Exit Mode (5).
    ExitMode,
    /// Attention (6).
    Attention,
    /// A command 16...31 whose meaning the SVID defines, such as the
    /// DisplayPort commands in [`DisplayPortCommand`].
    SvidSpecific(u8),
    /// A reserved command: 0, 7...15.
    Reserved(u8),
}

impl From<VdmCommand> for u8 {
    fn from(value: VdmCommand) -> Self {
        match value {
            VdmCommand::DiscoverIdentity => 0x1,
            VdmCommand::DiscoverSVIDS => 0x2,
            VdmCommand::DiscoverModes => 0x3,
            VdmCommand::EnterMode => 0x4,
            VdmCommand::ExitMode => 0x5,
            VdmCommand::Attention => 0x6,
            VdmCommand::SvidSpecific(command) | VdmCommand::Reserved(command) => command,
        }
    }
}

impl From<u8> for VdmCommand {
    fn from(value: u8) -> Self {
        match value {
            0x01 => VdmCommand::DiscoverIdentity,
            0x02 => VdmCommand::DiscoverSVIDS,
            0x03 => VdmCommand::DiscoverModes,
            0x04 => VdmCommand::EnterMode,
            0x05 => VdmCommand::ExitMode,
            0x06 => VdmCommand::Attention,
            0x10..=0x1F => VdmCommand::SvidSpecific(value),
            _ => VdmCommand::Reserved(value),
        }
    }
}

/// VDM Type bit of the VDM header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VdmType {
    /// Unstructured VDM, per PD 3.2 Table 6.28.
    Unstructured,
    /// Structured VDM, per PD 3.2 Table 6.29.
    Structured,
}

impl From<VdmType> for bool {
    fn from(value: VdmType) -> Self {
        match value {
            VdmType::Unstructured => false,
            VdmType::Structured => true,
        }
    }
}

impl From<bool> for VdmType {
    fn from(value: bool) -> Self {
        match value {
            true => VdmType::Structured,
            false => VdmType::Unstructured,
        }
    }
}

/// A VDM header, structured or unstructured according to its VDM Type bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VdmHeader {
    /// A structured VDM header.
    Structured(VdmHeaderStructured),
    /// An unstructured VDM header.
    Unstructured(VdmHeaderUnstructured),
}

impl VdmHeader {
    /// Write the header in wire order (little endian) to the first four bytes of `buf`.
    pub fn to_bytes(self, buf: &mut [u8]) {
        match self {
            VdmHeader::Structured(header) => header.to_bytes(buf),
            VdmHeader::Unstructured(header) => header.to_bytes(buf),
        }
    }

    /// The Standard or Vendor ID.
    pub fn svid(self) -> u16 {
        match self {
            VdmHeader::Structured(header) => header.standard_or_vid(),
            VdmHeader::Unstructured(header) => header.standard_or_vid(),
        }
    }
}

impl From<VdmHeader> for u32 {
    fn from(value: VdmHeader) -> Self {
        match value {
            VdmHeader::Structured(header) => header.into(),
            VdmHeader::Unstructured(header) => header.into(),
        }
    }
}

impl From<u32> for VdmHeader {
    fn from(value: u32) -> Self {
        let header = VdmHeaderRaw(value);
        match header.vdm_type() {
            VdmType::Structured => VdmHeader::Structured(VdmHeaderStructured(value)),
            VdmType::Unstructured => VdmHeader::Unstructured(VdmHeaderUnstructured(value)),
        }
    }
}

bitfield! {
    /// The fields common to both VDM header kinds.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub struct VdmHeaderRaw(pub u32): Debug, FromStorage, IntoStorage {
        /// VDM Standard or Vendor ID
        pub standard_or_vid: u16 @ 16..=31,
        /// VDM Type (Unstructured/Structured)
        pub vdm_type: bool [VdmType] @ 15,
    }
}

bitfield! {
    /// Structured VDM header, per PD 3.2 Table 6.29.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct VdmHeaderStructured(pub u32): Debug, FromStorage, IntoStorage {
        /// VDM Standard or Vendor ID
        pub standard_or_vid: u16 @ 16..=31,
        /// VDM Type (Unstructured/Structured)
        pub vdm_type: bool [VdmType] @ 15,
        /// Structured VDM version, major
        pub vdm_version_major: u8 [VdmVersionMajor] @ 13..=14,
        /// Structured VDM version, minor
        pub vdm_version_minor: u8 [VdmVersionMinor] @ 11..=12,
        /// Object Position
        pub object_position: u8 @ 8..=10,
        /// Command Type
        pub command_type: u8 [VdmCommandType] @ 6..=7,
        /// Command
        pub command: u8 [VdmCommand] @ 0..=4,
    }
}

vdo_to_bytes!(VdmHeaderRaw, VdmHeaderStructured, VdmHeaderUnstructured);

impl Default for VdmHeaderStructured {
    fn default() -> Self {
        Self(0).with_vdm_type(VdmType::Structured)
    }
}

wire_enum! {
    /// Structured VDM Version (Major), per PD 3.2 Table 6.29.
    pub enum VdmVersionMajor {
        /// Version 1.0, deprecated.
        Version10 = 0b00,
        /// Version 2.x.
        Version2x = 0b01,
    }
}

wire_enum! {
    /// Structured VDM Version (Minor), per PD 3.2 Table 6.29.
    pub enum VdmVersionMinor {
        /// Version 2.0, used by ports implemented before USB PD R3.1 V1.6.
        Version20 = 0b00,
        /// Version 2.1, used by ports implemented from USB PD R3.1 V1.6 on.
        Version21 = 0b01,
    }
}

bitfield! {
    /// Unstructured VDM header, per PD 3.2 Table 6.28.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct VdmHeaderUnstructured(pub u32): Debug, FromStorage, IntoStorage {
        /// Vdm Standard or Vendor ID
        pub standard_or_vid: u16 @ 16..=31,
        /// Vdm Type (Unstructured/Structured)
        pub vdm_type: bool [VdmType] @ 15,
        /// Message defined
        pub data: u16 @ 0..=14
    }
}
