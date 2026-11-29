//! Deposit a few notes, then prove a withdrawal for one of them.
//!
//!   cargo run --release -- --execute   # run the program, no proof (seconds)
//!   cargo run --release -- --prove     # real proof + verify (~30 s on a laptop CPU)
//!   cargo run --release -- --prove --mode groth16   # small proof for Ethereum

use alloy_sol_types::SolType;
use clap::Parser;
use mixer_lib::{commitment, nullifier_hash, Hash, MerkleTree, PublicValues};
use sp1_sdk::{
    blocking::{ProveRequest, Prover, ProverClient},
    include_elf, Elf, ProvingKey, SP1Stdin,
};

const MIXER_ELF: Elf = include_elf!("mixer-program");

#[derive(Parser)]
struct Args {
    #[arg(long)]
    execute: bool,
    #[arg(long)]
    prove: bool,
    /// Use a wrong secret, to see the withdrawal get rejected.
    #[arg(long)]
    cheat: bool,
    /// Proof type: core, compressed, or groth16 (the one Ethereum verifies).
    #[arg(long, default_value = "core")]
    mode: String,
}

/// What the mixer contract would do with the public values.
fn contract_accepts(public: &PublicValues, known_root: Hash, spent: &[Hash]) -> Result<(), &'static str> {
    if public.root.0 != known_root {
        return Err("unknown Merkle root (not a real deposit)");
    }
    if spent.contains(&public.nullifierHash.0) {
        return Err("note already spent");
    }
    Ok(())
}

fn main() {
    sp1_sdk::utils::setup_logger();
    let args = Args::parse();
    if args.execute == args.prove {
        eprintln!("Use either --execute or --prove");
        std::process::exit(1);
    }

    // 1. Deposits: each user picks a random (nullifier, secret) and publishes only the commitment.
    //    Fixed bytes here so the demo is repeatable.
    let notes: Vec<(Hash, Hash)> = (1..=4u8).map(|i| ([i; 32], [i + 100; 32])).collect();
    let leaves: Vec<Hash> = notes.iter().map(|(n, s)| commitment(n, s)).collect();
    let tree = MerkleTree::new(&leaves);
    println!("deposits: {}, root: 0x{}", leaves.len(), hex::encode(tree.root()));

    // 2. Withdraw note #2 to a fresh address.
    let index = 2;
    let (nullifier, mut secret) = notes[index];
    if args.cheat {
        secret = [0xAA; 32]; // a secret nobody deposited
    }
    let (path, bits) = tree.proof(index);
    let recipient = [0x42u8; 20];

    let mut stdin = SP1Stdin::new();
    stdin.write(&nullifier);
    stdin.write(&secret);
    stdin.write(&path);
    stdin.write(&bits);
    stdin.write(&recipient);

    let client = ProverClient::from_env();

    let public_bytes = if args.execute {
        let (output, report) = client.execute(MIXER_ELF, stdin).run().unwrap();
        println!("executed, cycles: {}", report.total_instruction_count());
        output.as_slice().to_vec()
    } else {
        let pk = client.setup(MIXER_ELF).expect("setup failed");
        let request = client.prove(&pk, stdin);
        let start = std::time::Instant::now();
        let proof = match args.mode.as_str() {
            "core" => request.run(),
            "compressed" => request.compressed().run(),
            "groth16" => request.groth16().run(),
            m => panic!("unknown mode {m}"),
        }
        .expect("proving failed");
        let prove_time = start.elapsed();

        let start = std::time::Instant::now();
        client.verify(&proof, pk.verifying_key(), None).expect("verification failed");
        println!("{} proof generated in {:.1?}, verified in {:.1?}", args.mode, prove_time, start.elapsed());

        proof.save("proof.bin").expect("save failed");
        let file_size = std::fs::metadata("proof.bin").unwrap().len();
        println!("proof file: {} bytes", file_size);
        if args.mode == "groth16" {
            println!("on-chain proof bytes: {}", proof.bytes().len());
        }
        proof.public_values.as_slice().to_vec()
    };

    // 3. The contract checks the public values.
    let public = PublicValues::abi_decode(&public_bytes).unwrap();
    println!("public root:          0x{}", hex::encode(public.root));
    println!("public nullifierHash: 0x{}", hex::encode(public.nullifierHash));
    println!("public recipient:     {}", public.recipient);
    assert_eq!(public.nullifierHash.0, nullifier_hash(&nullifier));

    match contract_accepts(&public, tree.root(), &[]) {
        Ok(()) => println!("✅ contract accepts the withdrawal"),
        Err(e) => println!("❌ contract rejects: {e}"),
    }
}
