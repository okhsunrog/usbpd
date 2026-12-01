//! Discover Identity: the identity VDOs and the ACK that carries them, per PD 3.2 Sec. 6.4.4.3.1.
use heapless::Vec;
use proc_bitfield::bitfield;
use uom::si::power::milliwatt;

use super::{
    ActiveCableVdo1, ActiveCableVdo2, PD_SID, PassiveCableVdo, VdmCommand, VdmCommandType, VdmHeader,
    VdmHeaderStructured, VdmVersionMajor, VdmVersionMinor, VpdVdo,
};
use crate::protocol_layer::message::data::Data;
use crate::protocol_layer::message::header::SpecificationRevision;
use crate::protocol_layer::message::{Message, Payload};
use crate::units::Power;

wire_enum! {
    /// SOP Product Type (UFP) of the ID Header VDO, per PD 3.2 Table 6.33 and Table 6.34.
    ///
    /// Only meaningful in an answer received on SOP; see
    /// [`IdHeaderVdo::product_type_cable_plug`] for SOP' and SOP''.
    pub enum UfpProductType {
        /// Not a UFP, or no suitable category.
        NotUfp = 0b000,
        /// PDUSB Hub. Returns a [`UfpVdo`].
        PdUsbHub = 0b001,
        /// PDUSB Peripheral. Returns a [`UfpVdo`].
        PdUsbPeripheral = 0b010,
        /// Power Sink Device, e.g. a power bank.
        Psd = 0b011,
    }
}

impl UfpProductType {
    /// Whether a Discover Identity ACK carries a [`UfpVdo`] for this product type.
    pub fn has_vdo(self) -> bool {
        matches!(self, Self::PdUsbHub | Self::PdUsbPeripheral)
    }
}

wire_enum! {
    /// SOP Product Type (DFP) of the ID Header VDO, per PD 3.2 Table 6.33 and Table 6.36.
    ///
    /// Reserved (zero) in answers on SOP' and SOP''.
    pub enum DfpProductType {
        /// Not a DFP, or no suitable category.
        NotDfp = 0b000,
        /// PDUSB Hub. Returns a [`DfpVdo`].
        PdUsbHub = 0b001,
        /// PDUSB Host. Returns a [`DfpVdo`].
        PdUsbHost = 0b010,
        /// Power Brick (charger). Returns a [`DfpVdo`].
        PowerBrick = 0b011,
    }
}

impl DfpProductType {
    /// Whether a Discover Identity ACK carries a [`DfpVdo`] for this product type.
    pub fn has_vdo(self) -> bool {
        matches!(self, Self::PdUsbHub | Self::PdUsbHost | Self::PowerBrick)
    }
}

wire_enum! {
    /// SOP' Product Type (Cable Plug/VPD) of the ID Header VDO, per PD 3.2 Table 6.33 and Table 6.35.
    ///
    /// Only meaningful in an answer received on SOP' or SOP''; see
    /// [`IdHeaderVdo::product_type_ufp`] for SOP.
    pub enum CablePlugProductType {
        /// Not a cable plug or VPD.
        NotCablePlug = 0b000,
        /// Passive Cable. Returns a [`PassiveCableVdo`].
        PassiveCable = 0b011,
        /// Active Cable. Returns [`ActiveCableVdo1`] and [`ActiveCableVdo2`].
        ActiveCable = 0b100,
        /// VCONN Powered USB Device. Returns a [`VpdVdo`].
        Vpd = 0b110,
    }
}

/// Connector Type of the ID Header VDO, per PD 3.2 Table 6.33.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ConnectorType {
    /// 00b, reserved for compatibility with legacy systems that did not set the field.
    Legacy,
    /// 01b, reserved.
    Reserved,
    /// USB Type-C receptacle.
    UsbTypeCReceptacle,
    /// USB Type-C plug.
    UsbTypeCPlug,
}

impl From<ConnectorType> for u8 {
    fn from(value: ConnectorType) -> Self {
        match value {
            ConnectorType::Legacy => 0b00,
            ConnectorType::Reserved => 0b01,
            ConnectorType::UsbTypeCReceptacle => 0b10,
            ConnectorType::UsbTypeCPlug => 0b11,
        }
    }
}

