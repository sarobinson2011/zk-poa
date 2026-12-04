# NullTrace v0.2.1

This maintenance release updates curve25519-dalek from 4.1.3 to 5.1.0 to address an arithmetic error in the AVX-512 backend. For 4.1.3 the affected configuration requires a nightly compiler and an x86-64 CPU with AVX-512 IFMA and VL. The v0.2.0 instructions specify stable Rust 1.95.0, which avoids that backend. The workspace now pins that toolchain. [RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0620.html)

The Rust CLIs report version 0.2.1. Commitments and proofs use the 0.2.0 wire format and interoperate with the v0.2.0 release. The public source package includes the Rust workspace and synthetic ID circuit.

# NullTrace v0.2.0

This source release contains the Rust workspace and the Noir synthetic ID-pattern circuit. It is prepared from the accepted 17-file v0.2.0 source archive with SHA-256 `4e803635700b86f16d50736c4b427f27e2f5aa50d6fa5ffdb4c0827015b8ac20`.

## Scope

- The Rust verifier creates a trusted file commitment and checks Schnorr proofs of knowledge of the committed witness scalar.
- The Rust prover streams a file or standard input through a 4 KiB read buffer.
- The Noir circuit proves that a private synthetic ID satisfies the ASCII pattern and opens the Poseidon commitment for the public engagement nonce.

## Replay

The README includes the CLI quickstart, the workspace and WASI checks, the release timing and size gates, and the Noir proof replay. `SHA256SUMS` covers the source and documentation members. The project sources use the MIT licence with credit to `sarobinson2011`. The dependency inventory records upstream licences.
