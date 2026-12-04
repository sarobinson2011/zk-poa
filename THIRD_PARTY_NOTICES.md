# Third-party dependencies

The archive carries the NullTrace project sources. Cargo retrieves the following separately licensed packages, including test and platform dependencies, using `Cargo.lock`.

The Noir circuit retrieves Poseidon v0.4.0 at commit `e105cdd5c79c222860d53c5dfdb8fa8012b291c0`. Its upstream licence is Apache-2.0. [Poseidon licence](https://github.com/noir-lang/poseidon/blob/v0.4.0/LICENSE)

The proof replay uses the separately downloaded Nargo and Barretenberg releases and Barretenberg's public proving parameters. The README pins the tested tool versions and parameter digests.

The licence expressions below come from the resolved Cargo package metadata. The corresponding upstream packages carry their licence texts and notices.

| Package | Version | Declared licence |
| --- | --- | --- |
| [anstream](https://crates.io/crates/anstream/1.0.0) | 1.0.0 | `MIT OR Apache-2.0` |
| [anstyle](https://crates.io/crates/anstyle/1.0.14) | 1.0.14 | `MIT OR Apache-2.0` |
| [anstyle-parse](https://crates.io/crates/anstyle-parse/1.0.0) | 1.0.0 | `MIT OR Apache-2.0` |
| [anstyle-query](https://crates.io/crates/anstyle-query/1.1.5) | 1.1.5 | `MIT OR Apache-2.0` |
| [anstyle-wincon](https://crates.io/crates/anstyle-wincon/3.0.11) | 3.0.11 | `MIT OR Apache-2.0` |
| [arrayvec](https://crates.io/crates/arrayvec/0.7.9) | 0.7.9 | `MIT OR Apache-2.0` |
| [assert_cmd](https://crates.io/crates/assert_cmd/2.2.2) | 2.2.2 | `MIT OR Apache-2.0` |
| [autocfg](https://crates.io/crates/autocfg/1.5.1) | 1.5.1 | `Apache-2.0 OR MIT` |
| [base64](https://crates.io/crates/base64/0.22.1) | 0.22.1 | `MIT OR Apache-2.0` |
| [bitflags](https://crates.io/crates/bitflags/2.13.2) | 2.13.2 | `MIT OR Apache-2.0` |
| [blake3](https://crates.io/crates/blake3/1.8.9) | 1.8.9 | `CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception` |
| [block-buffer](https://crates.io/crates/block-buffer/0.12.1) | 0.12.1 | `MIT OR Apache-2.0` |
| [bstr](https://crates.io/crates/bstr/1.14.0) | 1.14.0 | `MIT OR Apache-2.0` |
| [byteorder](https://crates.io/crates/byteorder/1.5.1) | 1.5.1 | `Unlicense OR MIT` |
| [cc](https://crates.io/crates/cc/1.12.0) | 1.12.0 | `MIT OR Apache-2.0` |
| [cfg-if](https://crates.io/crates/cfg-if/1.0.5) | 1.0.5 | `MIT OR Apache-2.0` |
| [chrono](https://crates.io/crates/chrono/0.4.45) | 0.4.45 | `MIT OR Apache-2.0` |
| [clap](https://crates.io/crates/clap/4.6.10) | 4.6.10 | `MIT OR Apache-2.0` |
| [clap_builder](https://crates.io/crates/clap_builder/4.6.10) | 4.6.10 | `MIT OR Apache-2.0` |
| [clap_derive](https://crates.io/crates/clap_derive/4.6.9) | 4.6.9 | `MIT OR Apache-2.0` |
| [clap_lex](https://crates.io/crates/clap_lex/1.1.2) | 1.1.2 | `MIT OR Apache-2.0` |
| [colorchoice](https://crates.io/crates/colorchoice/1.0.5) | 1.0.5 | `MIT OR Apache-2.0` |
| [constant_time_eq](https://crates.io/crates/constant_time_eq/0.6.2) | 0.6.2 | `CC0-1.0 OR MIT-0 OR Apache-2.0` |
| [cpufeatures](https://crates.io/crates/cpufeatures/0.2.17) | 0.2.17 | `MIT OR Apache-2.0` |
| [cpufeatures](https://crates.io/crates/cpufeatures/0.3.1) | 0.3.1 | `MIT OR Apache-2.0` |
| [crypto-common](https://crates.io/crates/crypto-common/0.2.2) | 0.2.2 | `MIT OR Apache-2.0` |
| [curve25519-dalek](https://crates.io/crates/curve25519-dalek/5.1.0) | 5.1.0 | `BSD-3-Clause` |
| [curve25519-dalek-derive](https://crates.io/crates/curve25519-dalek-derive/0.1.1) | 0.1.1 | `MIT/Apache-2.0` |
| [difflib](https://crates.io/crates/difflib/0.4.0) | 0.4.0 | `MIT` |
| [digest](https://crates.io/crates/digest/0.11.3) | 0.11.3 | `MIT OR Apache-2.0` |
| [errno](https://crates.io/crates/errno/0.3.15) | 0.3.15 | `MIT OR Apache-2.0` |
| [fastrand](https://crates.io/crates/fastrand/2.5.0) | 2.5.0 | `Apache-2.0 OR MIT` |
| [fiat-crypto](https://crates.io/crates/fiat-crypto/0.3.0) | 0.3.0 | `MIT OR Apache-2.0 OR BSD-1-Clause` |
| [find-msvc-tools](https://crates.io/crates/find-msvc-tools/0.1.16) | 0.1.16 | `MIT OR Apache-2.0` |
| [getrandom](https://crates.io/crates/getrandom/0.2.17) | 0.2.17 | `MIT OR Apache-2.0` |
| [getrandom](https://crates.io/crates/getrandom/0.4.3) | 0.4.3 | `MIT OR Apache-2.0` |
| [heck](https://crates.io/crates/heck/0.5.0) | 0.5.0 | `MIT OR Apache-2.0` |
| [hex](https://crates.io/crates/hex/0.4.3) | 0.4.3 | `MIT OR Apache-2.0` |
| [hybrid-array](https://crates.io/crates/hybrid-array/0.4.15) | 0.4.15 | `MIT OR Apache-2.0` |
| [is_terminal_polyfill](https://crates.io/crates/is_terminal_polyfill/1.70.2) | 1.70.2 | `MIT OR Apache-2.0` |
| [itoa](https://crates.io/crates/itoa/1.0.19) | 1.0.19 | `MIT OR Apache-2.0` |
| [keccak](https://crates.io/crates/keccak/0.1.6) | 0.1.6 | `Apache-2.0 OR MIT` |
| [libc](https://crates.io/crates/libc/0.2.191) | 0.2.191 | `MIT OR Apache-2.0` |
| [linux-raw-sys](https://crates.io/crates/linux-raw-sys/0.12.1) | 0.12.1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| [memchr](https://crates.io/crates/memchr/2.8.3) | 2.8.3 | `Unlicense OR MIT` |
| [merlin](https://crates.io/crates/merlin/3.0.0) | 3.0.0 | `MIT` |
| [num-traits](https://crates.io/crates/num-traits/0.2.19) | 0.2.19 | `MIT OR Apache-2.0` |
| [once_cell](https://crates.io/crates/once_cell/1.21.4) | 1.21.4 | `MIT OR Apache-2.0` |
| [once_cell_polyfill](https://crates.io/crates/once_cell_polyfill/1.70.2) | 1.70.2 | `MIT OR Apache-2.0` |
| [predicates](https://crates.io/crates/predicates/3.1.4) | 3.1.4 | `MIT OR Apache-2.0` |
| [predicates-core](https://crates.io/crates/predicates-core/1.0.10) | 1.0.10 | `MIT OR Apache-2.0` |
| [predicates-tree](https://crates.io/crates/predicates-tree/1.0.13) | 1.0.13 | `MIT OR Apache-2.0` |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.107) | 1.0.107 | `MIT OR Apache-2.0` |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | `MIT OR Apache-2.0` |
| [r-efi](https://crates.io/crates/r-efi/6.0.0) | 6.0.0 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` |
| [rand_core](https://crates.io/crates/rand_core/0.6.4) | 0.6.4 | `MIT OR Apache-2.0` |
| [rand_core](https://crates.io/crates/rand_core/0.10.1) | 0.10.1 | `MIT OR Apache-2.0` |
| [regex-automata](https://crates.io/crates/regex-automata/0.4.19) | 0.4.19 | `MIT OR Apache-2.0` |
| [rustc_version](https://crates.io/crates/rustc_version/0.4.1) | 0.4.1 | `MIT OR Apache-2.0` |
| [rustix](https://crates.io/crates/rustix/1.1.6) | 1.1.6 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| [rustversion](https://crates.io/crates/rustversion/1.0.23) | 1.0.23 | `MIT OR Apache-2.0` |
| [semver](https://crates.io/crates/semver/1.0.28) | 1.0.28 | `MIT OR Apache-2.0` |
| [serde](https://crates.io/crates/serde/1.0.229) | 1.0.229 | `MIT OR Apache-2.0` |
| [serde_core](https://crates.io/crates/serde_core/1.0.229) | 1.0.229 | `MIT OR Apache-2.0` |
| [serde_derive](https://crates.io/crates/serde_derive/1.0.229) | 1.0.229 | `MIT OR Apache-2.0` |
| [serde_json](https://crates.io/crates/serde_json/1.0.154) | 1.0.154 | `MIT OR Apache-2.0` |
| [shlex](https://crates.io/crates/shlex/2.0.1) | 2.0.1 | `MIT OR Apache-2.0` |
| [stats_alloc](https://crates.io/crates/stats_alloc/0.1.10) | 0.1.10 | `MIT` |
| [strsim](https://crates.io/crates/strsim/0.11.1) | 0.11.1 | `MIT` |
| [subtle](https://crates.io/crates/subtle/2.6.1) | 2.6.1 | `BSD-3-Clause` |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | `MIT OR Apache-2.0` |
| [syn](https://crates.io/crates/syn/3.0.10) | 3.0.10 | `MIT OR Apache-2.0` |
| [tempfile](https://crates.io/crates/tempfile/3.27.0) | 3.27.0 | `MIT OR Apache-2.0` |
| [termtree](https://crates.io/crates/termtree/0.5.1) | 0.5.1 | `MIT` |
| [thiserror](https://crates.io/crates/thiserror/2.0.21) | 2.0.21 | `MIT OR Apache-2.0` |
| [thiserror-impl](https://crates.io/crates/thiserror-impl/2.0.21) | 2.0.21 | `MIT OR Apache-2.0` |
| [typenum](https://crates.io/crates/typenum/1.20.1) | 1.20.1 | `MIT OR Apache-2.0` |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.27) | 1.0.27 | `(MIT OR Apache-2.0) AND Unicode-3.0` |
| [utf8parse](https://crates.io/crates/utf8parse/0.2.2) | 0.2.2 | `Apache-2.0 OR MIT` |
| [wait-timeout](https://crates.io/crates/wait-timeout/0.2.1) | 0.2.1 | `MIT/Apache-2.0` |
| [wasi](https://crates.io/crates/wasi/0.11.1+wasi-snapshot-preview1) | 0.11.1+wasi-snapshot-preview1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| [windows-link](https://crates.io/crates/windows-link/0.2.1) | 0.2.1 | `MIT OR Apache-2.0` |
| [windows-sys](https://crates.io/crates/windows-sys/0.61.2) | 0.61.2 | `MIT OR Apache-2.0` |
| [zeroize](https://crates.io/crates/zeroize/1.9.2) | 1.9.2 | `Apache-2.0 OR MIT` |
| [zeroize_derive](https://crates.io/crates/zeroize_derive/1.5.0) | 1.5.0 | `Apache-2.0 OR MIT` |
| [zmij](https://crates.io/crates/zmij/1.0.23) | 1.0.23 | `MIT` |
