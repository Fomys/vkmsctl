use clap::{Parser, Subcommand};
use serde_valid::json::FromJsonReader;
use serde_valid::json::ToJsonWriter;
use std::error::Error;
use std::fs;
use std::fs::File;
use std::io;
use std::io::stdin;
use std::io::stdout;
use std::path::Path;
use std::path::PathBuf;
use vkmsctl::DrmInfo;
use vkmsctl::VkmsDeviceBuilder;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Directory were configfs is mounted.
    #[arg(long, default_value = "/sys/kernel/config")]
    pub configfs_path: PathBuf,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Create a new VKMS device.
    Create {
        /// Path to the JSON file describing the VKMS device.
        ///
        /// If not set, use stdin
        path: Option<PathBuf>,
    },

    /// Read a "drm_info -j" output and generate a vkms configuration from it
    ///
    /// Example usage:
    ///     drm_info -j | vkmsctl drm-info-to-config | jq .[0] | vkmsctl create
    DrmInfoToConfig {
        /// Path to the drm_info output file
        ///
        /// If not set, use stdin
        path: Option<PathBuf>,
    },

    /// List all VKMS devices.
    ///
    /// Note that the output of this command is only a representation of the state of the VKMS
    /// device as it is in the filesystem.
    /// It doesn't include any state that is not stored in the filesystem.
    List {},

    /// Remove a VKMS device.
    Remove {
        /// Name of the VKMS device to remove.
        name: String,
    },
}

/// Creates a VKMS device from the given JSON file.
///
/// # Errors
///
/// Returns an error if the JSON file is invalid or the VKMS device cannot be built.
pub fn create_vkms_device<P1: AsRef<Path>, P2: AsRef<Path>>(
    configfs_path: P1,
    json_path: P2,
) -> Result<(), io::Error> {
    let builder = VkmsDeviceBuilder::from_json(json_path)?;
    builder.build(configfs_path)?;

    Ok(())
}

/// List all VKMS devices in the given configfs path.
///
/// # Errors
///
/// Returns an error if there is a problem reading the device from the filesystem.
fn list_vkms_devices<P: AsRef<Path>>(configfs_path: P) -> Result<(), Box<dyn Error>> {
    let mut devices = Vec::new();

    let device_dirs = fs::read_dir(configfs_path.as_ref().join("vkms"))?;
    for device_dir in device_dirs {
        let name = device_dir?.file_name().to_string_lossy().into_owned();
        let device = VkmsDeviceBuilder::from_fs(configfs_path.as_ref(), &name)?;
        devices.push(device);
    }

    println!("{}", serde_json::to_string_pretty(&devices).unwrap());

    Ok(())
}

/// Remove a VKMS device in the given configfs path.
///
/// # Errors
///
/// Returns an error if there is a problem deleting the device from the filesystem.
fn remove_vkms_device<P: AsRef<Path>>(configfs_path: P, name: &str) -> Result<(), Box<dyn Error>> {
    let device = VkmsDeviceBuilder::from_fs(configfs_path.as_ref(), name)?;
    device.remove(configfs_path.as_ref())?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let configfs_path = args.configfs_path;

    match args.command {
        Some(Commands::Create { path }) => {
            let reader: &mut dyn io::Read = match path {
                Some(f) => &mut File::open(&f)?,
                None => &mut stdin(),
            };
            let builder = VkmsDeviceBuilder::from_json_reader(reader)?;
            builder.build(configfs_path)?;
            Ok(())
        }
        Some(Commands::DrmInfoToConfig { path }) => {
            let reader: &mut dyn io::Read = match path {
                Some(f) => &mut File::open(&f)?,
                None => &mut stdin(),
            };
            let drm_info = DrmInfo::from_json(reader)?;

            drm_info.to_json_writer(stdout())?;

            Ok(())
        }
        Some(Commands::List {}) => list_vkms_devices(&configfs_path),
        Some(Commands::Remove { name }) => remove_vkms_device(&configfs_path, &name),
        None => Err(Box::new(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Unknown command provided",
        ))),
    }
}
