# Spec Delta

## MODIFIED Requirements

### Requirement: Janelas móveis e redimensionáveis
Toda janela ou diálogo do aplicativo SHALL poder ser arrastada pelo título e redimensionada livremente pelas bordas e cantos (tanto para expandir quanto para encolher até um tamanho mínimo utilizável), sem travamento por pivô central durante o redimensionamento. A janela SHALL abrir centralizada na primeira vez e envolver conteúdo extenso em área rolável interna.

#### Scenario: Arrastar uma janela
- **WHEN** o usuário arrasta o título de qualquer diálogo (preferências, conexão, exportar, sobre, confirmações)
- **THEN** a janela se move e permanece na nova posição enquanto estiver aberta

#### Scenario: Redimensionar
- **WHEN** o usuário arrasta qualquer borda ou canto de uma janela para ampliar ou reduzir seu tamanho
- **THEN** a janela muda de tamanho livremente na direção arrastada e seu conteúdo se ajusta com rolagem interna quando não couber

#### Scenario: Janela maior que a tela
- **WHEN** a janela do aplicativo é pequena
- **THEN** os diálogos continuam acessíveis, com rolagem interna

### Requirement: Botões globais à direita
Os botões de preferências e de alternar tema SHALL ficar alinhados ao canto direito da barra de ferramentas, em qualquer largura de janela em que a barra caiba em uma linha. Os grupos de controles da barra de ferramentas (conexão/transação e ações de script/execução) SHALL ter separação visual clara em grupos coesos. Em janelas estreitas SHALL passar para a linha seguinte sem sobrepor outros elementos.

#### Scenario: Janela larga
- **WHEN** a janela tem largura suficiente
- **THEN** preferências e tema aparecem juntos na borda direita da barra, com os grupos de conexão e execução visualmente distintos

#### Scenario: Janela estreita
- **WHEN** a largura não comporta a barra inteira
- **THEN** a barra quebra de linha e nenhum botão fica cortado ou sobreposto
