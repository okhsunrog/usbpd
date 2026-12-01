//! Source_Capabilities_Extended, the Source Capabilities Extended Data Block
//! (SCEDB), per PD 3.2 Sec. 6.5.1 and Table 6.54.
use byteorder::{ByteOrder, LittleEndian};
use proc_bitfield::bitfield;

bitfield! {
    /// A Peak Current field of the SCEDB (offsets 14, 16 and 18).
    #[derive(Clone, Copy, PartialEq, Eq, Default)]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct PeakCurrent(pub u16): Debug, FromStorage, IntoStorage {
        /// Overload in 10 % steps; values above 25 count as 250 %.
        pub overload_tenths: u8 @ 0..=4,
        /// Overload period in 20 ms steps.
        pub period_20ms: u8 @ 5..=10,
        /// Duty cycle in 5 % steps.
        pub duty_cycle_5_percent: u8 @ 11..=14,
        /// VBUS voltage droop during the overload.
        pub vbus_droop: bool @ 15,
    }
}

impl PeakCurrent {
    /// Overload in percent, clipped to 250 %.
    pub fn overload_percent(&self) -> u16 {
        u16::from(self.overload_tenths().min(25)) * 10
    }

    /// Overload period in milliseconds.
    pub fn period_ms(&self) -> u16 {
        u16::from(self.period_20ms()) * 20
    }

    /// Duty cycle in percent.
    pub fn duty_cycle_percent(&self) -> u8 {
        self.duty_cycle_5_percent() * 5
    }
}

/// The 25-byte Source Capabilities Extended Data Block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SourceCapabilitiesExtended {
    /// The block as sent.
    pub raw: [u8; Self::SIZE],
}

impl SourceCapabilitiesExtended {
    /// Size of the data block in bytes.
    pub const SIZE: usize = 25;

    /// Decode the data block, or `None` if it is shorter than 25 bytes.
    pub fn from_bytes(buf: &[u8]) -> Option<Self> {
        Some(Self {
            raw: buf.get(..Self::SIZE)?.try_into().ok()?,
        })
    }

    /// Write the data block, returning the number of bytes written.
    pub fn to_bytes(&self, buf: &mut [u8]) -> usize {
        buf[..Self::SIZE].copy_from_slice(&self.raw);
        Self::SIZE
    }

    /// USB-IF vendor ID; 0xFFFF when the vendor has none.
    pub fn vid(&self) -> u16 {
        LittleEndian::read_u16(&self.raw[0..2])
    }

    /// Product ID.
    pub fn pid(&self) -> u16 {
        LittleEndian::read_u16(&self.raw[2..4])
    }

    /// USB-IF XID; zero when the vendor has none.
    pub fn xid(&self) -> u32 {
        LittleEndian::read_u32(&self.raw[4..8])
    }

    /// Firmware version.
    pub fn fw_version(&self) -> u8 {
        self.raw[8]
    }

    /// Hardware version.
    pub fn hw_version(&self) -> u8 {
        self.raw[9]
    }

    /// Voltage regulation load step: 150 mA/µs (`Some(150)`), 500 mA/µs
    /// (`Some(500)`), or `None` for a reserved code.
    pub fn load_step_ma_per_us(&self) -> Option<u16> {
        match self.raw[10] & 0b11 {
            0b00 => Some(150),
            0b01 => Some(500),
            _ => None,
        }
    }

    /// Voltage regulation magnitude: 90 % of IoC when set, otherwise 25 %.
    pub fn ioc_90_percent(&self) -> bool {
        self.raw[10] & 0b100 != 0
    }

    /// Holdup time in milliseconds after the AC input is removed; zero when not supported.
    pub fn holdup_time_ms(&self) -> u8 {
        self.raw[11]
    }

    /// LPS compliant (SPR).
    pub fn lps_compliant(&self) -> bool {
        self.raw[12] & 0b001 != 0
    }

    /// PS1 compliant (SPR).
    pub fn ps1_compliant(&self) -> bool {
        self.raw[12] & 0b010 != 0
    }

    /// PS2 compliant (SPR).
    pub fn ps2_compliant(&self) -> bool {
        self.raw[12] & 0b100 != 0
    }

    /// Low touch current EPS.
    pub fn low_touch_current(&self) -> bool {
        self.raw[13] & 0b001 != 0
    }

