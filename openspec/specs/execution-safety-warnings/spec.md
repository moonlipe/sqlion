# execution-safety-warnings Specification

## Purpose

Fornece avisos claros ao usuário quando configura parâmetros de execução de alto impacto, alertando sobre consumo de memória e lentidão em blocos grandes de linhas e sobre cancelamento automático por tempo limite.

## Requirements

### Requirement: Aviso de memória e lentidão para linhas por consulta acima de 200
Quando `Linhas por página de resultado` (`max_rows`) estiver configurada para um valor estritamente maior que `200`, a interface de Preferências SHALL exibir um aviso destacado informando que valores maiores aumentam o consumo de memória e podem causar lentidão.

#### Scenario: Valor acima de 200
- **WHEN** o usuário define `Linhas por página de resultado` para `500`
- **THEN** é exibido um aviso destacado alertando sobre maior uso de memória e possível lentidão

#### Scenario: Valor até 200
- **WHEN** `Linhas por página de resultado` está em `200` ou menos
- **THEN** o aviso de memória e lentidão não é exibido

### Requirement: Notificação ao alterar o tempo limite de consulta
Sempre que o usuário alterar `Tempo limite das consultas` (`query_timeout_secs`) em Preferências, o aplicativo SHALL exibir uma notificação inline destacada explicando claramente que esse limite cancela automaticamente a execução da consulta ao ser ultrapassado.

#### Scenario: Alterar tempo limite para valor positivo
- **WHEN** o usuário altera `Tempo limite das consultas` de `0` para `30` s
- **THEN** o aplicativo exibe aviso inline destacado informando que a execução da query será cancelada automaticamente se ultrapassar `30 s`

#### Scenario: Alterar tempo limite para zero
- **WHEN** o usuário altera `Tempo limite das consultas` para `0` s
- **THEN** o aplicativo exibe aviso inline destacado informando que o cancelamento automático por tempo limite foi desativado (sem limite)
