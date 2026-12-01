//! Get_Manufacturer_Info and Manufacturer_Info, per PD 3.2 Sec. 6.5.6 and 6.5.7.
//!
//! A port asks its port partner, a cable plug (on SOP' or SOP'') or one of a
//! partner's batteries for its USB vendor and product IDs and a short
//! manufacturer string.
use byteorder::{ByteOrder, LittleEndian};
use heapless::Vec;

/// What a Get_Manufacturer_Info message asks about, per PD 3.2 Table 6.60.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ManufacturerInfoTarget {
    /// The port or cable plug that receives the message.
    PortOrCablePlug,
    /// A battery, numbered from zero: 0...3 are fixed batteries, 4...7 hot
    /// swappable ones.
    Battery(u8),
    /// A reserved target code, with the raw reference byte.
    Reserved {
        /// The target code.
        target: u8,
        /// The reference byte.
        reference: u8,
    },
}

/// Get_Manufacturer_Info, the Get Manufacturer Info Data Block (GMIDB).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GetManufacturerInfo {
    /// What the request asks about.
    pub target: ManufacturerInfoTarget,
}

impl GetManufacturerInfo {
    /// Size of the data block in bytes.
    pub const SIZE: usize = 2;

    /// Decode the data block, or `None` if it is shorter than two bytes.
    pub fn from_bytes(buf: &[u8]) -> Option<Self> {
        let [target, reference, ..] = *buf else {
            return None;
        };
        let target = match target {
            0 => ManufacturerInfoTarget::PortOrCablePlug,
            1 => ManufacturerInfoTarget::Battery(reference),
            target => ManufacturerInfoTarget::Reserved { target, reference },
        };
        Some(Self { target })
    }

    /// Write the data block, returning the number of bytes written.
    pub fn to_bytes(&self, buf: &mut [u8]) -> usize {
        let (target, reference) = match self.target {
            // The reference is reserved and zero unless a battery is asked about.
            ManufacturerInfoTarget::PortOrCablePlug => (0, 0),
            ManufacturerInfoTarget::Battery(battery) => (1, battery),
            ManufacturerInfoTarget::Reserved { target, reference } => (target, reference),
        };
        buf[0] = target;
        buf[1] = reference;
        Self::SIZE
    }
}

/// Manufacturer_Info, the Manufacturer Info Data Block (MIDB), per PD 3.2 Table 6.61.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ManufacturerInfo {
    /// USB-IF vendor ID; 0xFFFF when the vendor has none or the target is invalid.
    pub vid: u16,
    /// Product ID assigned by the manufacturer.
    pub pid: u16,
    /// The manufacturer string bytes as sent, up to the null terminator.
    string: Vec<u8, { ManufacturerInfo::MAX_STRING_LEN }>,
}

impl ManufacturerInfo {
    /// The longest manufacturer string, without its null terminator.
    pub const MAX_STRING_LEN: usize = 21;
    /// What a responder sends when it does not recognise the requested target.
    pub const NOT_SUPPORTED: &'static str = "Not Supported";

    /// Create a data block; `None` if the string is longer than
    /// [`MAX_STRING_LEN`](Self::MAX_STRING_LEN) or contains a null byte.
    pub fn new(vid: u16, pid: u16, string: &[u8]) -> Option<Self> {
        if string.contains(&0) {
            return None;
        }
        Some(Self {
            vid,
            pid,
            string: Vec::from_slice(string).ok()?,
        })
    }

    /// Decode the data block, or `None` if it is shorter than the four ID bytes.
    ///
    /// The string ends at the first null byte or after
    /// [`MAX_STRING_LEN`](Self::MAX_STRING_LEN) bytes; a missing terminator
    /// is accepted.
    pub fn from_bytes(buf: &[u8]) -> Option<Self> {
        let ids = buf.get(..4)?;
        let string = &buf[4..];
        let end = string.iter().position(|&byte| byte == 0).unwrap_or(string.len());
        let string = &string[..end.min(Self::MAX_STRING_LEN)];
        Some(Self {
            vid: LittleEndian::read_u16(&ids[..2]),
            pid: LittleEndian::read_u16(&ids[2..]),
            string: Vec::from_slice(string).ok()?,
        })
    }

    /// The manufacturer string bytes, without the null terminator.
    pub fn string_bytes(&self) -> &[u8] {
        &self.string
    }

    /// The manufacturer string, if it is valid UTF-8 (the specification asks for ASCII).
    pub fn string(&self) -> Option<&str> {
        core::str::from_utf8(&self.string).ok()
    }

    /// Whether the responder did not recognise the requested target.
    pub fn is_not_supported(&self) -> bool {
        self.string_bytes() == Self::NOT_SUPPORTED.as_bytes()
    }

    /// Size of the data block in bytes, including the null terminator.
    pub fn data_size(&self) -> usize {
        4 + self.string.len() + 1
    }

