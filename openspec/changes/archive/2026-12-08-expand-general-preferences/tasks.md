# Tasks

## 1. Modelo de fontes independentes em `Prefs`

- [x] 1.1 Adicionar `editor_font_size: Option<f32>` e `grid_font_size: Option<f32>` (com `#[serde(default)]`) e os helpers `effective_editor_font_size()` / `effective_grid_font_size()` em `src/store.rs`; verificar com testes unitários de fallback para `font_size` em JSON legado e de ida e volta com valores personalizados
- [x] 1.2 Aplicar `effective_editor_font_size()` no editor SQL (`src/tabs.rs`) e `effective_grid_font_size()` (com altura de linha proporcional) no grid de resultados (`src/grid.rs`); verificar com testes unitários que o tamanho da fonte do editor e a altura/fonte do grid respondem independentemente de `font_size`

## 2. Confirmação ao sair (`confirm_exit`)

- [x] 2.1 Adicionar `Dialog::ConfirmExit` em `src/dialogs.rs` e interceptar `viewport().close_requested()` e `Arquivo › Sair` em `src/app.rs` quando `prefs.confirm_exit` estiver ligada (com flag `allow_close` ao confirmar); verificar com testes de estado que fechar com `confirm_exit = true` abre `Dialog::ConfirmExit`, cancelar mantém aberto e `confirm_exit = false` fecha direto

## 3. Aba Geral completa e estrutura semi-pronta das demais 4 abas

- [x] 3.1 Organizar a aba `Geral` em cards (*Aparência & Estilo*, *Tipografia* com os 3 sliders e botão "Igualar à interface", *Sessão & Histórico* expondo `confirm_exit`, `restore_tabs`, `history_days` e `history_page`, e *Arquivos & Scripts*) e registrar os novos itens na busca global de Preferências; verificar com testes que a busca encontra `"Confirmar ao sair"`, `"Editor SQL"` e `"Itens por página"`
- [x] 3.2 Garantir funções dedicadas e cards estruturados nas demais 4 abas (`Editor SQL`, `Execução & Grid`, `Conexões`, `Atalhos`) prontas para receber as próximas 4 changes do backlog; verificar que `Dialog::History` respeita `prefs.history_page` e que todas as abas renderizam sem erro em teste

## 4. Integração

- [ ] 4.1 Rodar `cargo test` e `cargo build --release`, verificando na prática as fontes independentes (UI/Editor/Grid), a confirmação ao sair e a paginação do histórico
