# Arte do WorldBox 2

Todo o desenho do jogo é pixel art feito por código, em `crates/game/src/art/`. Não há arquivo de imagem no projeto, fora o
ícone. Cada figura é desenhada uma vez, em pixel inteiro, e guardada na placa de vídeo.

## As regras do desenho

- **Desenho feito a 16 pixels por tile e mostrado a 20** (`WORLD_PX`, em `pen.rs`): tudo aparece com 80% do tamanho, e o chão usa a
  mesma grade. Sem suavizar borda; o pixel do mundo nunca muda de tamanho dentro de uma figura.
- **Construção tem profundidade só para trás, nunca para o lado** (decisão do Felipe): vê-se a frente e o telhado. A inclinação é
  `RISE`, em `solid.rs`, escolhida comparando 0,4, 0,6, 0,8 e 1,0 dentro do jogo.
- **Âncora na base, no meio.** A coisa fica de pé no tile dela e o resto sobe por cima dos vizinhos.
- **Ser vivo é pequeno** (`art/small.rs`), desenhado para o tamanho em que aparece, e não encolhido.
- **A figura assenta no chão** (`seated`, em `pen.rs`): a base perde o contorno preto, ganha a cor da terra e uma sombra rente.
- **Contorno escuro de um pixel**, tons chapados, luz vinda do alto à esquerda, sombra em pontilhado.
- **Tudo olha para a direita.** Para a esquerda é o espelho, feito na hora.
- **Animação em passos**, nunca deslizando: parado, passos, preparar o golpe, bater e descansar.
- **A árvore na frente de uma construção é desenhada menor**, para não escondê-la.
- **A casa é a régua.** Uma pessoa tem perto de um terço da altura dela e nenhuma árvore passa do telhado. Os tamanhos estão
  em `sprite`, nas tabelas de `crates/sim/src/data/tables.rs`, e mudar um deles muda a escala do mundo.

## Onde está cada coisa

| O quê | Arquivo |
|---|---|
| Pincel de pixel (formas, contorno, luz, pontilhado) | `art/pen.rs` |
| Árvores, arbustos, pedras, minérios | `art/nature.rs` |
| Povos, bichos, monstros, roupa, armas, barcos e passos | `art/beings.rs`, com os bichos pequenos em `art/small.rs` |
| Construções, por material e por povo | `art/buildings.rs`, montadas com os sólidos de `art/solid.rs` |
| Ícones da interface | `art/icons.rs` |
| Brinquedos do menu | `art/molds.rs` |
| Chão, água, neve, estrada, lavoura, fronteira | `world/terrain.wgsl` e `world/looks.rs` |
| Fogo, fumaça, raio, explosão, nuvem | `world/objects.rs` e `world/sprites.wgsl` |
| Desastres (meteoro, tornado, onda, buraco negro...) | `world/disasters.rs` |
| Luz do dia e da noite | `sun`, em `app.rs`; as janelas acesas são os pixels marcados por `lamps`, em `art/buildings.rs` |

## Para ver tudo de uma vez

```powershell
cargo run -p worldbox2 --bin art_sheet -- folha.png
```

Cada figura num arquivo separado, em PNG transparente (é daqui que saem o ícone e as artes da loja):

```powershell
cargo run -p worldbox2 --bin art_export -- uma-pasta
```

## Desenho feito à mão

O jogo ainda não carrega PNG. Se um dia entrar desenho do Aseprite, o lugar é o `world/atlas.rs`: procurar o arquivo pelo
`id` da coisa antes de desenhar por código, e cair no código quando ele não existir. As regras acima valem para o desenho.
