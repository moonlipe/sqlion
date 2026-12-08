# Proposal

## Why

Após a reorganização visual da janela de Preferências (5 abas com cards e busca global), o próximo passo para aproximar o Sqlion da amplitude de configuração do DBeaver é evoluir as opções funcionais por domínio de forma incremental. Esta change foca na aba **Geral** — expondo opções já existentes no modelo mas ocultas na UI e adicionando controles independentes de fonte — enquanto deixa a estrutura de cards das outras 4 abas (`Editor SQL`, `Execução & Grid`, `Conexões`, `Atalhos`) preparada para as próximas changes do backlog.

## What Changes

- **Aba `Geral` completa**:
  - Expor **Confirmar ao sair** (`confirm_exit`, já presente em `Prefs`, porém sem controle na UI e sem diálogo/fluxo conectado se aplicável).
  - **Tamanhos de fonte independentes**: além do tamanho de fonte geral da interface (`font_size`), permitir configurar separadamente a fonte do **Editor SQL** (`editor_font_size`) e do **Grid de Resultados** (`grid_font_size`), aplicados em tempo real nas respectivas áreas.
  - Expor **Itens por página no Histórico** (`history_page`, já existente em `Prefs`) junto de **Dias de histórico** (`history_days`) no card de Histórico & Sessão.
  - Consolidar nos cards de `Geral` as opções existentes (Tema claro/escuro, Estilo visual, Restaurar abas da última sessão, Pasta padrão de scripts).
- **Base "semi-pronta" para as demais 4 abas (backlog)**:
  - Manter `Editor SQL`, `Execução & Grid`, `Conexões` e `Atalhos` organizadas com cards estruturados e os campos atuais alocados, deixando pontos de extensão claros no modelo `Prefs` (`#[serde(default)]`) e na UI para as próximas 4 changes:
    1. *Editor SQL* (indentação/tab, word wrap, comportamento de execução de script)
    2. *Execução & Grid* (formatação de data/número, cópia com cabeçalho, auto-fetch)
    3. *Conexões* (segurança por ambiente, connect timeout, keep-alive)
    4. *Atalhos* (customização de keybindings e detecção de conflitos)

## Capabilities

### New Capabilities
- `general-preferences`: configurações completas da aba Geral (confirmação ao sair, fontes independentes para interface, editor SQL e grid de resultados, paginação do histórico) e preparação estrutural dos cards das demais 4 abas (`Editor SQL`, `Execução & Grid`, `Conexões`, `Atalhos`) para o backlog incremental.

### Modified Capabilities

(nenhuma)

## Impact

- `src/store.rs`: novos campos em `Prefs` (`editor_font_size`, `grid_font_size` com `#[serde(default)]` mantendo compatibilidade com `workspace.json` antigo).
- `src/dialogs.rs`: cards da aba `Geral` e estrutura preparada nas demais 4 abas.
- `src/tabs.rs`, `src/grid.rs`, `src/app.rs`: aplicação efetiva de `editor_font_size`, `grid_font_size` e `confirm_exit`.
