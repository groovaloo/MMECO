# Registo de Evolução da Visão — Moral Money Ecosystem

Ficheiro vivo. Cada entrada é uma ideia nova que o Nuno recorda ao longo do tempo,
sobre coisas que ainda não estavam escritas nos documentos originais (constituição,
arquitetura, manual do BuildCoin). Regista-se aqui primeiro; depois, quando a ideia
estabilizar, deve migrar para o documento oficial relevante (constitution.md,
architecture.md, etc).

---

## 2026-07-22 — Agente proativo de distribuição de projetos

**Ideia:**
Hoje (docs/architecture) o fluxo é sempre: a pessoa cria um projeto, outras pessoas
juntam-se voluntariamente. É um mercado passivo — o sistema nunca atribui trabalho,
só espera que alguém o proponha ou se voluntarie.

A ideia nova acrescenta duas capacidades que ainda não existem em lado nenhum:

1. **Distribuição por reputação:** em vez de esperar sempre por voluntários, os
   agentes podem enviar/atribuir um projeto a pessoas específicas, escolhidas
   consoante a reputação de cada uma no domínio relevante.

2. **Agente planeador proativo:** um agente que analisa o estado da comunidade,
   identifica o que falta (ex: falta um poço, a estufa precisa de reforço),
   e avança ele próprio com a criação e distribuição desse projeto — sem esperar
   que uma pessoa o proponha primeiro.

**Como isto se encaixa no que já existe:**
- O Agente Territorial e o Agente de Integridade continuam a validar o trabalho
  no fim, como já estava previsto.
- O que muda é o *início* do ciclo: passa a poder ser o sistema a iniciar o
  projeto e a financiá-lo antecipadamente a partir do Tesouro Comunitário, não
  só a pessoa a propor e a comunidade a validar depois.
- O Tesouro passa a funcionar também como orçamento de encomendas, não só como
  reserva de valor.

**Não substitui o modelo antigo** — o fluxo pessoa propõe, outras juntam-se
continua a existir em paralelo. Isto é uma segunda via, não uma migração forçada.

**Confirmado nesta conversa (não é novo, já estava documentado):**
- A stablecoin já existe: 1 BuildCoin = 1,00€ = 1 m² de terreno bruto (RAW),
  conforme `ai_agents/VERSAO_1.0_REALISMO_CALDAS.md`.


> Nota (08/12/2026): a pasta `ai_agents/` saiu deste repositório público (experiências em Python, com dados reais). As referências abaixo ficam como histórico.

## 2026-07-22 — Nota sobre agentes antigos (ai_agents/*.py)

Os scripts em `ai_agents/` (ex: `agente_etica.py` com Ollama/Llama3, prompts fixos)
representam uma fase imatura/exploratória do design dos agentes. Os agentes mais
recentes do Nuno trabalham sobretudo com **tools** (ferramentas), não com prompts
soltos a um LLM local. Ao desenhar os agentes de produção (planeador proativo,
avaliador de projetos, etc.), não replicar o padrão antigo — assumir uma arquitetura
baseada em tool use, mais próxima do que se usa hoje em agentes de produção.

## 2026-07-22 (continuação) — Conselho de 5: só em disputa, não sempre

**Ideia:**
O conselho de 5 especialistas **não é o caminho normal** — só é acionado
quando há disputa. No caso normal (sem disputa):

1. A pessoa tira uma foto no início do projeto (projetos grandes) ou só no
   fim (projetos pequenos)
2. Um **agente Python** valida a foto + metadados (timestamp, etc.)
3. Sem disputa → cria-se o bloco diretamente, atividade segue sem fricção
4. **Sem vigilância, sem câmaras** — a prova é sempre voluntária e pontual,
   nunca monitorização contínua

O conselho de 5 só entra em jogo se alguém contestar o resultado dessa
validação automática.

**Correção à composição do conselho:**
Não deve ser sempre os 5 com mais reputação nesse domínio — isso cria um
grupo fechado de gente que já se conhece todos. Pelo menos um dos 5 deve ter
reputação **noutra área**, para trazer uma perspetiva externa ao domínio em
disputa.

