# Moral Money Ecosystem (MMECO)

[![Testar e compilar o MMECO](https://github.com/groovaloo/MMECO/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/groovaloo/MMECO/actions/workflows/rust.yml)

A research prototype: a blockchain built with **Substrate (Polkadot SDK)** where influence in a community comes from real contributions (work, knowledge, capital, infrastructure, services), not from permanent titles.

**Status:** prototype. The node compiles and produces finalised blocks on a local development chain. It has not run as a public network.

## What is in the chain

`blockchain-core/` is a Rust workspace with a node (Aura block production, Grandpa finality), a runtime and three custom pallets:

| Pallet | What it does |
|---|---|
| `reputation` | Reputation points per domain (agriculture, construction, energy, governance, health, logistics), added by other pallets |
| `projects` | Create a project and join it; funding a project and evaluating it when finished are administrator actions. The evaluation pays the contributor in BuildCoin, in proportion to quality and area, and adds reputation in that domain |
| `governance` | Proposals per domain, one vote per account, votes open for 7 days; a proposal can only be closed after its deadline |

Administrator actions use the root origin (`pallet-sudo`) for now. The design hands them to a council of the five people with the highest reputation in the domain (see `docs/reputation-system.md`); that council is not implemented yet.

## Tests

18 tests across the three pallets and the runtime, run on every push by GitHub Actions together with a full build of the node. Some of them were first written to expose known flaws (anyone could evaluate their own project and create tokens; a small reward was announced and not paid; anyone could close a vote at any time) and now check the fixes.

## Build and run

Ubuntu 24.04 (a newer C++ compiler rejects this version of RocksDB):

```bash
sudo apt-get install -y build-essential pkg-config clang libclang-dev libssl-dev protobuf-compiler cmake
cd blockchain-core
cargo test --locked -p pallet-reputation -p pallet-projects -p pallet-governance -p mmeco-runtime
cargo build --release --locked -p mmeco-node
./target/release/mmeco-node --dev
```

The Rust version is pinned in `rust-toolchain.toml`. A first build takes about 15 minutes and 13 GB of disk.

## Repository structure

- `blockchain-core/` — the node, runtime and pallets (the part that is built and tested).
- `docs/` — the concept: constitution, community model, reputation system, architecture; `docs/arquivo/` keeps old reports.
- `frontend/` — a placeholder page.
- `BUILD_LOG.md` — technical log of the builds.

Most of the documentation is in Portuguese.
