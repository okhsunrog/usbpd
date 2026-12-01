//! Vendor defined message tests.
//!
//! The passive cable fixtures are Discover Identity ACKs a POWER-Z KM003C
//! (firmware 1.9.5) captured on SOP' while its USB-C eMarker module queried
//! the seated cable.
use uom::si::electric_current::ampere;
use uom::si::electric_potential::volt;
use uom::si::power::milliwatt;

use super::*;
use crate::protocol_layer::message::header::SpecificationRevision;

const R3: SpecificationRevision = SpecificationRevision::R3_X;
use crate::protocol_layer::message::data::Data;
use crate::protocol_layer::message::{Message, Payload};

/// A 5 A, USB 3.2 Gen 1 passive cable from vendor 0x163E (wire bytes, message header first).
const BRANDED_CABLE_ACK: &[u8] = &[
    0x8F, 0x51, 0x41, 0xA0, 0x00, 0xFF, 0x3E, 0x16, 0x00, 0x18, 0x00, 0x01, 0x00, 0x00, 0xB6, 0x02, 0xE9, 0x0C, 0x41,
    0x48, 0x08, 0x00,
];

/// An uncertified 5 A, USB 3.2 / USB4 Gen 2 passive cable without a vendor ID.
const UNBRANDED_CABLE_ACK: &[u8] = &[
    0x8F, 0x51, 0x41, 0xA0, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x18, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x42,
    0x40, 0x08, 0x00,
];

/// The KM003C's own Discover Identity request on SOP'.
const DISCOVER_IDENTITY_REQUEST: &[u8] = &[0x8F, 0x10, 0x01, 0xA0, 0x00, 0xFF];

fn vendor_defined(wire: &[u8]) -> (VdmHeader, heapless::Vec<u32, 7>) {
    match Message::from_bytes(wire).unwrap().payload {
        Some(Payload::Data(Data::VendorDefined(vdm))) => vdm,
        other => panic!("not a vendor defined message: {other:?}"),
    }
}

fn ack_header() -> VdmHeaderStructured {
    VdmHeaderStructured::default()
        .with_standard_or_vid(PD_SID)
        .with_vdm_version_major(VdmVersionMajor::Version2x)
        .with_vdm_version_minor(VdmVersionMinor::Version21)
        .with_command_type(VdmCommandType::ResponderACK)
        .with_command(VdmCommand::DiscoverIdentity)
}

#[test]
fn request_header_decodes() {
    let (header, vdos) = vendor_defined(DISCOVER_IDENTITY_REQUEST);
    let VdmHeader::Structured(header) = header else {
        panic!("structured VDM expected");
    };
    assert_eq!(header.standard_or_vid(), PD_SID);
    assert_eq!(header.vdm_version_major(), VdmVersionMajor::Version2x);
    assert_eq!(header.vdm_version_minor(), VdmVersionMinor::Version20);
    assert_eq!(header.command_type(), VdmCommandType::InitiatorREQ);
    assert_eq!(header.command(), VdmCommand::DiscoverIdentity);
    assert!(vdos.is_empty());

    assert_eq!(
        DiscoverIdentityAck::parse(IdentityResponder::CablePlug, R3, VdmHeader::Structured(header), &vdos),
        Err(DiscoverIdentityError::NotAck(VdmCommandType::InitiatorREQ))
    );
}