impl From<u8> for ConnectorType {
    /// Decode the two-bit field; higher bits are ignored.
    fn from(value: u8) -> Self {
        match value & 0b11 {
            0b00 => ConnectorType::Legacy,
            0b01 => ConnectorType::Reserved,
            0b10 => ConnectorType::UsbTypeCReceptacle,
            _ => ConnectorType::UsbTypeCPlug,
        }
    }
}

bitfield! {
    /// ID Header VDO, per PD 3.2 Table 6.33.
    ///
    /// Bits 29...27 hold the UFP product type in an answer on SOP and the
    /// cable plug product type in an answer on SOP' or SOP''; both getters
    /// read the same bits.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct IdHeaderVdo(pub u32): Debug, FromStorage, IntoStorage {
        /// USB Communications Capable as USB Host.
        pub usb_host_capable: bool @ 31,
        /// USB Communications Capable as a USB Device.
        pub usb_device_capable: bool @ 30,
        /// SOP Product Type (UFP), valid on SOP.
        pub product_type_ufp: u8 [UfpProductType] @ 27..=29,
        /// SOP' Product Type (Cable Plug/VPD), valid on SOP' and SOP''.
        pub product_type_cable_plug: u8 [CablePlugProductType] @ 27..=29,
        /// Modal Operation Supported.
        pub modal_operation_supported: bool @ 26,
        /// SOP Product Type (DFP), valid on SOP; reserved on SOP' and SOP''.
        pub product_type_dfp: u8 [DfpProductType] @ 23..=25,
        /// Connector Type.
        pub connector_type: u8 [ConnectorType] @ 21..=22,
        /// USB Vendor ID assigned by USB-IF.
        pub usb_vendor_id: u16 @ 0..=15,
    }
}

bitfield! {
    /// Cert Stat VDO, per PD 3.2 Table 6.37.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct CertStatVdo(pub u32): Debug, FromStorage, IntoStorage {
        /// XID assigned by USB-IF before certification; zero for an uncertified product.
        pub xid: u32 @ 0..=31,
    }
}

bitfield! {
    /// Product VDO, per PD 3.2 Table 6.38.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct ProductVdo(pub u32): Debug, FromStorage, IntoStorage {
        /// USB Product ID.
        pub usb_product_id: u16 @ 16..=31,
        /// Device release number in binary-coded decimal.
        pub bcd_device: u16 @ 0..=15,
    }
}

wire_enum! {
    /// USB Highest Speed field of the UFP and cable VDOs, per PD 3.2 Table 6.39,
    /// Table 6.41 and Table 6.42.
    ///
    /// A DFP treats a reserved (higher) value as the highest speed it supports itself.
    pub enum UsbHighestSpeed {
        /// USB 2.0 only, no SuperSpeed.
        Usb2Only = 0b000,
        /// USB 3.2 Gen 1 (5 Gb/s).
        Usb32Gen1 = 0b001,
        /// USB 3.2 Gen 2 or USB4 Gen 2 (10 Gb/s per lane).
        Usb32Usb4Gen2 = 0b010,
        /// USB4 Gen 3 (20 Gb/s per lane).
        Usb4Gen3 = 0b011,
        /// USB4 Gen 4 (40 Gb/s per lane).
        Usb4Gen4 = 0b100,
    }
}

wire_enum! {
    /// VCONN Power field of the UFP VDO, per PD 3.2 Table 6.39.
    pub enum VconnPower {
        /// 1 W.
        P1W = 0b000,
        /// 1.5 W.
        P1_5W = 0b001,
        /// 2 W.
        P2W = 0b010,
        /// 3 W.
        P3W = 0b011,
        /// 4 W.
        P4W = 0b100,
        /// 5 W.
        P5W = 0b101,
        /// 6 W.
        P6W = 0b110,
    }
}

impl VconnPower {
    /// The power, or `None` for a reserved code.
    pub fn power(self) -> Option<Power> {
        let milliwatts = match self {
            Self::P1W => 1_000,
            Self::P1_5W => 1_500,
            Self::P2W => 2_000,
            Self::P3W => 3_000,
            Self::P4W => 4_000,
            Self::P5W => 5_000,
            Self::P6W => 6_000,
            Self::Reserved(_) => return None,
        };
        Some(Power::new::<milliwatt>(milliwatts))
    }
}

