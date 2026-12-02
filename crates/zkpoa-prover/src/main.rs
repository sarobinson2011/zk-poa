use std::error::Error;
use std::fs::File;
use std::io::{self, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::{SecondsFormat, Utc};
use clap::{ArgGroup, Parser, Subcommand};
use rand_core::OsRng;
use zkpoa_core::{Commitment, CHUNK_SIZE};

#[derive(Parser)]
#[command(version, about = "Stream a witness and generate a zk-poa proof")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Prove knowledge of a committed witness from a file or standard input.
    #[command(group(ArgGroup::new("witness").required(true).args(["file", "stdin"])))]
    Prove {
        #[arg(long)]
        commitment: PathBuf,
        #[arg(long)]
        file: Option<PathBuf>,
        #[arg(long)]
        stdin: bool,
        /// Write to a new file. The default destination is stdout.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Encode the compact proof JSON as a single Base64 line.
        #[arg(long)]
        base64: bool,
    },
}

fn main() -> ExitCode {
    let Command::Prove {
        commitment,
        file,
        stdin: _,
        out,
        base64,
    } = Cli::parse().command;
    match prove(&commitment, file.as_deref(), out.as_deref(), base64) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("prove: {error}");
            ExitCode::FAILURE
        }
    }
}

fn prove(
    commitment: &Path,
    file: Option<&Path>,
    out: Option<&Path>,
    base64: bool,
) -> Result<(), Box<dyn Error>> {
    let commitment =
        File::open(commitment).map_err(|error| format!("could not open commitment: {error}"))?;
    let commitment: Commitment = serde_json::from_reader(BufReader::new(commitment))
        .map_err(|_| "could not read v0.2 commitment JSON")?;
    let witness = match file {
        Some(file) => File::open(file),
        // Read from the duplicated handle to keep witness bytes out of std's shared stdin buffer.
        None => duplicate_stdin(),
    }
    .map_err(|error| format!("could not open witness: {error}"))?;

    // A full-capacity read bypasses an empty BufReader buffer and fills the core's
    // zeroizing chunk directly, including after short reads.
    let witness = BufReader::with_capacity(CHUNK_SIZE, witness);
    let timestamp = Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);
    let proof = zkpoa_core::prove(witness, &commitment, timestamp, &mut OsRng)?;
    let mut output = if base64 {
        STANDARD.encode(serde_json::to_vec(&proof)?).into_bytes()
    } else {
        serde_json::to_vec_pretty(&proof)?
    };
    output.push(b'\n');

    match out {
        Some(path) => File::create_new(path).and_then(|mut file| file.write_all(&output)),
        None => io::stdout().lock().write_all(&output),
    }
    .map_err(|error| format!("could not write proof: {error}"))?;
    Ok(())
}

#[cfg(unix)]
fn duplicate_stdin() -> io::Result<File> {
    use std::os::fd::AsFd;

    io::stdin().as_fd().try_clone_to_owned().map(File::from)
}

#[cfg(windows)]
fn duplicate_stdin() -> io::Result<File> {
    use std::os::windows::io::AsHandle;

    io::stdin().as_handle().try_clone_to_owned().map(File::from)
}