**Problema de arranque (comunidades pequenas):**
Com poucas pessoas (ex: 500 membros), pode não existir 5 médicos — talvez
só exista 1 médico part-time. O mecanismo de seleção do conselho tem de lidar
com isto sem bloquear o sistema.
*(Nota: isto já estava parcialmente previsto em `docs/community-system.md`
secção 11 Community Bootstrapping — reforça a ideia, já não é nova, mas
importa não esquecer de a implementar.)*

**Estado:** ideia em maturação, ainda não implementar. O Nuno vai continuar a
acrescentar mais pontos antes de passarmos a código.

## 2026-07-22 (continuação) — Reputação oculta: só os agentes a conhecem

**Ideia:**
A reputação de cada pessoa não deve ser publicamente visível para outros
membros. Só os agentes (o sistema) a conhecem e usam para decidir, por
exemplo, quem fiscaliza/valida o quê. Objetivo: evitar compadrios — se toda
a gente sabe quem tem reputação alta num domínio, essa pessoa pode ser
alvo de favores, pressão social ou escolha antecipada para ser sempre quem
valida/decide.

**Tensão a resolver (importante, não ignorar):**
Isto entra em conflito direto com um princípio já documentado (constituição
e `SYSTEM_OVERVIEW.md`): "blockchain público, transparente, imutável",
"Rastreabilidade: cada Buildcoin pode ser rastreado até à sua origem".
Uma blockchain pública normal (como a que já temos a correr) tem todo o
estado legível por qualquer pessoa — incluindo a `pallet-reputation` tal
como está implementada hoje (`ReputationOf` é storage público, qualquer nó
ou explorador pode ler a reputação de qualquer conta).

Para reputação ser realmente oculta aos membros mas visível ao sistema,
seria preciso uma de duas abordagens (a decidir mais tarde, não implementar
já):
1. **Reputação fora da chain pública** — guardada num sistema separado que só
   os agentes acedem, e a blockchain só regista o resultado das decisões
   (quem foi escolhido, não porquê) — quebra a rastreabilidade total.
2. **Reputação encriptada on-chain** — usando técnicas de privacidade
   (ex: provas de conhecimento zero) para o sistema conseguir comparar/
   selecionar sem revelar os valores. Tecnicamente muito mais complexo.

**Estado:** ideia em maturação. Ainda não implementar — só registar a
tensão para não esquecer que exige uma escolha de arquitetura, não é
trivial.

## 2026-07-22 (continuação) — Inspiração: Zapatistas, não outras DAOs/comunidades

**Contexto (não é mudança de design, é a razão por trás do design):**
O modelo de governação (conselhos temporários, sem classe política
permanente, decisão por competência) foi inspirado sobretudo nos
**zapatistas** — não noutras DAOs ou comunidades intencionais modernas.

Razão: o Nuno pesquisou várias comunidades centralizadas ao longo dos anos
e quase todas morreram ao fim de poucos anos. Os zapatistas são a exceção —
uma comunidade agrícola, de governação simples, que já dura **há mais de 30
anos**. A ligação é mais sobre o modelo de **governação** (descentralizada,
sem hierarquia fixa) do que sobre a parte agrícola em si.

**Nota do próprio Nuno:** há aqui uma tensão a explorar — a ideia recente de
"reputação oculta" pode ser uma mudança de visão que ele próprio ainda não
tem a certeza se quer manter. Fica por decidir, não é definitivo.

## 2026-07-22 (continuação) — Pontos centrais da visão (declarados diretamente)

1. Eliminar completamente a corrupção
2. Eliminar a vigilância
3. Comunidade descentralizada e autónoma
4. Independência de energia, água e outras infraestruturas físicas
5. Independência financeira
6. Forma legal ainda em aberto — possivelmente associação inicialmente,
   ou outra estrutura; por decidir

**Pedido do Nuno:** a partir de agora, sempre que ele for dizendo pontos da
visão, para além de registar, devo fazer de advogado do diabo — questionar
ativamente inconsistências e tensões, não só arquivar passivamente.

## 2026-07-22 (continuação) — Clarificações e uma reversão

