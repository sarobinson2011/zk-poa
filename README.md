# NullTrace · zk-poa v0.2.1

NullTrace is a Rust and Noir toolkit for authorised audit experiments. Its Rust tools check a zero-knowledge proof against a trusted reference commitment without receiving the underlying bytes. The Noir circuit attests that a private synthetic identifier matches a fixed pattern. [Release notes](RELEASE_NOTES.md)

The Rust proof establishes knowledge of the scalar derived from the reference bytes. Claims about the source host, file path and time of access require independent evidence.

Version 0.2.1 uses curve25519-dalek 5.1.0 and reads and writes the 0.2.0 commitment and proof format. For the affected build configurations in the previous release, see the [RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0620.html).

## Run an audit on a synthetic file

Run this from the repository root using Rust 1.95.0. The demo creates a fresh directory for its input, commitment and proof.

```sh
(
  set -eu
  cargo build --locked --release
  demo="$(mktemp -d)"
  printf 'synthetic audit fixture\n' > "$demo/witness.bin"
  target/release/zkpoa-verifier commit \
    --file "$demo/witness.bin" --engagement-id AUDIT-TEST --out "$demo/commitment.json"
  target/release/zkpoa-prover prove \
    --commitment "$demo/commitment.json" --file "$demo/witness.bin" --out "$demo/proof.json"
  target/release/zkpoa-verifier verify \
    --commitment "$demo/commitment.json" --proof "$demo/proof.json"
  printf 'Demo files are in %s\n' "$demo"
)
```

The verifier prints `[VALID]` and exits `0` for a valid proof. It prints `[INVALID]` with a reason and exits `1` for an invalid proof. Commitment setup generates a random 16-byte challenge nonce unless you supply `--nonce <HEX>`.

Pass `--stdin` to the prover for a piped witness. With no `--out`, the prover writes its proof to stdout. `--base64` emits compact JSON as one standard Base64 line at the selected destination. Decode it to JSON before running `verify`. Both commands create new files when given `--out`.

## Protocol

