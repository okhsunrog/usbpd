//! Discover SVIDs and Discover Modes answers, per PD 3.2 Sec. 6.4.4.3.2 and 6.4.4.3.3.
use heapless::Vec;

use super::{PD_SID, VdmCommand, VdmCommandType, VdmHeader, VdmHeaderStructured};

/// Why a vendor defined message is not the expected discovery ACK.
#[derive(thiserror::Error, Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DiscoveryError {
    /// The VDM is unstructured.
    #[error("unstructured VDM")]
    Unstructured,
    /// Discover SVIDs carries an SVID other than the PD SID.
    #[error("SVID {0:#06x} is not the PD SID")]
    NotPdSid(u16),
    /// The command is not the expected one.
    #[error("unexpected command {0:?}")]
    UnexpectedCommand(VdmCommand),
    /// The command type is not ACK.
    #[error("command type {0:?} is not ACK")]
    NotAck(VdmCommandType),
    /// An ACK without the VDO it must carry.
    #[error("ACK without VDOs")]
    NoVdos,
}

fn structured_ack(header: VdmHeader, command: VdmCommand) -> Result<VdmHeaderStructured, DiscoveryError> {
    let VdmHeader::Structured(header) = header else {
        return Err(DiscoveryError::Unstructured);
    };
    if header.command() != command {
        return Err(DiscoveryError::UnexpectedCommand(header.command()));
    }
    if header.command_type() != VdmCommandType::ResponderACK {
        return Err(DiscoveryError::NotAck(header.command_type()));
    }
    Ok(header)
}

/// A Discover SVIDs ACK: the SVIDs for which the responder has modes, per
/// PD 3.2 Sec. 6.4.4.3.2 and Table 6.45.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DiscoverSvidsAck {
    /// The structured VDM header.
    pub header: VdmHeaderStructured,
    svids: Vec<u16, 12>,
    /// Whether the list ended with a 0x0000 SVID. Without the terminator the
    /// responder has more SVIDs, and Discover SVIDs must be sent again for them.
    pub complete: bool,
}

impl DiscoverSvidsAck {
    /// Decode a Discover SVIDs ACK from a VDM header and the VDOs after it.
    ///
    /// The SVIDs are read two per VDO, upper half first, up to the first
    /// 0x0000 SVID.
    pub fn parse(header: VdmHeader, vdos: &[u32]) -> Result<Self, DiscoveryError> {
        let header = structured_ack(header, VdmCommand::DiscoverSVIDS)?;
        if header.standard_or_vid() != PD_SID {
            return Err(DiscoveryError::NotPdSid(header.standard_or_vid()));
        }
        if vdos.is_empty() {
            return Err(DiscoveryError::NoVdos);
        }
        let mut svids = Vec::new();
        let mut complete = false;
        for svid in vdos.iter().flat_map(|vdo| [(vdo >> 16) as u16, *vdo as u16]) {
            if svid == 0 {
                complete = true;
                break;
            }
            // A message carries at most six VDOs, twelve SVIDs.
            if svids.push(svid).is_err() {
                break;
            }
        }
        Ok(Self {
            header,
            svids,
            complete,
        })
    }

    /// The SVIDs in the order the responder listed them, without the terminator.
    pub fn svids(&self) -> &[u16] {
        &self.svids
    }
}

/// A Discover Modes ACK: the modes the responder supports for one SVID, per
/// PD 3.2 Sec. 6.4.4.3.3.
///
/// The mode VDOs are defined by the SVID's owner; see
/// [`ThunderboltCableModeVdo`](super::ThunderboltCableModeVdo),
/// [`ThunderboltDeviceModeVdo`](super::ThunderboltDeviceModeVdo) and
/// [`DisplayPortCapabilities`](super::DisplayPortCapabilities).
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DiscoverModesAck {
    /// The structured VDM header; its SVID is the one the modes belong to.
    pub header: VdmHeaderStructured,
    modes: Vec<u32, 6>,
}

impl DiscoverModesAck {
    /// Decode a Discover Modes ACK from a VDM header and the VDOs after it.
    pub fn parse(header: VdmHeader, vdos: &[u32]) -> Result<Self, DiscoveryError> {
        let header = structured_ack(header, VdmCommand::DiscoverModes)?;
        if vdos.is_empty() {
            return Err(DiscoveryError::NoVdos);
        }
        Ok(Self {
            header,
            modes: vdos.iter().copied().take(6).collect(),
        })
    }

    /// The SVID the modes belong to.
    pub fn svid(&self) -> u16 {
        self.header.standard_or_vid()
    }

    /// The mode VDOs; the first is object position 1 in Enter Mode.
    pub fn modes(&self) -> &[u32] {
        &self.modes
    }
}
