# Changelog: worldbox-2

A versão mais nova fica em cima. Ela mora aqui e no `Cargo.toml` (até a 2.1.1, no `package.json`), sempre com o mesmo número.

## 3.1.0 (26/12/2026)

Todos os desenhos do mundo foram refeitos, ainda em pixel art. As regras do mundo não mudaram: os mundos salvos continuam iguais, com a mesma história.

**Novo**

- **Construções com profundidade.** As 22 construções mostram a frente e o telhado inteiro subindo para trás, com telha, viga, janela acesa e porta. Mudam com o material, com o povo e de uma para a outra. Lavoura agora tem trigo, cenoura e outras plantas.
- **As estações aparecem nas árvores.** Cerejeira na primavera, copa amarela, laranja e vermelha no outono, galho pelado no inverno, com pétala e folha caindo.
- **Gente com cara própria.** Rosto, barba e cabelo variam, a roupa segue o ofício e a cor do reino, e a arma, o escudo, a armadura e a ferramenta aparecem na mão e no corpo.
- **Tornado, tsunami e terremoto agora aparecem na tela**: o funil girando com o que arrancou, a parede de água com espuma e a poeira subindo. Erguer e derrubar construção também levanta poeira.
- **O retrato do painel é o da própria pessoa** em que você clicou, e o da construção mostra o material e o povo dela.

**Mudou**

- **Tudo no mapa ficou 20% menor**, para as aldeias e florestas respirarem. Dá para chegar mais perto do que antes.
- Árvores, pedras e minérios têm oito desenhos de cada um. As que ficam na frente de uma construção são menores, para não escondê-la.
- Bichos e gente andam com mais quadros, preparam o golpe antes de bater, trabalham e descansam. Na água, afundam até o peito.
- Grama, rocha, barranco e fronteira redesenhados. A fronteira do reino virou uma faixa listrada da cor dele.
- A explosão tem fogo com brasa por dentro, onda no chão e fumaça que se desfaz em pedaços. Meteoro cai com cauda, incêndio solta fagulha, bênção e maldição soltam estrelinhas.
- Guerra, alerta e doença aparecem como desenhos pequenos em cima da pessoa.

**Corrigido**

- Neve pintava árvore e pedra inteiras de branco. Agora ela só assenta por cima.
- Os desenhos se encostavam na lista de obras da aldeia.
- O retrato de gente e bicho pequeno sobrava na moldura.

## 3.0.0 (26/12/2026)

O jogo foi reescrito do zero em Rust. Agora é um programa nativo do Windows, um `.exe` só, sem Electron, e o mundo foi todo redesenhado, ainda em pixel art.

**Novo**

- **Mundo redesenhado, 16 pixels por quadro de terra.** Árvore, casa, bicho, gente, água, neve, montanha e estrada ganharam desenho novo, com contorno, luz, sombra e fumaça de chaminé. O relevo faz sombra e o mar tem fundo.
- **Interface nova, de forminha de areia.** Os poderes ficam em oito gavetas embaixo, com desenho próprio para cada um dos 188. A ficha do que você clicou abre à direita. O mapa ocupa a tela toda.
- **Menu principal.** Seu último mundo aparece vivo dentro da caixa de areia, e "Continuar" leva direto para ele.
- **O mundo se guarda sozinho** a cada cinco minutos e ao sair. Mundo sem nome que seria trocado por outro vai para os mundos salvos, com o nome e o ano dele.
- **Controle.** Dá para jogar inteiro com ele, só com o teclado ou só com o mouse. Todas as teclas e botões podem ser trocados.
- **Inglês**, ao lado do português. A troca vale na hora, inclusive na crônica.
- **Avisos no alto da tela** para guerra, revolta e feito raro; clicar leva ao lugar.
- **Opções**: tamanho da interface, painéis cheios, mínimos ou nenhum, tela cheia, limite de quadros, sombras, brilho, nuvens, tremor, menos movimento e três volumes.

**Mudou**

- **A simulação é a mesma, só que mais rápida.** A mesma semente gera exatamente o mesmo mundo da 2.1.1, com a mesma história. Cada passo custa de 1,4 a 2,6 vezes menos, e ela roda separada do desenho: mundo pesado não trava mais a tela.
- Raio, meteoro, fogo e explosão foram refeitos.
- Os sons foram refeitos no programa novo, ainda sem arquivo de áudio nenhum.
- O programa instalado passou de uns 230 MB para 18 MB.

**Corrigido**

- Dois mundos abertos na mesma sessão não dividem mais nada entre si.
- Abrir o jogo duas vezes traz a janela que já estava aberta, em vez de deixar duas gravando os mesmos mundos.

**Saiu**

- O Electron e tudo o que era da versão em TypeScript. O código antigo continua na versão v2.1.1 do repositório.

Os mundos salvos na 2.x abrem nesta. **Quem está na 2.1.1 não atualiza pelo botão**: é preciso instalar de novo pelo `instalar.bat` ou pelo comando do README, e o instalador tira a versão antiga.

