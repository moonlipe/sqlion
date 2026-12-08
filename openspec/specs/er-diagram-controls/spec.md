# er-diagram-controls Specification

## Purpose

Adiciona controles interativos de navegação e organização ao diagrama ER (zoom, ajuste à tela, auto-layout e filtro de tabelas) e cards de entidade com hierarquia visual clara para chaves primárias e estrangeiras.

## Requirements

### Requirement: Barra de controles flutuante no diagrama ER
A aba de diagrama ER SHALL oferecer controles interativos para zoom (`-`, percentual atual, `+`, além de zoom com roda do mouse), `Ajustar à tela` (Fit to Screen), `Auto-layout` (reorganizar as tabelas sem sobreposição) e um campo de `Filtrar tabelas` para destacar ou filtrar entidades visíveis.

#### Scenario: Zoom e ajustar à tela
- **WHEN** o usuário aplica zoom no diagrama ER e depois aciona `Ajustar à tela`
- **THEN** o nível de zoom e o deslocamento se ajustam para enquadrar todas as tabelas visíveis na área do canvas

#### Scenario: Auto-layout após mover tabelas
- **WHEN** o usuário arrasta tabelas para posições bagunçadas e aciona `Auto-layout`
- **THEN** as tabelas são reposicionadas em grade limpa sem sobreposição

#### Scenario: Filtrar tabelas no diagrama
- **WHEN** o usuário digita parte do nome de uma tabela no filtro do diagrama ER
- **THEN** apenas as tabelas correspondentes (e suas relações entre si) permanecem em foco no canvas

### Requirement: Cards de entidade com badges PK e FK
Cada tabela no diagrama ER SHALL ser exibida como um card com cabeçalho destacado, colunas alinhadas (nome à esquerda, tipo à direita) e distintivos visuais claros para `PK` e `FK`.

#### Scenario: Visualizar chaves na tabela
- **WHEN** o diagrama ER exibe uma tabela com chave primária e chave estrangeira
- **THEN** as colunas PK e FK exibem badges distintos em cor e contraste legíveis
