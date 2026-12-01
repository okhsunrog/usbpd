//! Status and PPS_Status, per PD 3.2 Sec. 6.5.2 and 6.5.10.
use byteorder::{ByteOrder, LittleEndian};
use heapless::Vec;

/// Temperature status of a port or a PPS source, per PD 3.2 Tables 6.55 and 6.62.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TemperatureStatus {
    /// Not supported.
    NotSupported,
    /// Normal.
    Normal,
    /// Warning.
    Warning,
    /// Over temperature.
    OverTemperature,
}

impl TemperatureStatus {
    fn from_bits(bits: u8) -> Self {
        match bits & 0b11 {
            0b00 => Self::NotSupported,
            0b01 => Self::Normal,
            0b10 => Self::Warning,
            _ => Self::OverTemperature,
        }
    }
}

/// A Status message payload. Its layout depends on who answered: a port on
/// SOP sends the 7-byte SDB ([`port`](Self::port)), a cable plug on SOP' or
/// SOP'' the 2-byte SPDB ([`cable_plug`](Self::cable_plug)).
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Status {
    raw: Vec<u8, 7>,
}

impl Status {
    /// Keep up to seven bytes of a Status payload.
    pub fn from_bytes(buf: &[u8]) -> Self {
        Self {
            raw: buf.iter().copied().take(7).collect(),
        }
    }

    /// The payload as sent.
    pub fn as_bytes(&self) -> &[u8] {
        &self.raw
    }

    /// Write the payload, returning the number of bytes written.
    pub fn to_bytes(&self, buf: &mut [u8]) -> usize {
        buf[..self.raw.len()].copy_from_slice(&self.raw);
        self.raw.len()
    }

    /// The SOP Status Data Block, or `None` if the payload is shorter than 7 bytes.
    pub fn port(&self) -> Option<PortStatus> {
        Some(PortStatus(self.raw.as_slice().try_into().ok()?))
    }

    /// The SOP'/SOP'' Status Data Block, or `None` if the payload is shorter than 2 bytes.
    pub fn cable_plug(&self) -> Option<CablePlugStatus> {
        Some(CablePlugStatus(self.raw.get(..2)?.try_into().ok()?))
    }
}

/// Internal temperature: `None` when not supported, `Some(1)` for under 2 °C.
fn internal_temp(byte: u8) -> Option<u8> {
    (byte != 0).then_some(byte)
}

/// The SOP Status Data Block (SDB), per PD 3.2 Table 6.55.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PortStatus(pub [u8; 7]);

impl PortStatus {
    /// Internal temperature in °C; `None` when not supported, 1 for under 2 °C.
    pub fn internal_temp_celsius(&self) -> Option<u8> {
        internal_temp(self.0[0])
    }

    /// External power is present.
    pub fn external_power(&self) -> bool {
        self.0[1] & 1 << 1 != 0
    }

    /// The external power is AC (otherwise DC); meaningful with external power.
    pub fn external_power_ac(&self) -> bool {
        self.0[1] & 1 << 2 != 0
    }

    /// Powered from a battery.
    pub fn battery_power(&self) -> bool {
        self.0[1] & 1 << 3 != 0
    }

    /// Powered from an internal source other than a battery.
    pub fn internal_non_battery_power(&self) -> bool {
        self.0[1] & 1 << 4 != 0
    }

    /// The batteries providing power: hot swappable in the upper nibble, fixed in the lower.
    pub fn present_battery_input(&self) -> u8 {
        self.0[2]
    }

    /// An over-current event.
    pub fn ocp_event(&self) -> bool {
        self.0[3] & 1 << 1 != 0
    }

    /// An over-temperature event.
    pub fn otp_event(&self) -> bool {
        self.0[3] & 1 << 2 != 0
    }

    /// An over-voltage event.
    pub fn ovp_event(&self) -> bool {
        self.0[3] & 1 << 3 != 0
    }

    /// In PPS mode: current limit mode (otherwise constant voltage).
    pub fn pps_current_limit(&self) -> bool {
        self.0[3] & 1 << 4 != 0
    }

    /// Temperature status.
    pub fn temperature_status(&self) -> TemperatureStatus {
        TemperatureStatus::from_bits(self.0[4] >> 1)
    }

    /// Power Status bits 1...5: power limited by the cable, by other ports,
    /// by the external power, by events, by temperature.
    pub fn power_status(&self) -> u8 {
        self.0[5]
    }

    /// New Power State (bits 0...2 of Power State Change): 1 = S0,
    /// 2 = Modern Standby, 3 = S3, 4 = S4, 5 = S5, 6 = G3; 0 when not supported.
    pub fn new_power_state(&self) -> u8 {
        self.0[6] & 0b111
    }