    /// Ground pin supported.
    pub fn ground_pin(&self) -> bool {
        self.raw[13] & 0b010 != 0
    }

    /// Ground pin intended for protective earth.
    pub fn ground_pin_protective_earth(&self) -> bool {
        self.raw[13] & 0b100 != 0
    }

    /// Peak Current 1, 2 and 3.
    pub fn peak_currents(&self) -> [PeakCurrent; 3] {
        [14, 16, 18].map(|offset| PeakCurrent(LittleEndian::read_u16(&self.raw[offset..offset + 2])))
    }

    /// Touch Temp: 0 for IEC 60950-1, 1 and 2 for IEC 62368-1 TS1 and TS2.
    pub fn touch_temp(&self) -> u8 {
        self.raw[20]
    }

    /// An external supply is present.
    pub fn external_supply(&self) -> bool {
        self.raw[21] & 0b001 != 0
    }

    /// The external supply is unconstrained; meaningful only with an external supply.
    pub fn external_supply_unconstrained(&self) -> bool {
        self.raw[21] & 0b010 != 0
    }

    /// An internal battery is present.
    pub fn internal_battery(&self) -> bool {
        self.raw[21] & 0b100 != 0
    }

    /// Number of fixed batteries.
    pub fn fixed_batteries(&self) -> u8 {
        self.raw[22] & 0x0F
    }

    /// Number of hot swappable battery slots.
    pub fn hot_swappable_battery_slots(&self) -> u8 {
        self.raw[22] >> 4
    }

    /// SPR Source PDP rating in watts.
    pub fn spr_pdp_watts(&self) -> u8 {
        self.raw[23] & 0x7F
    }

    /// EPR Source PDP rating in watts; zero for an SPR-only source.
    pub fn epr_pdp_watts(&self) -> u8 {
        self.raw[24]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields() {
        let mut raw = [0u8; 25];
        raw[..4].copy_from_slice(&[0xD1, 0x2B, 0x34, 0x12]);
        raw[4..8].copy_from_slice(&0x0000_10FAu32.to_le_bytes());
        raw[8..14].copy_from_slice(&[7, 2, 0b101, 16, 0b011, 0b011]);
        // 150 %, 10 ms... 200 ms period, 50 % duty, droop.
        let peak = 15 | 10 << 5 | 10 << 11 | 1 << 15;
        raw[14..16].copy_from_slice(&u16::to_le_bytes(peak));
        raw[16..18].copy_from_slice(&u16::to_le_bytes(30));
        raw[20..25].copy_from_slice(&[1, 0b101, 0x12, 100, 140]);
        let caps = SourceCapabilitiesExtended::from_bytes(&raw).unwrap();

        assert_eq!((caps.vid(), caps.pid(), caps.xid()), (0x2BD1, 0x1234, 0x10FA));
        assert_eq!((caps.fw_version(), caps.hw_version()), (7, 2));
        assert_eq!(caps.load_step_ma_per_us(), Some(500));
        assert!(caps.ioc_90_percent());
        assert_eq!(caps.holdup_time_ms(), 16);
        assert!(caps.lps_compliant() && caps.ps1_compliant() && !caps.ps2_compliant());
        assert!(caps.low_touch_current() && caps.ground_pin() && !caps.ground_pin_protective_earth());
        let [first, second, third] = caps.peak_currents();
        assert_eq!(
            (first.overload_percent(), first.period_ms(), first.duty_cycle_percent()),
            (150, 200, 50)
        );
        assert!(first.vbus_droop());
        assert_eq!(second.overload_percent(), 250, "values above 25 are clipped");
        assert_eq!(third, PeakCurrent(0));
        assert_eq!(caps.touch_temp(), 1);
        assert!(caps.external_supply() && !caps.external_supply_unconstrained() && caps.internal_battery());
        assert_eq!((caps.fixed_batteries(), caps.hot_swappable_battery_slots()), (2, 1));
        assert_eq!((caps.spr_pdp_watts(), caps.epr_pdp_watts()), (100, 140));

        let mut buffer = [0; 25];
        assert_eq!(caps.to_bytes(&mut buffer), 25);
        assert_eq!(buffer, raw);
        assert!(SourceCapabilitiesExtended::from_bytes(&raw[..24]).is_none());
    }
}
