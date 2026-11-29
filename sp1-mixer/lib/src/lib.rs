//! Shared code for the guest program (proved) and the script (host).
//! Same idea as the circom workshop, but with SHA-256 instead of Pedersen/MiMC.

use alloy_sol_types::sol;
use sha2::{Digest, Sha256};

/// Depth of the Merkle tree, same as Tornado Cash (2^20 deposits).
pub const LEVELS: usize = 20;

pub type Hash = [u8; 32];

sol! {
    /// What the proof makes public. A Solidity contract can decode this.
    struct PublicValues {
        bytes32 root;          // contract checks: is this a known root?
        bytes32 nullifierHash; // contract checks: not spent yet, then marks it spent
        address recipient;     // bound into the proof, so nobody can steal it in the mempool
    }
}

fn sha256(parts: &[&[u8]]) -> Hash {
    let mut h = Sha256::new();
    for p in parts {
        h.update(p);
    }
    h.finalize().into()
}

/// commitment = H(nullifier || secret)   (CommitmentHasher in circom)
pub fn commitment(nullifier: &Hash, secret: &Hash) -> Hash {
    sha256(&[nullifier, secret])
}

/// nullifierHash = H(nullifier)
pub fn nullifier_hash(nullifier: &Hash) -> Hash {
    sha256(&[nullifier])
}

/// H(left || right)   (HashLeftRight in circom)
pub fn hash_pair(left: &Hash, right: &Hash) -> Hash {
    sha256(&[left, right])
}

/// Walk from the leaf to the root.   (MerkleTreeChecker in circom)
/// index_bits[i] = false: we are the left child, true: we are the right child.
pub fn compute_root(leaf: Hash, path: &[Hash], index_bits: &[bool]) -> Hash {
    assert_eq!(path.len(), index_bits.len(), "path and index length differ");
    let mut node = leaf;
    for (sibling, is_right) in path.iter().zip(index_bits) {
        node = if *is_right {
            hash_pair(sibling, &node)
        } else {
            hash_pair(&node, sibling)
        };
    }
    node
}

/// Host-side helper: a simple full Merkle tree, padded with zero leaves.
/// (The contract keeps this tree on-chain in a real mixer.)
pub struct MerkleTree {
    /// layers[0] = leaves, layers[LEVELS] = [root]
    layers: Vec<Vec<Hash>>,
}

impl MerkleTree {
    pub fn new(leaves: &[Hash]) -> Self {
        // zeros[i] = root of an empty subtree of height i
        let mut zeros = vec![[0u8; 32]];
        for i in 0..LEVELS {
            zeros.push(hash_pair(&zeros[i], &zeros[i]));
        }
        let mut layers = vec![leaves.to_vec()];
        for level in 0..LEVELS {
            let cur = &layers[level];
            let next: Vec<Hash> = cur
                .chunks(2)
                .map(|pair| hash_pair(&pair[0], pair.get(1).unwrap_or(&zeros[level])))
                .collect();
            let next = if next.is_empty() { vec![zeros[level + 1]] } else { next };
            layers.push(next);
        }
        Self { layers }
    }

    pub fn root(&self) -> Hash {
        self.layers[LEVELS][0]
    }

    /// Sibling hashes and left/right bits for leaf `index`.
    pub fn proof(&self, mut index: usize) -> (Vec<Hash>, Vec<bool>) {
        let mut zero = [0u8; 32];
        let mut path = Vec::new();
        let mut bits = Vec::new();
        for level in 0..LEVELS {
            let layer = &self.layers[level];
            let sibling = layer.get(index ^ 1).copied().unwrap_or(zero);
            path.push(sibling);
            bits.push(index & 1 == 1);
            index /= 2;
            zero = hash_pair(&zero, &zero);
        }
        (path, bits)
    }
}
