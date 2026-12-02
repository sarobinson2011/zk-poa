use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::{cargo_bin_cmd, Command};
use base64::{engine::general_purpose::STANDARD, Engine};
use tempfile::tempdir;
use zkpoa_core::{Commitment, Proof};

const WITNESS: &[u8] = &[0xa5; 8193];

fn fixture(directory: &Path) -> (PathBuf, Commitment) {
    let commitment =
        zkpoa_core::commit(WITNESS, "AUDIT-TEST", "abcd", "2026-12-02T12:00:00Z").unwrap();
    let path = directory.join("commitment.json");
    fs::write(&path, serde_json::to_vec(&commitment).unwrap()).unwrap();
    (path, commitment)
}

fn prove(commitment: &Path) -> Command {
    let mut command = cargo_bin_cmd!("zkpoa-prover");
    command.args(["prove", "--commitment"]).arg(commitment);
    command
}

#[test]
fn streams_file_to_json_stdout_and_new_file() {
    let directory = tempdir().unwrap();
    let (path, commitment) = fixture(directory.path());
    let witness = directory.path().join("witness.bin");
    let proof_file = directory.path().join("proof.json");
    fs::write(&witness, WITNESS).unwrap();

    let result = prove(&path)
        .arg("--file")
        .arg(&witness)
        .assert()
        .success()
        .stderr("");
    let stdout_proof: Proof = serde_json::from_slice(&result.get_output().stdout).unwrap();
    assert_eq!(stdout_proof.telemetry.bytes_streamed, WITNESS.len() as u64);
    chrono::DateTime::parse_from_rfc3339(&stdout_proof.prover_timestamp).unwrap();
    zkpoa_core::verify(&commitment, &stdout_proof).unwrap();

    prove(&path)
        .arg("--file")
        .arg(&witness)
        .arg("--out")
        .arg(&proof_file)
        .assert()
        .success()
        .stdout("");
    let file_proof: Proof = serde_json::from_slice(&fs::read(proof_file).unwrap()).unwrap();
    assert_ne!(file_proof.r_point_hex, stdout_proof.r_point_hex);
    zkpoa_core::verify(&commitment, &file_proof).unwrap();
}

#[test]
fn streams_binary_stdin_and_encodes_compact_base64() {
    let directory = tempdir().unwrap();
    let (path, commitment) = fixture(directory.path());
    let result = prove(&path)
        .args(["--stdin", "--base64"])
        .write_stdin(WITNESS)
        .assert()
        .success()
        .stderr("");
    let stdout = std::str::from_utf8(&result.get_output().stdout).unwrap();
    assert_eq!(stdout.lines().count(), 1);
    let json = STANDARD.decode(stdout.trim_end()).unwrap();
    let proof: Proof = serde_json::from_slice(&json).unwrap();
    assert_eq!(json, serde_json::to_vec(&proof).unwrap());
    assert_eq!(proof.telemetry.bytes_streamed, WITNESS.len() as u64);
    zkpoa_core::verify(&commitment, &proof).unwrap();

    let encoded_file = directory.path().join("proof.b64");
    prove(&path)
        .args(["--stdin", "--base64", "--out"])
        .arg(&encoded_file)
        .write_stdin(WITNESS)
        .assert()
        .success()
        .stdout("");
    let encoded = fs::read_to_string(encoded_file).unwrap();
    let proof: Proof =
        serde_json::from_slice(&STANDARD.decode(encoded.trim_end()).unwrap()).unwrap();
    zkpoa_core::verify(&commitment, &proof).unwrap();
}

#[test]
fn requires_one_source_and_rejects_wrong_witness_without_emitting_output() {
    let directory = tempdir().unwrap();
    let (path, _) = fixture(directory.path());
    let out = directory.path().join("proof.json");

    prove(&path).assert().code(2).stdout("");
    prove(&path)
        .args(["--stdin", "--file", "unused"])
        .assert()
        .code(2)
        .stdout("");

    prove(&path)
        .args(["--stdin", "--out"])
        .arg(&out)
        .write_stdin("wrong witness")
        .assert()
        .code(1)
        .stdout("")
        .stderr("prove: witness does not match the public commitment\n");
    assert!(!out.exists());
}