bitfield! {
    /// UFP VDO, per PD 3.2 Table 6.39.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct UfpVdo(pub u32): Debug, FromStorage, IntoStorage {
        /// UFP VDO Version; [`UfpVdo::VERSION_1_3`] in PD 3.2.
        pub vdo_version: u8 @ 29..=31,
        /// Device Capability bits 0...3; also available as the separate flags below.
        pub device_capability: u8 @ 24..=27,
        /// USB 2.0 Device capable.
        pub usb2_device_capable: bool @ 24,
        /// USB 2.0 Device capable, Billboard only.
        pub usb2_billboard_only: bool @ 25,
        /// USB 3.2 Device capable.
        pub usb32_device_capable: bool @ 26,
        /// USB4 Device capable.
        pub usb4_device_capable: bool @ 27,
        /// VCONN power the alternate mode adapter needs; valid when [`vconn_required`](Self::vconn_required).
        pub vconn_power: u8 [VconnPower] @ 8..=10,
        /// The alternate mode adapter requires VCONN.
        pub vconn_required: bool @ 7,
        /// The alternate mode adapter does *not* require VBUS (the bit is
        /// inverted: 0 means VBUS is required).
        pub vbus_not_required: bool @ 6,
        /// Alternate Modes bits 0...2; also available as the separate flags below.
        pub alternate_modes: u8 @ 3..=5,
        /// Supports the TBT3 Alternate Mode.
        pub tbt3_alternate_mode: bool @ 3,
        /// Supports Alternate Modes that reconfigure the USB Type-C signals, other than TBT3.
        pub reconfiguring_alternate_modes: bool @ 4,
        /// Supports Alternate Modes that do not reconfigure the USB Type-C signals.
        pub non_reconfiguring_alternate_modes: bool @ 5,
        /// USB Highest Speed.
        pub usb_highest_speed: u8 [UsbHighestSpeed] @ 0..=2,
    }
}

impl UfpVdo {
    /// UFP VDO Version 1.3, defined by PD 3.2.
    pub const VERSION_1_3: u8 = 0b011;
    /// The versions [`DiscoverIdentityAck::parse`] decodes with this layout.
    pub const SUPPORTED_VERSIONS: &'static [u8] = &[Self::VERSION_1_3];
}

bitfield! {
    /// DFP VDO, per PD 3.2 Table 6.40.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct DfpVdo(pub u32): Debug, FromStorage, IntoStorage {
        /// DFP VDO Version; [`DfpVdo::VERSION_1_2`] in PD 3.2.
        pub vdo_version: u8 @ 29..=31,
        /// Host Capability bits 0...2; also available as the separate flags below.
        pub host_capability: u8 @ 24..=26,
        /// USB 2.0 Host capable.
        pub usb2_host_capable: bool @ 24,
        /// USB 3.2 Host capable.
        pub usb32_host_capable: bool @ 25,
        /// USB4 Host capable.
        pub usb4_host_capable: bool @ 26,
        /// Port number, unique among the DFPs of the product.
        pub port_number: u8 @ 0..=4,
    }
}

impl DfpVdo {
    /// DFP VDO Version 1.2, defined by PD 3.2.
    pub const VERSION_1_2: u8 = 0b010;
    /// The versions [`DiscoverIdentityAck::parse`] decodes with this layout.
    pub const SUPPORTED_VERSIONS: &'static [u8] = &[Self::VERSION_1_2];
}

vdo_to_bytes!(IdHeaderVdo, CertStatVdo, ProductVdo, UfpVdo, DfpVdo);

/// Which kind of responder answered Discover Identity.
///
/// The ID Header VDO's product type bits mean different things for a port
/// partner (SOP) and for a cable plug or VPD (SOP' or SOP''), so the
/// responder must be known to decode the product type VDOs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum IdentityResponder {
    /// The port partner, answering on SOP.
    PortPartner,
    /// A cable plug or VPD, answering on SOP' or SOP''.
    CablePlug,
}

