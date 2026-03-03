use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct ServerContext {
    // In a real TFHE/SEAL implementation, this holds the context, keys, etc.
    // For this MVP stub, we store a simulated representation of the public key
    pub public_key_base64: String,
}

impl ServerContext {
    pub fn new(public_key_base64: String) -> Self {
        Self {
            public_key_base64,
        }
    }
}
