# Sparky Adaptive Resource Manager — Fase 0: diagnóstico

Referência técnica: `Sparky-Adaptive-Resource-Manager-plano-tecnico.md` (v1.0).
Data do diagnóstico: 2026-11-18. Commit analisado: `5996ac9` (`main`, v0.32.0).

## Branch

- Branch da feature: `feat/sparky-adaptive-resource-manager`.
- Branch-base: `main`. Todas as features e correções partem da `main` e voltam
  por PR com o Quality Gate. A `integration/sparky-next` é local, serve só para
  gerar pacotes de teste e tem o mesmo conteúdo da `main`.
- Trabalhos de outros agentes: não há branches remotas além da `main`. As
  worktrees em `dist/` estão em HEAD destacado e não foram tocadas.

## Ambiente de referência

| Item | Valor medido |
|---|---|
| Kernel | 7.3.4-arch1-1 |
| CPU | Ryzen 5 5500, 6 núcleos físicos, 12 threads, SMT irmãos `0,6`, L3 16 MiB único |
| Governor | `performance` |
| RAM | 15,4 GiB; swap zram de 4 GiB |
| GPU | Radeon RX 6600 (`amdgpu`, `card1`), 8 GiB de VRAM |
| Escalonadores de I/O | `none` e `mq-deadline` |
| `sched_ext` | disponível, desabilitado |

## Capacidades do Linux sem privilégio

Testadas com um processo descartável do próprio usuário.

| Interface | Resultado | Reversível sem privilégio |
|---|---|---|
| PSI cpu, memory, io (leitura) | disponível | — |
| Gatilhos PSI (`some 150ms/2s`) | aceitos nas três fontes | — |
| `sched_setaffinity` | reduzir e restaurar funcionou | sim |
| `ioprio` (`none`, best-effort 0–7, idle) | todas as trocas funcionaram, inclusive voltar a `none` | sim |
| `setpriority` (nice) | elevar funcionou; voltar a 0 deu `EACCES` | **não** (`RLIMIT_NICE` = 0) |
| amdgpu sysfs | `gpu_busy_percent`, `mem_busy_percent`, VRAM, `power1_average`, `temp1_input` | — |
| debugfs (DRM, sched) | negado | — |
| rtkit | presente, `MinNiceLevel` = -15 | só para threads que pedem para si |

### cgroups v2

- Controladores delegados ao `user@1000.service`: `cpu memory pids`. O
  controlador `io` **não** é delegado.
- O compositor e tudo o que ele lança (Steam, jogos, OBS, Discord iniciados
  pelo lançador) ficam em `session-3.scope`, criado pelo logind e de
  propriedade do root. O usuário não pode criar subgrupos nem mudar pesos ali.
- Só os serviços do `systemd --user` e os Flatpaks ficam em `app.slice`,
  onde o usuário tem delegação.

Consequência: hoje não há como redistribuir CPU por cgroup para jogos e OBS
sem privilégio ou sem mudar a forma como o compositor lança aplicativos.

## Referência inicial de desempenho

Sessão Sparky aberta, Steam em segundo plano, sem jogo, 348 processos e
1216 threads. Medido com Python em `nice 10` (o custo em Rust deve ser menor
e será medido na Fase 2).

| Leitura | p50 | p95 |
|---|---|---|
| `/proc/stat` | 26 µs | 32 µs |
| `/proc/meminfo` | 13 µs | 13 µs |
| PSI cpu + memory + io | 31 µs | 32 µs |
| amdgpu busy + VRAM | 27 µs | 34 µs |
| varredura de todos os `/proc/*/stat` | 5,0 ms | 5,6 ms |

- CPU total em 60 s: média de 2,31% e pico de 7,49% das 12 threads.
- PSI `some avg60`: cpu 0,00, memory 0,00, io 0,02.

Orçamento do plano em gaming: 0,1% de um núcleo, ou seja, 1 ms de CPU por
segundo. As leituras leves cabem nesse orçamento com folga a cada 2 s. Uma
varredura completa de processos não cabe se for feita a cada 2 s: em gaming,
a coleta por processo precisa se limitar aos processos de interesse, com
varredura completa espaçada.

