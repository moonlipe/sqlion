# Design

## Context

Veja `proposal.md` para a motivação. Estado atual observado no código:

- `src/store.rs`: `Prefs` já possui `confirm_exit: bool` (linha 53, padrão `false`) e `history_page: usize` (linha 43, padrão `200`), mas **nenhum dos dois** tem controle na UI de Preferências; além disso, `confirm_exit` nunca é lido no fluxo de fechamento (`src/app.rs`).
- `src/tabs.rs` (linha 802): o editor SQL lê `sh.store.prefs.font_size` diretamente.
- `src/grid.rs`: o grid de resultados herda o tamanho de fonte global aplicado por `theme::apply(ctx, dark, font_size)` em `src/app.rs` (linhas 137 e 1914).
- Esta change constrói sobre a estrutura de 5 abas + cards + busca global introduzida em `redesign-ui-and-keyboard-navigation`.

## Goals / Non-Goals

**Goals:**
- Tornar a aba `Geral` 100% funcional e completa (confirmação ao sair real, fontes independentes para UI/Editor/Grid e paginação do histórico).
- Estruturar os cards e o modelo `Prefs` das outras 4 abas (`Editor SQL`, `Execução & Grid`, `Conexões`, `Atalhos`) para que as próximas 4 changes do backlog adicionem apenas campos e comportamentos sem retrabalho de layout.

**Non-Goals:**
- Implementar nesta change as novas funcionalidades de `Editor SQL` (word wrap, indentação), `Execução & Grid` (formatadores de data/número, auto-fetch), `Conexões` (connect timeout, keep-alive) ou `Atalhos` editáveis — cada uma será tratada em sua própria change do backlog.

## Decisions

1. **Fontes independentes (`editor_font_size` e `grid_font_size`)**:
   - Adicionar `#[serde(default)] pub editor_font_size: Option<f32>` e `#[serde(default)] pub grid_font_size: Option<f32>` em `Prefs` (`src/store.rs`), com helpers `Prefs::effective_editor_font_size(&self) -> f32` e `Prefs::effective_grid_font_size(&self) -> f32` que retornam `self.font_size` quando `None`.
   - Na UI (card *Tipografia* em `Geral`), mostrar 3 sliders (Interface, Editor SQL, Grid de Resultados) e um botão discreto "Igualar à interface" (que zera os `Option` para `None`).
   - Em `src/tabs.rs`, o editor SQL passa a usar `sh.store.prefs.effective_editor_font_size()` na construção do `FontId::monospace(...)` e do layout de sintaxe.
   - Em `src/grid.rs`, aplicar `ui.style_mut().text_styles` (ou `FontId` explícito para cabeçalhos e células) usando `grid_font_size`, ajustando a altura de linha proporcionalmente (`(grid_font_size * 1.65).max(20.0)`) para não cortar texto em fontes maiores.
   - *Alternativa descartada:* usar `f32` obrigatório com valor fixo `14.0` — quebraria quem já aumentou `font_size` no `workspace.json` antigo (o editor voltaria para 14 px em vez de acompanhar o `font_size` escolhido).

2. **Confirmação ao sair (`confirm_exit`)**:
   - Adicionar `Dialog::ConfirmExit` em `src/dialogs.rs` (usando `win()`, `Esc` para cancelar, `Enter` ou botão "Sair" para confirmar) e uma flag `allow_close: bool` em `App`.
   - Interceptar `ctx.input(|i| i.viewport().close_requested())` em `App::update()`: se `self.sh.store.prefs.confirm_exit && !self.allow_close`, chamar `ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose)` e abrir `Dialog::ConfirmExit`.
   - No menu `Arquivo › Sair`, seguir o mesmo fluxo (se `confirm_exit`, abre `Dialog::ConfirmExit`; senão fecha direto). Ao confirmar em `Dialog::ConfirmExit`, setar `allow_close = true` e enviar `ViewportCommand::Close`.

3. **Estrutura semi-pronta das demais 4 abas**:
   - Padronizar na aba `Geral` os cards: *Aparência & Estilo*, *Tipografia*, *Sessão & Histórico* (com `restore_tabs`, `history_days`, `history_page`, `confirm_exit`) e *Arquivos & Scripts* (`scripts_dir`).
   - Garantir que cada uma das outras 4 abas tenha sua função dedicada (`prefs_tab_editor`, `prefs_tab_exec_grid`, `prefs_tab_connections`, `prefs_tab_shortcuts`) e entradas registradas no índice da busca global, facilitando a adição incremental das próximas 4 changes.

## Risks / Trade-offs

- [Altura fixa de linha no `grid.rs` pode cortar fontes de 20-22 px] → Derivar a altura da linha da célula a partir de `effective_grid_font_size()` e cobrir com teste unitário.
- [Interceptação de `close_requested()` pode travar saída em testes headless ou `--screenshot`] → Só interceptar quando `prefs.confirm_exit` for `true` (padrão é `false`), e permitir saída imediata quando `allow_close` for `true`.

## Migration Plan

`editor_font_size` e `grid_font_size` usam `#[serde(default)]` (`None`), acompanhando automaticamente o `font_size` existente em `workspace.json`. `confirm_exit` e `history_page` já existem em `Prefs`. Nenhuma migração manual necessária.
