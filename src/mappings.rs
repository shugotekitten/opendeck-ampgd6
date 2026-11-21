use mirajazz::{
    device::DeviceQuery,
    types::{HidDeviceInfo, ImageFormat, ImageMirroring, ImageMode, ImageRotation},
};

// Device namespace: must be unique between all the plugins, 2 characters long and match `DeviceNamespace` field in `manifest.json`
// Previously used "99" from the source project akp153, now changed to "d6" for this plugin
pub const DEVICE_NAMESPACE: &str = "d6";

pub const ROW_COUNT: usize = 3;
pub const COL_COUNT: usize = 5;
pub const KEY_COUNT: usize = ROW_COUNT * COL_COUNT;
pub const ENCODER_COUNT: usize = 0;

#[derive(Debug, Clone)]
pub enum Kind {
    AMPGD6,
    AMPGD6V2,
}

pub const FIFINE_VID: u16 = 0x3142;
pub const AMPGD6_PID: u16 = 0x0007;
// Later hardware revision, reports as "HOTSPOTEKUSB HID DEMO" but is the same device
pub const AMPGD6_ALT_PID: u16 = 0x0060;

// Map all queries to usage page 65440 and usage id 1 for now
pub const AMPGD6_QUERY: DeviceQuery = DeviceQuery::new(65440, 1, FIFINE_VID, AMPGD6_PID);
pub const AMPGD6_ALT_QUERY: DeviceQuery = DeviceQuery::new(65440, 1, FIFINE_VID, AMPGD6_ALT_PID);

pub const QUERIES: [DeviceQuery; 2] = [
    AMPGD6_QUERY,
    AMPGD6_ALT_QUERY,
];

/// Returns correct image format for device kind and key
pub fn get_image_format_for_key(kind: &Kind, _key: u8) -> ImageFormat {
    let size = match kind {
        // Measured on real 0007 hardware with a calibration grid: the panel shows
        // exactly 100x100. Anything larger is cropped on the top/left edges, which
        // makes icons look stuck to the top-left with dead space bottom/right
        // (the old 105 value had this symptom). Matches the Companion definition.
        Kind::AMPGD6 => (100, 100),
        // Reported as 112x112 in PRs #6 and #7. Not verified: the 0007 shows the
        // same "gap bottom/right" symptom when the image is too LARGE, and the
        // Companion definition gives 100x100 for both PIDs.
        // TODO: confirm on real 0060 hardware (maintainer owns only 0007).
        Kind::AMPGD6V2 => (112, 112),
    };

    ImageFormat {
        mode: ImageMode::JPEG,
        size,
        rotation: ImageRotation::Rot180, // AMPGD6 needs 180° rotation
        mirror: ImageMirroring::None,  // No mirroring needed for AMPGD6
    }
}

impl Kind {
    /// Matches devices VID+PID pairs to correct kinds
    pub fn from_vid_pid(vid: u16, pid: u16) -> Option<Self> {
        match vid {
            FIFINE_VID => match pid {
                AMPGD6_PID => Some(Kind::AMPGD6),
                AMPGD6_ALT_PID => Some(Kind::AMPGD6V2),
                _ => None,
            },
            _ => None,
        }
    }

    /// Returns protocol version for device
    pub fn protocol_version(&self) -> usize {
        match self {
            Self::AMPGD6 => 1, // Back to version 1 - the error might be related to button count or initialization
            // The 0060 revision reports MaxOutputReportSize 1024, so it needs the
            // larger packet size that mirajazz only uses for protocol version >= 2
            Self::AMPGD6V2 => 3,
        }
    }

    /// There is no point relying on manufacturer/device names reported by the USB stack,
    /// so we return custom names for all the kinds of devices
    pub fn human_name(&self) -> String {
        match &self {
            Self::AMPGD6 | Self::AMPGD6V2 => "FIFINE Ampligame D6",
        }
        .to_string()
    }

    /// Because "v1" devices all share the same serial number, use custom suffix to be able to connect
    /// two devices with the different revisions at the same time
    pub fn id_suffix(&self) -> String {
        match &self {
            Self::AMPGD6 => "AMPGD6",
            Self::AMPGD6V2 => "AMPGD6V2",
        }
        .to_string()
    }
}

#[derive(Debug, Clone)]
pub struct CandidateDevice {
    pub id: String,
    pub dev: HidDeviceInfo,
    pub kind: Kind,
}