#[test]
fn captured_branded_passive_cable() {
    let (header, vdos) = vendor_defined(BRANDED_CABLE_ACK);
    assert_eq!(vdos.as_slice(), &[0x1800_163E, 0x0000_0100, 0x0CE9_02B6, 0x0008_4841]);

    let ack = DiscoverIdentityAck::parse(IdentityResponder::CablePlug, R3, header, &vdos).unwrap();
    assert_eq!(
        ack.id_header.product_type_cable_plug(),
        CablePlugProductType::PassiveCable
    );
    // The legacy connector type value must not panic.
    assert_eq!(ack.id_header.connector_type(), ConnectorType::Legacy);
    assert_eq!(ack.id_header.usb_vendor_id(), 0x163E);
    assert!(!ack.id_header.modal_operation_supported());
    assert_eq!(ack.cert_stat.xid(), 0x100);
    assert_eq!(ack.product.usb_product_id(), 0x0CE9);
    assert_eq!(ack.product.bcd_device(), 0x02B6);

    let ProductTypeVdos::PassiveCable(cable) = ack.product_type_vdos else {
        panic!("passive cable VDO expected, got {:?}", ack.product_type_vdos);
    };
    assert_eq!(cable.hw_version(), 0);
    assert_eq!(cable.fw_version(), 0);
    assert_eq!(cable.vdo_version(), PassiveCableVdo::VERSION_1_0);
    assert_eq!(cable.cable_assembly(), CableAssembly::TypeCToTypeC);
    assert!(!cable.epr_capable());
    assert_eq!(cable.cable_latency(), CableLatency::From10To20ns);
    assert_eq!(cable.termination(), PassiveCableTermination::VconnRequired);
    assert_eq!(cable.max_vbus_voltage(), MaxVbusVoltage::V20);
    assert_eq!(cable.effective_max_vbus_voltage().get::<volt>(), 20);
    assert_eq!(cable.vbus_current(), VbusCurrentHandling::A5);
    assert_eq!(cable.max_vbus_current().unwrap().get::<ampere>(), 5);
    assert_eq!(cable.usb_highest_speed(), UsbHighestSpeed::Usb32Gen1);
}

#[test]
fn captured_unbranded_passive_cable() {
    let (header, vdos) = vendor_defined(UNBRANDED_CABLE_ACK);
    let ack = DiscoverIdentityAck::parse(IdentityResponder::CablePlug, R3, header, &vdos).unwrap();

    assert_eq!(ack.id_header.usb_vendor_id(), 0);
    assert_eq!(ack.cert_stat.xid(), 0);
    let ProductTypeVdos::PassiveCable(cable) = ack.product_type_vdos else {
        panic!("passive cable VDO expected");
    };
    assert_eq!(cable.usb_highest_speed(), UsbHighestSpeed::Usb32Usb4Gen2);
    assert_eq!(cable.termination(), PassiveCableTermination::VconnNotRequired);
    assert_eq!(cable.max_vbus_current().unwrap().get::<ampere>(), 5);
    assert_eq!(cable.cable_latency(), CableLatency::From10To20ns);
}

#[test]
fn captured_ack_round_trips() {
    let (header, vdos) = vendor_defined(BRANDED_CABLE_ACK);
    let ack = DiscoverIdentityAck::parse(IdentityResponder::CablePlug, R3, header, &vdos).unwrap();
    assert_eq!(ack.vdos(), vdos);

    let message = Message {
        header: Message::from_bytes(BRANDED_CABLE_ACK).unwrap().header,
        payload: Some(Payload::Data(ack.to_data())),
    };
    let mut buffer = [0u8; 30];
    let len = message.to_bytes(&mut buffer);
    assert_eq!(&buffer[..len], BRANDED_CABLE_ACK);
}

/// The example of PD 3.2 Appendix C.1.2: an active Gen 2 cable with
/// modal operation.
const SPEC_EXAMPLE_ACTIVE_VDO1: u32 = 0b010 << 21 // VDO Version 1.2 as the example states
        | 0b10 << 18 // USB Type-C
        | 0b0001 << 13 // latency < 10 ns
        | 0b11 << 11 // both ends active
        | 0b01 << 5 // 3 A
        | 1 << 4 // VBUS through cable
        | 1 << 3; // SOP'' controller present
const SPEC_EXAMPLE_ACTIVE_VDO2: u32 = 70 << 24 | 80 << 16 | 0b010 << 12 | 2 << 6 | 1 << 3 | 1;

