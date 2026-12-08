# general-preferences Specification

## Purpose

Define as configurações funcionais completas da aba Geral (confirmação ao sair, tamanhos de fonte independentes para interface, editor SQL e grid de resultados, e paginação do histórico) e a estrutura semi-pronta das demais 4 abas de Preferências para expansão incremental.

## Requirements

### Requirement: Confirmação ao sair do aplicativo
A aba Geral de Preferências SHALL expor a opção "Confirmar ao sair" (`confirm_exit`). Quando ligada, tentar fechar a janela do aplicativo ou acionar Arquivo › Sair SHALL abrir um diálogo de confirmação antes de encerrar; quando desligada (padrão), o aplicativo SHALL encerrar diretamente como antes.

#### Scenario: Fechar com confirmação ligada
- **WHEN** o usuário ativa "Confirmar ao sair" em Preferências › Geral e tenta fechar o aplicativo
- **THEN** o encerramento é interceptado e um diálogo pergunta se deseja realmente sair (com opções Sair e Cancelar)

#### Scenario: Cancelar saída
- **WHEN** o diálogo de confirmação ao sair está aberto e o usuário escolhe Cancelar (ou pressiona `Esc`)
- **THEN** o aplicativo permanece aberto sem perder abas ou conexões

#### Scenario: Fechar com confirmação desligada
- **WHEN** "Confirmar ao sair" está desligada e o usuário fecha o aplicativo
- **THEN** o aplicativo encerra normalmente sem exibir diálogo de confirmação

### Requirement: Tamanhos de fonte independentes para Interface, Editor SQL e Grid
A aba Geral SHALL permitir configurar separadamente o tamanho da fonte da Interface, do Editor SQL e do Grid de Resultados (faixa de 10 a 22 px), com opção de restaurar/acompanhar o tamanho da Interface. Alterar qualquer um dos três SHALL refletir imediatamente na área correspondente e ser salvo em `workspace.json`, preservando compatibilidade com arquivos antigos que possuam apenas o tamanho geral.

#### Scenario: Fonte maior apenas no Editor SQL
- **WHEN** o usuário define a fonte da Interface em 13 px e a do Editor SQL em 16 px
- **THEN** o texto do editor SQL é renderizado em 16 px enquanto menus, navegador e barra mantêm 13 px

#### Scenario: Fonte menor apenas no Grid de Resultados
- **WHEN** o usuário define a fonte do Grid de Resultados em 11 px
- **THEN** cabeçalhos e células do grid de resultados são renderizados em 11 px sem alterar o editor SQL nem a interface

#### Scenario: Workspace antigo sem fontes separadas
- **WHEN** o aplicativo carrega um `workspace.json` que só possui `font_size`
- **THEN** Editor SQL e Grid acompanham `font_size` sem erro

### Requirement: Paginação do histórico configurável na aba Geral
A aba Geral SHALL expor o controle de "Itens por página no histórico" junto de "Dias de histórico" no card de Histórico & Sessão, aplicando o limite configurado ao abrir o diálogo de Histórico de consultas.

#### Scenario: Alterar itens por página do histórico
- **WHEN** o usuário altera "Itens por página no histórico" para 50 e abre o Histórico
- **THEN** o histórico passa a exibir até 50 entradas por página

### Requirement: Estrutura semi-pronta das demais 4 abas de Preferências
As abas `Editor SQL`, `Execução & Grid`, `Conexões` e `Atalhos` SHALL manter seus cards de seção estruturados com todas as opções existentes devidamente alocadas e seções de backlog organizadas para receber novas configurações sem refatoração do layout principal.

#### Scenario: Navegar pelas 4 abas preparadas
- **WHEN** o usuário abre Preferências e visita `Editor SQL`, `Execução & Grid`, `Conexões` e `Atalhos`
- **THEN** todas as opções existentes aparecem agrupadas em seus cards correspondentes, pesquisáveis pela busca global e prontas para expansão futura