/// The product type VDOs of a Discover Identity ACK, per PD 3.2 Sec. 6.4.4.3.1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ProductTypeVdos {
    /// The product type defines no VDO.
    None,
    /// A UFP that is not also a DFP with a VDO.
    Ufp(UfpVdo),
    /// A DFP that is not also a UFP with a VDO.
    Dfp(DfpVdo),
    /// A dual-role data product: UFP VDO, a zero pad object, then DFP VDO.
    Drd {
        /// The UFP VDO.
        ufp: UfpVdo,
        /// The DFP VDO.
        dfp: DfpVdo,
    },
    /// A passive cable.
    PassiveCable(PassiveCableVdo),
    /// An active cable.
    ActiveCable {
        /// Active Cable VDO 1.
        vdo1: ActiveCableVdo1,
        /// Active Cable VDO 2.
        vdo2: ActiveCableVdo2,
    },
    /// A VCONN Powered USB Device.
    Vpd(VpdVdo),
    /// Product type VDOs in a layout this decoder does not know, kept as sent.
    ///
    /// Decoding them with the PD 3.2 tables would report wrong ratings: PD 2.0
    /// cables (Structured VDM 1.0) place other fields in the same bits.
    Unsupported {
        /// Why the VDOs were not decoded.
        layout: UnsupportedLayout,
        /// The product type VDOs that followed the Product VDO, up to three.
        vdos: RawVdos,
    },
}

/// Why product type VDOs were kept raw, see [`ProductTypeVdos::Unsupported`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum UnsupportedLayout {
    /// The ACK uses a reserved Structured VDM version.
    StructuredVdmVersion {
        /// Structured VDM Version (Major).
        major: VdmVersionMajor,
        /// Structured VDM Version (Minor).
        minor: VdmVersionMinor,
    },
    /// The VDO's version field holds a version whose layout is not known.
    VdoVersion(u8),
    /// The message header names USB PD 1.0 or 2.0 (raw Specification
    /// Revision code); PD 2.0 cable VDOs place other fields in the same bits.
    SpecificationRevision(u8),
}

/// Up to three VDOs, kept as sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RawVdos {
    words: [u32; 3],
    len: u8,
}

impl RawVdos {
    /// Keep the first three of `vdos`.
    pub fn new(vdos: &[u32]) -> Self {
        let len = vdos.len().min(3);
        let mut words = [0; 3];
        words[..len].copy_from_slice(&vdos[..len]);
        Self { words, len: len as u8 }
    }

    /// The VDOs in wire order.
    pub fn as_slice(&self) -> &[u32] {
        &self.words[..usize::from(self.len)]
    }
}

/// Why a vendor defined message is not a Discover Identity ACK.
#[derive(thiserror::Error, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DiscoverIdentityError {
    /// The VDM is unstructured.
    #[error("unstructured VDM")]
    Unstructured,
    /// The SVID is not the PD SID.
    #[error("SVID {0:#06x} is not the PD SID")]
    NotPdSid(u16),
    /// The command is not Discover Identity.
    #[error("command {0:?} is not Discover Identity")]
    NotDiscoverIdentity(VdmCommand),
    /// The command type is not ACK.
    #[error("command type {0:?} is not ACK")]
    NotAck(VdmCommandType),
    /// Fewer than the three identity VDOs (ID Header, Cert Stat, Product).
    #[error("{0} VDOs, an ACK needs at least 3")]
    TooFewVdos(usize),
    /// The message is not a `Vendor_Defined` data message.
    #[error("not a Vendor_Defined message")]
    NotVendorDefined,
    /// The message header carries a reserved Specification Revision.
    #[error("reserved specification revision {0}")]
    ReservedSpecificationRevision(u8),
    /// The ID Header announces product type VDOs that the message lacks,
    /// such as an Active Cable VDO 2 or a DRD's DFP VDO.
    #[error("product type VDO missing")]
    MissingProductTypeVdo,
}

/// A Discover Identity ACK, per PD 3.2 Sec. 6.4.4.3.1 and Figure 6.16.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DiscoverIdentityAck {
    /// Who answered, which decides how the ID Header's product type reads.
    pub responder: IdentityResponder,
    /// The structured VDM header.
    pub header: VdmHeaderStructured,
    /// ID Header VDO.
    pub id_header: IdHeaderVdo,
    /// Cert Stat VDO.
    pub cert_stat: CertStatVdo,
    /// Product VDO.
    pub product: ProductVdo,
    /// The VDOs the product type in the ID Header defines.
    pub product_type_vdos: ProductTypeVdos,
}

