# Tasks

## 1. Busca global estável e avisos de execução

- [x] 1.1 Fixar `Id` explícito no `TextEdit` da busca global em `Dialog::Prefs` (`src/dialogs.rs`) para impedir perda de foco ao digitar o primeiro caractere; verificar com teste `egui` simulando digitação de múltiplas letras consecutivas mantendo o foco no campo de busca
- [x] 1.2 Exibir aviso inline destacado de memória e lentidão em `max_rows` quando `p.max_rows > 200`, e exibir aviso inline destacado ao alterar `query_timeout_secs` explicando o cancelamento automático da query; verificar com testes unitários

## 2. Modelo e aplicação de atalhos editáveis

- [x] 2.1 Definir `ShortcutAction`, `KeyBind` (conversão para `egui::Modifiers` / `egui::Key` e formatação legível) e `Prefs.shortcuts: BTreeMap<String, KeyBind>` (`#[serde(default)]`) em `src/store.rs`, com testes de serialização, compatibilidade legada e parsing de teclas
- [x] 2.2 Substituir os atalhos globais fixos em `App::frame_logic` e textos de atalho em menus/tooltips (`src/app.rs`) para ler dinamicamente de `prefs.shortcuts`; verificar com testes unitários que um atalho customizado aciona a ação esperada

## 3. UI de edição e detecção de conflitos na aba Atalhos

- [x] 3.1 Transformar `prefs_tab_shortcuts` (`src/dialogs.rs`) em tabela interativa com captura de tecla (tratando `Esc` para cancelar captura sem fechar Preferências), detecção/aviso de conflito com outra ação e botões de restaurar padrão individual e geral; verificar com testes de estado e captura

## 4. Validação final

- [ ] 4.1 Rodar `cargo test` e `cargo build --release`, validando busca contínua em Preferências, avisos de `max_rows > 200` e `query_timeout_secs`, e edição de atalhos
