# NullTrace v0.2.0

This source release contains the Rust workspace and the Noir synthetic ID-pattern circuit. It is prepared from the accepted 17-file v0.2.0 source archive with SHA-256 `4e803635700b86f16d50736c4b427f27e2f5aa50d6fa5ffdb4c0827015b8ac20`.

## Scope

- The Rust verifier creates a trusted file commitment and checks Schnorr proofs of knowledge of the committed witness scalar.
- The Rust prover streams a file or standard input through a 4 KiB read buffer.
- The Noir circuit proves that a private synthetic ID satisfies the ASCII pattern and opens the Poseidon commitment for the public engagement nonce.

## Replay

The README includes the CLI quickstart, the workspace and WASI checks, the release timing and size gates, and the Noir proof replay. `SHA256SUMS` covers the source and documentation members. The project sources use the MIT licence with credit to `sarobinson2011`. The dependency inventory records upstream licences.
