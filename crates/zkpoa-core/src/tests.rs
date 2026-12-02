use std::num::NonZeroU32;

use rand_core::{CryptoRng, RngCore};
use serde_json::json;
use zeroize::Zeroize;

use super::*;

const WITNESS: &[u8] = b"NullTrace synthetic fixture\x00\xff\n";
const ENGAGEMENT: &str = "AUDIT-2026-001";
const NONCE: &str = "9f86d081884c7d659a2feaa0c55ad015";
const CREATED: &str = "2026-12-02T12:00:00Z";
const TIMESTAMP: &str = "2026-12-02T12:05:00Z";

struct FixtureRng(u8);

impl CryptoRng for FixtureRng {}

impl RngCore for FixtureRng {
    fn next_u32(&mut self) -> u32 {
        u32::from_le_bytes([self.0; 4])
    }

    fn next_u64(&mut self) -> u64 {
        u64::from_le_bytes([self.0; 8])
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        dest.fill(self.0);
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        self.fill_bytes(dest);
        if self.0 == u8::MAX {
            return Err(NonZeroU32::new(rand_core::Error::CUSTOM_START)
                .unwrap()
                .into());
        }
        Ok(())
    }
}

fn fixture() -> (Commitment, Proof) {
    let commitment = commit(WITNESS, ENGAGEMENT, NONCE, CREATED).unwrap();
    let proof = prove(WITNESS, &commitment, TIMESTAMP, &mut FixtureRng(42)).unwrap();
    (commitment, proof)
}

#[test]
fn matches_v02_reference_vector() {
    // Reference used Python BLAKE3 and integer reduction, libsodium and STROBE-128.
    let (commitment, proof) = fixture();
    assert_eq!(
        commitment.public_commitment_hex,
        "ae43c29d9df3476f889f4c0508181ef82b3a08255fa640083f2143e6f4aa5f2a"
    );
    assert_eq!(
        proof.r_point_hex,
        "d25eb852e5e1179bb23efc8bd03f89f8223da41da3818d46700645c6a39ce95d"
    );
    assert_eq!(
        proof.s_scalar_hex,
        "00bf84de452b547c368bfbc62256f6a19f8c768143c2c9237e6c7a23f441bd0d"
    );
    verify(&commitment, &proof).unwrap();
}

#[test]
fn proves_and_verifies_after_json_round_trip() {
    let (commitment, proof) = fixture();
    let commitment_json = serde_json::to_value(&commitment).unwrap();
    let proof_json = serde_json::to_value(&proof).unwrap();

    assert_eq!(
        commitment_json,
        json!({
            "version": "0.2.0",
            "engagement_id": ENGAGEMENT,
            "challenge_nonce": NONCE,
            "curve": "ristretto255",
            "public_commitment_hex": commitment.public_commitment_hex,
            "created_at": CREATED
        })
    );
    assert_eq!(
        proof_json,
        json!({
            "version": "0.2.0",
            "engagement_id": ENGAGEMENT,
            "challenge_nonce": NONCE,
            "r_point_hex": proof.r_point_hex,
            "s_scalar_hex": proof.s_scalar_hex,
            "prover_timestamp": TIMESTAMP,
            "telemetry": {
                "bytes_streamed": WITNESS.len(),
                "prove_duration_ms": proof.telemetry.prove_duration_ms
            }
        })
    );
    let commitment: Commitment = serde_json::from_value(commitment_json).unwrap();
    let proof: Proof = serde_json::from_value(proof_json).unwrap();

    verify(&commitment, &proof).unwrap();
    let another = prove(WITNESS, &commitment, TIMESTAMP, &mut FixtureRng(43)).unwrap();
    assert_ne!(another.r_point_hex, proof.r_point_hex);
    verify(&commitment, &another).unwrap();
}

#[test]
fn rejects_a_different_canonical_response_or_point() {
    let (commitment, proof) = fixture();
    let mut altered = proof.clone();
    let s_bytes = decode_hex(&proof.s_scalar_hex, "s_scalar_hex").unwrap();
    let s = Option::<Scalar>::from(Scalar::from_canonical_bytes(s_bytes)).unwrap();
    altered.s_scalar_hex = hex::encode((s + Scalar::ONE).as_bytes());
    assert!(matches!(
        verify(&commitment, &altered),
        Err(Error::Equation)
    ));

    altered = proof;
    altered.r_point_hex = hex::encode(RistrettoPoint::mul_base(&Scalar::ONE).compress().as_bytes());
    assert!(matches!(
        verify(&commitment, &altered),
        Err(Error::Equation)
    ));
}