**Vigilância — clarificado, não é isento de tensão:**
Não é o sistema a vigiar. É a própria pessoa que tem câmara e tira fotos.
Para projetos longos (casa, estufa), o agente pede várias fotos/pontos de
situação ao longo dos meses, com dados de quem interveio, e o agente
**reconhece essas pessoas** para verificar se bate certo. *(Nota: o
reconhecimento de pessoas ao longo do tempo aproxima-se de reconhecimento
biométrico/facial — mesmo sendo voluntário e pontual, é mais invasivo do que
uma simples foto isolada. Vale a pena decidir explicitamente até onde este
reconhecimento vai.)*

**REVERTIDO: reputação oculta.**
O Nuno voltou à posição original — **transparência total**. Acha mais justo
e que vai funcionar melhor. A ideia de só os agentes conhecem a reputação
(registada acima, 2026-07-22) fica descartada por agora.

**Fora de escopo por agora:**
Como a comunidade se liga ao Estado português / governação estadual formal —
logo se vê. Prioridade atual é perceber como a comunidade descentralizada
funciona internamente, não a camada legal externa.

**Conselho fundador — aceite como necessário no arranque:**
Numa comunidade pequena tem de haver membros fundadores; não há alternativa
prática. Mas a visão é: **ninguém está acima de ninguém, todos no mesmo
plano.** A reputação existe e é validada pelo que a pessoa deu à comunidade —
mas o Nuno rejeita explicitamente que isto se torne meritocracia.

