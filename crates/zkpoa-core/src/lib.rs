//! Streaming Ristretto255 Schnorr proofs for the zk-poa v0.2 wire format.

#![forbid(unsafe_code)]

mod schema;

use std::io::{self, Read};
use std::ops::{Add, Mul};
use std::time::Instant;

use curve25519_dalek::ristretto::{CompressedRistretto, RistrettoPoint};
use curve25519_dalek::scalar::Scalar;
use curve25519_dalek::traits::Identity;
use merlin::Transcript;
use rand_core::CryptoRngCore;
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

pub use schema::{Commitment, Proof, Telemetry};

pub const CHUNK_SIZE: usize = 4096;
const VERSION: &str = "0.2.0";
const CURVE: &str = "ristretto255";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not read witness")]
    WitnessRead(#[from] io::Error),
    #[error("unsupported commitment or proof version")]
    Version,
    #[error("unsupported commitment curve")]
    Curve,
    #[error("challenge_nonce must contain a nonempty, even number of hex digits")]
    NonceEncoding,
    #[error("{0} exceeds Merlin's transcript message length limit")]
    TranscriptLength(&'static str),
    #[error("engagement_id does not match the commitment")]
    EngagementMismatch,
    #[error("challenge_nonce does not match the commitment")]
    NonceMismatch,
    #[error("invalid 32-byte lowercase hex encoding for {0}")]
    Hex(&'static str),
    #[error("invalid or identity Ristretto point in {0}")]
    Point(&'static str),
    #[error("non-canonical response scalar")]
    ResponseScalar,
    #[error("witness derives the zero scalar")]
    ZeroWitness,
    #[error("witness does not match the public commitment")]
    WitnessMismatch,
    #[error("could not sample proof nonce")]
    Entropy,
    #[error("proof nonce reduced to zero")]
    ZeroProofNonce,
    #[error("Schnorr verification equation failed")]
    Equation,
}

/// Hash the witness and create its public commitment at audit setup.
pub fn commit(
    witness: impl Read,
    engagement_id: impl Into<String>,
    challenge_nonce: impl Into<String>,
    created_at: impl Into<String>,
) -> Result<Commitment, Error> {
    let engagement_id = engagement_id.into();
    let challenge_nonce = challenge_nonce.into();
    validate_message_length(&engagement_id, "engagement_id")?;
    validate_nonce(&challenge_nonce)?;
    let (x, _) = witness_scalar(witness)?;
    if bool::from(x.ct_eq(&Scalar::ZERO)) {
        return Err(Error::ZeroWitness);
    }

    let public_commitment_hex = hex::encode(RistrettoPoint::mul_base(&x).compress().as_bytes());
    drop(x);
    Ok(Commitment {
        version: VERSION.into(),
        engagement_id,
        challenge_nonce,
        curve: CURVE.into(),
        public_commitment_hex,
        created_at: created_at.into(),
    })
}

/// Prove knowledge of the committed witness scalar using fresh caller-supplied entropy.
///
/// Use an OS-backed CSPRNG, such as `rand_core::OsRng`, in native callers.
/// The supplied timestamp is included in the transcript verbatim.
pub fn prove(
    witness: impl Read,
    commitment: &Commitment,
    prover_timestamp: impl Into<String>,
    rng: &mut impl CryptoRngCore,
) -> Result<Proof, Error> {
    let start = Instant::now();
    let y = commitment_point(commitment)?;
    let prover_timestamp = prover_timestamp.into();
    validate_message_length(&prover_timestamp, "prover_timestamp")?;
    let (x, bytes_streamed) = witness_scalar(witness)?;
    if !bool::from(RistrettoPoint::mul_base(&x).ct_eq(&y)) {
        return Err(Error::WitnessMismatch);
    }

    // Dalek's Scalar::random uses the same reduction with an unwiped local buffer.
    let mut nonce_bytes = Zeroizing::new([0u8; 64]);
    rng.try_fill_bytes(&mut *nonce_bytes)
        .map_err(|_| Error::Entropy)?;
    let r = Zeroizing::new(Scalar::from_bytes_mod_order_wide(&nonce_bytes));
    drop(nonce_bytes);
    if bool::from(r.ct_eq(&Scalar::ZERO)) {
        return Err(Error::ZeroProofNonce);
    }

    let ephemeral = RistrettoPoint::mul_base(&r).compress();
    let c = challenge(commitment, &prover_timestamp, &y.compress(), &ephemeral);
    let product = Zeroizing::new(Mul::mul(&c, &*x));
    let s = Add::add(&*r, &*product);
    drop(product);
    drop(r);
    drop(x);

    Ok(Proof {
        version: VERSION.into(),
        engagement_id: commitment.engagement_id.clone(),
        challenge_nonce: commitment.challenge_nonce.clone(),
        r_point_hex: hex::encode(ephemeral.as_bytes()),
        s_scalar_hex: hex::encode(s.as_bytes()),
        prover_timestamp,
        telemetry: Telemetry {
            bytes_streamed,
            prove_duration_ms: start.elapsed().as_millis().try_into().unwrap_or(u64::MAX),
        },
    })
}

/// Verify a proof against its original public commitment and audit challenge.
pub fn verify(commitment: &Commitment, proof: &Proof) -> Result<(), Error> {
    if proof.version != VERSION {
        return Err(Error::Version);
    }
    if proof.engagement_id != commitment.engagement_id {
        return Err(Error::EngagementMismatch);
    }
    if proof.challenge_nonce != commitment.challenge_nonce {
        return Err(Error::NonceMismatch);
    }

    let y = commitment_point(commitment)?;
    let ephemeral = decode_point(&proof.r_point_hex, "r_point_hex")?;
    let s_bytes = decode_hex(&proof.s_scalar_hex, "s_scalar_hex")?;
    let s = Option::<Scalar>::from(Scalar::from_canonical_bytes(s_bytes))
        .ok_or(Error::ResponseScalar)?;

    validate_message_length(&proof.prover_timestamp, "prover_timestamp")?;
    let c = challenge(
        commitment,
        &proof.prover_timestamp,
        &y.compress(),
        &ephemeral.compress(),
    );
    if bool::from(RistrettoPoint::mul_base(&s).ct_eq(&(ephemeral + c * y))) {
        Ok(())
    } else {
        Err(Error::Equation)
    }
}

fn witness_scalar(mut witness: impl Read) -> io::Result<(Zeroizing<Scalar>, u64)> {
    let mut hasher = Zeroizing::new(blake3::Hasher::new());
    let mut chunk = Zeroizing::new([0u8; CHUNK_SIZE]);
    loop {
        match witness.read(&mut *chunk) {
            Ok(0) => break,
            Ok(n) => hasher.update(&chunk[..n]),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
    }
    drop(chunk);

    let bytes_streamed = hasher.count();
    let mut hash_64 = Zeroizing::new([0u8; 64]);
    Zeroizing::new(hasher.finalize_xof()).fill(&mut *hash_64);
    drop(hasher);
    let scalar = Zeroizing::new(Scalar::from_bytes_mod_order_wide(&hash_64));
    drop(hash_64);
    Ok((scalar, bytes_streamed))
}

fn validate_nonce(nonce: &str) -> Result<(), Error> {
    validate_message_length(nonce, "challenge_nonce")?;
    if nonce.is_empty()
        || !nonce.len().is_multiple_of(2)
        || !nonce.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(Error::NonceEncoding);
    }
    Ok(())
}

fn validate_message_length(value: &str, field: &'static str) -> Result<(), Error> {
    u32::try_from(value.len())
        .map(|_| ())
        .map_err(|_| Error::TranscriptLength(field))
}

fn commitment_point(commitment: &Commitment) -> Result<RistrettoPoint, Error> {
    if commitment.version != VERSION {
        return Err(Error::Version);
    }
    if commitment.curve != CURVE {
        return Err(Error::Curve);
    }
    validate_message_length(&commitment.engagement_id, "engagement_id")?;
    validate_nonce(&commitment.challenge_nonce)?;
    decode_point(&commitment.public_commitment_hex, "public_commitment_hex")
}

fn decode_hex(value: &str, field: &'static str) -> Result<[u8; 32], Error> {
    let mut bytes = [0u8; 32];
    if value.len() != bytes.len() * 2 || value.bytes().any(|b| b.is_ascii_uppercase()) {
        return Err(Error::Hex(field));
    }
    hex::decode_to_slice(value, &mut bytes).map_err(|_| Error::Hex(field))?;
    Ok(bytes)
}

fn decode_point(value: &str, field: &'static str) -> Result<RistrettoPoint, Error> {
    let point = CompressedRistretto(decode_hex(value, field)?)
        .decompress()
        .ok_or(Error::Point(field))?;
    if bool::from(point.ct_eq(&RistrettoPoint::identity())) {
        return Err(Error::Point(field));
    }
    Ok(point)
}

fn challenge(
    commitment: &Commitment,
    timestamp: &str,
    y: &CompressedRistretto,
    ephemeral: &CompressedRistretto,
) -> Scalar {
    let mut transcript = Transcript::new(b"zk-poa.schnorr.ristretto255.v1");
    transcript.append_message(b"engagement_id", commitment.engagement_id.as_bytes());
    transcript.append_message(b"challenge_nonce", commitment.challenge_nonce.as_bytes());
    transcript.append_message(b"prover_timestamp", timestamp.as_bytes());
    transcript.append_message(b"public_commitment_Y", y.as_bytes());
    transcript.append_message(b"ephemeral_R", ephemeral.as_bytes());
    let mut bytes = [0u8; 64];
    transcript.challenge_bytes(b"challenge_c", &mut bytes);
    Scalar::from_bytes_mod_order_wide(&bytes)
}

#[cfg(test)]
mod tests;