/// The example's VDO Version 1.2 is not a version PD 3.2 defines, so the
/// VDOs stay raw; with Version 1.3, which real PD 3.x cables send, the same
/// fields decode.
#[test]
fn spec_example_active_cable() {
    let id_header = 0b100 << 27 | 1 << 26 | 0x1234;
    let vdos = [
        id_header,
        0xABCD,
        0x5678_0100,
        SPEC_EXAMPLE_ACTIVE_VDO1,
        SPEC_EXAMPLE_ACTIVE_VDO2,
    ];
    let as_sent = DiscoverIdentityAck::parse(
        IdentityResponder::CablePlug,
        R3,
        VdmHeader::Structured(ack_header()),
        &vdos,
    )
    .unwrap();
    let ProductTypeVdos::Unsupported { layout, vdos: raw } = as_sent.product_type_vdos else {
        panic!("raw VDOs expected, got {:?}", as_sent.product_type_vdos);
    };
    assert_eq!(layout, UnsupportedLayout::VdoVersion(0b010));
    assert_eq!(raw.as_slice(), &vdos[3..]);
    assert_eq!(as_sent.vdos().as_slice(), &vdos);

    let vdo1 = ActiveCableVdo1(SPEC_EXAMPLE_ACTIVE_VDO1)
        .with_vdo_version(ActiveCableVdo1::VERSION_1_3)
        .0;
    let ack = DiscoverIdentityAck::parse(
        IdentityResponder::CablePlug,
        R3,
        VdmHeader::Structured(ack_header()),
        &[id_header, 0xABCD, 0x5678_0100, vdo1, SPEC_EXAMPLE_ACTIVE_VDO2],
    )
    .unwrap();
    assert_eq!(
        ack.id_header.product_type_cable_plug(),
        CablePlugProductType::ActiveCable
    );
    assert!(ack.id_header.modal_operation_supported());

    let ProductTypeVdos::ActiveCable { vdo1, vdo2 } = ack.product_type_vdos else {
        panic!("active cable VDOs expected, got {:?}", ack.product_type_vdos);
    };
    assert_eq!(vdo1.vdo_version(), ActiveCableVdo1::VERSION_1_3);
    assert_eq!(vdo1.cable_assembly(), CableAssembly::TypeCToTypeC);
    assert!(!vdo1.epr_capable());
    assert_eq!(vdo1.cable_latency(), CableLatency::Under10ns);
    assert_eq!(vdo1.termination(), ActiveCableTermination::BothEndsActive);
    assert_eq!(vdo1.max_vbus_voltage(), MaxVbusVoltage::V20);
    assert!(!vdo1.sbu_not_supported());
    assert_eq!(vdo1.sbu_type(), SbuType::Passive);
    assert_eq!(vdo1.max_vbus_current().unwrap().get::<ampere>(), 3);
    assert!(vdo1.vbus_through_cable());
    assert!(vdo1.sop_double_prime_controller_present());
    assert_eq!(vdo1.usb_highest_speed(), UsbHighestSpeed::Usb2Only);

    assert_eq!(vdo2.max_operating_temperature_celsius(), 70);
    assert_eq!(vdo2.shutdown_temperature_celsius(), 80);
    assert_eq!(vdo2.u3_cld_power(), U3CldPower::From1To5mW);
    assert!(!vdo2.u3_to_u0_through_u3s());
    assert_eq!(vdo2.physical_connection(), PhysicalConnection::Copper);
    assert_eq!(vdo2.active_element(), ActiveElement::Redriver);
    assert!(!vdo2.usb4_not_supported());
    assert_eq!(vdo2.usb2_hub_hops_consumed(), 2);
    assert!(!vdo2.usb2_not_supported());
    assert!(!vdo2.usb32_not_supported());
    assert!(vdo2.two_lanes());
    assert!(!vdo2.optically_isolated());
    assert!(!vdo2.usb4_asymmetric_mode());
    assert!(vdo2.gen2_or_higher());
}

#[test]
fn active_cable_fields_use_the_shared_bit_positions() {
    // EPR, latency and voltage sit where they do in the passive VDO.
    let vdo = ActiveCableVdo1(1 << 17 | 0b1001 << 13 | 0b11 << 9 | 0b10 << 5);
    assert!(vdo.epr_capable());
    assert_eq!(vdo.cable_latency(), CableLatency::Ns2000);
    assert_eq!(vdo.max_vbus_voltage(), MaxVbusVoltage::V50);
    assert_eq!(vdo.effective_max_vbus_voltage().get::<volt>(), 50);
    // Without a VBUS wire the current field is ignored.
    assert!(!vdo.vbus_through_cable());
    assert_eq!(vdo.max_vbus_current(), None);
    assert_eq!(
        vdo.with_vbus_through_cable(true)
            .max_vbus_current()
            .unwrap()
            .get::<ampere>(),
        5
    );
}

