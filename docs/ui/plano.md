# Interface do WorldBox 2 (versão nativa)

O jogo é pixel art e continua pixel art. Tudo o que aparece na tela usa pixel inteiro: 16 por tile no mundo; na interface, 2 pixels de tela por pixel de arte em 1080p e 3 em 1440p.

## HUD

O que o jogador decide, e o que precisa saber para decidir:

| Momento | Decide | Precisa saber | Como aparece |
|---|---|---|---|
| Criando terra | qual poder e onde | poder na mão, tamanho do pincel | fixo, embaixo no centro, e o círculo no próprio mapa |
| Observando | acelerar, parar, para onde olhar | velocidade, ano e estação | fixo, embaixo à esquerda, junto do minimapa |
| Observando | se o mundo vai bem | população, reinos, guerras | fixo, no alto à esquerda, três ícones com número |
| Algo aconteceu | ir ver ou ignorar | o quê, onde | aparece quando muda, no alto no centro; o clique leva ao lugar |
| Curioso com alguém | acompanhar, mandar | nome, vida, fome, ofício, reino, ordens possíveis | só ao pedir: clique no mapa abre a ficha à direita |
| Comparando | interferir ou não | preços, espécies, história do mundo | só ao pedir: ficha do mundo à direita |

Fica fora por não levar a decisão nenhuma: número de quadros por segundo (só com a opção ligada), coordenada do tile, contagem de tiles queimando.

HUD cheia, mínima (só poder na mão e velocidade) e nenhuma, trocadas por F1.

## Telas

```
Menu ─ Continuar ─────────────── Mundo
     ├ Criar mundo ─ (semente, tamanho, terra, clima, vida) ─ Mundo
     ├ Mundos salvos ─────────── Mundo
     ├ Opções
     └ Sair
Mundo ─ Pausa ─ Salvar, Mundos salvos, Opções, Menu
      ├ Ficha da criatura, da aldeia, do tile
      └ Ficha do mundo (números, espécies, preços, crônica)
```

| Ação mais repetida | Toques |
|---|---|
| trocar de poder na mesma gaveta | 1 |
| trocar de gaveta e poder | 2 |
| pausar ou acelerar | 1 |
| ver uma criatura | 1 |
| ir ao lugar de um aviso | 1 |

Voltar é sempre Esc, B no controle ou o botão de seta no mesmo canto da ficha. No mapa, Esc primeiro larga o poder, depois fecha a ficha, depois abre a pausa.

## Ideias

### 1. Forminhas de areia (escolhida)

IDEIA: brinquedo de caixa de areia. O jogo é uma caixa de areia, e quem brinca nela usa forminha, balde e pá.
Material e forma: plástico grosso em pixel, canto recortado de 3 pixels, lábio claro em cima e escuro embaixo; painel é a bandeja, botão é a forminha, barra é a canaleta cheia de areia colorida.
Letra: Galmuri 11 Bold, gorda e desenhada na grade, como letra moldada.
Cor: bandeja clara de gelo, texto ameixa, forminha escolhida amarela, ação azul, perigo vermelho.
Selecionado / apertado / bloqueado: a forminha escolhida fica amarela e sobe 1 pixel; apertada, afunda 2; bloqueada, vira marca funda na areia, sem plástico, com o motivo.
Movimento e som: entra em 3 passos inteiros, bate como plástico oco; perigo raspa na areia.

### 2. Céu sem painel

IDEIA: constelações. O jogador é o céu; cada poder é uma estrela, e as gavetas são constelações que se ligam no alto da tela.
Material e forma: nenhum painel; pontos e linhas de 1 pixel sobre a noite, e a cena escurece em volta deles.
Letra: Galmuri 11, fina, clara.
Cor: fundo escuro, texto quase branco, escolhida dourada.
Selecionado / apertado / bloqueado: a estrela cresce e acende as linhas; bloqueada é só um ponto apagado.
Movimento e som: as linhas se desenham; nota de vidro.
Descartada: 188 poderes viram 188 pontos sem forma, e a neve clara do mapa engole o traço de 1 pixel.

### 3. Tabuinhas de barro

IDEIA: as primeiras contas dos povos do mapa, marcadas em barro molhado.
Material e forma: placas de barro com sulco; ícone é carimbo fundo.
Letra: entalhada, em caixa alta.
Cor: barro médio, sulco escuro, tinta vermelha no escolhido.
Selecionado / apertado / bloqueado: escolhido leva tinta; bloqueado racha.
Movimento e som: barro seco batendo.
Descartada: some em cima do deserto e da estrada, e um texto pequeno em cima de sulco cansa.

## Menu