#[test]
fn rejects_noncanonical_or_malformed_encodings() {
    let (mut commitment, proof) = fixture();
    let mut altered = proof.clone();
    // The group order, encoded little endian, must not decode as scalar zero.
    altered.s_scalar_hex =
        "edd3f55c1a631258d69cf7a2def9de1400000000000000000000000000000010".into();
    assert!(matches!(
        verify(&commitment, &altered),
        Err(Error::ResponseScalar)
    ));
    altered.s_scalar_hex = "01".into();
    assert!(matches!(
        verify(&commitment, &altered),
        Err(Error::Hex("s_scalar_hex"))
    ));

    altered = proof.clone();
    altered.r_point_hex = "ff".repeat(32);
    assert!(matches!(
        verify(&commitment, &altered),
        Err(Error::Point("r_point_hex"))
    ));
    altered.r_point_hex = "zz".repeat(32);
    assert!(matches!(
        verify(&commitment, &altered),
        Err(Error::Hex("r_point_hex"))
    ));

    commitment.public_commitment_hex = "ff".repeat(32);
    assert!(matches!(
        verify(&commitment, &proof),
        Err(Error::Point("public_commitment_hex"))
    ));
}

#[test]
fn rejects_identity_points_and_zero_nonce() {
    let (mut commitment, mut proof) = fixture();
    assert!(matches!(
        prove(WITNESS, &commitment, TIMESTAMP, &mut FixtureRng(0)),
        Err(Error::ZeroProofNonce)
    ));
    assert!(matches!(
        prove(WITNESS, &commitment, TIMESTAMP, &mut FixtureRng(u8::MAX)),
        Err(Error::Entropy)
    ));

    proof.r_point_hex = "00".repeat(32);
    assert!(matches!(
        verify(&commitment, &proof),
        Err(Error::Point("r_point_hex"))
    ));
    commitment
        .public_commitment_hex
        .clone_from(&proof.r_point_hex);
    assert!(matches!(
        verify(&commitment, &proof),
        Err(Error::Point("public_commitment_hex"))
    ));
}

#[test]
fn rejects_engagement_and_nonce_mismatches() {
    let (commitment, proof) = fixture();
    let mut altered = proof.clone();
    altered.engagement_id.push('X');
    assert!(matches!(
        verify(&commitment, &altered),
        Err(Error::EngagementMismatch)
    ));

    altered = proof;
    altered.challenge_nonce = "ab".repeat(16);
    assert!(matches!(
        verify(&commitment, &altered),
        Err(Error::NonceMismatch)
    ));
}

#[test]
fn transcript_binds_timestamp_and_metadata_even_when_both_records_are_changed() {
    let (commitment, proof) = fixture();
    let mut altered_proof = proof.clone();
    altered_proof.prover_timestamp = "2026-12-02T12:05:01Z".into();
    assert!(matches!(
        verify(&commitment, &altered_proof),
        Err(Error::Equation)
    ));

    let mut altered_commitment = commitment.clone();
    altered_commitment.engagement_id.push('X');
    altered_proof = proof.clone();
    altered_proof
        .engagement_id
        .clone_from(&altered_commitment.engagement_id);
    assert!(matches!(
        verify(&altered_commitment, &altered_proof),
        Err(Error::Equation)
    ));

    altered_commitment = commitment;
    altered_commitment.challenge_nonce.make_ascii_uppercase();
    altered_proof = proof;
    altered_proof
        .challenge_nonce
        .clone_from(&altered_commitment.challenge_nonce);
    assert!(matches!(
        verify(&altered_commitment, &altered_proof),
        Err(Error::Equation)
    ));
}

