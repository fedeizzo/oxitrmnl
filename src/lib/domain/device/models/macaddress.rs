use std::fmt::Display;

use regex::Regex;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MacAddress(String);

impl Display for MacAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", &self.0)
    }
}

impl MacAddress {
    pub fn inner_value(&self) -> &String {
        &self.0
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MacAddressError {
    Duplicated,
    Malformed,
    Unknown(String),
}

impl Display for MacAddressError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MacAddressError::Duplicated => write!(f, "duplicate mac address"),
            MacAddressError::Malformed => write!(
                f,
                "malformed mac address, allowed format: XX-XX-XX-XX-XX-XX"
            ),
            MacAddressError::Unknown(msg) => write!(f, "unknown error {}", msg),
        }
    }
}

impl MacAddress {
    pub fn new(addr: &str) -> Result<MacAddress, MacAddressError> {
        // Pattern: AA:BB:CC:DD:EE:FF or AA-BB-CC-DD-EE-FF
        match Regex::new(r"^([0-9A-Fa-f]{2}[:-]){5}[0-9A-Fa-f]{2}$") {
            Ok(re) => {
                if re.is_match(addr) {
                    Ok(MacAddress(addr.to_string()))
                } else {
                    Err(MacAddressError::Malformed)
                }
            }
            Err(_) => Err(MacAddressError::Unknown(
                "cannot compile the regex".to_string(),
            )),
        }
    }
}

#[cfg(test)]
mod new {
    use super::*;

    #[test]
    fn valid_mac_address() {
        let expected_mac_address = MacAddress {
            0: "AA:BB:CC:DD:EE:FF".to_string(),
        };

        let mac_address = MacAddress::new("AA:BB:CC:DD:EE:FF");

        assert!(mac_address.is_ok());
        assert_eq!(mac_address.unwrap(), expected_mac_address);
    }

    #[test]
    fn invalid_mac_address() {
        let expected_mac_address = MacAddressError::Malformed;

        let mac_address = MacAddress::new("hello world!");

        assert!(mac_address.is_err());
        assert_eq!(mac_address.unwrap_err(), expected_mac_address);
    }
}
