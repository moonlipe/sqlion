# theme-presets Specification

## Purpose

Permite alternar entre o estilo visual padrão Modern Clean e o estilo opcional Glass / Frutiger Aero, combinados com os modos Claro e Escuro, seguindo os tokens de design do aplicativo.

## Requirements

### Requirement: Presets de estilo visual Modern Clean e Glass Aero
O aplicativo SHALL oferecer dois presets de estilo visual — `Modern Clean` (padrão) e `Glass / Frutiger Aero` — combináveis com os modos Claro e Escuro (resultando em 4 combinações: Modern Dark, Modern Light, Aero Midnight Dark e Aero Ice Light). A escolha SHALL ser persistida nas preferências do usuário, com fallback seguro para `Modern Clean` ao carregar arquivos antigos.

#### Scenario: Trocar para estilo Glass Aero
- **WHEN** o usuário seleciona o estilo `Glass / Frutiger Aero` em Preferências › Geral
- **THEN** a interface aplica imediatamente a paleta Aero (tons azul-noite no escuro ou gelo no claro, destaque `#2FA4FF`, superfícies translúcidas e bordas especulares sutis) e salva a preferência

#### Scenario: Compatibilidade com workspace antigo
- **WHEN** o aplicativo carrega um `workspace.json` salvo por versão anterior sem campo de estilo visual
- **THEN** assume `Modern Clean` sem erro e preserva o modo claro/escuro existente
