use std::fs;
use std::path::Path;

use assert_cmd::{cargo_bin_cmd, Command};
use rand_core::OsRng;
use tempfile::tempdir;
use zkpoa_core::Commitment;

const WITNESS: &[u8] = b"synthetic reference\0\xff\n";

fn commit(file: &Path, out: &Path) -> Command {
    let mut command = cargo_bin_cmd!("zkpoa-verifier");
    command
        .args(["commit", "--engagement-id", "AUDIT-TEST"])
        .arg("--file")
        .arg(file)
        .arg("--out")
        .arg(out);
    command
}

fn verify(commitment: &Path, proof: &Path) -> Command {
    let mut command = cargo_bin_cmd!("zkpoa-verifier");
    command
        .args(["verify", "--commitment"])
        .arg(commitment)
        .arg("--proof")
        .arg(proof);
    command
}

#[test]
fn generates_fresh_16_byte_nonces_and_preserves_supplied_hex() {
    let directory = tempdir().unwrap();
    let witness = directory.path().join("witness.bin");
    fs::write(&witness, WITNESS).unwrap();
    let mut generated = Vec::new();
    for name in ["first.json", "second.json"] {
        let out = directory.path().join(name);
        commit(&witness, &out).assert().success().stdout("");
        let record: Commitment = serde_json::from_slice(&fs::read(out).unwrap()).unwrap();
        assert_eq!(record.engagement_id, "AUDIT-TEST");
        assert_eq!(record.challenge_nonce.len(), 32);
        assert!(record
            .challenge_nonce
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
        chrono::DateTime::parse_from_rfc3339(&record.created_at).unwrap();
        generated.push(record.challenge_nonce);
    }
    assert_ne!(generated[0], generated[1]);

    let supplied = directory.path().join("supplied.json");
    commit(&witness, &supplied)
        .args(["--nonce", "Ab12"])
        .assert()
        .success();
    let record: Commitment = serde_json::from_slice(&fs::read(supplied).unwrap()).unwrap();
    assert_eq!(record.challenge_nonce, "Ab12");
}

#[test]
fn verifies_a_proof_and_reports_invalid_input_with_exit_code_one() {
    let directory = tempdir().unwrap();
    let witness = directory.path().join("witness.bin");
    let commitment_file = directory.path().join("commitment.json");
    let proof_file = directory.path().join("proof.json");
    fs::write(&witness, WITNESS).unwrap();
    commit(&witness, &commitment_file).assert().success();
    let commitment = serde_json::from_slice(&fs::read(&commitment_file).unwrap()).unwrap();
    let mut proof =
        zkpoa_core::prove(WITNESS, &commitment, "2026-12-02T12:05:00Z", &mut OsRng).unwrap();
    fs::write(&proof_file, serde_json::to_vec(&proof).unwrap()).unwrap();
    verify(&commitment_file, &proof_file)
        .assert()
        .code(0)
        .stdout("[VALID]\n");

    proof.challenge_nonce = "00".repeat(16);
    fs::write(&proof_file, serde_json::to_vec(&proof).unwrap()).unwrap();
    verify(&commitment_file, &proof_file)
        .assert()
        .code(1)
        .stdout("[INVALID] challenge_nonce does not match the commitment\n");

    fs::write(&proof_file, b"\"synthetic-malformed-proof\"").unwrap();
    verify(&commitment_file, &proof_file)
        .assert()
        .code(1)
        .stdout("[INVALID] could not read v0.2 proof JSON\n");
}

#[test]
fn commit_preserves_an_existing_destination() {
    let directory = tempdir().unwrap();
    let witness = directory.path().join("witness.bin");
    fs::write(&witness, WITNESS).unwrap();
    commit(&witness, &witness).assert().code(1).stdout("");
    assert_eq!(fs::read(witness).unwrap(), WITNESS);
}
