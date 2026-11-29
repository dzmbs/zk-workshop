//! The withdraw proof, written as normal Rust.
//! Same statement as circuits/lib/withdraw.circom:
//!   "I know (nullifier, secret) whose commitment is a leaf in the tree with this root."
//! Private: nullifier, secret, Merkle path.   Public: root, nullifierHash, recipient.
#![no_main]
sp1_zkvm::entrypoint!(main);

use alloy_sol_types::{private::Address, SolType};
use mixer_lib::{commitment, compute_root, nullifier_hash, Hash, PublicValues};

pub fn main() {
    // Private inputs: only the prover sees these.
    let nullifier: Hash = sp1_zkvm::io::read();
    let secret: Hash = sp1_zkvm::io::read();
    let path: Vec<Hash> = sp1_zkvm::io::read();
    let index_bits: Vec<bool> = sp1_zkvm::io::read();
    let recipient: [u8; 20] = sp1_zkvm::io::read();

    // No constraints to write: the zkVM proves every instruction ran correctly.
    let leaf = commitment(&nullifier, &secret);
    let root = compute_root(leaf, &path, &index_bits);

    // Public outputs: everything committed here is in the proof's public values.
    let public = PublicValues {
        root: root.into(),
        nullifierHash: nullifier_hash(&nullifier).into(),
        recipient: Address::from(recipient),
    };
    sp1_zkvm::io::commit_slice(&PublicValues::abi_encode(&public));
}