## Componentes reutilizáveis

- **`sparky-ipc`**: socket Unix por sessão, JSON por linha, enums tipados,
  `Client` síncrono e assinatura de eventos (`WorkspacesChanged`, `Locked`,
  `Unlocked`).
- **`sparky-monitor`**: parsers de `/proc` e do DRM e o trait `SystemFiles`
  com fake para testes. Hoje estão dentro do binário do monitor.
- **`sparky-hardware`**: parsers puros de nome de CPU e GPU, sem topologia.
- **Escrita atômica**: o padrão completo (tmp, `sync_all`, rename, fsync do
  diretório, modo 600) existe só no `sparky-keyring`.
- **Interface**: iced 0.14, `sparky_ui::switch`, kit de linhas do settings,
  gráficos em canvas do monitor e `Catalog::for_domain` do `sparky-i18n`.
- **Configuração**: `sparky.toml` com `deny_unknown_fields`; uma seção nova
  exige entrar no schema do `sparky-config`.

## Lacunas

- **IPC**: não informa janela em foco, lista de janelas, app_id nem PID. Não
  tem versão de protocolo, limite de payload nem controle de assinantes lentos.
  O compositor já conhece app_id e consegue o PID do cliente Wayland.
- **Ciclo de vida**: os componentes da sessão são lançados sem supervisão nem
  reinício. Não há `.service` de usuário para daemons da sessão além do portal.
- **Telemetria**: o monitor não lê PSI, cgroups nem topologia da CPU.
- **Privilégios**: não existe helper root, `.policy` nem allowlist. O único uso
  de privilégio é `pkexec` direto no `sparky-store`.
- **Persistência**: não há crate de checkpoints nem uso de `XDG_STATE_HOME`
  além dos logs do compositor.
- **Interface**: não existe seção de desempenho no settings.

## Biblioteca neural

| Opção | Situação |
|---|---|
| Implementação própria em f32 | sem dependências, determinística, ~15 mil parâmetros na configuração inicial, treino com Adam abaixo de 1 MiB |
| Burn 0.22.1 (`flex` + `autodiff`) | tem GRU nativa; framework genérico e pesado para o tamanho do modelo; formato de checkpoint muda entre versões 0.x |
| Candle 0.11.1 | arrasta `tokenizers`, `zip` e `rayon` obrigatórios |
| tch-rs | exige libtorch em C++; descartado |
| dfdx, neuronika | sem release desde 2023 e 2022; descartados |

Recomendação: implementação própria, com gradient checking numérico nos testes
e Burn como plano B. Custos e latência ainda são estimativas e serão medidos
na Fase 4.

## Riscos

| Risco | Situação |
|---|---|
| Intervenções reversíveis limitadas | sem privilégio, só afinidade e prioridade de I/O; nice e cgroups dos apps dependem de decisão do mantenedor |
| Contexto gráfico | depende de estender o IPC do compositor |
| Orçamento em gaming | varredura completa de processos excede 0,1% de um núcleo a cada 2 s |
| Validação de gaming e OBS | exige sessões reais conduzidas pelo usuário |
| Testes de pressão de RAM | só em ambiente descartável |
| Telemetria de frametime e OBS | não há fonte confiável no sistema hoje |

## Decisões do mantenedor após o diagnóstico

| Tema | Decisão (2026-11-18) |
|---|---|
| Intervenções | Helper root com allowlist de operações tipadas e regra polkit |
| Contexto gráfico | Estender o `sparky-ipc` e o compositor com janelas, foco, app_id e PID, versão de protocolo e limite de payload |
| Ciclo de vida | Unit `systemd --user` presa ao `sparky-session.target`, com reinício, limites rígidos e watchdog |
| Rede neural | Implementação própria em f32, sem framework |

## Quality Gates

Todos os gates (QG01–QG21): **não executados**.

## Fases 1 e 2: resultados medidos

Medido em 2026-11-18 com o binário release, sem jogo aberto e sem o compositor
novo (o contexto gráfico ficou indisponível durante a medição).