#[test]
fn an_active_cable_needs_vdo2() {
    let parse = |vdos: &[u32]| {
        DiscoverIdentityAck::parse(
            IdentityResponder::CablePlug,
            R3,
            VdmHeader::Structured(ack_header()),
            vdos,
        )
    };
    assert_eq!(
        parse(&[0b100 << 27, 0, 0, 0x0008_2010]),
        Err(DiscoverIdentityError::MissingProductTypeVdo)
    );
    let ack = parse(&[0b100 << 27, 0, 0, 0x0068_2010, 0x4650_2089]).unwrap();
    assert!(matches!(ack.product_type_vdos, ProductTypeVdos::ActiveCable { .. }));
    assert_eq!(ack.vdos().len(), 5);
}

/// The 240 W cable's answer to the meter's SVDM 1.0 request: a PD 3.0
/// message with SVDM 1.0 and the same Cable VDO as its SVDM 2.0 answer.
const SVDM_1_0_CABLE_ACK: &[u8] = &[
    0x8F, 0x5F, 0x41, 0x80, 0x00, 0xFF, 0x0F, 0x06, 0x60, 0x18, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40,
    0x2E, 0x0A, 0x00,
];

#[test]
fn a_pd3_answer_in_svdm_1_0_keeps_the_pd3_layout() {
    let message = Message::from_bytes(SVDM_1_0_CABLE_ACK).unwrap();
    let ack = DiscoverIdentityAck::from_message(IdentityResponder::CablePlug, &message).unwrap();
    assert_eq!(ack.header.vdm_version_major(), VdmVersionMajor::Version10);
    let ProductTypeVdos::PassiveCable(cable) = ack.product_type_vdos else {
        panic!("passive cable VDO expected, got {:?}", ack.product_type_vdos);
    };
    assert_eq!(cable.0, 0x000A_2E40);
    assert!(cable.epr_capable());
    assert_eq!(cable.effective_max_vbus_voltage().get::<volt>(), 50);

    // Not a Vendor_Defined message.
    assert_eq!(
        DiscoverIdentityAck::from_message(
            IdentityResponder::CablePlug,
            &Message::from_bytes(&[0x41, 0x02]).unwrap()
        ),
        Err(DiscoverIdentityError::NotVendorDefined)
    );
}

#[test]
fn a_pd2_answer_keeps_the_cable_vdo_raw() {
    // A PD 2.0 cable: its Cable VDO puts SuperSpeed directionality where
    // PD 3.x has the maximum voltage.
    let header = VdmHeader::Structured(
        ack_header()
            .with_vdm_version_major(VdmVersionMajor::Version10)
            .with_vdm_version_minor(VdmVersionMinor::Version20),
    );
    let vdos = [0b011 << 27 | 0x05AC, 0, 0x1234_0001, 0x0000_0640];
    let ack =
        DiscoverIdentityAck::parse(IdentityResponder::CablePlug, SpecificationRevision::R2_0, header, &vdos).unwrap();

    assert_eq!(ack.id_header.usb_vendor_id(), 0x05AC);
    assert_eq!(ack.product.usb_product_id(), 0x1234);
    let ProductTypeVdos::Unsupported { layout, vdos: raw } = ack.product_type_vdos else {
        panic!("raw VDOs expected, got {:?}", ack.product_type_vdos);
    };
    assert_eq!(layout, UnsupportedLayout::SpecificationRevision(0b01));
    assert_eq!(raw.as_slice(), &[0x0000_0640]);
    assert_eq!(ack.vdos().as_slice(), &vdos);

    // A reserved minor version is not decoded either.
    let header = ack_header().with_vdm_version_minor(VdmVersionMinor::Reserved(2));
    let ack =
        DiscoverIdentityAck::parse(IdentityResponder::CablePlug, R3, VdmHeader::Structured(header), &vdos).unwrap();
    assert!(matches!(
        ack.product_type_vdos,
        ProductTypeVdos::Unsupported {
            layout: UnsupportedLayout::StructuredVdmVersion { .. },
            ..
        }
    ));
}

