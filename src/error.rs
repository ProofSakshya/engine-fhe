use std::fmt;

#[derive(Debug)]
pub enum FheError {
    CryptoError(String),
    SimdError(String),
    SerializationError(String),
    InvalidKey(String),
}

impl fmt::Display for FheError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FheError::CryptoError(msg) => write!(f, "Cryptographic Error: {}", msg),
            FheError::SimdError(msg) => write!(f, "SIMD Error: {}", msg),
            FheError::SerializationError(msg) => write!(f, "Serialization Error: {}", msg),
            FheError::InvalidKey(msg) => write!(f, "Invalid Key Error: {}", msg),
        }
    }
}

impl std::error::Error for FheError {}
