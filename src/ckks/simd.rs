use crate::error::FheError;

/// SIMD (Single Instruction Multiple Data) batching utilities for CKKS.
/// This allows packing thousands of values (e.g., N=16,384 slots) into a single ciphertext.
pub struct SimdBatcher {
    pub slot_count: usize,
}

impl SimdBatcher {
    pub fn new(slot_count: usize) -> Self {
        Self { slot_count }
    }

    /// Packs a vector of f64 into a padded array suitable for batch encryption.
    pub fn pack(&self, data: &[f64]) -> Result<Vec<f64>, FheError> {
        if data.len() > self.slot_count {
            return Err(FheError::SimdError("Data exceeds slot count".into()));
        }
        
        let mut padded = vec![0.0; self.slot_count];
        padded[..data.len()].copy_from_slice(data);
        
        Ok(padded)
    }
}