    /// Write the data block, returning the number of bytes written.
    pub fn to_bytes(&self, buf: &mut [u8]) -> usize {
        LittleEndian::write_u16(&mut buf[..2], self.vid);
        LittleEndian::write_u16(&mut buf[2..4], self.pid);
        buf[4..4 + self.string.len()].copy_from_slice(&self.string);
        buf[4 + self.string.len()] = 0;
        self.data_size()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol_layer::message::extended::Extended;
    use crate::protocol_layer::message::{Message, Payload};

    // A POWER-Z KM003C (firmware 2.0.7) running its USB-C eMarker module
    // asks a passive cable's plug on SOP' about battery 1, then about itself.
    const GET_BATTERY_1: &[u8] = &[0x86, 0x94, 0x02, 0x80, 0x01, 0x01];
    const BATTERY_NOT_SUPPORTED: &[u8] = &[
        0x87, 0xD5, 0x12, 0x80, 0xFF, 0xFF, 0x00, 0x00, b'N', b'o', b't', b' ', b'S', b'u', b'p', b'p', b'o', b'r',
        b't', b'e', b'd', 0x00,
    ];
    const GET_CABLE_PLUG: &[u8] = &[0x86, 0x96, 0x02, 0x80, 0x00, 0x00];
    const CABLE_PLUG_INFO: &[u8] = &[0x87, 0xA7, 0x05, 0x80, 0x0F, 0x06, 0x00, 0x00, 0x00];

    fn extended(wire: &[u8]) -> Extended {
        match Message::from_bytes(wire).unwrap().payload {
            Some(Payload::Extended(extended)) => extended,
            other => panic!("not an extended message: {other:?}"),
        }
    }

    fn round_trip(wire: &[u8]) {
        let message = Message::from_bytes(wire).unwrap();
        let mut buffer = [0; 30];
        let len = message.to_bytes(&mut buffer);
        assert_eq!(&buffer[..len], wire);
    }

    #[test]
    fn captured_requests() {
        let request = |wire| match extended(wire) {
            Extended::GetManufacturerInfo(request) => request.target,
            other => panic!("Get_Manufacturer_Info expected, got {other:?}"),
        };
        assert_eq!(request(GET_BATTERY_1), ManufacturerInfoTarget::Battery(1));
        assert_eq!(request(GET_CABLE_PLUG), ManufacturerInfoTarget::PortOrCablePlug);
        round_trip(GET_BATTERY_1);
        round_trip(GET_CABLE_PLUG);
    }

    #[test]
    fn captured_answers() {
        let Extended::ManufacturerInfo(battery) = extended(BATTERY_NOT_SUPPORTED) else {
            panic!("Manufacturer_Info expected");
        };
        assert_eq!((battery.vid, battery.pid), (0xFFFF, 0));
        assert_eq!(battery.string(), Some(ManufacturerInfo::NOT_SUPPORTED));
        assert!(battery.is_not_supported());

        let Extended::ManufacturerInfo(cable) = extended(CABLE_PLUG_INFO) else {
            panic!("Manufacturer_Info expected");
        };
        assert_eq!((cable.vid, cable.pid), (0x060F, 0));
        assert_eq!(cable.string(), Some(""));
        assert!(!cable.is_not_supported());

        round_trip(BATTERY_NOT_SUPPORTED);
        round_trip(CABLE_PLUG_INFO);
    }

    #[test]
    fn malformed_blocks() {
        assert_eq!(GetManufacturerInfo::from_bytes(&[0]), None);
        assert_eq!(
            GetManufacturerInfo::from_bytes(&[7, 3]).unwrap().target,
            ManufacturerInfoTarget::Reserved {
                target: 7,
                reference: 3
            }
        );
        assert_eq!(ManufacturerInfo::from_bytes(&[0x0F, 0x06, 0]), None);
        // No terminator, and a string longer than the limit.
        let mut long = [b'A'; 30];
        long[..4].copy_from_slice(&[1, 0, 2, 0]);
        let info = ManufacturerInfo::from_bytes(&long).unwrap();
        assert_eq!(info.string_bytes().len(), ManufacturerInfo::MAX_STRING_LEN);
        // Invalid UTF-8 is kept as bytes.
        let info = ManufacturerInfo::from_bytes(&[1, 0, 2, 0, 0xFF, 0]).unwrap();
        assert_eq!(info.string(), None);
        assert_eq!(info.string_bytes(), &[0xFF]);

        assert!(ManufacturerInfo::new(1, 2, &[b'a'; 22]).is_none());
        assert!(ManufacturerInfo::new(1, 2, b"a\0b").is_none());
        let info = ManufacturerInfo::new(0x1209, 0x0001, b"usbpd").unwrap();
        let mut buffer = [0xAA; 26];
        assert_eq!(info.to_bytes(&mut buffer), 10);
        assert_eq!(ManufacturerInfo::from_bytes(&buffer[..10]).unwrap(), info);
    }
}
