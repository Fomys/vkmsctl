use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct DrmInfo {
    connectors: Vec<ConnectorInfo>,
    encoders: Vec<EncoderInfo>,
    crtcs: Vec<CrtcInfo>,
    planes: Vec<PlaneInfo>,
}
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct ConnectorInfo {
    id: usize,
    status: usize,
    encoders: Vec<usize>,
}
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct EncoderInfo {
    id: usize,
    possible_crtcs: usize,
}
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct CrtcInfo {
    id: usize,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct PlaneInfo {
    id: usize,
    possible_crtcs: usize,
    properties: PlaneProperties,
}
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct PlaneProperties {
    #[serde(rename = "type")]
    kind: PlaneTypeProperty,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct PlaneTypeProperty {
    raw_value: usize,
}

use serde_valid::json::FromJsonValue;
use serde_valid::Validate;

use crate::ConnectorConfig;
use crate::ConnectorStatus;
use crate::CrtcConfig;
use crate::EncoderConfig;
use crate::PlaneConfig;
use crate::PlaneKind;
use crate::VkmsDeviceBuilder;
impl DrmInfo {
    fn to_vkms_device(&self, name: &str) -> VkmsDeviceBuilder {
        let mut builder = VkmsDeviceBuilder::new(name);

        for crtc in &self.crtcs {
            let mut crtc_config = CrtcConfig::new(&format!("CRTC_{}", crtc.id));
            crtc_config = crtc_config.writeback_enabled(false);
            builder = builder.add_crtc(crtc_config);
        }

        for plane in &self.planes {
            let mut plane_config = PlaneConfig::new(&format!("PLANE_{}", plane.id));
            plane_config = plane_config.kind(match plane.properties.kind.raw_value {
                2 => PlaneKind::Cursor,
                1 => PlaneKind::Primary,
                0 => PlaneKind::Overlay,
                _ => panic!(),
            });
            let mut possible_crtcs = vec![];
            for (i, crtc) in builder.crtcs.iter().enumerate() {
                if (plane.possible_crtcs & (1 << i)) == (1 << i) {
                    possible_crtcs.push(crtc.name.to_string());
                }
            }
            plane_config = plane_config.possible_crtcs(&possible_crtcs);
            builder = builder.add_plane(plane_config);
        }

        for encoder in &self.encoders {
            let mut encoder_config = EncoderConfig::new(&format!("ENCODER_{}", encoder.id));
            let mut possible_crtcs = vec![];

            for (i, crtc) in builder.crtcs.iter().enumerate() {
                if (encoder.possible_crtcs & (1 << i)) == (1 << i) {
                    possible_crtcs.push(crtc.name.to_string());
                }
            }
            encoder_config = encoder_config.possible_crtcs(&possible_crtcs);
            builder = builder.add_encoder(encoder_config);
        }

        for connector in &self.connectors {
            let mut connector_config = ConnectorConfig::new(&format!("CONNECTOR_{}", connector.id));
            connector_config = connector_config.status(match connector.status {
                1 => ConnectorStatus::Connected,
                2 => ConnectorStatus::Disconnected,
                3 => ConnectorStatus::Unknown,
                _ => panic!(),
            });
            let mut possible_encoders = vec![];
            for encoder in &connector.encoders {
                possible_encoders.push(format!("ENCODER_{}", encoder));
            }
            connector_config = connector_config.possible_encoders(&possible_encoders);
            builder = builder.add_connector(connector_config);
        }

        builder
    }

    pub fn from_json(reader: &mut dyn io::Read) -> Result<Vec<VkmsDeviceBuilder>, io::Error> {
        let json: serde_json::Value = serde_json::from_reader(reader)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let mut devices = Vec::new();

        for (name, card) in json.as_object().unwrap() {
            let drm_info = Self::from_json_value(card.clone())
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            let vkms_builder = drm_info
                .to_vkms_device(&PathBuf::from(&name).file_name().unwrap().to_string_lossy());
            devices.push(vkms_builder);
        }
        Ok(devices)
    }
}
