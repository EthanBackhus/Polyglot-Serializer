use borsh::{BorshSerialize, BorshDeserialize};

pub trait Serializer {
    // return Vec<u8>, giving ownership of new bytes
    fn to_bytes<T>(&self, value: &T) -> Result<Vec<u8>, Box<dyn std::error::Error>>
    where 
        T: BorshSerialize 
            + serde::Serialize
            + wincode::SchemaWrite<wincode::config::DefaultConfig, Src = T>;

    // convert bytes back to data, generic data type
    fn from_bytes<T>(&self, bytes: &[u8]) -> Result<T, Box<dyn std::error::Error>>
    where 
        T: BorshDeserialize
            + for<'de> serde::Deserialize<'de>
            + for<'de> wincode::SchemaRead<'de, wincode::config::DefaultConfig, Dst = T>;
}

pub struct BorshSerializer;
pub struct WincodeSerializer;
pub struct JsonSerializer;


impl Serializer for BorshSerializer {
    fn to_bytes<T>(&self, value: &T) -> Result<Vec<u8>, Box<dyn std::error::Error>> 
    where
        T: BorshSerialize 
            + serde::Serialize
            + wincode::SchemaWrite<wincode::config::DefaultConfig, Src = T>,
    {
        let bytes = borsh::to_vec(value)?;
        Ok(bytes)
    }

    fn from_bytes<T>(&self, bytes: &[u8]) -> Result<T, Box<dyn std::error::Error>> 
    where
        T: BorshDeserialize
            + for<'de> serde::Deserialize<'de>
            + for<'de> wincode::SchemaRead<'de, wincode::config::DefaultConfig, Dst = T>,
    {
        let value = borsh::from_slice(bytes)?;
        Ok(value)
    }
}


impl Serializer for WincodeSerializer {
    fn to_bytes<T>(&self, value: &T) -> Result<Vec<u8>, Box<dyn std::error::Error>> 
    where
        T: BorshSerialize 
            + serde::Serialize
            + wincode::SchemaWrite<wincode::config::DefaultConfig, Src = T>,
    {
        let bytes = wincode::serialize(value)?;
        Ok(bytes)
    }

    fn from_bytes<T>(&self, bytes: &[u8]) -> Result<T, Box<dyn std::error::Error>> 
    where
        T: BorshDeserialize
            + for<'de> serde::Deserialize<'de>
            + for<'de> wincode::SchemaRead<'de, wincode::config::DefaultConfig, Dst = T>,
    {
        let value = wincode::deserialize(bytes)?;
        Ok(value)
    }
}

impl Serializer for JsonSerializer {
    fn to_bytes<T>(&self, value: &T) -> Result<Vec<u8>, Box<dyn std::error::Error>> 
    where
        T: BorshSerialize 
            + serde::Serialize
            + wincode::SchemaWrite<wincode::config::DefaultConfig, Src = T>,
    {
        let value = serde_json::to_vec(value)?;
        Ok(value)
    }

    fn from_bytes<T>(&self, bytes: &[u8]) -> Result<T, Box<dyn std::error::Error>> 
    where
        T: BorshDeserialize
            + for<'de> serde::Deserialize<'de>
            + for<'de> wincode::SchemaRead<'de, wincode::config::DefaultConfig, Dst = T>,
    {
        let value = serde_json::from_slice(bytes)?;
        Ok(value)
    }
}