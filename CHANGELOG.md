# Changelog

All notable changes to the `usbpd` and `usbpd-traits` crates are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `vendor_defined::DiscoverIdentityAck` decodes a Discover Identity ACK (PD 3.2 Sec. 6.4.4.3.1) from a port
  partner on SOP or a cable plug or VPD on SOP'/SOP'' (`IdentityResponder`), with the product type VDOs the ID
  Header announces (`ProductTypeVdos`), and encodes it back with `vdos()` and `to_data()`. `parse` takes the
  message's Specification Revision, and `from_message` reads it from a parsed message. The product type VDOs are
  decoded only in layouts PD 3.x defines: a PD 3.x message (Structured VDM 2.0, 2.1, or 1.0, which PD 3.x cable
  plugs answer an SVDM 1.0 request with while keeping their PD 3.x VDOs) and a known VDO version (each VDO type's
  `SUPPORTED_VERSIONS`; Active Cable VDO 1 accepts 1.0 and the 1.3 that PD 3.0/3.1 cables send). Otherwise, as for
  PD 2.0 cables, they are kept raw in `ProductTypeVdos::Unsupported` instead of being read with the wrong table. An
  active cable must send both Active Cable VDOs.
- Typed product type VDOs: `PassiveCableVdo`, `ActiveCableVdo1`, `ActiveCableVdo2`, `VpdVdo` and `DfpVdo`, with
  their field enums (`CableAssembly`, `CableLatency`, `MaxVbusVoltage`, `VbusCurrentHandling`, cable termination
  types, `U3CldPower`, …). `effective_max_vbus_voltage` applies the rule that the deprecated 30 V and 40 V codes
  mean 20 V.
- `IdHeaderVdo::product_type_cable_plug`, the SOP' reading of the ID Header's product type bits.
- `vendor_defined::DiscoverSvidsAck` (PD 3.2 Sec. 6.4.4.3.2) lists a responder's SVIDs up to the 0x0000
  terminator and tells whether more follow; `DiscoverModesAck` (Sec. 6.4.4.3.3) holds the mode VDOs of one SVID.
- `TBT_SVID`, `ThunderboltCableModeVdo` and `ThunderboltDeviceModeVdo` for the Thunderbolt 3 Alt Mode, with the
  field positions of the Linux kernel's `typec_tbt.h` (the modes are defined by USB4, not USB PD).
- `PD_SID`, `DPTC_SID` and `DisplayPortCommand`.
- DisplayPort Alt Mode objects with typed fields (positions from the Linux kernel's `typec_dp.h`):
  `DisplayPortCapabilities` gained the port capability, cable type, UHBR13.5 and DPAM 2.1 fields, and
  `DisplayPortStatus` and `DisplayPortConfigure` are new; `pin_assignments` turns a mask into letters.
- `Extended::SourceCapabilitiesExtended` carries the 25-byte SCEDB (PD 3.2 Sec. 6.5.1), `Extended::Status` the
  Status payload with `port()` (SDB) and `cable_plug()` (SPDB) views (Sec. 6.5.2), and `Extended::PpsStatus` the
  PPSSDB (Sec. 6.5.10). `Data::Revision` carries the RMDO (Sec. 6.4.12).
- `PassiveCableVdo::assumed_max_vbus_current`, which counts a reserved current code as the 3 A every USB Type-C
  cable carries.
- `Extended::GetManufacturerInfo` and `Extended::ManufacturerInfo` (PD 3.2 Sec. 6.5.6 and 6.5.7) are parsed and
  serialized, including from assembled chunks.
- `Data::VendorDefined` can be serialized with `Data::to_bytes`.

### Changed

- Updated `uom-ng` to 0.40. Applications that pass quantities to or from `usbpd` should use the same 0.40.x dependency.
- Breaking: decoding vendor defined messages never panics. Enums read from VDM fields gained a `Reserved(u8)`
  variant (or a `Legacy`/`Reserved` variant for `ConnectorType`), and `VdmCommand` gained `SvidSpecific(u8)`, which
  replaces `DisplayPortStatus` and `DisplayPortConfig` (see `DisplayPortCommand`).
- Breaking: the identity VDO types follow Rust naming and have documented fields: `VdmIdentityHeader` is now
  `IdHeaderVdo`, `CertStatVDO` is `CertStatVdo`, `ProductVDO` is `ProductVdo`, `UFPTypeVDO` is `UfpVdo`,
  `USBHighestSpeed` is `UsbHighestSpeed`, `SopProductTypeUfp`/`SopProductTypeDfp` are
  `UfpProductType`/`DfpProductType`, and `UFPVDOVersion` is replaced by `UfpVdo::VERSION_1_3`. Their fields are typed
  (`vdm_version_major`, `vdm_version_minor`, `usb_highest_speed`, `vconn_power`, …).
- `VendorDataObject` covers every identity VDO.

### Fixed

- The ID Header of a cable plug no longer panics on an active cable or VPD, or on the legacy connector type 00b
  that real cables send.
- The UFP VDO's VBUS Required bit is inverted in the specification (0 = required); it is now `vbus_not_required`.
- A `Vendor_Defined` message only carries the data objects its header counts.

## [3.1.0] — `usbpd`

### Added

- `epr` feature gate. The EPR protocol paths compile out when the feature is disabled, saving flash and RAM. Enabled by default.
  The EPR timer variants of `usbpd::timers::TimerType` require the feature.

## [3.0.0] — `usbpd`

### Added

- SPR and EPR source mode (`usbpd/src/source/`), first public release with it.
- Dual-role port (DRP) support (`usbpd/src/dual_role.rs`), with a DRP example.
- `uom-ng` for compile-time evaluation of unit conversion factors. Quantities from
  the original `uom` crate are distinct types. Note: `uom-ng` is a fork used for an
  important feature for now, and may be replaced in the future.

### Known limitations

- `Wait` message handling is incomplete.
- Message-type coverage is incomplete.
- The SPR/EPR source-mode policy engine is new in this release and is covered by
  host tests only.

## `usbpd-traits`

### [2.0.0] — 2026-02-09

### Changed

- `Driver::wait_for_vbus` takes `&mut self`.

### Added

- `Driver::HAS_AUTO_RETRY`: skip the protocol-layer retry loop when the PHY
  retries transmission automatically.

## `usbpd`

### [2.0.0] — 2026-02-09

### Added

- EPR sink mode: EPR messages, chunked extended messages, EPR mode entry/exit,
  EPR source capability handling.
- `serde` derives on sink capabilities.

### Changed

- Policy engine restructured into a module with dedicated host tests, plus many
  spec compliance fixes.
- Extended messages are sent using chunked mode.
- Requires `usbpd-traits` 2.0.

## [1.1.3] — 2025-08-14

- Refactor of PDO request naming and flexibility.

## [1.1.2] — 2025-08-10

- Documentation updates.

## [1.1.1] — 2025-08-03

- Version bump for `usbpd-traits` 1.1.0.

## [1.1.0] — 2025-08-03

- Transition from `futures` to `embassy-futures`.
- PPS periodic request as keep-alive.
- Fallible message parsing (parsing error type).
- `thiserror` error types.

## [1.0.3] — 2025-07-03

- Added `serde` support.

## [1.0.2] — 2025-06-23

- Made message types public, fixed `log` feature compilation.

## [1.0.1] — 2025-06-15

- CI-only change. Published alongside `usbpd-traits` 1.0.1, which adds the
  optional `Driver::HAS_AUTO_GOOD_CRC` constant.

## [1.0.0] — 2025-05-10

- First stable release.
- Split into two crates: `usbpd` and `usbpd-traits`.