#[test]
fn unknown_vdo_versions_stay_raw() {
    let parse = |responder, id_header: u32, vdos: &[u32]| {
        let mut all = heapless::Vec::<u32, 7>::from_slice(&[id_header, 0, 0]).unwrap();
        all.extend_from_slice(vdos).unwrap();
        DiscoverIdentityAck::parse(responder, R3, VdmHeader::Structured(ack_header()), &all)
            .unwrap()
            .product_type_vdos
    };
    // A passive cable VDO with version 001b.
    assert_eq!(
        parse(IdentityResponder::CablePlug, 0b011 << 27, &[1 << 21 | 0x40]),
        ProductTypeVdos::Unsupported {
            layout: UnsupportedLayout::VdoVersion(1),
            vdos: RawVdos::new(&[1 << 21 | 0x40]),
        }
    );
    // A DRD whose DFP VDO has an older version.
    let ufp = UfpVdo(0).with_vdo_version(UfpVdo::VERSION_1_3).0;
    let dfp = DfpVdo(0).with_vdo_version(0b001).0;
    assert!(matches!(
        parse(
            IdentityResponder::PortPartner,
            1 << 30 | 0b010 << 27 | 0b010 << 23,
            &[ufp, 0, dfp]
        ),
        ProductTypeVdos::Unsupported {
            layout: UnsupportedLayout::VdoVersion(0b001),
            ..
        }
    ));
}

#[test]
fn deprecated_voltages_count_as_20v() {
    for (code, nominal, effective) in [(0b00, 20, 20), (0b01, 30, 20), (0b10, 40, 20), (0b11, 50, 50)] {
        let cable = PassiveCableVdo(code << 9);
        assert_eq!(cable.max_vbus_voltage().nominal().get::<volt>(), nominal);
        assert_eq!(cable.effective_max_vbus_voltage().get::<volt>(), effective);
    }
    // A VPD counts every code as 20 V.
    assert_eq!(VpdVdo(0b11 << 15).effective_max_vbus_voltage().get::<volt>(), 20);
}

#[test]
fn passive_latency_code_8_differs_from_active() {
    assert_eq!(PassiveCableVdo(0b1000 << 13).cable_latency(), CableLatency::Over70ns);
    assert_eq!(ActiveCableVdo1(0b1000 << 13).cable_latency(), CableLatency::Ns1000);
    assert_eq!(
        PassiveCableVdo(0b1001 << 13).cable_latency(),
        CableLatency::Reserved(0b1001)
    );
    assert_eq!(PassiveCableVdo(0).cable_latency(), CableLatency::Reserved(0));
    assert_eq!(
        PassiveCableVdo(0)
            .with_cable_latency(CableLatency::From60To70ns)
            .cable_latency_code(),
        0b0111
    );
}

#[test]
fn vpd_vdo() {
    let ack = DiscoverIdentityAck::parse(
        IdentityResponder::CablePlug,
        R3,
        VdmHeader::Structured(ack_header()),
        &[0b110 << 27, 0, 0, 1 << 14 | 25 << 7 | 12 << 1 | 1],
    )
    .unwrap();
    let ProductTypeVdos::Vpd(vpd) = ack.product_type_vdos else {
        panic!("VPD VDO expected");
    };
    assert_eq!(vpd.charge_through_current().unwrap().get::<ampere>(), 5);
    assert_eq!(vpd.vbus_impedance_milliohms(), Some(50));
    assert_eq!(vpd.ground_impedance_milliohms(), Some(12));

    let no_charge_through = VpdVdo(0);
    assert_eq!(no_charge_through.charge_through_current(), None);
    assert_eq!(no_charge_through.vbus_impedance_milliohms(), None);
}