| Medida | Resultado |
|---|---|
| Testes do crate `sparky-resources` | 75 aprovados |
| RSS do daemon | 3,1 MiB, pico 3,1 MiB |
| CPU do daemon em repouso (ciclo de 5 s, 300 s) | 0,030% de um núcleo |
| Amostra do sistema (p50 / p95) | 103 µs / 488 µs |
| Tabela incremental de processos (p50 / p95) | 186 µs / 208 µs |
| Varredura completa de processos (p50 / p95) | 3,5 ms / 3,6 ms |
| Reconhecimento de contexto (p50 / p95) | 9,6 µs / 10,3 µs |

Reprodução: `cargo run -p sparky-resources --release --example telemetry_cost`.

A primeira medição deu 0,100% por causa de varreduras completas a cada ciclo.
A tabela incremental lê só os processos novos e relê todos a cada 60 s.

Pendências: CPU no ciclo de 2 s durante jogos (QG07) e a precisão do
reconhecimento de contexto em sessões reais. As duas continuam **não validadas**.

Desvio registrado: "comunicação" é reconhecida, mas sozinha não suspende o
treinamento. Sem detectar uma chamada de voz, o Discord aberto o dia todo
impediria qualquer aprendizado.

## Fases 3 e 4: primeiro traço real

Traço `trace-desktop-1`: 20 min de desktop em 2026-11-18, amostra a cada
2 s, 600 linhas, sem jogo. Gravado com `--example record_trace`. Só métricas
agregadas, sem nomes de processos.

Baseline estatístico (`--example baseline_eval`), erro médio absoluto (MAE) em
pontos percentuais com horizonte de 10 s:

| Métrica | Persistência | Holt α0,5 β0,2 | SES α0,5 | SES α0,2 |
|---|---|---|---|---|
| CPU | 3,774 | 4,954 | 3,463 | 3,234 |
| Memória | 0,350 | 0,484 | 0,327 | 0,298 |
| GPU | 0,583 | 0,664 | 0,527 | 0,510 |
| PSI de I/O | 0,171 | 0,212 | 0,176 | 0,183 |

A tendência de Holt piorou todas as métricas neste uso. O baseline passou a ser
suavização exponencial simples (α = 0,2, sem tendência). Viés: α foi escolhido
neste mesmo traço; precisa ser reconfirmado com traços novos.

Comparação neural (`--example neural_eval`): 70% treino, 30% teste em ordem
temporal, 40 linhas de folga contra vazamento, semente fixa.

| Métrica (10 s) | Persistência | SES | GRU |
|---|---|---|---|
| CPU | 5,536 | 4,698 | 4,608 |
| Memória | 0,446 | 0,367 | 0,335 |
| GPU | 0,586 | 0,541 | 0,406 |
| PSI de I/O | 0,219 | 0,223 | 0,519 |
| VRAM | 0,044 | 0,047 | 0,789 |

- Parâmetros: o serviço usa só a GRU, com 5.166 parâmetros (limite 100 mil).
  A avaliação também treinou um MLP de 1.626 parâmetros para comparação, que
  não entra no serviço.
- Inferência medida com GRU + MLP juntos: p50 35 µs, p95 36 µs, p99 39 µs
  (meta 1 ms). Como o serviço roda só a GRU, esse valor é um teto.
- Treino: 32 ms por época com 366 exemplos.

Conclusão: **inconclusivo**. A GRU ganhou em CPU, memória e GPU e perdeu nas
métricas próximas de zero. Com 20 min de dados não há base para a promoção. A
validação incremental exige vencer o baseline na média geral, então este
modelo seria recusado e o serviço continuaria no baseline. QG13 segue **não
validado**.

## Quality Gates em 2026-11-18

