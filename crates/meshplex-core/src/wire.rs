//! Bounded, versioned binary envelope for signed service advertisements.

use crate::{
    OverlayEndpoint, OverlayId, ServiceId, SignedAdvertisementError, SignedServiceAdvertisement,
};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

const MAGIC: &[u8; 4] = b"MPAD";
const VERSION: u8 = 1;
const MAX_SIZE: usize = 16_384;
const MAX_ENDPOINTS: usize = 64;
const MAX_NAME: usize = 128;

/// Errors raised while encoding or decoding a wire advertisement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdvertisementWireError {
    TooLarge,
    Truncated,
    InvalidMagic,
    UnsupportedVersion,
    InvalidEndpointCount,
    InvalidOverlay,
    InvalidName,
    InvalidAddress,
    InvalidPortFlag,
    TrailingBytes,
    InvalidRecord(SignedAdvertisementError),
}

impl std::fmt::Display for AdvertisementWireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "wire error: {self:?}")
    }
}

impl std::error::Error for AdvertisementWireError {}

impl SignedServiceAdvertisement {
    /// Encode a bounded version-1 envelope.
    ///
    /// The signed canonical payload is independent of this wire format.
    pub fn encode(&self) -> Result<Vec<u8>, AdvertisementWireError> {
        validate(&self.endpoints).map_err(AdvertisementWireError::InvalidRecord)?;

        let mut bytes = Vec::with_capacity(128);
        bytes.extend(MAGIC);
        bytes.push(VERSION);
        bytes.extend(self.public_key);
        bytes.extend(self.service_id.as_bytes());
        bytes.extend(self.issued_at.to_be_bytes());
        bytes.extend(self.expires_at.to_be_bytes());
        bytes.extend((self.endpoints.len() as u16).to_be_bytes());

        for endpoint in &self.endpoints {
            match &endpoint.network {
                OverlayId::Cjdns => bytes.push(0),
                OverlayId::Yggdrasil => bytes.push(1),
                OverlayId::Other(name) => {
                    if name.is_empty() || name.len() > MAX_NAME {
                        return Err(AdvertisementWireError::InvalidName);
                    }

                    bytes.push(2);
                    bytes.push(name.len() as u8);
                    bytes.extend(name.as_bytes());
                }
            }

            match endpoint.address {
                IpAddr::V4(address) => {
                    bytes.push(4);
                    bytes.extend(address.octets());
                }
                IpAddr::V6(address) => {
                    bytes.push(6);
                    bytes.extend(address.octets());
                }
            }

            match endpoint.port {
                Some(port) => {
                    bytes.push(1);
                    bytes.extend(port.to_be_bytes());
                }
                None => bytes.push(0),
            }
        }

        bytes.extend(self.signature);

        if bytes.len() > MAX_SIZE {
            return Err(AdvertisementWireError::TooLarge);
        }

        Ok(bytes)
    }

    /// Decode an envelope structurally.
    ///
    /// Callers must verify its signature and time validity before trusting it.
    pub fn decode(input: &[u8]) -> Result<Self, AdvertisementWireError> {
        if input.len() > MAX_SIZE {
            return Err(AdvertisementWireError::TooLarge);
        }

        let mut reader = Reader {
            bytes: input,
            offset: 0,
        };

        if reader.take(4)? != MAGIC {
            return Err(AdvertisementWireError::InvalidMagic);
        }

        if reader.u8()? != VERSION {
            return Err(AdvertisementWireError::UnsupportedVersion);
        }

        let public_key: [u8; 32] = reader
            .take(32)?
            .try_into()
            .map_err(|_| AdvertisementWireError::Truncated)?;
        let id: [u8; 32] = reader
            .take(32)?
            .try_into()
            .map_err(|_| AdvertisementWireError::Truncated)?;

        let service_id = ServiceId::from_public_key(&public_key).map_err(|error| {
            AdvertisementWireError::InvalidRecord(SignedAdvertisementError::Identity(error))
        })?;

        if service_id.as_bytes() != &id {
            return Err(AdvertisementWireError::InvalidRecord(
                SignedAdvertisementError::InvalidSignature,
            ));
        }

        let issued_at = reader.u64()?;
        let expires_at = reader.u64()?;

        if expires_at <= issued_at {
            return Err(AdvertisementWireError::InvalidRecord(
                SignedAdvertisementError::InvalidValidityWindow,
            ));
        }

        let endpoint_count = reader.u16()? as usize;

        if endpoint_count == 0 || endpoint_count > MAX_ENDPOINTS {
            return Err(AdvertisementWireError::InvalidEndpointCount);
        }

        let mut endpoints = Vec::with_capacity(endpoint_count);

        for _ in 0..endpoint_count {
            let network = match reader.u8()? {
                0 => OverlayId::Cjdns,
                1 => OverlayId::Yggdrasil,
                2 => {
                    let name_length = reader.u8()? as usize;

                    if name_length == 0 || name_length > MAX_NAME {
                        return Err(AdvertisementWireError::InvalidName);
                    }

                    let name = std::str::from_utf8(reader.take(name_length)?)
                        .map_err(|_| AdvertisementWireError::InvalidName)?;

                    OverlayId::Other(name.to_owned())
                }
                _ => return Err(AdvertisementWireError::InvalidOverlay),
            };

            let address = match reader.u8()? {
                4 => {
                    let octets: [u8; 4] = reader
                        .take(4)?
                        .try_into()
                        .map_err(|_| AdvertisementWireError::Truncated)?;
                    IpAddr::V4(Ipv4Addr::from(octets))
                }
                6 => {
                    let octets: [u8; 16] = reader
                        .take(16)?
                        .try_into()
                        .map_err(|_| AdvertisementWireError::Truncated)?;
                    IpAddr::V6(Ipv6Addr::from(octets))
                }
                _ => return Err(AdvertisementWireError::InvalidAddress),
            };

            let port = match reader.u8()? {
                0 => None,
                1 => Some(reader.u16()?),
                _ => return Err(AdvertisementWireError::InvalidPortFlag),
            };

            endpoints.push(OverlayEndpoint {
                network,
                address,
                port,
            });
        }

        let signature: [u8; 64] = reader
            .take(64)?
            .try_into()
            .map_err(|_| AdvertisementWireError::Truncated)?;

        if !reader.is_finished() {
            return Err(AdvertisementWireError::TrailingBytes);
        }

        validate(&endpoints).map_err(AdvertisementWireError::InvalidRecord)?;

        Ok(Self {
            service_id,
            public_key,
            issued_at,
            expires_at,
            endpoints,
            signature,
        })
    }
}

