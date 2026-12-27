# Changelog: worldbox-2

A versão mais nova fica em cima. Ela mora aqui e no `Cargo.toml` (até a 2.1.1, no `package.json`), sempre com o mesmo número.

## 4.0.0 (27/12/2026)

O mundo ganhou som de verdade, música, noite, desastres que se veem chegar e um chão novo.

**Os mundos salvos continuam abrindo.** Ao abrir um deles, as ruas das aldeias são traçadas de novo. Já uma **semente** agora dá outro mundo: o terreno mudou desde a primeira linha.

**Novo**

- **Oito músicas**, compostas para o jogo e tocadas por instrumentos feitos em código: uma para o menu, uma para cada estação, uma para a noite e duas para a guerra, que entram quando uma guerra é declarada. Entre uma e outra o mundo respira. O volume da música é separado, em Opções.
- **Doze bichos:** galinha, vaca, cavalo, elefante, camelo, leão, macaco, jacaré, tartaruga, baleia, caranguejo e urso-polar. Cada um vive na terra dele, come o que é dele e foge de quem deve.
- **Nove poderes de destruição:** bomba atômica, buraco negro, raio orbital, vulcão novo, chuva ácida, granizo, tempestade, gafanhotos e horda de zumbis.
- **Dia e noite.** A luz fica dourada no fim da tarde e azul à noite, e as janelas acendem. Dá para desligar em Opções.
- **Adiantar o tempo:** 1, 10 ou 50 anos de uma vez, com o progresso na tela e um botão de parar. No fim o jogo conta o que mudou.
- **Desfazer.** O botão ao lado do pincel (ou `Z`) devolve o mundo inteiro para antes do último toque, várias vezes.
- **Pincel redondo, quadrado e solto**, com o contorno do tamanho certo no mapa. `Shift` ou `Ctrl` com a roda do mouse muda o tamanho, e `Q` volta à ferramenta anterior.
- **Cinco formatos de mundo:** continentes, uma terra só, arquipélago, mar no meio e duas terras. E um controle só para os rios.
- **Aldeia encolhe, se junta e some.** Quem perde gente devolve terra, os últimos moradores mudam para a vizinha, e um reino de uma aldeia só pode entrar em paz para um maior. Aldeias do mesmo reino se ligam por estradas.

**Mudou**

- **Todos os sons foram refeitos**, em estéreo e com eco. Cada bicho tem a voz dele quando você chega perto, cada povo tem o seu jeito de falar, cada desastre tem o seu ronco, e há grilos à noite e martelos na vila.
- **Os desastres levam tempo.** O meteoro cai do céu, o tornado anda, a onda corre terra adentro, o terremoto se espalha, a era do gelo e a seca avançam. No fim a crônica conta mortos e obras no chão.
- **A geração de mundo foi refeita:** golfos, penínsulas, serras em cadeia, chuva que para na serra, rios que dão volta, gelo quebrado no mar. As bordas do mapa não são mais um quadro escuro: o mar fica raso na borda.
- **As nuvens cobrem o mapa inteiro**, em frentes que nascem, andam e se desfazem. Antes ficavam só nas bordas.
- **Bichos, gente e monstros são menores** no mapa, e tudo assenta no chão: a base das figuras tem terra e sombra, e o chão em volta das construções é batido.
- **Aldeia com cara de aldeia:** praça no meio, ruas que se aproveitam em vez de uma por casa, lavoura junta em volta do moinho e muralha fechada, com portões e torres.
- **O fogo da praça afasta fera.** Só um bicho faminto entra na aldeia atrás de gente. Antes os primeiros moradores de um povo podiam acabar na barriga de dois ursos, e um povo inteiro sumia em três de cada oito mundos.
- Velocidades: meia, 1, 2, 4, 8 e 16. O relógio mostra o ano inteiro numa faixa com as quatro estações.
- O chão queimado se recupera quando o mato volta. Antes um mundo velho acabava marrom.
- Bicho procura a terra dele: pasta lá, tem cria lá, e quando uma caçada o leva para longe ele volta. Antes havia pinguim passeando no deserto.

## 3.2.1 (27/12/2026)

**Corrigido**

- O botão debaixo do mouse acende mesmo com a mão devagar. Em monitor de muitos quadros por segundo ele podia ficar apagado.
- Com o mouse, só acende o que está debaixo dele. Antes o último botão continuava aceso depois que o cursor saía, e a área de clique parecia errada.

## 3.2.0 (26/12/2026)

O mundo passou a funcionar como prometia: os povos param de morrer à toa, crescem, fazem comércio e tomam terra uns dos outros. Os desenhos não mudaram.

**Os mundos salvos continuam abrindo**, e seguem daqui com as regras novas. Já uma **semente** agora dá outra história: o terreno, os rios e as aldeias do começo são os mesmos, o que acontece depois muda.

**Novo**

- **A guerra conquista aldeia.** Soldados que seguram a praça inimiga, em número maior que a defesa, vão quebrando a resistência dela. Quando cai, a aldeia muda de bandeira com o povo, as casas e o chão. Antes só aldeia vazia mudava de dono, e em 20 mil passos não acontecia nenhuma vez.
- **Quem perdeu a aldeia procura outra**, do mesmo reino ou de um povo que o aceite, em vez de vagar nas ruínas até morrer.
- **Inimigo em comum aproxima.** Dois reinos em guerra com o mesmo terceiro tendem a virar aliados.

**Mudou**

- **O comércio acontece.** O mercado é construído mais cedo, a moeda é descoberta mais cedo e as caravanas vão mais longe. Antes quase nenhum mundo fechava um negócio.
- O exército marcha junto para a mesma aldeia inimiga, em vez de cada soldado ir para um lado, e come do celeiro inimigo quando chega.
- Subir montanha é mais lento que andar no plano.
- Colônia nova só nasce onde dá para chegar a pé. Para atravessar o mar, só de navio.
- Celeiro vazio aperta aos poucos. Antes matava a aldeia inteira antes de alguém trazer comida.

**Corrigido**

- **Gente morrendo de fome com o celeiro cheio.** Era a maior causa de morte. A aldeia inteira corria atrás de um bicho até o outro lado do mapa, quem trabalhava longe não voltava para comer, e muita gente ficava presa na quina de um morro ou de um lago.
- O poder de erguer montanha abria um buraco de mar no meio dela.
- Embarcar colonos descontava cada pessoa duas vezes da aldeia, e navio que não achava terra perdia a tripulação. Agora ela volta para casa.
- Depois de carregar um mundo, família nova podia nascer com o número de uma antiga.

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
