use log::{debug, info};

use super::{
    models::device::{CreateDeviceRequest, Device, DeviceError, GetDeviceRequest},
    ports::{DeviceRepository, DeviceService},
};

pub struct Service<R>
where
    R: DeviceRepository,
{
    repo: R,
}

impl<R> Service<R>
where
    R: DeviceRepository,
{
    pub fn new(repo: R) -> Service<R> {
        Service { repo }
    }
}

impl<R> DeviceService for Service<R>
where
    R: DeviceRepository + std::marker::Sync,
{
    async fn create_device(&self, request: &CreateDeviceRequest) -> Result<Device, DeviceError> {
        let result = self.repo.create_device(request).await?;

        info!("new device created, mac address: {}", request.mac_address);

        Ok(result)
    }

    async fn get_device(&self, request: &GetDeviceRequest) -> Result<Device, DeviceError> {
        let result = self.repo.get_device(request).await?;

        debug!(
            "got device from repository, mac address: {}",
            request.mac_address
        );

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use std::future;

    use crate::domain::device::{
        models::{
            device::{CreateDeviceRequest, Device, DeviceError},
            macaddress::{MacAddress, MacAddressError},
        },
        ports::{DeviceService, MockDeviceRepository},
    };

    use super::Service;

    #[tokio::test]
    async fn create_device_without_errors() {
        let mut mock_device_repository = MockDeviceRepository::new();
        let request = CreateDeviceRequest::new(
            "api_key".to_string(),
            MacAddress::new("AA:BB:CC:DD:EE:FF").unwrap(),
        );
        let mock_argument = request.clone();
        let returned_device = Device::new(request.api_key.clone(), request.mac_address.clone());
        let mock_return = returned_device.clone();
        mock_device_repository
            .expect_create_device()
            .times(1)
            .withf_st(move |x| *x == mock_argument)
            .returning(move |_| Box::pin(future::ready(Ok(mock_return.clone()))));
        let service = Service::new(mock_device_repository);

        let device = service.create_device(&request).await;

        assert!(device.is_ok());
        assert_eq!(device.unwrap(), returned_device);
    }

    #[tokio::test]
    async fn create_device_with_errors() {
        let mut mock_device_repository = MockDeviceRepository::new();
        let request = CreateDeviceRequest::new(
            "api_key".to_string(),
            MacAddress::new("AA:BB:CC:DD:EE:FF").unwrap(),
        );
        let mock_argument = request.clone();
        let returned_device = DeviceError::Unkwnown;
        mock_device_repository
            .expect_create_device()
            .times(1)
            .withf_st(move |x| *x == mock_argument)
            .returning(move |_| Box::pin(future::ready(Err(DeviceError::Unkwnown))));
        let service = Service::new(mock_device_repository);

        let device = service.create_device(&request).await;

        assert!(device.is_err());
        assert_eq!(device.unwrap_err(), returned_device);
    }
}
