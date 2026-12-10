## Problema e resultado

Descreva o comportamento anterior, a mudança e o resultado esperado.

## Validação

Liste os comandos executados, resultados e eventuais verificações manuais pendentes.
Para correções, informe qual teste reproduziu o problema antes da mudança.
Para SemVer, explique o impacto e a versão escolhida, ou por que não há mudança de versão.

## Checklist do projeto

- [ ] Escopo e branch: usei uma branch própria e mantive as mudanças no escopo solicitado.
- [ ] SRP e DIP: responsabilidades claras, funções pequenas, dependências invertidas e nenhuma abstração prematura.
- [ ] Código e erros: respeitei o limite de arquivos, evitei ifs aninhados e duplicação, tratei falhas esperadas e não acrescentei comentários sem autorização.
- [ ] Testes: adicionei cobertura dos comportamentos relevantes e regressões aplicáveis, com evidência de TDD, sem novos warnings.
- [ ] Versão e pacotes: avaliei SemVer, compatibilidade, lockfile, manifests e formatos de pacote afetados.
- [ ] Sessão gráfica: não executei operações disruptivas sem autorização e identifiquei validações gráficas ou PAM ainda pendentes.
- [ ] Segurança: segui o `ci/SECURITY-GATE.md`, sem código malicioso, coleta ou envio de dados, credenciais, telemetria ou comunicação externa sem justificativa; alterações sensíveis aguardam o label `seguranca-revisada` aplicado por um mantenedor.
