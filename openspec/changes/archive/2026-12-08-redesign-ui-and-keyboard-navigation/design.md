# Design

## Context

Veja `proposal.md` para a motivação. Estado atual observado no código:

- `src/theme.rs`: `pal(dark: bool)` e `apply(ctx, dark, size)` atendem apenas Claro/Escuro em um único estilo plano. Os tokens de referência para **Modern Clean** (`#111319`/`#5B9CFF`/`#F0A830`) e **Glass / Frutiger Aero** (`#081425`/`#2FA4FF`/`#F0A830`) estão documentados em `stitch_sqlion_desktop_ui/sqlion_design_system.md` e `sqlion_glass_frutiger_aero_design_system.md`.
- `src/dialogs.rs`:
  - `win()` (linha 1219) usa `.default_pos(center).pivot(Align2::CENTER_CENTER).resizable(true)` sem `default_size`/`min_size` e sem `ScrollArea` uniforme, fazendo o redimensionamento travar na largura natural do `Grid` e crescer de forma simétrica pouco intuitiva.
  - Nenhum diálogo trata `Key::Escape` de forma centralizada.
  - `Dialog::Params` (linhas 476-518) não foca o primeiro `TextEdit` na abertura, não seleciona o texto ao ganhar foco e só confirma no clique de "OK".
  - `Dialog::Prefs` (linhas 926-1010) empilha todas as ~23 opções numa lista vertical única; `Dialog::Shortcuts` fica isolado.
  - `Dialog::Conn` e `Dialog::Export` usam um único `Grid` plano sem agrupamento em cards e sem prévia na exportação.
- `src/app.rs`: `toolbar()` (linhas 909-1031) e `navigator()` (linhas 1204-1244) funcionam, mas com pouca diferenciação visual entre grupos de botões e hierarquia de projetos/conexões.
- `src/tabs.rs`: `ErTab` (linhas 1829-1960) desenha caixas fixas de 220 px e linhas ortogonais com pan/drag, mas sem zoom, `Fit to Screen`, `Auto-layout` ou filtro de tabelas.

## Goals / Non-Goals

**Goals:**
- Unificar o estilo visual em torno de `Palette` + `UiStyle` (`Modern` | `Aero`) e helpers reutilizáveis (`section_card`, `win_sized`, `dialog_footer`) sem introduzir dependências externas.
- Garantir ergonomia de teclado previsível em todos os modais (`Esc`, foco inicial, seleção total e `Ctrl+Enter` em `Params`).
- Reorganizar Preferências (5 abas + cards + busca global), Conexão, Exportação (com prévia ao vivo), barra de ferramentas, navegador e ER Diagram mantendo 100% das funcionalidades existentes.

**Non-Goals:**
- Adicionar novas chaves funcionais estilo DBeaver em `Prefs` (como fontes independentes ou atalhos editáveis) — fica na change `expand-general-preferences` e no backlog subsequente.
- Reescrever a interface fora do `egui` ou adicionar fontes TTF customizadas externas pesadas (mantemos as fontes atuais do `egui`/`theme.rs` com ajustes de escala/contraste).
- Exportação de imagem PNG/SVG do diagrama ER (mantemos o foco nos controles interativos de visualização: zoom, fit, auto-layout e filtro).

## Decisions

1. **Tema Dual (`UiStyle::Modern | UiStyle::Aero`)**:
   - Adicionar `#[derive(Default)] pub enum UiStyle { #[default] Modern, Aero }` e `#[serde(default)] pub ui_style: UiStyle` em `Prefs` (`src/store.rs`).
   - Atualizar `theme::pal_for(dark, style)` (com `theme::pal(dark)` delegando para `Modern` para não quebrar testes existentes) e `theme::apply(ctx, dark, style, size)`.
   - No modo `Aero`, usar a paleta azul-noite (`#081425` / `#152031` / `#2FA4FF`) no escuro e azul-gelo (`#F9F9FF` / `#E7EEFF` / `#2FA4FF`) no claro, além de um helper visual em `icons.rs` que desenha borda especular superior de 1 px e preenchimento translúcido/gradiente sutil em cards, barras e botões primários.
   - *Alternativa descartada:* manter apenas um tema fixo Modern ou criar 4 enums separados — separar `dark: bool` e `ui_style: UiStyle` mantém o botão rápido Claro/Escuro na barra funcionando em ambos os estilos.

2. **Redimensionamento livre no `win()`**:
   - Em `dialogs.rs`, remover `.pivot(egui::Align2::CENTER_CENTER)` do `win()` e calcular `.default_pos(...)` a partir do centro menos metade de `default_size` (ex.: `win_sized(ctx, title, [w, h])`, com `win()` usando padrão `[520.0, 380.0]`), combinando `.resizable(true)`, `.min_size([260.0, 140.0])`, `.collapsible(false)` e `.constrain(true)`.
   - Envolver o corpo dos diálogos de formulário em `egui::ScrollArea::both().auto_shrink([false, false])` (com rodapé fixo fora do scroll quando aplicável) para que o usuário possa encolher a janela livremente abaixo da largura natural do conteúdo.
   - *Alternativa descartada:* manter `.pivot(CENTER_CENTER)` — no `egui`, o pivô central faz a janela deslocar ambos os lados ao arrastar uma borda e causa sensação de resistência no resize.