| Composição | O que aparece primeiro | Problema |
|---|---|---|
| A. Título à esquerda com coluna de botões embaixo | o botão grande | é a de sempre, vício 26 |
| B. Areia ocupa a tela; o último mundo é uma ilha viva dentro da caixa, à esquerda do centro; título carimbado na areia em volta dela; as opções são forminhas de formas diferentes largadas à direita | o mundo do jogador | precisa de ordem clara entre as forminhas |
| C. Mapa em tela cheia com faixa embaixo | o mapa | igual à HUD, não parece menu |

Fechada: **B**. O que a pessoa quer ver ao abrir é o próprio mundo, e nenhum outro jogo da pasta tem a areia como chão da tela. "Continuar" é o balde, 1,6 vez maior que as outras formas.

## Sistema

Letra: **Galmuri 11 Bold** (SIL OFL), única família. Desenhada para texto pequeno em pixel, com todos os acentos do português e algarismos sem confusão entre 5, 6, 8 e 9. Comparada com Pixelify Sans (o 5 parece 9), Silkscreen (só maiúsculas), Handjet (fina demais) e VT323 (cara de terminal). Tamanhos em 1080p: 24, 48, 72 e 96, sempre múltiplos inteiros da grade.

| Papel | Cor | Forma que acompanha |
|---|---|---|
| Bandeja | `#E8F1F5`, lábio `#FFFFFF`, borda de baixo `#A9BFCC` | canto recortado |
| Texto | `#33204A` | |
| Texto secundário | `#5E4E78` | sempre alinhado à coluna do principal |
| Escolhido e foco | `#FFCB2E`, borda `#8A5A00` | sobe 1 pixel e ganha contorno duplo |
| Ação | `#1F6FE0`, texto branco | única forma com base grossa |
| Perigo | `#C8321F`, texto branco | ícone de raio ou caveira |
| Ganho | `#1E7A40` | seta para cima |
| Contorno | `#241433` | 1 pixel de arte em volta de tudo |

Ícones: o que existe no mundo aparece com o próprio desenho do mundo, refeito no tamanho do botão (árvore, casa, lobo). Ação que não tem corpo ganha desenho próprio de 20 pixels, com o mesmo pincel, a mesma luz e o mesmo contorno do mundo.

Títulos grandes saem da mesma letra ampliada por contorno (Scale2x e Scale3x), para o pixel dela continuar do tamanho dos outros.

## Defeitos

Vistos na primeira volta das imagens (`-1.png`) e consertados na segunda (`-2.png`):

1. As abas cortavam o próprio nome ("Terren", "Biomas" pela metade): a largura da bandeja não cabia as oito. Agora cada aba tem a largura do nome.
2. Árvore, árvore da selva e árvore do pântano viravam quadrados verdes: o desenho do mundo era maior que o botão. Agora cada coisa é redesenhada no tamanho do botão.
3. Os seis minérios eram a mesma pedra cinza. Agora cada um mostra o que sai dele.
4. Vinte e oito poderes em fila com o mesmo peso (vício 1). Agora vêm em grupos: tempo, terra, bichos, plantas, pedras.
5. A ficha cortava "34 anos" na borda, sobrava um palmo vazio embaixo e o retrato tinha 16 pixels. Agora o ofício e a aldeia ficam em duas linhas e o retrato tem 44.
6. Fantasma e coxa apareciam duas vezes com sentidos diferentes. Covarde virou pintinho e gordo virou porco.
7. O placar tinha um terço vazio à direita. Agora ele termina no último número.
8. No menu, o balde tapava um quarto do mundo e os brinquedos encostavam na borda dele.

Ficou para o código: alinhar a caixa do mundo com o título, tirar o balde de cima do mar e apagar os pontinhos brancos dos bichos vistos de muito longe.

Vistos no jogo rodando, em duas rodadas de fotos, e consertados:

1. Na bandeja aberta o foco começava no placar: teclado e controle não escolhiam poder nenhum. Agora começa no poder em uso.
2. Em 200% a folha de criar mundo e a bandeja passavam por cima do próprio rodapé. Agora a folha rola e a bandeja muda de linha.
3. Nomes de aldeia cortados pela borda da tela ou metade embaixo do painel. Agora o nome que não cabe inteiro some.
4. Sair do mundo pedia quatro vezes o botão de voltar. Agora bandeja e painel fecham juntos.
5. Letra branca em cima dos brinquedos do menu com contraste de 3,3 a 4,4. O plástico escureceu.
6. A data quase encostava na borda do relógio e o botão principal do menu pequeno tinha o peso dos outros.
7. A fumaça do meteoro era uma mancha lisa com um risco na diagonal e o raio parecia uma corrente. Os dois foram refeitos.
8. "Create world" saía do botão em inglês com a interface de 125% para cima.

