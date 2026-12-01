//! Revision message, the Revision Message Data Object (RMDO), per PD 3.2
//! Sec. 6.4.12 and Table 6.52.
use proc_bitfield::bitfield;

bitfield! {
    /// The highest USB PD revision and version a port supports.
    #[derive(Clone, Copy, PartialEq, Eq)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct RevisionDataObject(pub u32): Debug, FromStorage, IntoStorage {
        /// Revision, major (3 for USB PD 3.2).
        pub revision_major: u8 @ 28..=31,
        /// Revision, minor (2 for USB PD 3.2).
        pub revision_minor: u8 @ 24..=27,
        /// Version, major (1 for Version 1.1).
        pub version_major: u8 @ 20..=23,
        /// Version, minor (1 for Version 1.1).
        pub version_minor: u8 @ 16..=19,
    }
}

#[cfg(test)]
mod tests {
    use crate::protocol_layer::message::data::Data;
    use crate::protocol_layer::message::{Message, Payload};

    #[test]
    fn revision_3_2_version_1_1() {
        // PD 3.2 Sec. 6.4.12's example, sent as a Revision message (one data object).
        let wire = [0xAC, 0x11, 0x00, 0x00, 0x11, 0x32];
        let message = Message::from_bytes(&wire).unwrap();
        let Some(Payload::Data(Data::Revision(revision))) = message.payload else {
            panic!("Revision expected, got {:?}", message.payload);
        };
        assert_eq!(revision.0, 0x3211_0000);
        assert_eq!((revision.revision_major(), revision.revision_minor()), (3, 2));
        assert_eq!((revision.version_major(), revision.version_minor()), (1, 1));

        let mut buffer = [0; 6];
        assert_eq!(message.to_bytes(&mut buffer), 6);
        assert_eq!(buffer, wire);
    }
}