#[test]
fn rejects_wrong_witness_and_proof_for_another_commitment() {
    let (commitment, _) = fixture();
    let wrong: &[u8] = b"different synthetic fixture";
    assert!(matches!(
        prove(wrong, &commitment, TIMESTAMP, &mut FixtureRng(42)),
        Err(Error::WitnessMismatch)
    ));
    let other = commit(wrong, ENGAGEMENT, NONCE, CREATED).unwrap();
    let other_proof = prove(wrong, &other, TIMESTAMP, &mut FixtureRng(42)).unwrap();
    verify(&other, &other_proof).unwrap();
    assert!(matches!(
        verify(&commitment, &other_proof),
        Err(Error::Equation)
    ));
}

#[test]
fn rejects_unsupported_version_curve_and_invalid_nonce() {
    let (mut commitment, mut proof) = fixture();
    proof.version = "0.3.0".into();
    assert!(matches!(verify(&commitment, &proof), Err(Error::Version)));
    proof.version = "0.2.0".into();
    commitment.version = "0.3.0".into();
    assert!(matches!(verify(&commitment, &proof), Err(Error::Version)));
    commitment.version = "0.2.0".into();
    commitment.curve = "ed25519".into();
    assert!(matches!(verify(&commitment, &proof), Err(Error::Curve)));

    for invalid_nonce in ["", "0", "0x12", "g1"] {
        assert!(matches!(
            commit(WITNESS, ENGAGEMENT, invalid_nonce, CREATED),
            Err(Error::NonceEncoding)
        ));
    }
}

struct FragmentedReader<'a> {
    remaining: &'a [u8],
    interrupt: bool,
}

impl Read for FragmentedReader<'_> {
    fn read(&mut self, target: &mut [u8]) -> io::Result<usize> {
        assert_eq!(target.len(), CHUNK_SIZE);
        if std::mem::take(&mut self.interrupt) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let len = self.remaining.len().min(1031);
        target[..len].copy_from_slice(&self.remaining[..len]);
        self.remaining = &self.remaining[len..];
        Ok(len)
    }
}

#[test]
fn streams_short_reads_and_retries_interruptions_in_4096_byte_buffers() {
    let witness: Vec<u8> = (0..CHUNK_SIZE * 2 + 19).map(|i| (i % 251) as u8).collect();
    let commitment = commit(witness.as_slice(), ENGAGEMENT, NONCE, CREATED).unwrap();
    let stream = FragmentedReader {
        remaining: &witness,
        interrupt: true,
    };
    let proof = prove(stream, &commitment, TIMESTAMP, &mut FixtureRng(42)).unwrap();
    assert_eq!(proof.telemetry.bytes_streamed, witness.len() as u64);
    verify(&commitment, &proof).unwrap();
}

#[test]
fn supports_empty_witness_and_rejects_truncated_read_on_io_error() {
    let witness: &[u8] = b"";
    let commitment = commit(witness, ENGAGEMENT, NONCE, CREATED).unwrap();
    let proof = prove(witness, &commitment, TIMESTAMP, &mut FixtureRng(42)).unwrap();
    assert_eq!(proof.telemetry.bytes_streamed, 0);
    verify(&commitment, &proof).unwrap();

    struct Fault;
    impl Read for Fault {
        fn read(&mut self, target: &mut [u8]) -> io::Result<usize> {
            target[0] = 0xa5;
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }
    let failing_stream = WITNESS.chain(Fault);
    assert!(matches!(
        commit(failing_stream, ENGAGEMENT, NONCE, CREATED),
        Err(Error::WitnessRead(error)) if error.kind() == io::ErrorKind::BrokenPipe
    ));
}

#[test]
fn zeroizing_clears_sensitive_byte_buffers_on_drop() {
    // Borrow the bytes so their storage stays alive after the wrapper is dropped.
    struct BufferRef<'a>(&'a mut [u8]);

    impl Zeroize for BufferRef<'_> {
        fn zeroize(&mut self) {
            self.0.zeroize();
        }
    }

    let mut chunk = [0xa5; CHUNK_SIZE];
    let mut wide = [0x5a; 64];
    drop(Zeroizing::new(BufferRef(&mut chunk)));
    drop(Zeroizing::new(BufferRef(&mut wide)));
    assert_eq!(chunk, [0; CHUNK_SIZE]);
    assert_eq!(wide, [0; 64]);
}
