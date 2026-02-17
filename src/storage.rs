use crate::serializer::Serializer;
use std::marker::PhantomData;
use borsh::{BorshSerialize, BorshDeserialize};

pub struct Storage<T, S> {
    pub data: Option<Vec<u8>>,
    serializer: S,
    _phantom: PhantomData<T>
}

impl <T, S> Storage<T, S>
where
    S: Serializer,
    T: BorshSerialize 
            + serde::Serialize
            + wincode::SchemaWrite<wincode::config::DefaultConfig, Src = T>
            + BorshDeserialize
            + for<'de> serde::Deserialize<'de>
            + for<'de> wincode::SchemaRead<'de, wincode::config::DefaultConfig, Dst = T> {

    pub fn new(serializer: S) -> Self {
        Storage {
            data: None,
            serializer,
            _phantom: PhantomData::<T>
        }
    }

    pub fn save(&mut self, value: &T) -> Result<(), Box<dyn std::error::Error>> {
        self.data = Some(self.serializer.to_bytes(value)?);
        Ok(())
    }

    pub fn load(&self) -> Result<T, Box<dyn std::error::Error>> {
        match &self.data {
            Some(bytes) => self.serializer.from_bytes(bytes),
            None => Err("No data stored".into())
        }
    }

    pub fn has_data(&self) -> bool {
        self.data.is_some()
    }
}