#[test]
fn drd_port_partner_skips_the_pad() {
    let id_header = 1 << 31 | 1 << 30 | 0b010 << 27 | 0b010 << 23 | 0b10 << 21 | 0x1209;
    let ufp = UfpVdo(0)
        .with_vdo_version(UfpVdo::VERSION_1_3)
        .with_usb32_device_capable(true)
        .with_vconn_required(true)
        .with_vconn_power(VconnPower::P1_5W)
        .with_usb_highest_speed(UsbHighestSpeed::Usb32Usb4Gen2);
    let dfp = DfpVdo(0)
        .with_vdo_version(DfpVdo::VERSION_1_2)
        .with_usb32_host_capable(true)
        .with_port_number(3);

    let ack = DiscoverIdentityAck::parse(
        IdentityResponder::PortPartner,
        R3,
        VdmHeader::Structured(ack_header()),
        &[id_header, 0, 0, ufp.0, 0, dfp.0],
    )
    .unwrap();
    assert_eq!(ack.id_header.product_type_ufp(), UfpProductType::PdUsbPeripheral);
    assert_eq!(ack.id_header.product_type_dfp(), DfpProductType::PdUsbHost);
    assert_eq!(ack.id_header.connector_type(), ConnectorType::UsbTypeCReceptacle);
    assert_eq!(ack.product_type_vdos, ProductTypeVdos::Drd { ufp, dfp });
    assert_eq!(ufp.device_capability(), 0b0100);
    assert_eq!(ufp.vconn_power().power().unwrap().get::<milliwatt>(), 1_500);
    assert_eq!(dfp.port_number(), 3);
    assert_eq!(ack.vdos().as_slice(), &[id_header, 0, 0, ufp.0, 0, dfp.0]);
}

#[test]
fn port_partner_product_types() {
    let parse = |vdos: &[u32]| {
        DiscoverIdentityAck::parse(
            IdentityResponder::PortPartner,
            R3,
            VdmHeader::Structured(ack_header()),
            vdos,
        )
    };
    // A power brick returns only a DFP VDO.
    let ack = parse(&[0b011 << 23, 0, 0, DfpVdo(0).with_vdo_version(DfpVdo::VERSION_1_2).0]).unwrap();
    assert!(matches!(ack.product_type_vdos, ProductTypeVdos::Dfp(_)));
    // A PSD returns none; extra objects are ignored.
    let ack = parse(&[0b011 << 27, 0, 0, 0xDEAD_BEEF]).unwrap();
    assert_eq!(ack.product_type_vdos, ProductTypeVdos::None);
    // The same bits mean "passive cable" to a cable plug.
    let ack = DiscoverIdentityAck::parse(
        IdentityResponder::CablePlug,
        R3,
        VdmHeader::Structured(ack_header()),
        &[0b011 << 27, 0, 0, 0x0008_4040],
    )
    .unwrap();
    assert!(matches!(ack.product_type_vdos, ProductTypeVdos::PassiveCable(_)));
    // A hub without its UFP VDO is incomplete.
    assert_eq!(
        parse(&[0b001 << 27, 0, 0]),
        Err(DiscoverIdentityError::MissingProductTypeVdo)
    );
}

#[test]
fn other_vdms_are_rejected() {
    let parse =
        |header: VdmHeader, vdos: &[u32]| DiscoverIdentityAck::parse(IdentityResponder::CablePlug, R3, header, vdos);
    let vdos = [0b011 << 27, 0, 0, 0];

    assert_eq!(
        parse(VdmHeader::from(0x163E_0000), &vdos),
        Err(DiscoverIdentityError::Unstructured)
    );
    assert_eq!(
        parse(
            VdmHeader::Structured(ack_header().with_standard_or_vid(DPTC_SID)),
            &vdos
        ),
        Err(DiscoverIdentityError::NotPdSid(DPTC_SID))
    );
    assert_eq!(
        parse(
            VdmHeader::Structured(ack_header().with_command(VdmCommand::DiscoverSVIDS)),
            &vdos
        ),
        Err(DiscoverIdentityError::NotDiscoverIdentity(VdmCommand::DiscoverSVIDS))
    );
    assert_eq!(
        parse(
            VdmHeader::Structured(ack_header().with_command_type(VdmCommandType::ResponderNAK)),
            &[]
        ),
        Err(DiscoverIdentityError::NotAck(VdmCommandType::ResponderNAK))
    );
    assert_eq!(
        parse(VdmHeader::Structured(ack_header()), &vdos[..2]),
        Err(DiscoverIdentityError::TooFewVdos(2))
    );
}

#[test]
fn svid_specific_and_reserved_commands_decode() {
    assert_eq!(VdmCommand::from(0x10), VdmCommand::SvidSpecific(0x10));
    assert_eq!(VdmCommand::from(0x1F), VdmCommand::SvidSpecific(0x1F));
    assert_eq!(VdmCommand::from(0), VdmCommand::Reserved(0));
    assert_eq!(VdmCommand::from(7), VdmCommand::Reserved(7));
    assert_eq!(DisplayPortCommand::from(0x11), DisplayPortCommand::Configure);
    // A vendor VDM with a vendor command decodes without panicking.
    let header = VdmHeaderStructured(0x1234_8000 | 0x15);
    assert_eq!(header.command(), VdmCommand::SvidSpecific(0x15));
}