| Gate | Resultado | Evidência |
|---|---|---|
| QG01 Compilação | aprovado | `cargo test --workspace` compilou todos os crates |
| QG02 Qualidade | aprovado nos arquivos da branch | `cargo clippy --workspace --all-targets -D warnings` sem avisos; o `cargo fmt --check` acusa só arquivos do `sparky-bar` que a branch não toca |
| QG03 Regressão | aprovado | 2613 testes aprovados, 0 falhas, no workspace inteiro |
| QG04 Cobertura | aprovado | 164 testes no `sparky-resources`, além dos novos no IPC, config, monitor e settings |
| QG05 RAM normal | aprovado em repouso | RSS 3,1 MiB (meta 20 MiB) |
| QG06 RAM máxima | parcialmente | `MemoryMax=64M` na unit; pico em treino real não medido |
| QG07 CPU em jogo | não validado | 0,030% em repouso; falta sessão de jogo |
| QG08 GPU | aprovado | o modelo só usa CPU, sem dependência de GPU |
| QG09 Modelo | aprovado | 6.510 parâmetros no híbrido MLP + GRU usado pelo serviço (antes 5.166 só na GRU; limite 100 mil) |
| QG10 Inferência | aprovado | p95 39 µs no híbrido MLP + GRU usado pelo serviço (meta 1 ms) |
| QG11 Jogo | não validado | depende de sessões do usuário |
| QG12 Jogo + OBS | não validado | depende de sessões do usuário |
| QG13 Utilidade neural | inconclusivo | 20 min de dados; GRU melhor em CPU, memória e GPU, pior perto de zero |
| QG14 Autorizações | aprovado nos testes | política nunca encerra nem suspende processos; só nice, ioprio e afinidade; helper root só aceita nice 0..19 em processos do usuário |
| QG15 Rollback | aprovado nos testes | restauração real em processo descartável; registro em tmpfs desfaz após queda e SIGTERM |
| QG16 Privacidade | aprovado | `RestrictAddressFamilies=AF_UNIX`; sem títulos de janela nem linha de comando |
| QG17 Persistência | aprovado nos testes | checkpoints com checksum, anterior como reserva, escrita atômica 600 |
| QG18 Robustez | aprovado nos testes | filas, histórico, registro de decisões e payload limitados |
| QG19 Isolamento | aprovado | o compositor só responde a pedidos; o daemon pode cair sem afetá-lo |
| QG20 Compatibilidade | parcialmente | GPU AMD validada; NVIDIA e Intel ficam como dado ausente |
| QG21 Integração | parcialmente | testes de renderização do Monitor e do Settings; validação visual pendente |

Pendências: comparações A/B/C/D em jogos reais com modelo neural promovido.

## Helper root e pausa após reversão

O nice é aplicado sem privilégio, só no sentido de baixar a prioridade
(`nice` anterior entre 0 e o valor novo; processos com nice negativo ficam
de fora). Para restaurar, o daemon tenta direto e, com `EPERM`, chama
`pkexec /usr/lib/sparky/sparky-resources-helper nice <tid> <início> <valor>`.

| Camada | Regra |
|---|---|
| polkit | ação `org.sparky.resources.nice`: `allow_active=yes`, `allow_inactive=no`, `allow_any=no`; nunca pede senha |
| helper | só o verbo `nice`, valor de 0 a 19, tarefa > 1, dono real e efetivo igual a `PKEXEC_UID` (≠ 0), início da tarefa igual ao informado; confere o valor depois de escrever |
| daemon | só restaura valores que ele mesmo leu antes do ajuste; `pkexec` com limite de 5 s |

O polkit 128 trata processos de `user@.service` como parte da sessão ativa,
então `allow_active` vale para o serviço `--user`. Para o `pkexec` funcionar,
a unit deixou de usar `NoNewPrivileges=yes`; o risco é baixo, porque o
processo é do próprio usuário, que já pode chamar o `pkexec`.

Na validação do 0.32.0-2, o mesmo ajuste de afinidade no `steamwebhelper`
era aplicado e revertido a cada 2 a 4 minutos. Agora uma reversão por falta de
melhora deixa o processo em pausa por 10 min, dobrando a cada nova reversão
até 1 h; o planejador passa ao próximo consumidor ou não age. Um ajuste mantido
perdoa as reversões, e a reaplicação aparece no registro de decisões.

## Rede neural: variação, contexto e continuidade