## Conferência

Fotos do jogo rodando em 26/12/2026, 3440 x 1440, neve (clara), terra queimada com aldeia aberta (escura) e bandeja aberta sobre aldeia (cheia).

**Olhando**

1. Na borrada, primeiro aparece o mundo, que é o que se joga. Com a bandeja aberta, a bandeja. No menu, o mundo e o balde azul.
2. Em segundo vem o painel da direita quando alguém o abriu; nada disputa com ele. No menu, "Continuar" tem letra de 66 px contra 33 dos outros.
3. Sem o título: areia, balde, castelo e peixe de plástico em volta de um mundo visto de cima. É um jogo de brincar de fazer mundo.
4. Nenhum desta pasta tem a mesma pele. O `tordesilhas` também tem mapa com painéis, mas é papel e tinta; aqui é pixel e plástico claro.
5. Quatro caixas com tudo fechado (placar, relógio com mapa, abas, painel): cada uma existe porque o fundo muda de neve para carvão.
6. A descrição do poder ("Põe no mundo a espécie escolhida embaixo") continua sendo frase: há 188 poderes, e o ícone sozinho não explica o efeito.
7. Botão tem base escura de uma linha e luz em cima; rótulo não tem base. O escolhido é amarelo, o foco é moldura amarela.
8. O mundo ocupa a largura toda. O que se compara com o mapa (placar, relógio, abas) fica embaixo e em cima dele; o aviso urgente sai no centro.
9. Não. Os números de desempenho só aparecem se a pessoa ligar nas opções.
10. Vícios: 1 (poderes em grupos com espaço), 3 (números com desenho), 7 (aviso no centro), 14 (menor letra com 28,9 px em 1080p), 16 (nome de aldeia tem placa), 21 (nome do poder aparece no foco e no ponteiro), 23 (amarelo só para escolhido e foco), 26 (o menu são brinquedos espalhados na areia, sem coluna) e 27 conferidos um a um nas fotos. Fica do 21 o que é escolha: 40 ícones com o nome escrito embaixo de cada um não cabem, e o nome sai na linha de cima.

**Medindo**

11. `ui_check.py` saiu com 0 nas três folhas. Só reclama da última linha da lista de obras, cortada pela borda da lista porque a lista continua.
12. Pior contraste: clara 4,66 (data na crônica), escura 5,15 e cheia 5,33 (nome da aldeia). No menu, 4,31 no título, que tem 198 px e pede 3.
13. Em 1920 x 1080 e em 200% nada corta. Em 200% somem o mapa pequeno e o placar enquanto a bandeja está aberta, por falta de lugar.
14. `every_text_fits` abre 28 telas em duas resoluções, cinco tamanhos e duas línguas, e nenhum texto sai do botão nem da tela.

**Usando**

15. `navegacao.json`: 20 lugares com cada um dos três aparelhos, todos com volta, zero problemas.
16. O foco volta para onde estava: é o que o percurso com teclado e controle confere em cada volta.
17. Direcional segurado espera 400 ms e repete a cada 110. As telas entram em passos e aceitam o botão desde o primeiro quadro. Trocar de aparelho no meio troca os desenhos dos botões na hora; isso foi visto no percurso, não medido à parte.
18. Faltam de propósito: resolução (a tela cheia é sem borda e usa a do monitor), legenda (não há fala). Troca de teclas, tamanho da interface, painéis completos, mínimos ou nenhum, tremor e idioma estão lá.

### Na 3.1.0 (26/12/2026)

Os desenhos do mundo mudaram e os ícones vieram junto. Visto nas fotos e consertado: ícones de construção encostando na linha de baixo da lista de obras; retrato de gente com um terço da moldura; retrato de construção sempre no azul dos humanos, mesmo sendo casa de anão. O retrato agora é desenhado na hora para quem está no painel, com o rosto, a roupa e a cor do reino. Medido de novo: as três folhas saem com 0; pior contraste 4,98 na HUD e 4,31 no título do menu (198 px, pede 3).

### Na 4.0.0 (27/12/2026)

Mudaram: o relógio (faixa do ano com as quatro estações, meia velocidade, 16 e adiantar), a barra do poder (ponta do pincel e desfazer), as opções (música, dia e noite) e a tela de criar (formato e rios). Medido de novo no jogo rodando, com neve, noite com o painel da aldeia aberto e bandeja aberta: as três folhas saem com 0, pior contraste 4,98 na HUD e 4,31 no título do menu. Consertado no caminho: o nome da aldeia encostava 3 px na linha de baixo, e "Minérios" passava por cima da dica na tela de criar com a interface em 125%.
