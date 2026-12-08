# Tasks

## 1. Sistema de Tema Dual (Modern Clean e Glass / Frutiger Aero)

- [x] 1.1 Adicionar `UiStyle` (`Modern` padrão, `Aero`) em `src/store.rs` (`Prefs.ui_style` com `#[serde(default)]`); verificar com teste unitário de serialização/desserialização e compatibilidade com `workspace.json` legado sem `ui_style`
- [x] 1.2 Implementar paletas `Modern Clean` (Dark `#111319` / Light `#F9F9FF`, `#5B9CFF`, `#F0A830`) e `Glass / Frutiger Aero` (Midnight Dark `#081425` / Ice Light `#F9F9FF`, `#2FA4FF`, `#F0A830`) em `src/theme.rs` e helper visual `section_card` / acabamento especular Aero em `src/icons.rs`; verificar com testes unitários das 4 combinações de paleta e `cargo test`

## 2. Redimensionamento livre e navegação por teclado nos modais

- [x] 2.1 Atualizar `win()` e adicionar `win_sized()` em `src/dialogs.rs` removendo `.pivot(Align2::CENTER_CENTER)`, calculando posição inicial centralizada por `default_size`, definindo `min_size` e envolvendo formulários em `ScrollArea::both()`; verificar que nenhuma chamada `Window::new` existe fora do helper e testar o redimensionamento livre com teste de contexto `egui`
- [x] 2.2 Implementar fechamento global por `Esc` em `App::show_dialog()` respeitando popups/ComboBox abertos e executando limpeza de cancelamento (`pending_params = None` no `Params`); verificar com teste unitário simulando `Key::Escape` com e sem popup aberto
- [x] 2.3 Implementar foco inicial automático, seleção total ao ganhar foco (abertura, `Tab` e clique inicial) e confirmação via `Ctrl+Enter` em `Dialog::Params`, além de foco inicial nos diálogos de entrada curta (`Password`, `NewProject`, `OpenProject`, `RenameProject`, `RenameScript`, `Folder`); verificar com testes unitários de foco, seleção de cursor e submissão por `Ctrl+Enter`

## 3. Nova janela de Preferências (5 abas + cards + busca global)

- [x] 3.1 Reconstruir `Dialog::Prefs` em `src/dialogs.rs` com as 5 abas superiores fixas (`Geral`, `Editor SQL`, `Execução & Grid`, `Conexões`, `Atalhos`), cards de seção, seletor de estilo visual (`Modern Clean` / `Glass Aero`) na aba `Geral` e integração de `Dialog::Shortcuts` na aba `Atalhos`; verificar com teste que todas as 5 abas renderizam sem pânico e preservam as alterações de `Prefs`
- [x] 3.2 Implementar a barra de busca global no cabeçalho de Preferências filtrando opções entre todas as 5 abas com indicação da aba de origem e botão de limpar; verificar com teste unitário da função de filtro de preferências para termos de abas diferentes (ex.: `"NULL"`, `"Aero"`, `"commit"`)

## 4. Redesenho dos modais (Nova Conexão, Exportar Dados e demais diálogos)

- [x] 4.1 Reorganizar `Dialog::Conn` em cards de seção (*Banco & Destino*, *Organização & Segurança*, *Aparência*), adicionar alternância de visibilidade da senha e rodapé fixo com `Testar conexão`, status inline e `Salvar (Ctrl+Enter)`; verificar com teste de renderização e compilação limpa
- [x] 4.2 Reorganizar `Dialog::Export` em cards (seletor de formato em pílulas, opções dinâmicas, destino Arquivo/Área de transferência) e adicionar prévia ao vivo das primeiras linhas formatadas + envio por `Ctrl+Enter`; verificar com teste unitário que a prévia reflete imediatamente mudanças de formato e delimitador
- [x] 4.3 Aplicar o padrão visual de cards e rodapé consistente nos demais modais (`Import`, `History`, `Git`, `NewProject`, `OpenProject`, `ExportBundle`, `ImportBundle`, confirmações e `About`); verificar com `cargo test`

## 5. Workspace principal e controles do ER Diagram

- [x] 5.1 Refinar agrupamento visual da barra de ferramentas (`toolbar`) e contraste hierárquico do navegador (`navigator`) em `src/app.rs` seguindo os tokens Modern/Aero; verificar compilação e testes de layout de janela estreita/larga
- [x] 5.2 Implementar controles interativos no `ErTab` (`src/tabs.rs`): zoom (`-`, `%`, `+` e roda do mouse), `Ajustar à tela` (`fit_to_screen`), `Auto-layout` (`auto_layout`), `Filtrar tabelas` e cards de entidade com cabeçalho colorido e badges `PK`/`FK`; verificar com testes unitários de `fit_to_screen`, `auto_layout` e filtro de tabelas

## 6. Validação e integração final

- [ ] 6.1 Rodar `cargo test` e `cargo build --release`, validar visualmente os 4 modos de tema (Modern Dark/Light, Aero Dark/Light), teclado nos modais (`Esc`, `Tab`, `Ctrl+Enter` no `Params`) e controles do ER Diagram