impl DiscoverIdentityAck {
    /// Decode a Discover Identity ACK from a VDM header and the VDOs after it,
    /// as carried by [`Data::VendorDefined`](crate::protocol_layer::message::data::Data::VendorDefined).
    ///
    /// `revision` is the Specification Revision of the message header. The
    /// product type VDOs are decoded only in the layouts PD 3.x defines: a
    /// PD 3.x message with Structured VDM version 2.0, 2.1 or 1.0, and a VDO
    /// version listed on the VDO's type (`SUPPORTED_VERSIONS`). A PD 3.x
    /// cable plug answers a Structured VDM 1.0 request in version 1.0 but
    /// keeps its PD 3.x VDOs. Anything else, such as a PD 2.0 cable, is kept
    /// as [`ProductTypeVdos::Unsupported`]. VDOs beyond those the product
    /// type defines are ignored, as the specification requires.
    pub fn parse(
        responder: IdentityResponder,
        revision: SpecificationRevision,
        header: VdmHeader,
        vdos: &[u32],
    ) -> Result<Self, DiscoverIdentityError> {
        let VdmHeader::Structured(header) = header else {
            return Err(DiscoverIdentityError::Unstructured);
        };
        if header.standard_or_vid() != PD_SID {
            return Err(DiscoverIdentityError::NotPdSid(header.standard_or_vid()));
        }
        if header.command() != VdmCommand::DiscoverIdentity {
            return Err(DiscoverIdentityError::NotDiscoverIdentity(header.command()));
        }
        if header.command_type() != VdmCommandType::ResponderACK {
            return Err(DiscoverIdentityError::NotAck(header.command_type()));
        }
        let [id_header, cert_stat, product, product_type_vdos @ ..] = vdos else {
            return Err(DiscoverIdentityError::TooFewVdos(vdos.len()));
        };
        let id_header = IdHeaderVdo(*id_header);
        let product_type_vdos =
            Self::decode_product_type_vdos(responder, revision, header, id_header, product_type_vdos)?;

        Ok(Self {
            responder,
            header,
            id_header,
            cert_stat: CertStatVdo(*cert_stat),
            product: ProductVdo(*product),
            product_type_vdos,
        })
    }

    /// Decode a Discover Identity ACK from a parsed message, taking the
    /// Specification Revision from its header; see [`parse`](Self::parse).
    pub fn from_message(responder: IdentityResponder, message: &Message) -> Result<Self, DiscoverIdentityError> {
        let Some(Payload::Data(Data::VendorDefined((header, vdos)))) = &message.payload else {
            return Err(DiscoverIdentityError::NotVendorDefined);
        };
        let revision = message
            .header
            .spec_revision()
            .map_err(|_| DiscoverIdentityError::ReservedSpecificationRevision((message.header.0 >> 6) as u8 & 0b11))?;
        Self::parse(responder, revision, *header, vdos)
    }