**Constituição evolutiva:**
Pode ser alterada ao longo dos anos, à semelhança da Constituição dos EUA
e as suas emendas. Os princípios fundamentais (igualdade de valor entre
formas de contribuição — não é todos iguais no sentido hippie, é dinheiro

## 2026-07-22 (continuação) — Clarificações e uma reversão

**Vigilância — clarificado, não é isento de tensão:**
Não é o sistema a vigiar. É a própria pessoa que tem câmara e tira fotos.
Para projetos longos (casa, estufa), o agente pede várias fotos/pontos de
situação ao longo dos meses, com dados de quem interveio, e o agente
**reconhece essas pessoas** para verificar se bate certo. *(Nota: o
"reconhecimento" de pessoas ao longo do tempo aproxima-se de reconhecimento
biométrico/facial — mesmo sendo voluntário e pontual, é mais invasivo do que
uma simples foto isolada. Vale a pena decidir explicitamente até onde este
reconhecimento vai.)*

**REVERTIDO: reputação oculta.**
O Nuno voltou à posição original — **transparência total**. Acha mais justo
e que vai funcionar melhor. A ideia de "só os agentes conhecem a reputação"
(registada acima, 2026-07-22) fica descartada por agora.

**Fora de escopo por agora:**
Como a comunidade se liga ao Estado português / governação estadual formal —
"logo se vê". Prioridade atual é perceber como a comunidade descentralizada
funciona internamente, não a camada legal externa.

**Conselho fundador — aceite como necessário no arranque:**
Numa comunidade pequena tem de haver membros fundadores; não há alternativa
prática. Mas a visão é: **ninguém está acima de ninguém, todos no mesmo
plano.** A reputação existe e é validada pelo que a pessoa deu à comunidade —
mas o Nuno rejeita explicitamente que isto se torne meritocracia.

**Constituição evolutiva:**
Pode ser alterada ao longo dos anos, à semelhança da Constituição dos EUA
e as suas emendas. Os princípios fundamentais (igualdade de valor entre
formas de contribuição — não é "todos iguais" no sentido hippie, é "dinheiro
ou doutoramento não vale mais do que trabalho no campo") são o que deve
mudar raramente; o resto pode evoluir.

**Dúvida em aberto, admitida pelo próprio Nuno:** conselho de fundadores +
"ninguém acima de ninguém" + "reputação decide quem governa disputas" +
"rejeito meritocracia" — estas quatro ideias têm tensão entre si por
resolver.

## 2026-07-23 — RESOLVIDO: reputação = mérito, mas não "meritocracia" no sentido atual

O Nuno esclareceu a tensão anterior com um exemplo concreto: um médico
excelente pode ter reputação alta, mas se tiver falhas graves (ex: uma morte
evitável) perde mérito. Uma pessoa que não é médica, engenheira nem
construtora, mas que ajuda socialmente a comunidade de forma significativa,
também deve ganhar reputação — mesmo sem produzir nada tecnicamente
mensurável.

**Conclusão do próprio Nuno:** "No fundo, a reputação é mérito. Se calhar foi
por isso que, em vez de escrever mérito, escrevi reputação." Ou seja: o
problema nunca foi o conceito (mérito temporário, por domínio, sem classe
permanente) — foi só a palavra "meritocracia", que hoje tem conotação de
dinheiro/diplomas/estatuto fixo. O sistema **é** uma forma de mérito, só que
rotativo, sem classe fixa, e validado por contribuição real (incluindo
contribuição social/emocional, não só técnica).

**Tensão anterior fica resolvida como opção (a):** ninguém tem poder
permanente; poder temporário por mérito de domínio é aceite e desejado.

### Gap técnico concreto que isto revela (pallet-reputation atual)

A \`pallet-reputation\` que já está implementada só tem 6 domínios técnicos
(Agriculture, Construction, Energy, Governance, Health, Logistics), e a
única forma de ganhar reputação hoje é via \`evaluate_project\` na
\`pallet-projects\` — ou seja, **só existe reputação ligada a projetos com
output mensurável** (área em m², nota de qualidade).

Isto não consegue captar o exemplo que o próprio Nuno deu: a pessoa que
ajuda socialmente a comunidade, sem construir nada, sem ser médica. Falta:
- um domínio "social/comunitário" (ou mecanismo equivalente), e/ou
- uma forma de atribuir reputação **sem** estar ligada a um projeto formal
  com área/nota (ex: nomeação por pares, gratidão registada por outros
  membros, etc.)

**Ainda não implementar — só registar o gap**, já que o Nuno está em fase de
recolher mais pontos antes de voltarmos a código.

## 2026-07-23 — Fama ≠ mérito; não é socialismo; disputa é o único gatilho de intervenção

**Reputação não é fama:**
O mérito/reputação é sobre o que a pessoa **dá** à comunidade, não sobre
ficar popular ou famosa. Distinção importante e explícita.

**Não é uma comunidade socialista:**
Não quer casas todas iguais. Quem conseguir/precisar deve poder ter mais.
A ideia original de LSF (Light Steel Frame) foi só uma ideia inicial de
fábrica modular dentro da comunidade (empregava pessoas, vendia casas a
gente de fora com dinheiro, o que também conta como contribuição). O Nuno já
não sabe se avança com uma empresa de LSF — tem outros contactos para outro
tipo de casas entretanto. Não é uma decisão fechada.

**Objetivo social explícito (não é utopia):**
Pessoas sentirem-se livres, não vigiadas. Agentes e governação não
intrusivos. **Enquanto tudo correr bem, zero intervenção de ninguém.**
Intervenção só acontece havendo disputa.

**Exemplo concreto de disputa dado pelo Nuno:**
Um pintor bem reputado pinta a casa de alguém. No fim, o pintor manda foto e
diz "ficou muito bem". O dono da casa manda outra foto e diz "não, ficou mal
feito". Há disputa → aqui é que o mecanismo de resolução (conselho, ou
outro) tem de entrar.

### Duas tensões novas a levantar (advogado do diabo)

**1. O domínio "social/comunitário" (identificado ontem como gap) é
exatamente o mais vulnerável a virar concurso de popularidade.**
Se a reputação social depende de avaliação por pares (outras pessoas a
dizerem "esta pessoa ajuda muito"), e o próprio Nuno diz que reputação não
deve ser fama — como é que o sistema distingue contribuição social real de
popularidade pura, sem prova fotográfica nem m² para verificar objetivamente?
É precisamente o domínio mais difícil de proteger contra manipulação, e é o
que falta construir.

**2. Comprar uma casa com dinheiro externo "conta como contribuição" — isto
pode reabrir a porta da plutocracia que a constituição rejeita explicitamente.**
A constituição diz "Não à Plutocracia: dinheiro comprar poder de decisão".
O investidor de 4M€ em infraestrutura (exemplo já documentado) passa por
avaliação de um conselho antes de gerar reputação/BuildCoin. Mas se uma
pessoa de fora simplesmente **compra uma casa**, isso conta automaticamente
como contribuição — sem avaliação nenhuma? Se sim, é dinheiro a comprar
posição económica dentro da comunidade sem passar pelo mesmo portão que o
trabalho passa. Precisa de decisão explícita: comprar casa também exige
validação (conselho/agente), ou é uma via diferente e mais direta só porque
é dinheiro?

### Gap de implementação concreto exposto pelo exemplo do pintor

A \`pallet-projects\` de hoje só tem **um** \`evaluate_project(quality_score)\`
— um avaliador, uma nota, sem conceito de relatos conflituantes. O exemplo
do pintor exige duas submissões (pintor diz bem, dono diz mal) e só *depois*
disso é que se aciona a disputa. Falta:
- extrinsic para **cada parte** submeter o seu relato (não só um avaliador)
- deteção automática de conflito entre relatos
- só nesse caso, acionar o conselho de disputa

Ainda não implementar — continuar a registar enquanto o Nuno for pensando.

## 2026-07-23 — Tabela salarial (Grelha Oficial v1.2), baseada no Estado português

Confirmado em \`ai_agents/sistema_financeiro.py\`: existe uma grelha de 10
escalões salariais, usada como base para pagamentos, modelada diretamente
sobre a estrutura fiscal do Estado português:

| Escalão | €/h   | Categoria |
|---|---|---|
| 1 | 5,50 | Assistente Operacional (Base) |
| 2 | 6,50 | Assistente Operacional (Intermédio) |
| 3 | 7,50 | Assistente Operacional (Especializado) — *Nuno está aqui* |
| 4 | 8,50 | Assistente Técnico (Início) |
| 5 | 10,00 | Assistente Técnico (Especializado) |
| 6 | 12,00 | Técnico Superior (Júnior) |
| 7 | 14,00 | Técnico Superior (Intermédio) |
| 8 | 17,50 | Técnico Superior (Sénior) |
| 9 | 21,00 | Especialista / Médico |
| 10 | 25,00 | Teto Ético de Responsabilidade |

Regras fiscais anexas: TSU (Taxa Social Única) +23,75% para o custo do
ecossistema; retenção de Segurança Social -11% para o valor líquido do
trabalhador. Multiplicador de reputação aplicado por cima do valor do
escalão (ex: um utilizador com 1,8x codificado diretamente no ficheiro).

### Duas tensões levantadas (advogado do diabo)

**1. A grelha por escalão profissional contradiz diretamente o princípio da
equivalência ética.**
A constituição diz: "não é, uma pessoa lá porque tem... um doutoramento,
não tem mais valor que outra pessoa que trabalha no campo." Mas a grelha
paga ao Médico (Escalão 9, 21€/h) quase 4x mais que ao Assistente
Operacional Base (Escalão 1, 5,50€/h), só por categoria profissional — não
por contribuição real medida. Isto é exatamente a hierarquia por estatuto
profissional que a equivalência ética rejeita.

**2. TSU e Segurança Social são conceitos do Estado — tensão com
"independência financeira" declarada ontem.**
Se o objetivo é uma comunidade financeiramente independente, replicar as
taxas fiscais exatas do Estado português (TSU 23,75%, SS 11%) amarra o
sistema à mesma lógica fiscal de que se está a tentar libertar. Pode fazer
sentido como ponto de partida prático (evitar reinventar tudo), mas vale a
pena decidir se isto é definitivo ou só um placeholder.

**3. O multiplicador 1,8x do Nuno está codificado diretamente no ficheiro,
para sempre, por nome.**
Isto contradiz "ninguém está acima de ninguém" — é literalmente um privilégio
de fundador fixo no código, não uma reputação ganha e revista pela
comunidade. Mesmo sendo o fundador, se a visão é "sem classe permanente",
isto tem de vir da reputação ganha, não de estar hardcoded com o nome dele.

**Estado:** ainda em fase de registo, não implementar.

## 2026-07-23 — RESOLVIDO (parcialmente): comprar casa = motor económico, não atalho de reputação

**Exemplo dado pelo Nuno:** um casal reformado com dinheiro compra uma casa.
Essa compra dá trabalho a 10 jovens (ou não tão jovens) que estão a começar
a trabalhar. "Temos que juntar a parte económica à parte ética."

**Como isto resolve o ponto 3 da lista em aberto:**
O dinheiro do casal não compra reputação nem poder de decisão diretamente —
compra uma casa (um produto real). Esse dinheiro **financia trabalho real**
de outras pessoas, que por sua vez passam pelo ciclo normal de prova e
validação (fotos, avaliação, reputação, BuildCoin). Ou seja: capital não
salta o portão da avaliação — só cria a procura que gera o trabalho que
depois é avaliado normalmente. Isto também resolve como atrair mão-de-obra
especializada e investimento ao mesmo tempo: o motor económico (dinheiro de
fora) financia salários competitivos, sem dar ao investidor nenhum atalho
de estatuto comunitário.

**Nuance ainda por fechar (não é contradição, só falta decidir):**
E o próprio casal reformado — ganha alguma reputação por ter financiado 10
postos de trabalho? A constituição já reconhece capital como forma válida
de contribuição (exemplo do investidor de 4M€, que passa por avaliação de
conselho). Parece fazer sentido que o casal também possa ganhar reputação
proporcional ao impacto económico real (postos de trabalho criados), mas
avaliado como qualquer outra contribuição — não automático só por gastar
dinheiro, mas também não zero.

**Estado:** ideia central resolvida; falta só definir o mecanismo exato de
avaliação da contribuição de capital (proporcional a quê, avaliado por quem).

## 2026-07-23 — Investidor de capital ganha reputação; reputação nunca é fixa

**Confirmado pelo Nuno:** quem entra com dinheiro (compra casa, ou
investimento direto) também ganha reputação — não só quem trabalha
fisicamente. Exemplo: reformado compra 100m² + casa, isso dá trabalho a
oficina de construção, caixilharia, canalizadores, arquiteto, engenheiro —
o investidor ganha reputação proporcional a este impacto real.

**Ainda não resolvido (admitido pelo próprio Nuno):** o mecanismo exato de
como o "motor de agentes" calcula quanta reputação um investimento gera.
Pensou muito sobre isto, não chegou a conclusão. Fica em aberto
propositadamente.

**Princípio novo, importante:** "a reputação é sempre variável, sempre
auditável e nunca é fixa."

*Nota de síntese:* isto não é um mecanismo novo por inventar — encaixa
diretamente no conselho de disputa já definido (secção 4 do espelho da
constituição). O conselho de 5 (+1 de fora do domínio) já é, por definição,
o mecanismo de auditoria/revisão de reputação quando algo é contestado. Não
é preciso um sistema de auditoria separado — só confirmar que a reputação
pode ser revista para trás através desse mesmo canal, não só ajustada para a
frente por novo trabalho.

## 2026-07-23 — Correção: conselho é 4+1, não 5+1; agentes auditam-se uns aos outros

**Correção de composição:** o conselho de disputa é **4 membros do domínio +
1 de fora** = 5 no total (não 5+1=6, como eu tinha registado por engano).
O total do conselho continua a ser 5.

**Confirmado:** já existe um protótipo do conceito de "agentes a auditarem-se
uns aos outros" — \`ai_agents/auditor_ia.py\`. Lê o estado real da
\`pallet-projects\` na chain, deteta padrões suspeitos (ex: valor pedido
absurdo, sem prova), e abre disputa automaticamente. É o embrião do que o
Nuno quer: agentes que fiscalizam o trabalho de outros agentes, não só
humanos a validar humanos.

**Visão central reafirmada:** toda a governação e toda a criação (de
tarefas, avaliações, disputas) deve ser feita por agentes de IA — mas esses
agentes têm de operar **dentro da Constituição**, nunca por cima dela. O
Nuno comparou isto a mim ("LLM constitucional").

**Nota factual (não é lisonja, é relevante para o design):** o método de
treino que a Anthropic usa para me construir chama-se literalmente
"Constitutional AI" — um documento escrito de princípios guia o
comportamento do modelo, em vez de regras rígidas caso a caso. É uma técnica
real e publicada, não uma coincidência de nome. Pode ser diretamente
inspiradora para desenhar os agentes do MMECO: dar-lhes a constituição como
critério de avaliação embutido, em vez de codificar cada regra
manualmente.