No 0.32.0-5 instalado, as 21 primeiras rodadas de treino foram todas recusadas.
A rede errava de 2 a 4 vezes mais que a estatística, e a curva por rodada
ficava plana. Causas encontradas no código:

- toda rodada recusada era descartada, e a seguinte recomeçava dos mesmos
  pesos iniciais;
- a rede previa o valor absoluto, então precisava aprender sozinha que o
  próximo valor é quase igual ao atual;
- o contexto reconhecido (jogo, compilação, gravação) não entrava no modelo.

Mudanças:

| Ponto | Antes | Agora |
|---|---|---|
| Alvo | valor absoluto | variação em relação ao valor atual |
| Modelo inicial | saída aleatória | camada de saída zerada, que prevê "nada muda" |
| Arquitetura | GRU com uma camada linear de saída | híbrido MLP + GRU: a GRU lê a janela de métricas e o MLP (camada oculta ReLU de 32) combina o resumo dela com as 9 atividades do instante atual |
| Rodada recusada | descartada | a próxima rodada continua dela; apagar o aprendizado também a descarta |
| Parâmetros | 5.166 | 6.510 |
| Tela de coleta | "coletadas / mínimo" | "coletadas / janela · mín. 600"; a janela é de 7.200 amostras e a coleta continua nela |

O critério de promoção não mudou: o modelo só entra se errar pelo menos 5%
menos que a estatística nos 30% mais recentes.

Traço novo de 20 min (600 linhas a cada 2 s), com compilação no começo e o
resto quase ocioso. Erro médio absoluto (`--example neural_eval`), média das
14 previsões (7 métricas × 10 s e 60 s):

| Versão | GRU | Holt | Persistência |
|---|---|---|---|
| Valor absoluto, saída aleatória | 0,968 | 0,099 | 0,101 |
| Variação, saída aleatória | 0,813 | 0,099 | 0,101 |
| Variação, saída zerada, só GRU com contexto na entrada | 0,477 | 0,099 | 0,101 |
| Híbrido MLP + GRU (versão do serviço) | 0,174 | 0,099 | 0,101 |

O erro caiu de 0,968 para 0,174, mas a rede continua atrás da estatística
neste traço, que tem treino com a carga da compilação e teste ocioso. O
híbrido passou a seguir o planejamento (decisão 3, MLP + GRU). O MLP
classificador usado só na avaliação da fase 4 foi removido, porque o MLP
agora faz parte do modelo do serviço. Com 20 min e uma única mudança de regime, ainda não há base para
concluir a utilidade neural. QG13 continua **inconclusivo** e depende das
rodadas reais, com a janela de até 4 horas.

## Persistência do aprendizado e diagnóstico por contexto

No 0.32.0-6, reiniciar o PC apagava o aprendizado: só um modelo aprovado ia
para o disco, e nenhum tinha sido aprovado. O candidato em andamento, a coleta
e o histórico de rodadas ficavam só na memória (fase 5 incompleta).

Agora vão para `~/.local/state/sparky/resources`, no mesmo formato de
checkpoint (checksum, escrita atômica, cópia anterior como reserva e vínculo
com o hardware):

| Arquivo | Conteúdo | Quando grava |
|---|---|---|
| `candidate.ckpt` | candidato recusado de onde a próxima rodada continua | fim de cada rodada; apagado quando um modelo é aprovado |
| `rounds.ckpt` | número de rodadas e as últimas 16 do gráfico | fim de cada rodada |
| `history.ckpt` | coleta: até 7.200 amostras de métricas agregadas e contexto, cerca de 260 KB, sem nomes de processos | a cada 5 min |

Um reinício perde no máximo 5 min de coleta. Ao voltar, a coleta antiga é
encaixada 10 min antes da nova, para que nenhum exemplo de treino ligue dados
de antes e depois do reinício. "Apagar o que foi aprendido" remove os três
arquivos, além do modelo aprovado.

A média de uma rodada mistura desktop parado com os minutos de jogo, então
uma vantagem da rede no jogo pode sumir na média. Cada rodada agora grava no
journal o erro da rede e da estatística por grupo, métrica e horizonte, com a
contagem de previsões:

