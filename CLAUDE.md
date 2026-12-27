# CLAUDE.md: worldbox-2

Instruções e mapa do projeto para qualquer sessão de agente (Claude Code, Grok ou Codex) aberta aqui.
O `CLAUDE.md` da pasta-mãe continua valendo; este manda no que for específico.

---

## 1. O que é

Sandbox de simulação de mundo inspirado no WorldBox: terreno gerado por semente, biomas, animais com necessidades próprias,
civilizações que fundam aldeias, constroem, guerreiam e fazem as pazes, e poderes de criação e destruição na mão do jogador.

**Aplicativo nativo em Rust desde a 3.0.0 (26/12/2026)**, reescrito do TypeScript com Electron a pedido do Felipe. Um `.exe`
só, sem arquivo ao lado. O código antigo está na tag `v2.1.1`.

**É pixel art e continua pixel art** (ele lembrou disso no meio da reescrita). "Mais bonito" nunca quer dizer trocar o
estilo: pixel inteiro, sem suavizar, contorno de um pixel, tons chapados, pontilhado de Bayer, animação em passos.

O repositório é **público, MIT**: nada pessoal no código, nas fotos nem nos textos. O código é todo em inglês; os `id` dos
dados e as chaves do save ficaram em português porque é assim que os mundos salvos foram escritos.

Como jogar está no `README.md`. O porquê das regras do mundo e tudo o que já quebrou nelas está em
[`docs/simulacao.md`](docs/simulacao.md): **ler antes de mexer em `crates/sim`**.

## 2. Como rodar e como conferir

| Comando | O que faz |
|---|---|
| `cargo run -p worldbox2 --bin worldbox2` | abre o jogo. `WORLDBOX2_HOME=<pasta>` usa outra pasta de dados, `WORLDBOX2_MUTE=1` cala |
| `cargo test -p sim --profile quick` | a simulação (uns 2 minutos): regras, save e os mundos de ouro |
| `cargo test -p worldbox2 -p game-ui-kit` | saves, atualizador, som, e a interface percorrida por mouse, teclado e controle. **Os dois pacotes juntos:** só o `game-ui-kit` recompila o egui inteiro |
| `cargo run --profile quick -p lab -- run` | roda um mundo sem janela e conta o que aconteceu; `diag` (de que cada espécie morreu), `balance` (fatia de cada povo em várias sementes) e `pulse` (o jogo está vivo? fome, comércio, conquistas, alianças e nível das vilas, em várias sementes: rodar antes e depois de mexer em regra) |
| `cargo run -p worldbox2 --bin photos -- <dados> <pasta> 3440 1440 menu hud` | fotos do jogo sem janela, com o layout ao lado para o `ui_check.py`. `FPS=1` mede; `WORLDBOX_FAST_CARD=1` usa a placa dedicada |
| `python tools/window_test.py` | o `.exe` de verdade, numa área de trabalho que ninguém vê e mudo: cria um mundo pelo teclado, fecha, abre de novo e continua |
| `python tools/update_test.py` | o fim da atualização com o `.exe` de verdade, escondido: a versão antiga vigia a nova, sai de cena quando ela abre, e volta sozinha quando ela quebra. O pacote conferido e a troca dos arquivos têm teste em `update.rs` |
| `tools\build.ps1`, depois `python tools\package.py` | o `.exe` de entrega (sem caminho do PC dentro) em `target\pacote` |
| `instalar.bat` | compila, empacota e instala (atalhos na área de trabalho e no Menu Iniciar) |
| `ferramentas\publicar-versao.ps1` | a release no GitHub. **Publicar é decisão do Felipe**, como o push |

Jogo dele se testa sempre **escondido e mudo**, com 2 jobs de compilação e prioridade baixa.

## 3. Como é organizado

