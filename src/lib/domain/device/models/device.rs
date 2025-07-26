use std::fmt::Display;

use crate::domain::device::models::macaddress::MacAddress;
use rand::{distr::Alphanumeric, Rng};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Device {
    pub api_key: String,
    pub mac_address: MacAddress,
    pub friendly_name: String,
}

impl Device {
    pub fn new(api_key: String, mac_address: MacAddress) -> Device {
        let mut api_key = api_key;
        if api_key.is_empty() {
            api_key = Device::generate_api_key();
        }

        return Device {
            api_key,
            mac_address,
            friendly_name: "".to_string(),
        };
    }

    pub fn get(api_key: String, mac_address: MacAddress, friendly_name: String) -> Device {
        return Device {
            api_key,
            mac_address,
            friendly_name,
        };
    }

    pub fn update_friendly_name(&mut self, friendly_name: String) {
        self.friendly_name = friendly_name
    }

    pub fn generate_api_key() -> String {
        let mut rng = rand::rng();
        (0..20).map(|_| rng.sample(Alphanumeric) as char).collect()
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone)]
pub struct CreateDeviceRequest {
    pub api_key: String,
    pub mac_address: MacAddress,
}

impl CreateDeviceRequest {
    pub fn new(api_key: String, mac_address: MacAddress) -> CreateDeviceRequest {
        CreateDeviceRequest {
            api_key,
            mac_address,
        }
    }
}

pub struct GetDeviceRequest {
    pub mac_address: MacAddress,
}

impl GetDeviceRequest {
    pub fn new(mac_address: MacAddress) -> GetDeviceRequest {
        GetDeviceRequest { mac_address }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DeviceError {
    Duplicated(String),
    NotExisting(String),
    Unkwnown,
}

impl Display for DeviceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeviceError::Duplicated(id) => write!(f, "duplicated device {}", id),
            DeviceError::NotExisting(id) => write!(f, "device does not exist {}", id),
            DeviceError::Unkwnown => write!(f, "unknown error"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_without_api_key() {
        let mac_address = MacAddress::new("AA:BB:CC:DD:EE:FF").unwrap();
        let expected_device = Device {
            api_key: String::new(),
            mac_address: mac_address.clone(),
            friendly_name: String::new(),
        };

        let device = Device::new(String::new(), mac_address.clone());

        assert!(!device.api_key.is_empty());
        assert_eq!(device.mac_address, expected_device.mac_address);
    }

    #[test]
    fn new_with_api_key() {
        let mac_address = MacAddress::new("AA:BB:CC:DD:EE:FF").unwrap();
        let expected_device = Device {
            api_key: "ciao".to_string(),
            mac_address: mac_address.clone(),
            friendly_name: String::new(),
        };

        let device = Device::new("ciao".to_string(), mac_address.clone());

        assert_eq!(device, expected_device);
    }
}
