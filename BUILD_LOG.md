# MMECO Build Log

Histórico de erros de compilação (`cargo build` em `blockchain-core/`) e respetivas soluções, para não repetirmos diagnóstico já feito.

## 2026-07-22 — VPS DigitalOcean (Ubuntu 24.04, Rust stable via rustup)

### 1. `core2 v0.4.0` yanked do crates.io
**Erro:** `failed to select a version for the requirement core2 = "^0.4"` — toda a crate foi retirada (yanked) do registo.
**Causa:** dependência transitiva de `cid v0.9.0` ← `sc-network`. Sem `Cargo.lock` commitado, a resolução é sempre feita de novo e falha ao encontrar uma versão não-yanked.
**Solução:** descarregado o `.crate` diretamente do CDN estático (`static.crates.io`, ainda serve versões yanked) e adicionado patch em `blockchain-core/Cargo.toml`:
```toml
[patch.crates-io]
core2 = { path = "/root/vendor/core2-0.4.0" }
```
**Nota:** o path aponta para a VPS local — se mudar de máquina, é preciso vendorizar a crate outra vez ou substituir por um fork git.

### 2. `rust-src` component em falta
**Erro:** `Cannot compile the WASM runtime: no standard library sources found`
**Solução:** `rustup component add rust-src --toolchain stable-x86_64-unknown-linux-gnu`

### 3. `UncheckedExtrinsic` não satisfaz `Checkable<ChainContext<Runtime>>` (bug de longa data, já referido em GEMINI_RESUMO_MMECO.md)
**Erro:** `Executive::execute_block` / `apply_extrinsic` / etc. falhavam por trait bounds não satisfeitos.
**Causa raiz:** `runtime/src/lib.rs` definia `UncheckedExtrinsic<AccountId, RuntimeCall, Signature, TxExtension>` usando `AccountId` diretamente como tipo de endereço, mas o `Lookup` configurado é `AccountIdLookup<AccountId, ()>`, cuja `Source` é `MultiAddress<AccountId, ()>`, não `AccountId`. O `Checkable` nunca batia certo.
**Solução:** adicionado tipo `Address`:
```rust
pub type Address = polkadot_sdk::sp_runtime::MultiAddress<AccountId, ()>;
pub type UncheckedExtrinsic = generic::UncheckedExtrinsic<Address, RuntimeCall, Signature, TxExtension>;
```

### 4. Linker WASM: `undefined symbol: ext_crypto_*`, `ext_storage_*`, etc.
**Erro:** `rust-lld: error: ... undefined symbol` ao linkar o runtime WASM.
**Causa:** versão do Rust instalada (1.97.1) mais recente do que a que o branch `stable2412` do polkadot-sdk foi testado — o comportamento por omissão do `rust-lld` mudou entre versões quanto a símbolos importados do host (normal em runtimes Substrate, resolvidos em tempo de execução pelo nó).
**Solução (contorno):** `WASM_BUILD_RUSTFLAGS="-C link-arg=--allow-undefined" cargo build`
**Nota:** se possível, considerar fixar uma versão de Rust mais próxima da testada pelo polkadot-sdk stable2412 (ex: 1.81/1.82) via `rust-toolchain.toml`, para não depender deste contorno em builds futuros.

---
_Este ficheiro deve ser atualizado a cada novo erro/solução encontrados, para nunca perdermos o progresso entre sessões ou máquinas._

### 5. `Couldn't find the runtime_version section`
**Erro:** o build script do wasm-builder não encontrava a secção de versão no binário WASM.
**Causa:** faltava o atributo `#[polkadot_sdk::sp_version::runtime_version]` por cima da constante `pub const VERSION` em `runtime/src/lib.rs`.
**Solução:** adicionada a macro em falta.

### 6. `node/src/main.rs`, `chain_spec.rs`, `service.rs` nunca ligados / desatualizados
**Erro:** `cannot find module or crate polkadot_sdk` (main.rs usava prefixo errado), depois vários erros de API antiga em `service.rs` (15 erros: `FullNetworkConfiguration::new` com assinatura errada, `BuildNetworkParams` com campos em falta, `prometheus_config` como método em vez de campo, `CodeExecutor`/`RuntimeVersionOf` não satisfeitos para o executor, etc.) e `chain_spec.rs` a usar a API antiga `ChainSpec::from_genesis` com `pallet_sudo` (pallet que nem existe no runtime).
**Causa raiz:** `main.rs` nunca declarava `mod service;` nem `mod chain_spec;` — os ficheiros existiam mas nunca tinham sido compilados/testados. O `service.rs` e `chain_spec.rs` foram escritos para uma versão mais antiga da API do `sc-service`/`sc-network`/`sc-chain-spec`.
**Solução:**
- `chain_spec.rs` reescrito para usar `ChainSpec::builder(wasm_binary, None).with_genesis_config_patch(json!({...})).build()` (API atual, sem `pallet_sudo`).
- `service.rs` reescrito de raiz com base no template oficial `templates/solochain/node/src/service.rs` do próprio `polkadot-sdk` (branch `stable2412`), com consenso real Aura+Grandpa (o runtime já tinha as pallets configuradas, mas o nó usava um placeholder `sc_consensus_manual_seal`).
- `main.rs` religado com `mod service; mod chain_spec;`, `load_spec` real, e chamada a `service::new_full::<N>(config)` com o parâmetro genérico `NetworkBackend` (Libp2p/Litep2p) exigido pela API atual.
- Dependências adicionadas: `sc-consensus-manual-seal` (depois removida, não usada), `sc-client-api`, `sc-basic-authorship`, `serde_json`, `jsonrpsee` (alinhado para v0.24, a mesma usada internamente pelo polkadot-sdk — v0.20 causava duplicação de crates e erro de tipos incompatíveis).

