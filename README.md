# Polyglot Serializer

A generic storage system demonstrating Rust's trait system, generics, and PhantomData by implementing serialization/deserialization across multiple formats (Borsh, Wincode, and JSON).

## 🎯 Learning Objectives

This project demonstrates:
- **Generic Traits**: Creating traits that work across multiple types
- **PhantomData**: Zero-cost type tracking for generic containers
- **Trait Bounds**: Constraining generic types with required capabilities
- **Multiple Serialization Formats**: Working with binary and text-based serialization
- **Error Handling**: Using `Result` types for robust error management
- **Rust Module System**: Organizing code into logical modules

## 🏗️ Architecture
```
┌─────────────────────────────────────────────────────────────┐
│                     Storage<T, S>                           │
│  Generic container that stores serialized data as bytes     │
│  • T: Data type being stored                                │
│  • S: Serializer implementation                             │
│  • Uses PhantomData<T> for zero-cost type tracking         │
└─────────────────────────────────────────────────────────────┘
                              │
                              │ uses
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                    Serializer Trait                          │
│  Defines interface for serialization operations             │
│  • to_bytes<T>(&self, value: &T) -> Result<Vec<u8>>        │
│  • from_bytes<T>(&self, bytes: &[u8]) -> Result<T>         │
└─────────────────────────────────────────────────────────────┘
                              │
                    ┌─────────┴─────────┐
                    │                   │
                    ▼                   ▼
        ┌──────────────────┐  ┌──────────────────┐
        │ BorshSerializer  │  │ JsonSerializer   │  ...
        │ (Binary format)  │  │ (Text format)    │
        └──────────────────┘  └──────────────────┘
```

## 📦 Features

- **Three Serialization Formats**:
  - **Borsh**: Deterministic binary serialization (blockchain-focused)
  - **Wincode**: Fast binary serialization
  - **JSON**: Human-readable text format

- **Type-Safe Storage**: Compile-time guarantees that stored data matches expected types

- **Flexible Design**: Easy to add new serialization formats by implementing the `Serializer` trait

## 🚀 Usage
```rust
use crate::storage::Storage;
use crate::serializer::{BorshSerializer, JsonSerializer, WincodeSerializer};

// Define your data type
#[derive(Debug, PartialEq, BorshSerialize, BorshDeserialize, Serialize, Deserialize, SchemaWrite, SchemaRead)]
struct Person {
    name: String,
    favorite_anime: String
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let person = Person {
        name: "Luffy".to_string(),
        favorite_anime: "One Piece".to_string(),
    };

    // Use Borsh serialization
    let mut borsh_storage = Storage::new(BorshSerializer);
    borsh_storage.save(&person)?;
    let loaded = borsh_storage.load()?;
    assert_eq!(person, loaded);

    // Use JSON serialization
    let mut json_storage = Storage::new(JsonSerializer);
    json_storage.save(&person)?;
    let loaded = json_storage.load()?;
    assert_eq!(person, loaded);

    // Use Wincode serialization
    let mut wincode_storage = Storage::new(WincodeSerializer);
    wincode_storage.save(&person)?;
    let loaded = wincode_storage.load()?;
    assert_eq!(person, loaded);

    Ok(())
}
```

## 🧪 Testing

Run the test suite:
```bash
cargo test
```

Run with output:
```bash
cargo test -- --nocapture
```

Run a specific test:
```bash
cargo test test_borsh_serialization
```

## 📁 Project Structure
```
polyglot-serializer/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs          # Entry point and tests
    ├── serializer.rs    # Serializer trait and implementations
    ├── storage.rs       # Generic Storage container
    └── person.rs        # Data struct we're serializing
```

## 🔧 Dependencies
```toml
[dependencies]
borsh = { version = "1.0", features = ["derive"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
wincode = { version = "0.4.2", features = ["derive"] }
```

## 💡 Key Concepts Explained

### PhantomData
```rust
struct Storage<T, S> {
    data: Option<Vec<u8>>,
    serializer: S,
    _phantom: PhantomData<T>,  // Zero-sized type marker
}
```

`PhantomData<T>` tells the compiler: "This struct is associated with type `T`, even though we don't directly store it." This enables:
- Proper type checking
- Correct ownership semantics
- Zero runtime cost (compiles to nothing)

### Trait Bounds
```rust
impl<T, S> Storage<T, S>
where
    S: Serializer,
    T: BorshSerialize + BorshDeserialize
        + serde::Serialize + serde::de::DeserializeOwned
        + /* wincode traits */,
{
    // Methods here can assume T has all these capabilities
}
```

Trait bounds ensure that `T` implements all necessary serialization traits for all three formats.

### Generic Trait Design
```rust
trait Serializer {
    fn to_bytes<T>(&self, value: &T) -> Result<Vec<u8>, Box<dyn Error>>
    where
        T: /* required traits */;
    
    fn from_bytes<T>(&self, bytes: &[u8]) -> Result<T, Box<dyn Error>>
    where
        T: /* required traits */;
}
```

The trait is generic over the data type `T`, allowing each implementation to work with any serializable type.

## 📊 Serialization Format Comparison

| Format | Type | Speed | Size | Human-Readable | Use Case |
|--------|------|-------|------|----------------|----------|
| Borsh | Binary | Fast | Compact | ❌ | Blockchain, deterministic hashing |
| Wincode | Binary | Very Fast | Very Compact | ❌ | Internal storage, IPC |
| JSON | Text | Slower | Larger | ✅ | APIs, config files, debugging |

## 🙏 Acknowledgments

Created as part of the Turbin3 Q1 26 Advanced Builders course, demonstrating real-world patterns for generic serialization systems.

---

**Built with ❤️ and Rust 🦀**