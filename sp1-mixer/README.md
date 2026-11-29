# Tornado-style mixer in SP1

The same withdraw proof as `circuits/lib/withdraw.circom`, written as plain Rust and proved with the [SP1 zkVM](https://docs.succinct.xyz/) (v6.10.0).

**The statement:** "I know a `(nullifier, secret)` whose commitment is a leaf in the tree with this root", without saying which leaf.

## Run it

Install once:

```bash
curl -L https://sp1up.succinct.xyz | bash && sp1up
brew install protobuf
```

Then:

```bash
cd script
cargo run --release -- --execute           # run without a proof (~1 s, 60k cycles)
cargo run --release -- --execute --cheat   # wrong secret → contract rejects
cargo run --release -- --prove             # real proof + verify (~30 s, ~11 GB RAM on an M-series Mac)
```

## Files

| File | What it is | circom equivalent |
| --- | --- | --- |
| `lib/src/lib.rs` | Hashes, Merkle path, public values struct | `commitment_hasher`, `hash_left_right`, `merkletree_checker` |
| `program/src/main.rs` | The guest: what gets proved | `withdraw.circom` |
| `script/src/bin/main.rs` | Builds the tree, runs or proves, checks like the contract would | `scripts/withdraw.ts` + tests |

## circom vs SP1

| | circom | SP1 |
| --- | --- | --- |
| You write | Constraints (`<==`, `===`) | Normal Rust |
| Underconstrained bugs | Your job to prevent | The zkVM constrains every instruction (if the zkVM itself has no bugs; SP1 had a soundness CVE in 2026) |
| Hash | Pedersen / MiMC (cheap in circuits) | SHA-256 via a precompile |
| `if`, loops, `Vec` | Fixed at compile time | Just works |
| On-chain | Groth16 verifier from snarkjs | Wrap as Groth16 (`.groth16()`), verify with `sp1-contracts` |

## Measured (M-series Mac, 18 cores, 128 GB, CPU only, 2026-11-28)

Same withdraw statement, depth-20 tree, 3 public values.

| | circom Groth16 | SP1 core | SP1 compressed | SP1 Groth16 |
| --- | --- | --- | --- | --- |
| Prove time | **0.77 s** | 15.8 s | 40.6 s | **224 s** |
| Verify time (off-chain) | 8.5 ms | 88 ms | 38 ms | 219 ms |
| Proof size | **256 B** on-chain (725 B JSON) | 2.8 MB | 1.3 MB | **356 B** on-chain (1.8 KB file) |
| Peak RAM | 1.8 GB | 10.8 GB | 18.7 GB | 34.5 GB |
| Circuit size | 28,272 constraints | 59,853 cycles | | |
| One-time download | none | none | none | 7.9 GB circuit files |

Run them yourself: `cargo run --release -- --prove --mode core|compressed|groth16`.

## What's still on the developer

The zkVM removes constraint bugs, not logic bugs:

- **Commit the right public values.** The proof only binds what `commit_slice` outputs. Leave out `recipient` and anyone can front-run the withdrawal.
- **The contract must check them.** It checks that the root is known, that the nullifier is unspent, and that the program vkey is the expected one.
- **Pin the program.** A different program has a different vkey, so the contract must store and check the right one.

## Not done here

- **A Solidity contract.** Use `ISP1Verifier` from [sp1-contracts](https://github.com/succinctlabs/sp1-contracts) to verify the Groth16 proof on-chain.
