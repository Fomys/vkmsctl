use clap::{Parser, Subcommand};
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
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
        path: PathBuf,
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
fn list_vkms_devices<P: AsRef<Path>>(configfs_path: P) -> Result<(), io::Error> {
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
fn remove_vkms_device<P: AsRef<Path>>(configfs_path: P, name: &str) -> Result<(), io::Error> {
    let device = VkmsDeviceBuilder::from_fs(configfs_path.as_ref(), name)?;
    device.remove(configfs_path.as_ref())
}

fn main() -> Result<(), io::Error> {
    let args = Args::parse();
    let configfs_path = args.configfs_path;

    match args.command {
        Some(Commands::Create { path }) => create_vkms_device(&configfs_path, &path),
        Some(Commands::List {}) => list_vkms_devices(&configfs_path),
        Some(Commands::Remove { name }) => remove_vkms_device(&configfs_path, &name),
        None => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Unknown command provided",
        )),
    }
}