## Resultado

`cargo build` completo (workspace inteiro, perfil `dev`) termina com **exit code 0**. Binário `mmeco-node` gerado em `target/debug/mmeco-node`. Apenas 2 avisos cosméticos (imports não usados) e avisos de `deposit_event` nunca usado nas pallets (não afeta funcionamento).

## 2026-07-22 (continuação) — Arranque do nó e produção de blocos

### 7. `GenesisBuilder_get_preset is not found`
**Erro:** ao arrancar (`mmeco-node --dev --tmp`), o nó falhava a inicializar o estado genesis.
**Causa:** faltava implementar a runtime API `sp_genesis_builder::GenesisBuilder` no bloco `impl_runtime_apis!`.
**Solução:** adicionada a impl usando `frame_support::genesis_builder_helper::{build_state, get_preset}`.

### 8. Panic: `genesis authorities is non-empty; all weights are non-zero; qed` (grandpa/aux_schema)
**Causa:** o `chain_spec.rs` não definia autoridades Aura nem Grandpa no genesis.
**Solução:** `chain_spec.rs` reescrito para gerar `initial_authorities` a partir da seed //Alice e preencher `aura.authorities` e `grandpa.authorities` no patch JSON do genesis.

### 9. Nó arranca mas fica `Idle` no bloco #0 (não produz blocos)
**Causa:** a runtime API `SessionKeys` era um stub (`generate_session_keys` devolvia `Default::default()`), por isso a chave dev (//Alice) nunca era inserida na keystore e o Aura ficava sem chave para assinar.
**Solução:** adicionado módulo `pub mod opaque` com `impl_opaque_keys! { pub struct SessionKeys { aura, grandpa } }` e a impl real de `SessionKeys::generate_session_keys` / `decode_session_keys`. Tipos `AuraId`/`GrandpaId` adicionados.
**Nota:** o macro é `sp_runtime::impl_opaque_keys`, NÃO `sp_session::impl_opaque_keys` (erro E0433 se trocado).

## 2026-12-07 — Compilação reproduzida num PC pessoal (Ubuntu, Ryzen 5 5600X, 16 GB)

- `core2 0.4.0` passou a estar em `blockchain-core/vendor/` (o caminho antigo só existia na VPS).
- Rust fixado em 1.97.1 (`rust-toolchain.toml`) e `Cargo.lock` incluído no repositório.
- Pacotes de sistema necessários: `clang libclang-dev protobuf-compiler cmake libssl-dev`.
- Compilar: `cd blockchain-core && WASM_BUILD_RUSTFLAGS="-C link-arg=--allow-undefined" cargo build`
- Correr: `./target/debug/mmeco-node --dev --tmp`
- Resultado: o nó produziu blocos e finalizou-os (Aura + Grandpa), verificado por RPC local. Cerca de 15 minutos e 13 GB em disco.

## Testes
`cd blockchain-core && cargo test -p pallet-reputation -p pallet-projects -p pallet-governance` — 15 testes escritos à mão, todos passam (07/12/2026).
Os testes `falha_conhecida_*` descrevem comportamento atual que está errado e por corrigir: qualquer conta avalia o próprio projeto e cria moeda; recompensas abaixo do saldo mínimo não são pagas; qualquer conta fecha uma votação.

## 07/12/2026: três falhas encontradas pelos testes, corrigidas
1. Qualquer conta avaliava o próprio projeto e criava moeda. Agora só `EvaluatorOrigin` avalia (no runtime: administração, via `pallet-sudo`; na rede de desenvolvimento é a conta de testes Alice). Mais tarde pode passar para o conselho sem mudar a pallet.
2. Uma recompensa abaixo do saldo mínimo era anunciada e não paga. Agora a avaliação é recusada (`RewardBelowMinimum`).
3. Qualquer conta fechava uma votação quando queria. Agora há prazo (`VotingPeriod`, 7 dias): vota-se antes e só se fecha depois.

Verificado: 18 testes escritos à mão passam (pallets e runtime), o nó compila, produz e finaliza blocos.