#[test]
fn every_field_value_decodes_without_panicking() {
    // The Debug impls read every field, so they cover all getters.
    for shift in 0..32 {
        for pattern in [0u32, u32::MAX, 0x5555_5555, 0xAAAA_AAAA] {
            let raw = pattern.rotate_left(shift);
            let _ = format!(
                "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}",
                VdmHeader::from(raw),
                IdHeaderVdo(raw),
                CertStatVdo(raw),
                ProductVdo(raw),
                UfpVdo(raw),
                DfpVdo(raw),
                PassiveCableVdo(raw),
                ActiveCableVdo1(raw),
                ActiveCableVdo2(raw),
                VpdVdo(raw),
                DisplayPortCapabilities(raw),
                (
                    PassiveCableVdo(raw).cable_latency(),
                    ActiveCableVdo1(raw).cable_latency(),
                    UfpVdo(raw).vconn_power().power()
                ),
            );
            let _ = format!(
                "{:?}{:?}{:?}{:?}{:?}{:?}",
                DisplayPortStatus(raw),
                DisplayPortConfigure(raw),
                ThunderboltCableModeVdo(raw),
                ThunderboltDeviceModeVdo(raw),
                DiscoverSvidsAck::parse(VdmHeader::from(raw), &[raw; 6]),
                DiscoverModesAck::parse(VdmHeader::from(raw), &[raw; 6]),
            );
            for responder in [IdentityResponder::PortPartner, IdentityResponder::CablePlug] {
                let _ = DiscoverIdentityAck::parse(responder, R3, VdmHeader::Structured(ack_header()), &[raw; 6]);
            }
        }
    }
}

#[test]
fn wire_enums_round_trip() {
    for code in 0..=u8::MAX {
        assert_eq!(u8::from(UsbHighestSpeed::from(code)), code);
        assert_eq!(u8::from(CablePlugProductType::from(code)), code);
        assert_eq!(u8::from(UfpProductType::from(code)), code);
        assert_eq!(u8::from(DfpProductType::from(code)), code);
        assert_eq!(u8::from(VbusCurrentHandling::from(code)), code);
        assert_eq!(u8::from(VdmCommand::from(code)), code);
    }
    for code in 0..16 {
        assert_eq!(CableLatency::from_passive_code(code).code(), code);
        assert_eq!(CableLatency::from_active_code(code).code(), code);
    }
}

#[test]
fn a_reserved_passive_current_code_assumes_3a() {
    let cable = PassiveCableVdo(0);
    assert_eq!(cable.vbus_current(), VbusCurrentHandling::Reserved(0));
    assert_eq!(cable.max_vbus_current(), None);
    assert_eq!(cable.assumed_max_vbus_current().get::<ampere>(), 3);
    assert_eq!(PassiveCableVdo(0b10 << 5).assumed_max_vbus_current().get::<ampere>(), 5);
}

/// Discover SVIDs ACK of a USB4 Gen 3 passive cable, captured by a KM003C on SOP'.
const USB4_CABLE_SVIDS_ACK: &[u8] = &[
    0x8F, 0x33, 0x42, 0xA0, 0x00, 0xFF, 0x4E, 0x1E, 0x87, 0x80, 0x00, 0x00, 0x00, 0x00,
];