3. **Fechamento global com `Esc` sem quebrar popups**:
   - Em `App::show_dialog()`, antes de renderizar o diálogo, capturar se algum popup do `egui` estava aberto (`egui::Popup::is_any_open(ctx)` ou equivalente na API do `egui 0.36`).
   - Se `ctx.input(|i| i.key_pressed(egui::Key::Escape))` e nenhum popup estava aberto, marcar `cancel_by_esc = true`, fechar o modal (`keep = false`) e executar a limpeza específica do modal (em `Dialog::Params`, limpar `s.pending_params = None`).
   - *Alternativa descartada:* tratar `Esc` manualmente em cada um dos 27 braços do `match` — propenso a esquecimento em novos diálogos.

4. **Foco, seleção total e `Ctrl+Enter` em `Dialog::Params` (e foco inicial nos diálogos de entrada)**:
   - Adicionar um marcador de abertura (`dialog_just_opened: bool` em `App`, setado para `true` sempre que `self.dialog` passa a `Some(...)` ou troca de variante, e zerado após o primeiro frame).
   - Em `Dialog::Params`: no primeiro frame, chamar `first_resp.request_focus()`. Para cada `TextEdit` de parâmetro, se `resp.gained_focus()` (abertura programática, `Tab` ou clique inicial que move o foco), atualizar `egui::text_edit::TextEditState` com `CCursorRange::two(CCursor::new(0), CCursor::new(char_len))` e salvar via `state.store(ctx, resp.id)`.
   - Detectar `ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter))` dentro de `Dialog::Params` para acionar a mesma lógica do botão "OK".
   - Aplicar `request_focus()` no primeiro frame também nos diálogos de entrada curta (`Password`, `NewProject`, `OpenProject`, `RenameProject`, `RenameScript`, `Folder`).

5. **Preferências em 5 abas superiores + cards + busca global**:
   - Criar `enum PrefsTab { General, SqlEditor, ExecutionGrid, Connections, Shortcuts }` e campos `prefs_tab: PrefsTab`, `prefs_search: String` em `App`.
   - Helper `section_card(ui, title, add_contents)` usando `egui::Frame` com fundo de superfície elevada, borda sutil (`1px` especular no Aero) e `inner_margin` confortável.
   - Busca global: quando `prefs_search` não está vazio, filtrar um índice declarativo de metadados (aba, card, rótulo, palavras-chave) e renderizar os cards/itens correspondentes com um badge indicando a aba de origem; um botão `×` limpa a busca.
   - `Dialog::Shortcuts` passa a abrir `Dialog::Prefs` diretamente em `PrefsTab::Shortcuts` (evitando duplicação de UI).

6. **Prévia ao vivo em `Dialog::Export` e cards em `Dialog::Conn`**:
   - Em `Dialog::Export`, gerar a prévia reutilizando `crate::export::format_result` sobre um slice com até 5 linhas de `rows` (quando disponíveis em memória; se `rows` for `None`, mostrar um aviso curto de que a prévia completa depende da execução da consulta ou usar cabeçalho/amostra sintética).
   - Em `Dialog::Conn`, agrupar campos em 3 cards (*Banco & Destino*, *Organização & Segurança*, *Aparência*), adicionar toggle de visibilidade da senha (`show_pass: bool`) e rodapé fixo com `Testar conexão`, status inline e `Salvar (Ctrl+Enter)`.

7. **Controles interativos do `ErTab`**:
   - Estender `ErTab` em `src/tabs.rs` com `zoom: f32` (padrão `1.0`, clamp `0.25..=2.5`), `filter: String` e métodos `auto_layout(&mut self)` (grade limpa recalculada) e `fit_to_screen(&mut self, rect: Rect)` (calcula bounding box dos cards visíveis e ajusta `zoom` e `pan`).
   - Desenhar barra flutuante compacta (pílula no canto superior esquerdo do canvas) com `-`, percentual, `+`, `Ajustar`, `Auto-layout` e campo `Filtrar tabelas…`.
   - Aplicar `zoom` sobre posições, tamanhos de caixa e fontes proporcionais no `Painter`, com cabeçalho colorido nos cards e badges `PK` (âmbar `#F0A830`) e `FK` (azul `#5B9CFF`/`#2FA4FF`).

## Risks / Trade-offs

- [API de detecção de popup no `egui 0.36` pode variar de nome] → Verificar o método exato (`egui::Popup::is_any_open` / `ctx.memory(|m| m.any_popup_open())`) durante a implementação e cobrir com teste unitário de contexto `egui::Context`.
- [Selecionar tudo ao clicar no `TextEdit` pode dificultar posicionar o cursor no meio do texto] → Aplicar `select_all` apenas no evento `gained_focus()` (transição de sem foco → focado); cliques subsequentes quando o campo já tem foco posicionam o cursor normalmente.
- [Zoom em texto no `Painter` do `ErTab` pode ficar ilegível em zoom muito baixo] → Limitar `zoom` entre `0.35` e `2.5` e omitir/simplificar detalhes de tipo abaixo de `0.55`.
- [Reorganizar `Dialog::Prefs` e `Dialog::Conn` pode quebrar testes existentes que verificam UI ou `Window::new`] → Manter todas as janelas passando exclusivamente por `win()` / `win_sized()` em `dialogs.rs` e rodar `cargo test` a cada etapa.

## Migration Plan

`Prefs.ui_style` usa `#[serde(default)]` (`UiStyle::Modern`). Workspaces antigos carregam sem migração manual e preservam `dark: bool`. Reverter a change ignora o campo desconhecido `ui_style` no `serde_json`.