## 2.1.1 (17/10/2026)

**Corrigido**

- **O jogo instalado tem ícone próprio.** O atalho "WorldBox 2" (área de trabalho e menu Iniciar) e a janela mostravam o ícone do Electron; agora mostram um mundo em blocos, desenhado para o jogo. Quem já tem a cópia instalada: atualize pelo botão da aba de ajustes (a janela e a barra de tarefas pegam o ícone novo) e, para o atalho, rode o `instalar.bat` de novo (os mundos salvos não são mexidos).

## 2.1.0 (17/10/2026)

**Novo**

- **Instalar como aplicativo.** Dois cliques no `instalar.bat` da pasta do projeto instalam o jogo em `%LOCALAPPDATA%\WorldBox 2`, com atalho "WorldBox 2" na área de trabalho e no menu Iniciar. Ele baixa o Electron oficial e confere pelo SHA-256 antes de usar. Os mundos salvos são os mesmos de antes.
- **Botão de atualizar**, na aba de ajustes: mostra a sua versão, procura a mais nova no GitHub, mostra o que mudou e atualiza. O pacote é conferido pelo SHA-256 antes de trocar qualquer coisa, só o código do jogo é trocado (os mundos salvos nunca) e, se a versão nova não abrir, o jogo volta sozinho para a anterior e avisa.
- Rodando da pasta do projeto, o botão procura e mostra a versão nova, mas manda atualizar com `git pull`: quem se atualiza pelo botão é a cópia instalada.

**Mudou**

- O repositório no GitHub passou a ser público, com licença MIT.

## 2.0.0 (16/10/2026)

O mundo ganhou ano com estações, gente com ofício, som, bicho que dá passo e criatura que acha o caminho. Fecha tudo o que estava aberto no roteiro.

**Novo**

- **Estações do ano.** Primavera, verão, outono e inverno, mostradas na barra de baixo numa cor por estação. Na primavera o mato cresce rápido e os bichos têm filhote; no verão chove menos, a lavoura seca e a savana pega fogo sozinha de vez em quando; o outono é a colheita; no inverno a neve cobre o campo das terras frias, o mato para e a vila vive do celeiro. A neve vem e vai com o ano, sem trocar o tipo do chão.
- **Ofícios.** Todo adulto de vila é lavrador, lenhador, mineiro, construtor, ferreiro, mercador ou estudioso, e a vila escolhe quantos de cada pelo que falta no celeiro e pelo foco que você mandou. Cada um ganha perícia com o trabalho (o mestre traz metade a mais que o aprendiz), e com fome todo mundo larga o ofício e vai buscar comida. Clique numa pessoa para ver o ofício e a perícia; a ficha da vila mostra quantos de cada.
- **Preço por oferta e procura.** Cada material tem um preço do mundo inteiro, que sobe quando falta e desce quando sobra. A aba mundo mostra a tabela, com seta quando o preço está fora do normal.
- **Poço, banco e quartel com função.** O poço rega a lavoura, segura a seca do verão e apaga incêndio dentro da vila; o banco guarda o ouro num cofre quatro vezes maior, rende juros e barateia a compra; o quartel treina os soldados, que batem mais forte.
- **Som**, todo gerado na hora: vento, mar, chuva e fogo conforme o que está na tela, passarinho na primavera, e um som para raio, meteoro, vulcão, vila fundada, guerra, paz e descoberta. Volume e "sem som" na aba de ajustes.
- **Animação.** De perto, quem está indo a algum lugar dá passos: as pernas alternam, a asa bate, o peixe balança o rabo, a cobra ondula. Com o jogo pausado, todo mundo congela no meio do passo.
- **Busca de caminho.** Quem tem para onde ir e bate num lago, num rio ou numa enseada contorna em vez de ficar preso. O peixe faz o mesmo com a terra.

**Mudou**

- **Equilíbrio entre os povos**, medido em doze sementes antes e depois: os orcs passaram a ter filhos mais devagar e em ninhadas menores, os elfos um pouco mais depressa, e todo povo procura casa para ter filho com mais frequência. Os orcs, que ficavam em média com 41% da gente do mundo, caíram para 30%, e os elfos subiram de 11% para 15%; humanos e anões ficaram com 25% e 30%. Ainda é comum um povo crescer bem mais que os outros numa partida.
- A vila com casas recebe menos gente de fora: a imigração é para a vila que ainda não tem onde nascer ninguém.
- **A mina procura a rocha.** Ela podia entrar na montanha, mas ia para o primeiro lote livre e acabava no meio do campo; agora tenta primeiro um lote na serra.

## 1.0.0 (14/10/2026)

Primeira entrada deste changelog. O `package.json` dizia 0.1.0, o número que veio de quando o projeto foi criado; como o projeto já funciona e é usado, a versão passou a 1.0.0 (decisão sua, em 14/10/2026). O que veio antes está no histórico do git. Os marcos principais:

- 02/09/2026: o god-game em tiles como app de desktop, com o update de política, genética e 188 ferramentas.
