# CLAUDE.md - Regras do Atrito Boards

App de storyboard e animatic do Atrito Studio (parte do Atrito Suite).
Estas regras valem para assistentes de IA que trabalham aqui.

## Como trabalhar
- Primeiro conversar e decidir com o dono; só alterar e enviar depois do ok.
- Depois da primeira versão, toda mudança vai em uma branch separada, nunca direto na `main`.
- Uma função por vez. Só entra na `main` depois que o dono testar e aprovar.
- Quando um build do GitHub falhar, analisar o erro por conta própria. Não ficar
  acompanhando build em andamento: o dono avisa quando terminar.
- Para lançar uma versão: subir o número em `package.json`, `src-tauri/Cargo.toml`
  e `src-tauri/tauri.conf.json`, e enviar a etiqueta `vX.Y.Z`. O GitHub monta tudo.

## Estrutura
- Tudo do app está em `src/index.html` (um arquivo só), com fontes, logos e
  bibliotecas locais em `src/fonts`, `src/img` e `src/vendor`.
- O mesmo `src/` também roda como artifact no claude.ai. Lá existem sincronização
  entre computadores e a ligação com a planilha (pelo conector do Google). No app
  instalado (`window.__TAURI__`), os projetos ficam só no computador.
- Os dados ficam no IndexedDB `prancha` e nas chaves `prancha.*` do localStorage
  (nome antigo do app). Não renomear: quem já usa perderia os projetos.

## Visual
- Segue o Atrito Studio: temas Atrito Cinza e Atrito Grafite (os mesmos valores do
  Atrito Escrita e de `stuff/config/qss/Medium/less/themes/` no atrito-studio).
- Relevos dos anos 90, cantos retos, barras de título listradas.
- O amarelo #EDFF00 aparece só em detalhes, sempre sobre preto.
- Boldonse nos títulos, Aleo nos textos, Courier Prime no texto do roteiro.
- Logo e símbolo: não alterar o desenho; as versões negativas só trocam preto por branco.
- A folha de desenho é sempre branca, nos dois temas.

## O que não fazer
- Não gerar desenhos para o dono: o app é uma ferramenta, quem desenha é ele.
- Não colocar no repositório projetos, senhas ou chaves (ele é público).
  A chave de assinatura das atualizações fica só no segredo `TAURI_SIGNING_PRIVATE_KEY`.
