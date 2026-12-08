# Proposal

## Why

A interface atual do Sqlion tem atritos importantes de usabilidade no dia a dia: modais que não fecham com `Esc`, redimensionamento limitado por âncora/pivot, o diálogo de variáveis/parâmetros (`Params`) abrindo sem foco e sem envio por `Ctrl+Enter`, e uma tela de Preferências em lista vertical única que não escala bem. Além disso, o visual geral está apagado frente aos dois design systems definidos em `stitch_sqlion_desktop_ui/` (**Modern Clean** padrão e **Glass / Frutiger Aero** opcional).

## What Changes

- **Sistema de Tema Dual (`Modern Clean` e `Glass / Frutiger Aero`)**: manter Claro/Escuro e adicionar o preset de estilo visual (`Modern` padrão vs `Aero` com superfícies translúcidas, bordas especulares e gradientes sutis), seguindo os tokens de `stitch_sqlion_desktop_ui/sqlion_design_system.md` e `sqlion_glass_frutiger_aero_design_system.md`.
- **Navegação por teclado e redimensionamento livre dos modais**:
  - `Esc` fecha qualquer modal aberto (respeitando popups/ComboBox ativos e executando a limpeza de cancelamento).
  - `win()` com redimensionamento verdadeiramente livre (removendo o travamento do pivot central no resize e garantindo `ScrollArea` / tamanhos mínimos adequados).
  - Foco inicial automático e ordem de `Tab` consistente nos diálogos de entrada.
- **Modal de Variáveis/Parâmetros (`Vincular parâmetros`)**:
  - Inicia focado no primeiro campo, seleciona todo o texto ao iniciar, clicar ou navegar via `Tab`, e confirma/executa a query com `Ctrl+Enter`.
- **Nova tela de Preferências (5 abas superiores + cards + busca global)**:
  - 5 abas fixas no topo (`Geral`, `Editor SQL`, `Execução & Grid`, `Conexões`, `Atalhos` — absorvendo a referência pesquisável de atalhos).
  - Opções organizadas em cards de seção dentro de cada aba.
  - Barra de busca global no topo filtrando configurações entre todas as abas.
- **Redesenho visual dos modais e workspace principal**:
  - Modais `Nova/Editar Conexão` e `Exportar dados` (incluindo prévia ao vivo compacta) reorganizados em cards de seção e rodapé padronizado com status e atalhos.
  - Barra de ferramentas superior com agrupamento/hierarquia visual mais clara, navegador com maior contraste entre projetos/conexões e aba `ER Diagram` com cards estilizados, zoom, `Fit to Screen`, auto-layout e filtro de tabelas.

## Capabilities

### New Capabilities
- `modal-keyboard-navigation`: fechamento global de modais com `Esc`, foco inicial automático, seleção total no foco e envio por `Ctrl+Enter` no modal de parâmetros.
- `preferences-ui`: tela de Preferências com 5 abas superiores, cards de seção, busca global e aba integrada de Atalhos.
- `theme-presets`: suporte ao preset de estilo visual (`Modern Clean` padrão vs `Glass / Frutiger Aero`) combinado com os modos claro e escuro.
- `er-diagram-controls`: controles interativos no diagrama ER (zoom, ajuste à tela, auto-layout e filtro de tabelas) e cards de entidade estilizados.
- `data-export-preview`: prévia ao vivo compacta e seleção em pílulas/cards no modal de exportação de dados.

### Modified Capabilities
- `window-behavior`: atualização do comportamento de redimensionamento livre dos diálogos e do agrupamento visual da barra de ferramentas.

## Impact

- `src/theme.rs`, `src/icons.rs`, `src/store.rs`: paletas Modern/Aero, campo `ui_style` em `Prefs` (com `#[serde(default)]`).
- `src/dialogs.rs`, `src/bundle_dialogs.rs`: `win()` com resize livre, tratamento global de `Esc`, `Dialog::Params` com foco/seleção/`Ctrl+Enter`, nova `Dialog::Prefs` (5 abas + cards + busca), redesenho de `Dialog::Conn`, `Dialog::Export` (com prévia) e demais diálogos.
- `src/app.rs`, `src/tabs.rs`: barra de ferramentas agrupada, contraste do navegador e `ErTab` com controles de zoom/fit/auto-layout/filtro e cards estilizados.
- Referência visual: `stitch_sqlion_desktop_ui/`.
