use std::error::Error;
use std::fs::File;
use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use chrono::{SecondsFormat, Utc};
use clap::{Parser, Subcommand};
use rand_core::{OsRng, RngCore};
use zeroize::Zeroizing;
use zkpoa_core::{Commitment, Proof};

#[derive(Parser)]
#[command(version, about = "Create audit commitments and verify zk-poa proofs")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a trusted commitment from a reference file.
    Commit {
        #[arg(long)]
        file: PathBuf,
        #[arg(long)]
        engagement_id: String,
        #[arg(long, value_name = "HEX")]
        nonce: Option<String>,
        /// Write the commitment to a new JSON file.
        #[arg(long)]
        out: PathBuf,
    },
    /// Verify a JSON proof under its original commitment.
    Verify {
        #[arg(long)]
        commitment: PathBuf,
        #[arg(long)]
        proof: PathBuf,
    },
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Commit {
            file,
            engagement_id,
            nonce,
            out,
        } => match commit(&file, engagement_id, nonce, &out) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("commit: {error}");
                ExitCode::FAILURE
            }
        },
        Command::Verify { commitment, proof } => match verify(&commitment, &proof) {
            Ok(()) => {
                println!("[VALID]");
                ExitCode::SUCCESS
            }
            Err(error) => {
                println!("[INVALID] {error}");
                ExitCode::FAILURE
            }
        },
    }
}

fn commit(
    file: &Path,
    engagement_id: String,
    nonce: Option<String>,
    out: &Path,
) -> Result<(), Box<dyn Error>> {
    let nonce = match nonce {
        Some(nonce) => nonce,
        None => {
            let mut bytes = Zeroizing::new([0u8; 16]);
            OsRng
                .try_fill_bytes(&mut *bytes)
                .map_err(|_| "could not generate challenge nonce")?;
            hex::encode(bytes.as_slice())
        }
    };
    let witness = File::open(file).map_err(|error| format!("could not open witness: {error}"))?;
    let created_at = Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);
    let commitment = zkpoa_core::commit(witness, engagement_id, nonce, created_at)?;
    let mut json = serde_json::to_vec_pretty(&commitment)?;
    json.push(b'\n');
    File::create_new(out)
        .and_then(|mut output| output.write_all(&json))
        .map_err(|error| format!("could not write commitment: {error}"))?;
    Ok(())
}

fn verify(commitment: &Path, proof: &Path) -> Result<(), Box<dyn Error>> {
    let commitment =
        File::open(commitment).map_err(|error| format!("could not open commitment: {error}"))?;
    let commitment: Commitment = serde_json::from_reader(BufReader::new(commitment))
        .map_err(|_| "could not read v0.2 commitment JSON")?;
    let proof = File::open(proof).map_err(|error| format!("could not open proof: {error}"))?;
    let proof: Proof = serde_json::from_reader(BufReader::new(proof))
        .map_err(|_| "could not read v0.2 proof JSON")?;
    zkpoa_core::verify(&commitment, &proof)?;
    Ok(())
}
