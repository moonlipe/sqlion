# modal-keyboard-navigation Specification

## Purpose

Define a navegação por teclado consistente nos diálogos e modais do Sqlion, incluindo fechamento global por Esc, foco inicial automático, seleção total para substituição rápida e envio por Ctrl+Enter no modal de parâmetros.

## Requirements

### Requirement: Fechamento global de modais com Esc
Qualquer janela modal ou diálogo aberto no aplicativo SHALL fechar ao pressionar a tecla `Esc`, executando a mesma limpeza do botão Cancelar (como descartar execução pendente de parâmetros). Quando um popup interno (como lista suspensa ou seletor de cor) estiver aberto dentro do modal, o primeiro `Esc` SHALL fechar apenas o popup interno sem fechar o modal.

#### Scenario: Fechar diálogo com Esc
- **WHEN** o usuário abre qualquer modal (Preferências, Nova conexão, Exportar dados, Vincular parâmetros, Sobre, confirmações) e pressiona `Esc`
- **THEN** o modal fecha e o estado pendente associado ao cancelamento é limpo

#### Scenario: Popup aberto dentro do modal
- **WHEN** um ComboBox ou seletor de cor está aberto dentro de um modal e o usuário pressiona `Esc`
- **THEN** apenas o popup interno fecha, mantendo o modal aberto

### Requirement: Foco inicial e seleção total no modal de parâmetros
Ao abrir o modal de vincular parâmetros (`:param` e `${var}`), o primeiro campo de entrada SHALL receber foco automaticamente. Sempre que um campo desse modal ganhar foco (na abertura, ao navegar com `Tab` ou ao clicar inicialmente), o texto existente SHALL ficar totalmente selecionado para substituição imediata ao digitar.

#### Scenario: Abertura com foco no primeiro campo
- **WHEN** o usuário executa uma consulta com parâmetros ou variáveis e o modal abre
- **THEN** o primeiro campo já está focado e com o valor pré-preenchido totalmente selecionado

#### Scenario: Navegação com Tab seleciona tudo
- **WHEN** o usuário pressiona `Tab` para ir ao próximo parâmetro no modal
- **THEN** o campo seguinte recebe foco com todo o seu conteúdo selecionado

### Requirement: Envio por Ctrl+Enter no modal de parâmetros
Enquanto o modal de vincular parâmetros estiver aberto, pressionar `Ctrl+Enter` SHALL confirmar os valores preenchidos, fechando o modal e executando a consulta exatamente como clicar em OK.

#### Scenario: Enviar parâmetros com Ctrl+Enter
- **WHEN** o usuário preenche ou altera os valores no modal de parâmetros e pressiona `Ctrl+Enter`
- **THEN** o modal fecha e a consulta é executada com os valores informados

### Requirement: Foco inicial nos diálogos de entrada
Diálogos de entrada de texto único ou formulário curto (como senha, novo projeto, renomear projeto, renomear script e nova pasta) SHALL focar automaticamente o campo principal ao abrir, permitindo digitar imediatamente sem clique prévio.

#### Scenario: Diálogo de senha abre focado
- **WHEN** uma conexão sem senha local abre o diálogo de senha
- **THEN** o campo de senha já está focado e pronto para digitação
