# Design

## Context

- `src/dialogs.rs`:
  - `Dialog::Prefs` renderiza o botão limpar `"×"` antes do `TextEdit::singleline(&mut search)` dentro de `right_to_left` sem `.id(...)` explícito; ao digitar o primeiro caractere, `!search.is_empty()` passa a ser `true`, inserindo um widget antes do `TextEdit` e mudando seu ID sequencial.
  - `render_pref_item` trata `max_rows` e `query_timeout_secs` sem avisos dinâmicos de impacto/notificação.
  - `SHORTCUTS_LIST` é apenas uma constante estática de exibição.
- `src/app.rs`: `frame_logic` despacha os 13 atalhos globais de janela/editor por arrays fixos `(Modifiers, Key, ...)`.

## Goals / Non-Goals

**Goals:**
- Garantir digitação contínua na busca de Preferências com `.id(egui::Id::new("prefs_search_input"))`.
- Exibir aviso de memória/lentidão em `max_rows > 200` e aviso inline destacado ao alterar `query_timeout_secs`.
- Tornar os 13 atalhos globais configuráveis em `Prefs.shortcuts` com captura interativa, detecção de conflitos, reset para padrão e reflexo imediato na execução e rótulos de UI.

**Non-Goals:**
- Reatribuir atalhos modais fixos (`Esc` para fechar diálogo, `Tab`/`Enter` dentro de células do grid e autocomplete).

## Decisions

1. **Busca de Preferências (`src/dialogs.rs`)**:
   - Definir `.id(egui::Id::new("prefs_search_input"))` no `TextEdit::singleline(&mut search)` e também usar `enabled(!search.is_empty())` ou manter o botão `"×"` sem afetar a identidade do `TextEdit`.
2. **Avisos inline destacados em `max_rows` e `query_timeout_secs` (`src/dialogs.rs`)**:
   - Em `max_rows`: se `p.max_rows > 200`, desenhar aviso inline destacado (`pl.warn`) logo abaixo do controle alertando sobre memória e lentidão.
   - Em `query_timeout_secs`: detectar mudança (`r.changed()`) na sessão de Preferências e exibir banner/aviso inline destacado explicando que o tempo limite cancela automaticamente a execução da query quando ultrapassado (ou informa que está sem limite se `0`).
3. **Atalhos customizáveis (`src/store.rs`, `src/dialogs.rs`, `src/app.rs`)**:
   - Criar `ShortcutAction` (13 variantes: `Execute`, `Script`, `ExecuteNewTab`, `Explain`, `Format`, `Comment`, `Complete`, `Upper`, `Lower`, `Save`, `NewScript`, `CloseTab`, `RefreshNav`) e `KeyBind { ctrl: bool, shift: bool, alt: bool, key: String }`.
   - Armazenar `#[serde(default)] pub shortcuts: BTreeMap<String, KeyBind>` em `Prefs` (apenas overrides ou mapa completo com fallback para `default_binding(action)`), evitando quebrar `workspace.json` antigos.
   - Na UI (`prefs_tab_shortcuts`), manter estado transitório `capturing_shortcut: Option<ShortcutAction>` em `App`. Enquanto `capturing_shortcut.is_some()`, `App::frame_logic` e o `Esc` global de `dialogs.rs` cedem os eventos de tecla ao capturador.
   - Ao pressionar `Esc` durante a captura -> cancela a captura sem fechar Preferências. Ao pressionar tecla válida (`Key::A..Z`, `F1..F12`, `Enter`, `Space`, `Slash`, `Backslash`, `CloseBracket`, etc.), verifica conflito com outra ação; se houver conflito, exibe aviso indicando a ação em conflito e botão para confirmar troca (ou limpa a conflitante se confirmado).