    fn decode_product_type_vdos(
        responder: IdentityResponder,
        revision: SpecificationRevision,
        header: VdmHeaderStructured,
        id_header: IdHeaderVdo,
        vdos: &[u32],
    ) -> Result<ProductTypeVdos, DiscoverIdentityError> {
        #[derive(Clone, Copy)]
        enum Kind {
            Ufp,
            Dfp,
            Drd,
            PassiveCable,
            ActiveCable,
            Vpd,
        }

        let kind = match responder {
            IdentityResponder::PortPartner => match (
                id_header.product_type_ufp().has_vdo(),
                id_header.product_type_dfp().has_vdo(),
            ) {
                (false, false) => return Ok(ProductTypeVdos::None),
                (true, false) => Kind::Ufp,
                (false, true) => Kind::Dfp,
                (true, true) => Kind::Drd,
            },
            IdentityResponder::CablePlug => match id_header.product_type_cable_plug() {
                CablePlugProductType::PassiveCable => Kind::PassiveCable,
                CablePlugProductType::ActiveCable => Kind::ActiveCable,
                CablePlugProductType::Vpd => Kind::Vpd,
                CablePlugProductType::NotCablePlug | CablePlugProductType::Reserved(_) => {
                    return Ok(ProductTypeVdos::None);
                }
            },
        };

        let unsupported = |layout| ProductTypeVdos::Unsupported {
            layout,
            vdos: RawVdos::new(vdos),
        };
        if !matches!(revision, SpecificationRevision::R3_X) {
            return Ok(unsupported(UnsupportedLayout::SpecificationRevision(u8::from(
                revision,
            ))));
        }
        let (major, minor) = (header.vdm_version_major(), header.vdm_version_minor());
        let known_svdm = match major {
            VdmVersionMajor::Version2x => matches!(minor, VdmVersionMinor::Version20 | VdmVersionMinor::Version21),
            VdmVersionMajor::Version10 => true,
            VdmVersionMajor::Reserved(_) => false,
        };
        if !known_svdm {
            return Ok(unsupported(UnsupportedLayout::StructuredVdmVersion { major, minor }));
        }

        let vdo = |index: usize| {
            vdos.get(index)
                .copied()
                .ok_or(DiscoverIdentityError::MissingProductTypeVdo)
        };
        // The first VDO that carries an unknown version, if any.
        let unknown_version = |versions: &[(u8, &[u8])]| {
            versions
                .iter()
                .find(|(version, supported)| !supported.contains(version))
                .map(|(version, _)| UnsupportedLayout::VdoVersion(*version))
        };

        let decoded = match kind {
            Kind::Ufp => {
                let ufp = UfpVdo(vdo(0)?);
                match unknown_version(&[(ufp.vdo_version(), UfpVdo::SUPPORTED_VERSIONS)]) {
                    Some(layout) => unsupported(layout),
                    None => ProductTypeVdos::Ufp(ufp),
                }
            }
            Kind::Dfp => {
                let dfp = DfpVdo(vdo(0)?);
                match unknown_version(&[(dfp.vdo_version(), DfpVdo::SUPPORTED_VERSIONS)]) {
                    Some(layout) => unsupported(layout),
                    None => ProductTypeVdos::Dfp(dfp),
                }
            }
            Kind::Drd => {
                // Index 1 is the zero pad object.
                let (ufp, dfp) = (UfpVdo(vdo(0)?), DfpVdo(vdo(2)?));
                match unknown_version(&[
                    (ufp.vdo_version(), UfpVdo::SUPPORTED_VERSIONS),
                    (dfp.vdo_version(), DfpVdo::SUPPORTED_VERSIONS),
                ]) {
                    Some(layout) => unsupported(layout),
                    None => ProductTypeVdos::Drd { ufp, dfp },
                }
            }
            Kind::PassiveCable => {
                let cable = PassiveCableVdo(vdo(0)?);
                match unknown_version(&[(cable.vdo_version(), PassiveCableVdo::SUPPORTED_VERSIONS)]) {
                    Some(layout) => unsupported(layout),
                    None => ProductTypeVdos::PassiveCable(cable),
                }
            }
            Kind::ActiveCable => {
                let vdo1 = ActiveCableVdo1(vdo(0)?);
                match unknown_version(&[(vdo1.vdo_version(), ActiveCableVdo1::SUPPORTED_VERSIONS)]) {
                    Some(layout) => unsupported(layout),
                    None => ProductTypeVdos::ActiveCable {
                        vdo1,
                        vdo2: ActiveCableVdo2(vdo(1)?),
                    },
                }
            }
            Kind::Vpd => {
                let vpd = VpdVdo(vdo(0)?);
                match unknown_version(&[(vpd.vdo_version(), VpdVdo::SUPPORTED_VERSIONS)]) {
                    Some(layout) => unsupported(layout),
                    None => ProductTypeVdos::Vpd(vpd),
                }
            }
        };
        Ok(decoded)
    }

    /// The VDOs after the VDM header, in wire order.
    pub fn vdos(&self) -> Vec<u32, 7> {
        let mut vdos = Vec::new();
        let mut push = |vdo: u32| {
            // At most six objects: three identity VDOs and three product type VDOs.
            let _ = vdos.push(vdo);
        };
        push(self.id_header.0);
        push(self.cert_stat.0);
        push(self.product.0);
        match self.product_type_vdos {
            ProductTypeVdos::None => {}
            ProductTypeVdos::Ufp(ufp) => push(ufp.0),
            ProductTypeVdos::Dfp(dfp) => push(dfp.0),
            ProductTypeVdos::Drd { ufp, dfp } => {
                push(ufp.0);
                push(0);
                push(dfp.0);
            }
            ProductTypeVdos::PassiveCable(cable) => push(cable.0),
            ProductTypeVdos::ActiveCable { vdo1, vdo2 } => {
                push(vdo1.0);
                push(vdo2.0);
            }
            ProductTypeVdos::Vpd(vpd) => push(vpd.0),
            ProductTypeVdos::Unsupported { vdos: raw, .. } => raw.as_slice().iter().copied().for_each(push),
        }
        vdos
    }

    /// The ACK as a `Vendor_Defined` data message payload.
    pub fn to_data(&self) -> Data {
        Data::VendorDefined((VdmHeader::Structured(self.header), self.vdos()))
    }
}