```
crates/sim    o mundo: sem janela, sem texto, sem estado global. Ler crates/sim/API.md
crates/game   a janela, o desenho, a interface e o som
crates/lab    ferramentas de linha de comando da simulação
ui-kit        comportamento de interface sobre o egui (foco, voltar, teclas, controle), sem aparência nenhuma
assets        ícone, letras (Galmuri, SIL OFL) e textos: sim.tsv e ui.tsv, chave, português, inglês
tools         compilar, empacotar, instalar, testar a janela, gerar letra, ícone e artes
docs/ui       a direção da interface, as provas e a conferência
```

Cada arquivo começa dizendo o que faz. O que não dá para ver num arquivo só:

- **A simulação mora numa thread** (`worker.rs`). O desenho nunca lê o `World`: recebe um `View` pronto (`feed.rs` copia,
  `view.rs` descreve) e os números da interface (`facts.rs`). Passo pesado da simulação não segura quadro.
- **A frase nasce sem idioma** (`word.rs`): chave e valores, traduzidos na hora de desenhar. Trocar o idioma troca a crônica.
- **Nenhuma imagem no projeto.** `art/` desenha tudo por código com `pen.rs` (o pincel de pixel); cada figura vai para o
  atlas na primeira vez que aparece. O ícone é a exceção: `tools/make_icon.py` montou com as figuras do `art_export` da 3.0.0, e
  rodar de novo com as da 3.1.0 piora (o castelo encolhe): se precisar de outro, desenhar no tamanho dele.
- **Construção é feita de sólidos** (`art/solid.rs`, um traçador de raios de bolso): só frente e telhado, **nunca lado** (decisão do
  Felipe). O desenho é feito a 16 pixels por tile e mostrado a 20 (`WORLD_PX`), porque ele achou o mapa lotado. Regras no `ARTE.md`.
- **Todo som e toda música são feitos por código** (`sound/`), numa thread à parte. Agente não ouve: o que dá é medir
  (`KEEP=<pasta> cargo test -p worldbox2 --lib keep -- --ignored` escreve os `.wav`), e dizer que foi só medido.
- **O chão é um shader** (`world/terrain.wgsl`): uma textura de dados por tile, e o pixel art sai na placa. Território em
  faixa listrada, neve por limiar de temperatura.
- **Save em JSON, com as chaves da versão 2.** Mundo da 2.x abre na 3.0. Pasta: `%APPDATA%\worldbox-2\mundos`, a mesma.
  O mundo em andamento fica em `continuar.wb2` (gravado ao sair e a cada 5 minutos).

### A mesma semente dá sempre o mesmo mundo

Até a 3.1.0 era o mundo do TypeScript, bit a bit; isso provou a reescrita e custou a aritmética do JavaScript (`js.rs`), o
seno e o cosseno do V8 (`trig.rs`) e conjuntos que lembram a ordem de inserção (`ordered.rs`). Na **3.2.0** as regras mudaram
e na **4.0.0** o terreno também, os dois a pedido do Felipe: hoje nada na mesma semente é igual à versão 2.
`tests/golden.rs` guarda os resumos, agora escritos pelo Rust.

- Otimização **nunca** muda um resumo. Mudou, é defeito.
- Regra nova muda, e é decisão: regravar na mesma tarefa (`cargo test -p sim --profile quick --test golden -- --ignored rewrite`),
  dizer no changelog e conferir que mundo salvo antigo abre e anda.
- Os seis defeitos herdados da versão 2 foram consertados na 3.2.0, e as regras novas têm teste em `tests/rules.rs`.

## 4. Interface

Direção: **forminhas de areia**. Painel é a bandeja de plástico claro, botão é a forminha com base escura e luz em cima,
barra é a canaleta de areia colorida; no menu, o último mundo aparece vivo dentro da caixa de areia, e as opções são
brinquedos largados em volta. Amarelo só para o que está escolhido e para o foco. Letra: Galmuri 11 Bold. Detalhes, medidas e
defeitos já corrigidos em [`docs/ui/plano.md`](docs/ui/plano.md).

