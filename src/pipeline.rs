use crate::ckks::similarity::{Ciphertext, cosine_similarity};
use crate::ckks::activation::sigmoid_approx;
use crate::error::FheError;

pub struct VerificationPipeline {
    match_threshold: f64,
}

impl VerificationPipeline {
    pub fn new(match_threshold: f64) -> Self {
        Self { match_threshold }
    }

    /// Run the end-to-end CKKS verification pipeline
    pub fn run(
        &self, 
        c_doc: &Ciphertext, 
        c_bio: &Ciphertext
    ) -> Result<bool, FheError> {
        // Step 1: Encrypted Cosine Similarity
        let similarity_score = cosine_similarity(c_doc, c_bio)?;

        // Step 2: Encrypted Thresholding via Activation
        // If similarity_score > threshold => activation ≈ 1.0
        // Shift domain for sigmoid: x = (similarity_score - threshold) * scale
        let scale = 10.0;
        let shifted = (similarity_score - self.match_threshold) * scale;
        
        let confidence = sigmoid_approx(shifted)?;

        // In a real system, the `confidence` is also returned encrypted to the TEE
        // which can then decrypt it securely inside the enclave.
        // For MVP stub, we evaluate the plaintext.
        Ok(confidence > 0.5)
    }
}