An auditor creates a trusted commitment from the reference bytes. The core reads up to 4,096 bytes at a time and hashes them with BLAKE3. It reduces the 64-byte XOF output modulo the Ristretto255 group order to obtain the witness scalar `x`. The commitment is the compressed point `Y = xG`. [Ristretto255 specification](https://www.rfc-editor.org/rfc/rfc9496.html)

The prover streams the witness, checks `Y`, and derives an ephemeral point `R = rG` from fresh CSPRNG bytes. Merlin binds the engagement ID, the exact challenge nonce string, the prover timestamp, `Y`, and `R`, in that order, under `zk-poa.schnorr.ristretto255.v1`. The prover returns `s = r + cx`. The verifier decodes the points and canonical scalar, reconstructs `c`, and checks `sG = R + cY` using constant-time point equality. [Merlin transcript documentation](https://merlin.cool/)

The audit application controls challenge freshness and replay tracking. Public commitments allow guesses against low-entropy inputs. Proof JSON exposes the prover's self-reported byte count and duration as unauthenticated telemetry. `created_at` records commitment setup time outside the transcript.

The core accepts a caller-supplied CSPRNG, such as `rand_core::OsRng` in a native binary. It samples the same 64-byte wide reduction as Dalek's scalar sampler in a `Zeroizing` buffer so those bytes are wiped explicitly. Witness chunks, hash state, XOF state, and secret scalar wrappers are also wiped on drop. OS, compiler, and dependency copies can outlive these buffers.

## Verify the workspace

The reference build uses Rust 1.95.0. The unit tests include a synthetic protocol vector derived with libsodium, STROBE-128, and Python BLAKE3.

```sh
cargo test --locked --workspace
rustup target add wasm32-wasip1
cargo build --locked -p zkpoa-core --target wasm32-wasip1
```

## Measure the release prover

```sh
cargo test --locked --release -p zkpoa-prover --test footprint -- --ignored --nocapture
cargo build --locked --release --workspace
test "$(wc -c < target/release/zkpoa-prover)" -lt 1500000
```

The footprint test generates 4 KiB, 100 MB, and 512 MB synthetic streams in memory from a fixed-size buffer. It times the proof after commitment setup and measures allocations from `BufReader` construction through proof creation. It requires less than 500 ms for 100 MB, equal allocation counts and bytes across all three sizes, and zero reallocations. The release binary command checks the 1,500,000-byte limit on Unix.

## Noir synthetic ID-pattern attestation

The `pii_regex` circuit proves knowledge of a private nine-byte record matching `[A-Z]{2}[0-9]{6}[A-D]`. It packs the bytes into one big-endian integer and checks the BN254 Poseidon `hash_2([packed_record, engagement_nonce])` against the supplied commitment. The two public inputs are the engagement nonce and commitment, in that order. The verifier checks these values using the verification key derived from the agreed circuit.

The statement covers the record's format and its commitment. A prover can generate a qualifying synthetic ID independently, so any claim about access to a named source requires source authentication. The unblinded public digest permits checks of candidate IDs. Use synthetic records for this circuit.

Run the circuit tests with Nargo 1.0.0. The Poseidon dependency is tag `v0.4.0` at commit `e105cdd5c79c222860d53c5dfdb8fa8012b291c0`.

```sh
(cd circuits/pii_regex && nargo test --deny-warnings)
```

From the repository root, generate and verify the synthetic reference proof with Nargo 1.0.0 and Barretenberg 6.1.0. The replay stages a fresh circuit copy and uses Barretenberg's zero-knowledge `noir-recursive` target. [Noir release](https://github.com/noir-lang/noir/releases/tag/v1.0.0) · [Barretenberg release](https://github.com/AztecProtocol/aztec-packages/releases/tag/v6.1.0)

```sh
(
set -eu
demo="$(mktemp -d)"
cp -R circuits/pii_regex/Nargo.toml circuits/pii_regex/src "$demo/"
cd "$demo"
cat > Prover.toml <<'TOML'
record = [90, 88, 49, 50, 51, 52, 53, 54, 67]
engagement_nonce = "42"
commitment = "6958545427950619279852775692036485005206647729282102648794696450241985325239"
TOML
nargo execute --deny-warnings
mkdir -p target/crs target/key target/proof
curl -fsSL --range 0-4194303 --max-filesize 4194304 \
  https://crs.aztec-labs.com/g1_compressed.dat -o target/crs/bn254_g1_compressed.dat
curl -fsSL --max-filesize 128 \
  https://crs.aztec-labs.com/g2.dat -o target/crs/bn254_g2.dat
sha256sum -c <<'SHA256'
fad8203ae1fd103658d4bb33b2b4cf126a28352b5de4684737cff23cc15fb94b  target/crs/bn254_g1_compressed.dat
01797bfc4de5a96f0e516a9ea4537d18786dc30cb991aca4274c95822b69c32f  target/crs/bn254_g2.dat
SHA256
bb write_vk -b target/pii_regex.json -o target/key -t noir-recursive -c target/crs
bb prove -b target/pii_regex.json -w target/pii_regex.gz -k target/key/vk \
  -o target/proof -t noir-recursive -c target/crs
python3 - <<'PY'
from pathlib import Path

nonce = 42
commitment = 6958545427950619279852775692036485005206647729282102648794696450241985325239
expected = nonce.to_bytes(32, "big") + commitment.to_bytes(32, "big")
Path("target/expected_inputs").write_bytes(expected)
PY
bb verify -k target/key/vk -p target/proof/proof -i target/expected_inputs \
  -t noir-recursive -c target/crs
printf 'Noir demo files are in %s\n' "$demo"
)
```

## Licence

NullTrace project source is licensed under MIT. Copyright © 2026 `sarobinson2011`. [Licence](LICENSE) · [Third-party notices](THIRD_PARTY_NOTICES.md)