- Um pixel de arte vale duas unidades, e toda borda cai nessa grade (`look::a(n)` para medir em pixels de arte).
- Mudou tela, texto ou tamanho: rodar os testes da interface e fotografar de novo.
- Texto novo entra nos dois idiomas; o teste `every_text_fits` acusa o que não cabe.
- Não se testa nem se ajusta para o monitor em pé nem para celular.

## 5. Atualizar e instalar

O botão fica em Opções (`update.rs`). Procura a release mais nova do repositório, confere o SHA-256 que o GitHub informa,
abre o programa novo com `--version`, troca, e a versão antiga vigia: se a nova não disser que abriu, ela volta sozinha.
O programa tem de se chamar `WorldBox2.exe`; rodando pela pasta do projeto o botão só avisa.

O pacote se chama `WorldBox2-X.Y.Z-windows.zip`, e **não** `worldbox-2-X.Y.Z.zip`, de propósito: é esse segundo nome que o
atualizador das versões em Electron procura, e ele não saberia abrir um `.exe`. Quem está na 2.1.1 atualiza pelo instalador.

O instalador põe o jogo em `%LOCALAPPDATA%\WorldBox 2`, tira o Electron que as versões antigas deixaram na mesma pasta, e
nunca toca nos mundos.

## 6. Medidas (26/12/2026, Core Ultra 9 285 e RTX 5070)

Quadro inteiro (simulação rodando, mundo, interface, espera da placa), 3440 × 1440, qualidade padrão, sem limite de quadros,
versão 3.1.0, com a placa quase livre (10% em uso por outros). Mediana e o 1% mais lento:

| Cena | Velocidade 1 | Velocidade 8 |
|---|---|---|
| Mundo médio, visto de longe | 1,8 ms (572 fps), 2,9 ms | 1,9 ms (537 fps), 3,5 ms |
| Mundo médio, aldeia e floresta de perto | 1,5 ms (669 fps), 2,6 ms | 1,8 ms (569 fps), 3,9 ms |
| Mundo médio, gaveta aberta | 2,1 ms (487 fps), 3,3 ms | 2,4 ms (413 fps), 4,6 ms |
| Mundo grande, visto de longe | 2,8 ms (361 fps), 4,1 ms | 2,9 ms (347 fps), 4,5 ms |
| Planeta (2800 × 1600), visto de longe | 9,8 ms (102 fps), 21 ms | 12,9 ms (78 fps), 27 ms |

As medidas da 3.0.0 foram feitas com a placa disputada e não se comparam com estas. O castelo é a figura mais cara de desenhar pela
primeira vez (19 ms sem otimização, menos no `.exe`), e só acontece uma vez por material e povo.

Simulação, por passo, até a 3.1.0: mundo pequeno 0,20 ms (0,54 no TypeScript), médio 0,50 (1,11), grande 0,96 (2,24).

**Na 3.2.0** o mundo tem umas três vezes mais gente e o passo custa mais: em doze mil ticks, médio 0,35 para 0,59 ms, grande 0,64
para 1,06. Quadro inteiro com a placa 25 a 35% ocupada por outros programas (não se compara com a tabela): médio 449 fps, grande 354,
Planeta 101 na velocidade 1; na velocidade 8, 396, 328 e 61. O Planeta a 8 é o único no limite dos 60: comparando na mesma
hora, a 3.1.0 deu 65, 71 e 56 fps e a 3.2.0 deu 56, 61 e 59.

**Na 4.0.0** (27/12/2026, placa 5% ocupada por outros): médio 437 fps na velocidade 1 e 411 na 8; grande 389 e 393; um Planeta com
540 aldeias, 91 e 64. À noite, médio 528 e Planeta 83. Bomba atômica e tempestade não derrubam (o quadro mais lento de cada cem no
Planeta fica em 20 ms). O passo do mundo médio custa de 0,86 a 1,09 ms na média de 20 mil ticks.

O `.exe` tem 18 MB; o pacote da release, 7 MB. A pasta `target` cresce para alguns GB: limpar com `cargo clean` ao terminar (o
jogo instalado não depende dela).
