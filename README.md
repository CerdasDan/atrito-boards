# Atrito Boards

Storyboard e animatic do Atrito Studio. Você desenha os quadros com a mesa
digitalizadora, liga cada um ao roteiro e monta o animatic com tempo, câmera e áudio.

## Instalar

Na página [Releases](../../releases/latest), em **Assets**:
- **Windows**: o arquivo `.exe`.
- **Linux**: o `.AppImage` (qualquer distribuição) ou o `.deb` (Ubuntu, Debian, Mint).

Depois de instalado, o app avisa quando houver versão nova e se atualiza sozinho.

## O que tem

- **Desenho**: lápis com textura de papel, caneta, pincel, marcador e borracha com
  pressão e inclinação; balde; laço para mover, girar e espelhar; seta de movimento;
  camadas; guias de terços, centro, área segura e perspectiva de 1 a 3 pontos;
  mesa de luz; área extra em volta do quadro; girar e espelhar a tela.
- **Quadros**: plano, câmera, ação, diálogo, som, transição, notas e status.
  Numeração 1.1 ou 1A. Formatos 16:9, 9:16, 2.39:1, 4:3, 1:1 e 4:5, com a tela
  se adaptando aos formatos verticais.
- **Roteiro**: importa PDF, Fountain, `.fdx` e o backup `.json` do Atrito Escrita.
  As cenas viram quadros ligados ao roteiro; atualizar o roteiro mantém os desenhos.
- **Animatic**: linha do tempo, áudio guia, fusões, fades e movimento de câmera.
- **Exportar**: PDF (3 ou 6 quadros por página), vídeo, PNG, ZIP de imagens e
  timeline XML para Premiere e DaVinci. O áudio do vídeo sai em AAC dentro do MP4 ou, se o sistema não tiver esse codificador, num WAV separado e já alinhado.
- Histórico de versões e backup `.json`.

### Pressão da caneta no Windows

O app lê a caneta pelo Windows Ink. Na Wacom: Wacom Center › Pen settings,
adicione o Atrito Boards na linha Aplicativo e marque **Usar o Windows Ink** só para ele.

## Créditos e licenças

- Fontes: Boldonse, Aleo e Courier Prime, sob a SIL Open Font License 1.1 (`src/fonts`).
- jsPDF, JSZip e mp4-muxer, sob a licença MIT; pdf.js, sob a licença Apache 2.0 (`src/vendor`).
- O logo e o símbolo pertencem ao Atrito e não estão sob nenhuma licença aberta (`src/img/LEIA-ME.txt`).
- Feito com [Tauri](https://tauri.app).