    /// New Power State indicator (bits 3...5): 0 = off, 1 = on, 2 = blinking, 3 = breathing LED.
    pub fn new_power_state_indicator(&self) -> u8 {
        (self.0[6] >> 3) & 0b111
    }
}

/// The SOP'/SOP'' Status Data Block (SPDB), per PD 3.2 Table 6.56.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CablePlugStatus(pub [u8; 2]);

impl CablePlugStatus {
    /// The plug's internal temperature in °C; `None` when not supported, 1 for under 2 °C.
    pub fn internal_temp_celsius(&self) -> Option<u8> {
        internal_temp(self.0[0])
    }

    /// The plug is in thermal shutdown.
    pub fn thermal_shutdown(&self) -> bool {
        self.0[1] & 1 != 0
    }
}

/// The PPS Status Data Block (PPSSDB), per PD 3.2 Table 6.62.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PpsStatus(pub [u8; 4]);

impl PpsStatus {
    /// Size of the data block in bytes.
    pub const SIZE: usize = 4;

    /// Decode the data block, or `None` if it is shorter than 4 bytes.
    pub fn from_bytes(buf: &[u8]) -> Option<Self> {
        Some(Self(buf.get(..Self::SIZE)?.try_into().ok()?))
    }

    /// Write the data block, returning the number of bytes written.
    pub fn to_bytes(&self, buf: &mut [u8]) -> usize {
        buf[..Self::SIZE].copy_from_slice(&self.0);
        Self::SIZE
    }

    /// Output voltage in millivolts, or `None` when not supported.
    pub fn output_voltage_mv(&self) -> Option<u32> {
        match LittleEndian::read_u16(&self.0[0..2]) {
            0xFFFF => None,
            raw => Some(u32::from(raw) * 20),
        }
    }

    /// Output current in milliamperes, or `None` when not supported.
    pub fn output_current_ma(&self) -> Option<u32> {
        match self.0[2] {
            0xFF => None,
            raw => Some(u32::from(raw) * 50),
        }
    }

    /// Temperature status (PTF).
    pub fn temperature_status(&self) -> TemperatureStatus {
        TemperatureStatus::from_bits(self.0[3] >> 1)
    }

    /// Current limit mode (OMF); otherwise constant voltage.
    pub fn current_limit(&self) -> bool {
        self.0[3] & 1 << 3 != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol_layer::message::extended::Extended;
    use crate::protocol_layer::message::{Message, Payload};

    #[test]
    fn port_status() {
        let status = Status::from_bytes(&[45, 0b0000_0110, 0, 0b0000_1010, 0b0000_0100, 0b0000_0010, 0b0000_1011]);
        let port = status.port().unwrap();
        assert_eq!(port.internal_temp_celsius(), Some(45));
        assert!(port.external_power() && port.external_power_ac() && !port.battery_power());
        assert!(port.ocp_event() && !port.otp_event() && port.ovp_event() && !port.pps_current_limit());
        assert_eq!(port.temperature_status(), TemperatureStatus::Warning);
        assert_eq!(port.power_status(), 0b10);
        assert_eq!((port.new_power_state(), port.new_power_state_indicator()), (3, 1));
        assert_eq!(Status::from_bytes(&[0; 2]).port(), None);
    }

    #[test]
    fn cable_plug_status() {
        let status = Status::from_bytes(&[1, 1]);
        let plug = status.cable_plug().unwrap();
        assert_eq!(plug.internal_temp_celsius(), Some(1));
        assert!(plug.thermal_shutdown());
        assert_eq!(
            Status::from_bytes(&[0, 0])
                .cable_plug()
                .unwrap()
                .internal_temp_celsius(),
            None
        );
    }

    #[test]
    fn pps_status_message() {
        // Header: extended PPS_Status, one data object; chunked extended header of 4 bytes.
        let wire = [0x8C, 0x91, 0x04, 0x80, 0xFA, 0x00, 0x3C, 0b1010];
        let message = Message::from_bytes(&wire).unwrap();
        let Some(Payload::Extended(Extended::PpsStatus(status))) = message.payload else {
            panic!("PPS_Status expected, got {:?}", message.payload);
        };
        assert_eq!(status.output_voltage_mv(), Some(5_000));
        assert_eq!(status.output_current_ma(), Some(3_000));
        assert_eq!(status.temperature_status(), TemperatureStatus::Normal);
        assert!(status.current_limit());

        let mut buffer = [0; 8];
        assert_eq!(message.to_bytes(&mut buffer), 8);
        assert_eq!(buffer, wire);

        let unsupported = PpsStatus([0xFF, 0xFF, 0xFF, 0]);
        assert_eq!(unsupported.output_voltage_mv(), None);
        assert_eq!(unsupported.output_current_ma(), None);
        assert_eq!(unsupported.temperature_status(), TemperatureStatus::NotSupported);
    }
}
