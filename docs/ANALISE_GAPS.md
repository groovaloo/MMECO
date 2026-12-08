# Auditoria: Visão vs Implementação — Moral Money Ecosystem
**Data:** 2026-07-22

Comparação entre o que está escrito na documentação/constituição e o que
realmente existe em código (Rust/blockchain e Python) neste momento.

---

## 1. O que está sólido e coerente

- **Reputação por domínio** (construção, agricultura, energia, governação,
  saúde, logística) — conceito bem definido em 3 documentos diferentes de
  forma consistente, e agora implementado em `pallet-reputation`.
- **Equivalência ética** (trabalho = capital = conhecimento) — princípio
  claro, não exige código próprio, é uma regra de avaliação.
- **1 BuildCoin = 1€ = 1 m² de terreno bruto** — calibrado e documentado
  (`VERSAO_1.0_REALISMO_CALDAS.md`), consistente em todos os relatórios.
- **Governação por conselho temporário de 5** — conceito repetido de forma
  idêntica em 4 documentos diferentes ao longo de meses. É um princípio
  estável, não uma ideia de passagem.

---

## 2. O que ficou pelo caminho (regressões — existiu e foi perdido)

### 2.1 Sistema de fases com prova fotográfica (SHA-256) — PERDIDO
Em Março/2026 (`docs/HISTORICO_MARCO_2026.md`, entrada "Expansão do pallet
projects com fases dinâmicas"), a `pallet-projects` chegou a ter:
- `Phase` com `proof_hash: Option<[u8; 32]>`, estados
  (Pending/InProgress/ProofSubmitted/Validated/Rejected/Paid)
- extrinsics `add_phase`, `submit_proof`, `validate_phase`, `reject_phase`,
  `pay_phase`

**Esta lógica desapareceu por completo.** A pallet que encontrámos hoje (antes
da minha reescrita) era um esqueleto vazio, sem storage nem calls. Não sei
porquê nem quando se perdeu — vale a pena perceberes se foi um reset
intencional ou um acidente (ex: reescrita a partir de um checkpoint antigo).

**Impacto:** sem isto, não há **prova de trabalho** nenhuma no sistema atual.
Qualquer conta pode chamar `evaluate_project` e atribuir a nota que quiser,
sem nunca ter existido evidência do trabalho. Isto contraria diretamente o
princípio "Verificação por provas voluntárias" do `SYSTEM_OVERVIEW.md`.

---

## 3. Gaps na implementação que acabei de escrever (pallets novas)

Sendo honesto sobre o que construí esta noite — resolve o "compila e produz
blocos", mas tem lacunas reais face à tua visão:

1. **Sem prova de trabalho.** `evaluate_project` aceita a nota de qualquer
   conta assinada, sem exigir hash de prova nem qualquer evidência.
2. **Sem conselho de 5.** `pallet-governance::vote` é um voto popular simples
   (1 conta = 1 voto). A tua visão é sempre "os 5 com mais reputação no
   domínio decidem", não uma votação aberta a todos.
3. **Sem lastro territorial.** `evaluate_project` inventa o valor a partir da
   nota de qualidade diretamente. Devia consultar o nível de desenvolvimento
   real do terreno (bruto/básico/edificado/avançado) — que hoje só existe em
   Python (`sistema_territorial.py`), nunca foi portado.
4. **Emissão sem travão.** `T::Currency::deposit_creating` cria BuildCoin do
   nada, sem verificar se corresponde a valor territorial real. A tua
   constituição diz "só gerado quando projetos são validados" — falta a
   ligação entre a validação e um limite real de emissão.
5. **Sem decaimento de reputação.** A pallet-reputation só soma, nunca
   decresce por inatividade (`reputation-system.md` exige decaimento).
6. **Sem salvaguardas anti-manipulação.** Nenhuma deteção de padrões de
   avaliação cruzada, clusters, ou pesagem por reputação do avaliador — todas
   descritas em `reputation-algorithm.md`, nenhuma implementada.
7. **Sem tesouro comunitário on-chain.** O "cofre" (5% para o Tesouro) só
   existe na simulação Python. Não há conta de tesouro nem lógica de reserva
   na blockchain.

---

## 4. O que existe só em Python, nunca em Rust/blockchain

- `sistema_territorial.py` — valorização territorial por níveis
- `sistema_financeiro.py` — módulo fiscal/tesouro
- `sistema_integridade_privacidade.py` — blockchain + agentes (paralelo,
  não integrado com o Substrate real)
- `agente_etica.py` — auditor de ética via Ollama/Llama3 (nunca ligado à
  chain real, o comentário no código admite isto: "Aguardando compilação do
  nó")

Estes são protótipos conceituais válidos, mas nenhum foi ainda ligado à
blockchain que agora finalmente funciona.

---

## 5. Prioridade sugerida de correção (não vinculativa — a decidir)

1. Prova de trabalho (hash de evidência) antes de `evaluate_project` aceitar
   qualquer nota — é o maior buraco de confiança do sistema atual.
2. Conselho de 5 por reputação real em vez de voto popular na governança.
3. `pallet-territory` para dar lastro real ao valor emitido.
4. Conta de Tesouro on-chain com a taxa de 5%.
5. Decaimento de reputação e salvaguardas anti-manipulação (podem esperar,
   são menos urgentes que os 4 acima).