/// Minimal bounds-checked reader for the fixed wire envelope.
struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, length: usize) -> Result<&'a [u8], AdvertisementWireError> {
        let end = self
            .offset
            .checked_add(length)
            .ok_or(AdvertisementWireError::Truncated)?;
        let value = self
            .bytes
            .get(self.offset..end)
            .ok_or(AdvertisementWireError::Truncated)?;

        self.offset = end;
        Ok(value)
    }

    fn u8(&mut self) -> Result<u8, AdvertisementWireError> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, AdvertisementWireError> {
        let bytes = self
            .take(2)?
            .try_into()
            .map_err(|_| AdvertisementWireError::Truncated)?;
        Ok(u16::from_be_bytes(bytes))
    }

    fn u64(&mut self) -> Result<u64, AdvertisementWireError> {
        let bytes = self
            .take(8)?
            .try_into()
            .map_err(|_| AdvertisementWireError::Truncated)?;
        Ok(u64::from_be_bytes(bytes))
    }

    fn is_finished(&self) -> bool {
        self.offset == self.bytes.len()
    }
}

fn validate(endpoints: &[OverlayEndpoint]) -> Result<(), SignedAdvertisementError> {
    if endpoints.is_empty() {
        return Err(SignedAdvertisementError::NoEndpoints);
    }

    if endpoints.len() > MAX_ENDPOINTS {
        return Err(SignedAdvertisementError::UnsupportedEndpoint);
    }

    for (index, endpoint) in endpoints.iter().enumerate() {
        if let OverlayId::Other(name) = &endpoint.network {
            if name.is_empty() || name.len() > MAX_NAME {
                return Err(SignedAdvertisementError::UnsupportedEndpoint);
            }
        }

        if endpoints[..index].contains(endpoint) {
            return Err(SignedAdvertisementError::DuplicateEndpoint);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::SigningKey;
    use std::net::Ipv6Addr;

    fn endpoint() -> OverlayEndpoint {
        OverlayEndpoint {
            network: OverlayId::Other("mesh".into()),
            address: IpAddr::V6(Ipv6Addr::LOCALHOST),
            port: Some(443),
        }
    }

    #[test]
    fn encode_decode_and_verify() {
        let key = SigningKey::from_bytes(&[22; 32]);
        let advertisement =
            SignedServiceAdvertisement::sign(&key, vec![endpoint()], 100, 200).unwrap();

        let encoded = advertisement.encode().unwrap();
        let decoded = SignedServiceAdvertisement::decode(&encoded).unwrap();

        assert_eq!(advertisement, decoded);
        assert_eq!(decoded.verify_at(150, 0), Ok(()));
    }

    #[test]
    fn rejects_truncated_and_trailing_data() {
        let key = SigningKey::from_bytes(&[23; 32]);
        let advertisement =
            SignedServiceAdvertisement::sign(&key, vec![endpoint()], 100, 200).unwrap();

        let mut truncated = advertisement.encode().unwrap();
        truncated.pop();
        assert_eq!(
            SignedServiceAdvertisement::decode(&truncated),
            Err(AdvertisementWireError::Truncated)
        );

        let mut trailing = advertisement.encode().unwrap();
        trailing.push(0);
        assert_eq!(
            SignedServiceAdvertisement::decode(&trailing),
            Err(AdvertisementWireError::TrailingBytes)
        );
    }

    #[test]
    fn rejects_invalid_magic_and_oversized_input() {
        assert_eq!(
            SignedServiceAdvertisement::decode(b"bad!"),
            Err(AdvertisementWireError::InvalidMagic)
        );
        assert_eq!(
            SignedServiceAdvertisement::decode(&vec![0; MAX_SIZE + 1]),
            Err(AdvertisementWireError::TooLarge)
        );
    }
}
