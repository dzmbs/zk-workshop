# Powers of Tau file

`powers-of-tau-15.ptau` is the Hermez/Polygon `powersOfTau28_hez_final_15.ptau`
(phase-1 trusted setup, up to 2^15 = 32,768 constraints). hardhat-zkit uses it to
create the circuit proving keys (`npx hardhat zkit setup` / `zkit verifiers`).

It is committed because hardhat-zkit's built-in download location
(`storage.googleapis.com/zkevm/ptau/...`) no longer serves the files (HTTP 403).

- Source: https://circom.info/powersOfTau28_hez_final_15.ptau (link from the snarkjs README)
- blake2b-512 (matches the hash published in the snarkjs README):
  `982372c867d229c236091f767e703253249a9b432c1710b4f326306bfa2428a17b06240359606cfe4d580b10a5a1f63fbed499527069c18ae17060472969ae6e`

The file name must end in `-<power>.ptau` for hardhat-zkit to pick it up.
