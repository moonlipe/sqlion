# custom-shortcuts Specification

## Purpose

Permite ao usuário visualizar, capturar, validar conflitos e personalizar as teclas de atalho globais do aplicativo com persistência em disco e restauração para os padrões.

## Requirements

### Requirement: Personalização de teclas de atalho globais
A aba `Atalhos` em Preferências SHALL permitir editar a combinação de teclas (modificadores + tecla) de cada ação global suportada do Sqlion, salvar automaticamente em `workspace.json` (mantendo compatibilidade com arquivos antigos sem `shortcuts`) e restaurar individualmente ou todos para os valores padrão.

#### Scenario: Reatribuir atalho e executar ação
- **WHEN** o usuário clica para editar o atalho de "Executar instrução atual", pressiona `F9` e fecha Preferências
- **THEN** `F9` passa a disparar a execução da instrução no editor SQL, aparece nos tooltips/menus correspondentes e permanece salvo após reabrir o Sqlion

#### Scenario: Restaurar padrão
- **WHEN** o usuário aciona "Restaurar padrão" em um atalho modificado (ou "Restaurar todos")
- **THEN** o atalho volta imediatamente à combinação padrão original

### Requirement: Captura segura e detecção de conflitos
Durante a captura de um novo atalho na aba `Atalhos`, `Esc` SHALL cancelar a captura sem fechar Preferências, e combinações sem tecla principal (apenas modificador) SHALL ser ignoradas até uma tecla válida ser pressionada. Se a combinação escolhida já estiver atribuída a outra ação, o sistema SHALL alertar sobre o conflito e oferecer troca/substituição clara.

#### Scenario: Cancelar captura com Esc
- **WHEN** o usuário inicia a captura de um atalho e pressiona `Esc`
- **THEN** a captura é cancelada mantendo o atalho anterior e a janela de Preferências continua aberta

#### Scenario: Detectar conflito de atalho
- **WHEN** o usuário tenta atribuir `Ctrl+S` a "Formatar SQL" enquanto `Ctrl+S` já pertence a "Salvar script"
- **THEN** a interface sinaliza o conflito informando a ação já associada antes ou no momento da troca
