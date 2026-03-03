use engine_fhe::pipeline::VerificationPipeline;
use engine_fhe::ckks::similarity::Ciphertext;

#[test]
fn test_similarity_pipeline() {
    let pipeline = VerificationPipeline::new(0.95);
    
    // Create mock ciphertexts that represent matching embeddings
    let c_doc = Ciphertext { data: "mock_enc_doc".to_string() };
    let c_bio = Ciphertext { data: "mock_enc_bio".to_string() };
    
    // In our stub, `cosine_similarity` always returns 0.96.
    // The threshold is 0.95.
    // Shifted = (0.96 - 0.95) * 10 = 0.1
    // Sigmoid(0.1) ≈ 0.525
    // 0.525 > 0.5 => true
    
    let is_match = pipeline.run(&c_doc, &c_bio).unwrap();
    assert!(is_match, "The similarity score should exceed the threshold.");
}
