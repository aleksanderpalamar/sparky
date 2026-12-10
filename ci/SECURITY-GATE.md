# Security Quality Gate — Integridade e proteção de dados

Esta regra é rigorosa e tem como objetivo garantir a segurança e a integridade do código-fonte, sendo obrigatória para todos os Pull Requests, independentemente de serem novas funcionalidades, correções de bugs, refatorações ou atualizações de dependências.

Todo Pull Request deverá ser submetido a uma auditoria de segurança, sendo automaticamente reprovado caso seja identificado:

- Código malicioso de qualquer natureza.
- Coleta, armazenamento ou transmissão não autorizada de dados do usuário.
- Exfiltração de informações, credenciais, tokens, senhas ou chaves criptográficas.
- Telemetria não autorizada.
- Backdoors ou mecanismos de acesso não autorizado.
- Execução de comandos ou processos sem autorização.
- Comunicação externa sem finalidade legítima e devidamente justificada.
- Código ofuscado cuja finalidade não possa ser auditada.
- Dependências comprometidas, maliciosas ou com vulnerabilidades críticas não mitigadas.
- Alterações que enfraqueçam ou contornem os mecanismos de segurança existentes.
- Acesso indevido a arquivos, dispositivos, processos ou recursos do sistema operacional.

## Critérios obrigatórios de validação

- Análise estática de segurança (SAST).
- Análise de dependências e vulnerabilidades (SCA).
- Detecção de credenciais e informações sensíveis (Secret Scanning).
- Auditoria das alterações introduzidas pelo Pull Request.
- Verificação de permissões e comunicações externas.
- Testes de segurança e de regressão, quando aplicáveis.
- Revisão humana obrigatória para alterações consideradas sensíveis.

## Política de aprovação

- Tolerância zero para código malicioso.
- Tolerância zero para coleta ou transmissão não autorizada de dados.
- Na presença de comportamento suspeito não esclarecido, o Pull Request deverá permanecer bloqueado.
- A ausência ou falha de uma verificação obrigatória deverá impedir o merge.
- Nenhum desenvolvedor, agente de IA ou automação poderá ignorar, desabilitar ou contornar este Quality Gate.
- A aprovação funcional do código não substitui a aprovação de segurança.

**A segurança, a privacidade e a integridade dos dados do usuário são requisitos inegociáveis do projeto.**

## Implementação

O job **Segurança** do `.github/workflows/quality-gate.yml` é dependência do check
obrigatório **Quality Gate**. Falha, cancelamento ou ausência do job impedem o merge.

| Critério | Verificação |
|---|---|
| SAST | CodeQL v4.39.6 para Rust, Python e Actions, fixado por commit. Resultados com severidade de segurança 4.0 ou maior, ou nível `error`, reprovam (`python3 -m ci.security sarif`). |
| SCA | cargo-deny 0.22.3 com `deny.toml`: vulnerabilidades e crates retirados reprovam; só o índice do crates.io e o git do Smithay são origens aceitas. |
| Secret Scanning | gitleaks 8.30.1 em todo o histórico do repositório. |
| Auditoria das alterações | `ci/security`: analisa as linhas adicionadas e os arquivos alterados. |
| Permissões e comunicações externas | Regras de workflow e de comunicação externa da auditoria. |
| Testes | `ci/tests/test_security_*.py`, executados no job de convenções. |
| Revisão humana | Label `seguranca-revisada`, aplicado por um mantenedor depois do último push. |

### Bloqueios automáticos

Chave privada no código; acesso a `~/.ssh`, `~/.gnupg`, `/etc/shadow`, `.netrc`,
credenciais de nuvem ou perfis de navegador; download executado direto no shell;
conteúdo codificado longo (base64 ou bytes escapados); endpoints de telemetria de
terceiros; verificação TLS desativada; action sem SHA fixo; `continue-on-error: true`,
`pull_request_target` ou `write-all` em workflows; remoção do job de segurança.

### Alterações sensíveis

Exigem o label `seguranca-revisada`: comunicação externa, execução de comandos,
código `unsafe`, acesso a `/dev`, `/etc`, systemd, polkit ou udev, menções a senhas,
tokens, chaveiros ou telemetria, permissão de escrita em workflows, e qualquer
alteração em `.github/`, `ci/`, `packaging/`, `Cargo.toml`, `Cargo.lock`, `build.rs`,
`deny.toml`, `CLAUDE.md` e arquivos `.service`, `.rules`, `.policy`, `.install` ou
`.desktop`.

O label só vale se for aplicado depois do último push do PR. Um push novo invalida a
revisão anterior: remova e aplique o label de novo após revisar as mudanças. Agentes
de IA e automações nunca aplicam esse label.

### Integridade do auditor

Em PRs, a auditoria roda com o código de `ci/` da base do PR, e não com o código
proposto. Assim, um PR não consegue alterar o próprio auditor para se aprovar. As
mudanças em `ci/` passam a valer depois do merge.