| Grupo | Regra |
|---|---|
| desktop | sem jogo, compilação, gravação ou pressão crítica |
| entrada | primeiros 60 s com o contexto de jogo |
| jogo | jogo depois dos 60 s |
| outros | compilação, gravação ou pressão crítica sem jogo |

```sh
journalctl --user -u sparky-resources | grep diagnóstico
```

O cálculo usa a mesma passada da validação, sem custo extra. A margem de
promoção continua em 5% sobre a média geral.

## Unidades mortas, melhor candidato e regularização

O diagnóstico por contexto do 0.32.0-7 mostrou a rede prevendo saltos de GPU
e VRAM que não aconteciam durante a compilação (erro 15,67 contra 1,20) e
variações onde a métrica era sempre zero. A causa estava no híbrido: depois da
primeira rodada, só os 14 vieses da saída mudavam. As 32 unidades ReLU do MLP
tinham morrido, e a rede virou uma constante por métrica.

Mudanças:

| Ponto | Antes | Agora |
|---|---|---|
| Camada oculta do MLP | ReLU | tanh, sem região sem gradiente |
| Candidato guardado | o último | o que erra menos nos mesmos dados, entre o novo e o anterior |
| Saída | livre | encolhida 5% a cada passo, voltando para "nada muda" onde não há padrão |
| Taxa de aprendizado | 0,003 | 0,001 |
| Modelos salvos | vinculados ao hardware | vinculados ao hardware e à revisão 2 da rede; o candidato com unidades mortas é ignorado |

Medição com `--example rounds_eval` sobre a coleta real do serviço (2.400
amostras com contexto, incluindo jogo e compilação). Metade da coleta no
início e o resto chegando em 6 rodadas, como na janela do serviço:

| Rodada | Rede antes (tanh, sem regularização) | Rede agora | Estatística |
|---|---|---|---|
| 1 | 2,54 | 2,38 | 2,29 |
| 2 | 3,28 | 2,58 | 2,45 |
| 3 | 2,85 | 2,19 | 2,07 |
| 4 | 1,66 | 1,06 | 0,80 |
| 5 | 1,24 | 0,74 | 0,64 |
| 6 | 1,08 | 0,54 | 0,50 |

Na CPU em 10 s, que é a métrica em que o gerenciador age, a rede passou a
ganhar da estatística em várias rodadas: no jogo da rodada 3 (1,87 contra
2,11) e no desktop das rodadas 3 a 6 (por exemplo, 1,94 contra 2,16). Na
compilação sem jogo, ela ainda perde (1,80 contra 0,54), mas o erro caiu
pela metade. A média geral continua de 4% a 8% acima da estatística, abaixo
dos 5% de vantagem que a promoção exige. QG13 segue inconclusivo.

## Plano B: a rede corrige a estatística

No 0.32.0-8, a rede funcionava, mas ficava de 15% a 25% acima da estatística:
ela competia com a estatística sem enxergá-la. No plano B, a rede aprende com
os erros da estatística:

| Ponto | Antes | Agora |
|---|---|---|
| Alvo do treino | variação em relação ao valor atual | erro da estatística (valor real menos a previsão do Holt) |
| Previsão final | valor atual + saída da rede | previsão da estatística + correção da rede |
| Ponto de partida | "nada muda" | igual à estatística (saída zerada) |
| Entrada do MLP | 9 atividades | 9 atividades e as 14 previsões da estatística em relação ao valor atual |
| Parâmetros | 6.510 | 6.958 |
| Regularização da saída | 5% por passo | 10% por passo |
| Revisão dos modelos salvos | 2 | 3 |

O cálculo do Holt do treino e da validação fica num único módulo
(`application/reference.rs`). Um teste garante que ele produz os mesmos
números do `Baseline` que o serviço usa ao vivo.

Medição com `--example rounds_eval` sobre a coleta real do serviço (5.388
amostras, sendo metade no início e o resto chegando em 6 rodadas):