#[test]
fn captured_discover_svids_ack() {
    let (header, vdos) = vendor_defined(USB4_CABLE_SVIDS_ACK);
    let ack = DiscoverSvidsAck::parse(header, &vdos).unwrap();
    assert_eq!(ack.svids(), &[TBT_SVID, 0x1E4E]);
    assert!(ack.complete);

    // An odd count ends inside the last VDO.
    let ack = DiscoverSvidsAck::parse(header, &[0xFF01_8087, 0x1234_0000]).unwrap();
    assert_eq!(ack.svids(), &[DPTC_SID, TBT_SVID, 0x1234]);
    assert!(ack.complete);
    // Twelve SVIDs without a terminator: more follow.
    let ack = DiscoverSvidsAck::parse(header, &[0x0001_0002; 6]).unwrap();
    assert_eq!(ack.svids().len(), 12);
    assert!(!ack.complete);

    let nak = VdmHeader::Structured(
        ack_header()
            .with_command(VdmCommand::DiscoverSVIDS)
            .with_command_type(VdmCommandType::ResponderNAK),
    );
    assert_eq!(
        DiscoverSvidsAck::parse(nak, &[]),
        Err(DiscoveryError::NotAck(VdmCommandType::ResponderNAK))
    );
    assert_eq!(DiscoverSvidsAck::parse(header, &[]), Err(DiscoveryError::NoVdos));
    assert_eq!(
        DiscoverSvidsAck::parse(VdmHeader::Structured(ack_header()), &[1]),
        Err(DiscoveryError::UnexpectedCommand(VdmCommand::DiscoverIdentity))
    );
}

#[test]
fn thunderbolt_cable_mode() {
    let header = VdmHeader::Structured(
        ack_header()
            .with_standard_or_vid(TBT_SVID)
            .with_command(VdmCommand::DiscoverModes),
    );
    let vdo = u32::from(TBT_MODE) | 0b011 << 16 | 0b01 << 19 | 1 << 22 | 1 << 25;
    let ack = DiscoverModesAck::parse(header, &[vdo]).unwrap();
    assert_eq!(ack.svid(), TBT_SVID);

    let mode = ThunderboltCableModeVdo(ack.modes()[0]);
    assert_eq!(mode.tbt_mode(), TBT_MODE);
    assert_eq!(mode.cable_speed(), ThunderboltCableSpeed::Gbps10And20);
    assert_eq!(
        mode.rounded_support(),
        ThunderboltRoundedSupport::Gen3Gen4RoundedAndNonRounded
    );
    assert!(!mode.optical());
    assert!(mode.retimer());
    assert!(!mode.unidirectional_link_training());
    assert!(mode.active());

    let device = ThunderboltDeviceModeVdo(u32::from(TBT_MODE) | 1 << 16);
    assert!(device.tbt3_adapter());
    assert_eq!(DiscoverModesAck::parse(header, &[]), Err(DiscoveryError::NoVdos));
    // Discover Modes is valid with any SVID.
    let dp = VdmHeader::Structured(
        ack_header()
            .with_standard_or_vid(DPTC_SID)
            .with_command(VdmCommand::DiscoverModes),
    );
    assert_eq!(DiscoverModesAck::parse(dp, &[1, 2]).unwrap().modes(), &[1, 2]);
}

#[test]
fn displayport_objects() {
    // A monitor: UFP_D on a receptacle with pin assignments C and E.
    let caps = DisplayPortCapabilities(0x0014_0045);
    assert_eq!(caps.capability(), DisplayPortCapability::UfpD);
    assert!(caps.receptacle_indication());
    assert_eq!(caps.signaling_rate(), 0b0001);
    assert_eq!(
        pin_assignments(caps.ufp_d_pin_assignments()).collect::<heapless::String<6>>(),
        "CE"
    );
    assert_eq!(caps.cable_type(), DisplayPortCableType::Passive);
    assert_eq!(caps.effective_ufp_d_pins(), 0b1_0100);
    // An adapter with a captive plug lists its UFP_D pins in the DFP_D field.
    let adapter = DisplayPortCapabilities(0x0000_0C05);
    assert!(!adapter.receptacle_indication());
    assert_eq!(
        pin_assignments(adapter.effective_ufp_d_pins()).collect::<heapless::String<6>>(),
        "CD"
    );

    let status = DisplayPortStatus(0x0000_009A);
    assert_eq!(status.connection(), DisplayPortConnection::UfpD);
    assert!(status.enabled() && status.multi_function_preferred() && status.hpd_high());
    assert!(!status.irq_hpd() && !status.power_low());

    let configure = DisplayPortConfigure(0)
        .with_configuration(DisplayPortConfiguration::UfpUAsUfpD)
        .with_signaling_rate(1)
        .with_pin_assignment(1 << 3);
    assert_eq!(configure.0, 0x0000_0806);
    assert_eq!(
        pin_assignments(configure.pin_assignment()).collect::<heapless::String<6>>(),
        "D"
    );
}
