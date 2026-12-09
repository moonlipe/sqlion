# preferences-ui Specification

## Purpose

Organiza a janela de Preferências em 5 abas superiores fixas com cards de seção e barra de busca global, mantendo a descoberta rápida de configurações sem árvores complexas.

## Requirements

### Requirement: Cinco abas superiores fixas em Preferências
A janela de Preferências SHALL apresentar exatamente 5 abas superiores em linha única (`Geral`, `Editor SQL`, `Execução & Grid`, `Conexões` e `Atalhos`), sem sub-abas aninhadas. Dentro de cada aba, as opções SHALL ser agrupadas em cards de seção visualmente distintos.

#### Scenario: Alternar entre abas
- **WHEN** o usuário abre Preferências e seleciona cada uma das 5 abas superiores
- **THEN** o conteúdo abaixo troca para os cards da categoria selecionada sem duplicar opções

#### Scenario: Atalhos integrados
- **WHEN** o usuário seleciona a aba `Atalhos` em Preferências ou aciona a referência de atalhos
- **THEN** vê a lista completa de atalhos organizada em cards e pesquisável

### Requirement: Busca global em Preferências
A janela de Preferências SHALL exibir uma barra de busca no cabeçalho que filtra opções em todas as 5 abas simultaneamente por rótulo ou descrição, exibindo os resultados correspondentes com indicação da aba de origem e um botão para limpar o filtro. O campo de busca SHALL manter o foco de teclado continuamente enquanto o usuário digita ou apaga caracteres, inclusive quando o botão de limpar é exibido.

#### Scenario: Filtrar configuração de outra aba
- **WHEN** o usuário está na aba `Geral` e digita "NULL" na busca global
- **THEN** o campo de busca mantém o foco após cada caractere digitado (sem pular para o botão `×`) e a visualização mostra a opção de texto para NULL (indicando `Execução & Grid`) sem precisar trocar de aba manualmente

#### Scenario: Limpar busca
- **WHEN** o usuário limpa o campo de busca
- **THEN** a janela volta a exibir os cards normais da aba selecionada
