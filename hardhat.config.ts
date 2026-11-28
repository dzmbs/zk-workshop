import { HardhatUserConfig } from "hardhat/config";
import "@nomicfoundation/hardhat-toolbox";
import "@solarity/hardhat-zkit";
import "@solarity/chai-zkit";

const config: HardhatUserConfig = {
  solidity: "0.8.28",
  zkit: {
    // Pin the compiler so every machine uses the same one. zkit uses a native
    // `circom` if it is exactly this version, otherwise downloads it.
    compilerVersion: "2.2.2",
    compilationSettings: {
      skipFiles: ["lib"],
      // O2 removes redundant linear constraints: Withdraw drops from ~36k to
      // ~28k constraints, so it fits the bundled 2^15 ptau file.
      optimization: "O2",
    },
    setupSettings: {
      // The ptau file is bundled in the repo (see ptau/README.md), because the
      // default download location (Hermez bucket on Google Cloud) is gone.
      ptauDir: "ptau",
    },
  },
};

export default config;