| Rodada | 0.32.0-8 | Plano B | Estatística | CPU 10 s: plano B / estatística |
|---|---|---|---|---|
| 1 | 0,95 | 0,81 | 0,80 | 2,76 / 2,68 |
| 2 | 0,98 | 0,81 | 0,79 | 4,37 / 4,23 |
| 3 | 0,91 | 0,78 | 0,78 | 2,19 / 2,30 |
| 4 | 0,59 | 0,50 | 0,50 | 0,84 / 0,88 |
| 5 | 0,42 | 0,36 | 0,36 | 0,65 / 0,67 |
| 6 | 0,33 | 0,29 | 0,30 | 0,60 / 0,63 |

Da rodada 3 em diante, a rede ganha da estatística na CPU em 10 s em todos os
grupos (desktop, entrada no jogo e compilação) e empata na média geral. Um
piso que usava a estatística pura como candidato mínimo foi testado e
descartado: deixava a rede sempre igual à estatística e impedia o aprendizado
de se acumular entre rodadas.

A configuração D passa a ser "estatística + correção neural". O ganho de D
sobre C é exatamente o que a correção acrescenta. A promoção continua
exigindo 5% de vantagem na média geral, e QG13 segue inconclusivo.

## Erros recentes da estatística e migração do que foi aprendido

O 0.32.0-9 descartava o candidato do 0.32.0-8, que guardava o que a rede tinha
aprendido sobre o hardware do usuário. Ele não chegou a ser instalado. O
0.32.0-10 mantém a fórmula do plano B:

```
previsão da rede = previsão da estatística + correção
erro da rede     = previsão da rede − realidade
```

Os pesos continuam aprendendo com o erro da própria rede. As mudanças são:

| Ponto | 0.32.0-9 | 0.32.0-10 |
|---|---|---|
| Entrada do MLP | 9 atividades e 14 previsões da estatística | as mesmas e mais os 14 erros recentes da estatística (previsão feita 10 s e 60 s atrás contra o valor de agora) |
| Candidato do 0.32.0-8 (revisão 2) | ignorado | migrado: GRU e MLP copiados como estão, ligações das entradas novas em zero, camada de saída recomeçando |
| Parâmetros | 6.958 | 7.406 |
| Revisão dos modelos salvos | 3 | 4 |

A camada de saída recomeça porque mudou de significado: no 0.32.0-8 ela dava
a variação em relação ao valor atual, e agora dá a correção da estatística.
Os outros cerca de 6.500 parâmetros, onde fica o que a rede aprendeu sobre os
padrões do hardware, são mantidos. O serviço ao vivo guarda os últimos 90 s
de amostras e previsões para calcular os erros recentes, com a mesma função
usada no treino.

Medição com `--example rounds_eval` sobre a coleta real (7.200 amostras) e o
candidato do 0.32.0-8 que estava no disco:

| Ponto de partida | Rodada 1: rede / estatística | Rodadas 2 a 6 |
|---|---|---|
| Rede do zero | 1,02 / 0,63 | empata |
| Candidato migrado inteiro | 0,72 / 0,63 | empata |
| Candidato migrado, saída recomeçando (escolhido) | 0,63 / 0,63 | empata |

Nesta janela, quase toda de uso calmo, a rede empata com a estatística em
todas as rodadas. QG13 segue inconclusivo.

## Validação do treino em fatias

A avaliação do fim da rodada compara até três modelos: o novo, o candidato
anterior e o ativo. Ela roda na thread da política e do watchdog, então guarda
onde parou e confere o prazo a cada amostra. A preparação dos dados é feita uma
vez, no começo da fatia seguinte ao fim do treino.

Medido em 2026-12-14 em release, com 7.200 amostras sintéticas:

| Medida | Antes | Depois |
|---|---|---|
| Fatia com a avaliação (p50) | 226 ms | 40,0 ms |
| Fatia com a avaliação (máximo) | 259 ms | 40,0 ms |
| Maior atraso do aprendizado num ciclo | 259 ms | 41,4 ms |

Gravar o histórico ou um modelo em disco levou cerca de 5 ms (p50) e no máximo
31 ms. Essa gravação é feita depois da fatia e fica fora do prazo de 40 ms.

Reprodução: `cargo run -p sparky-resources --release --example slice_cost <pasta vazia>`.
