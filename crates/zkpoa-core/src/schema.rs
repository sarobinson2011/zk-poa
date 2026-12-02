use serde::{Deserialize, Serialize};

/// Public setup data. The verifier obtains this from a trusted setup.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Commitment {
    pub version: String,
    pub engagement_id: String,
    pub challenge_nonce: String,
    pub curve: String,
    pub public_commitment_hex: String,
    pub created_at: String,
}

/// Schnorr proof and its public transcript metadata.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Proof {
    pub version: String,
    pub engagement_id: String,
    pub challenge_nonce: String,
    pub r_point_hex: String,
    pub s_scalar_hex: String,
    pub prover_timestamp: String,
    pub telemetry: Telemetry,
}

/// Prover-reported metrics outside the authenticated transcript.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Telemetry {
    pub bytes_streamed: u64,
    pub prove_duration_ms: u64,
}
