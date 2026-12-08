# data-export-preview Specification

## Purpose

Melhora o modal de exportação de dados com seleção de formato em pílulas/cards, organização em seções claras e prévia ao vivo das primeiras linhas geradas antes de gravar ou copiar.

## Requirements

### Requirement: Prévia ao vivo no modal de exportação
O modal de Exportar dados SHALL exibir uma área de prévia compacta em fonte monoespaçada mostrando as primeiras linhas formatadas conforme o formato e as opções atualmente selecionadas (delimitador, aspas, cabeçalho, NULL, etc.), atualizando imediatamente ao alterar qualquer opção.

#### Scenario: Alterar delimitador atualiza prévia
- **WHEN** o usuário seleciona o formato CSV e muda o delimitador de `,` para `;`
- **THEN** a prévia ao vivo no modal reflete imediatamente as linhas separadas por `;`

### Requirement: Organização em cards no modal de exportação
O modal de Exportar dados SHALL agrupar a seleção de formato (pílulas/cards), as opções específicas do formato selecionado, o destino (Arquivo ou Área de transferência) e a prévia em cards de seção distintos, com atalho `Ctrl+Enter` para executar a exportação.

#### Scenario: Exportar para área de transferência com Ctrl+Enter
- **WHEN** o usuário seleciona "Área de transferência" e pressiona `Ctrl+Enter`
- **THEN** os dados formatados são copiados e o status de confirmação aparece no rodapé do modal
