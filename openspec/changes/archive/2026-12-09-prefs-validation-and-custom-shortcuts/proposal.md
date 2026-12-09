# Proposal

## Why

Ao utilizar as novas Preferências no dia a dia, quatro lacunas ficaram evidentes:
1. A busca global no cabeçalho perde o foco após o primeiro caractere porque o botão limpar (`×`) aparece antes do `TextEdit` sem `Id` fixo, deslocando o ID automático do campo e jogando o foco para o `"×"`.
2. Aumentar `Linhas por página de resultado` (`max_rows`) acima do padrão `200` não alerta sobre o impacto em memória e fluidez do grid.
3. Alterar `Tempo limite das consultas` (`query_timeout_secs`) não notifica explicitamente o usuário de que consultas acima do limite são canceladas automaticamente.
4. A aba `Atalhos` apenas exibe a lista estática, sem permitir personalizar as teclas de atalho das ações do workspace.

## What Changes

- **Correção do foco na busca de Preferências**: atribuir `Id` fixo ao campo de busca para que a digitação contínua funcione sem saltar para o botão `"×"`.
- **Aviso de memória e lentidão (`max_rows > 200`)**: exibir banner/alerta visual em `Execução & Grid` (e na busca global) sempre que `max_rows > 200`.
- **Notificação ao alterar `Tempo limite das consultas`**: ao modificar `query_timeout_secs`, emitir notificação explícita (toast + destaque inline) informando que execuções que ultrapassarem o limite configurado são canceladas automaticamente.
- **Atalhos de teclado editáveis**: persistir overrides de atalhos em `Prefs` (`#[serde(default)]`), permitir captura interativa de nova combinação na aba `Atalhos` com detecção de conflitos e restauração ao padrão, e aplicar os atalhos customizados em `App::frame_logic` e nos rótulos de menus/tooltips.

## Capabilities

### New Capabilities
- `custom-shortcuts`: personalização, persistência, detecção de conflitos e restauração dos atalhos globais do Sqlion.
- `execution-safety-warnings`: alertas visuais e notificações ao configurar limites elevados de linhas (`max_rows > 200`) ou alterar o tempo limite de execução (`query_timeout_secs`).

### Modified Capabilities
- `preferences-ui`: corrigir estabilidade de foco da barra de busca global durante a digitação e integrar edição interativa na aba `Atalhos`.

## Impact

- `src/store.rs`: modelo serializável `ShortcutBinding` e mapa `Prefs.shortcuts` com `#[serde(default)]`.
- `src/dialogs.rs`: `Id` fixo na busca global, avisos inline/toast em `max_rows` e `query_timeout_secs`, UI de captura/conflito/reset na aba `Atalhos` e bloqueio de atalhos globais enquanto captura estiver ativa.
- `src/app.rs`: despacho dinâmico de atalhos a partir de `prefs.shortcuts` e exibição dinâmica nos menus/tooltips.
