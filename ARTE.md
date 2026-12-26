# Arte do WorldBox 2

Todo o desenho do jogo é pixel art feito por código, em `crates/game/src/art/`. Não há arquivo de imagem no projeto, fora o
ícone. Cada figura é desenhada uma vez, em pixel inteiro, e guardada na placa de vídeo.

## As regras do desenho

- **16 pixels por tile**, sem suavizar borda. O pixel do mundo nunca muda de tamanho dentro de uma figura.
- **Âncora na base, no meio.** A coisa fica de pé no tile dela e o resto sobe por cima dos vizinhos.
- **Contorno escuro de um pixel**, tons chapados, luz vinda do alto à esquerda, sombra em pontilhado.
- **Tudo olha para a direita.** Para a esquerda é o espelho, feito na hora.
- **Animação em passos**: três quadros (parado e dois passos), nunca deslizando.
- **A casa é a régua.** Uma pessoa tem perto de um terço da altura dela e nenhuma árvore passa do telhado. Os tamanhos estão
  em `sprite`, nas tabelas de `crates/sim/src/data/tables.rs`, e mudar um deles muda a escala do mundo.

## Onde está cada coisa

| O quê | Arquivo |
|---|---|
| Pincel de pixel (formas, contorno, luz, pontilhado) | `art/pen.rs` |
| Árvores, arbustos, pedras, minérios | `art/nature.rs` |
| Povos, bichos, monstros, roupa, armas e passos | `art/beings.rs` |
| Construções, por material e por povo; barcos | `art/buildings.rs` |
| Ícones da interface | `art/icons.rs` |
| Brinquedos do menu | `art/molds.rs` |
| Chão, água, neve, estrada, lavoura, fronteira | `world/terrain.wgsl` e `world/looks.rs` |
| Fogo, fumaça, raio, explosão, nuvem | `world/objects.rs` e `world/sprites.wgsl` |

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
