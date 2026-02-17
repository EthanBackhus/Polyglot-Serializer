pub mod storage;
pub mod serializer;
pub mod person;

#[cfg(test)]
mod tests {
    use crate::serializer::{BorshSerializer, WincodeSerializer, JsonSerializer};
    use crate::person::Person;
    use crate::storage::Storage;

    #[test]
    fn test_borsh_serialization() -> Result<(), Box<dyn std::error::Error>> {
        let person = Person { 
            name: "Ethan".to_string(), 
            favorite_anime: "One Piece".to_string() 
        };

        let mut storage = Storage::new(BorshSerializer);
        storage.save(&person)?;
        let loaded= storage.load()?;
        assert_eq!(person, loaded);
        println!("Borsh works!");
        Ok(())
    }

    #[test]
    fn test_wincode_serialization() -> Result<(), Box<dyn std::error::Error>> {
        let person = Person { 
            name: "Ethan".to_string(), 
            favorite_anime: "One Piece".to_string() 
        };

        let mut storage = Storage::new(WincodeSerializer);
        storage.save(&person)?;
        let loaded= storage.load()?;
        assert_eq!(person, loaded);
        println!("Wincode works!");
        Ok(())
    }

    #[test]
    fn test_json_serialization() -> Result<(), Box<dyn std::error::Error>> {
        let person = Person { 
            name: "Ethan".to_string(), 
            favorite_anime: "One Piece".to_string() 
        };

        let mut storage = Storage::new(JsonSerializer);
        storage.save(&person)?;
        let loaded= storage.load()?;
        assert_eq!(person, loaded);
        println!("Json works!");
        Ok(())
    }
}

fn main() {

}