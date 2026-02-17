use borsh::{BorshSerialize, BorshDeserialize};
use serde::{Serialize, Deserialize};
use wincode::{SchemaWrite, SchemaRead};

#[derive(
    Debug,
    PartialEq,
    BorshSerialize,
    BorshDeserialize,
    Serialize,
    Deserialize,
    SchemaWrite,
    SchemaRead
)]
pub struct Person {
    pub name: String,
    pub favorite_anime: String
}