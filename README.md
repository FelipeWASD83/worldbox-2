# WorldBox 2

Um mundo em pixel art em cima da mesa: você gera um planeta, solta bichos e civilizações nele e assiste, ou interfere.
Inspirado no WorldBox, feito do zero.

É um **programa nativo para Windows**, escrito em Rust: um `.exe` só, que desenha direto na placa de vídeo. Em português e
em inglês.

![](docs/acervo/hero.png)

---

## Como instalar

Quem só quer jogar cola isto no PowerShell. Ele baixa a versão mais nova, confere o pacote, instala sem pedir administrador
e cria o atalho **WorldBox 2** na área de trabalho e no menu Iniciar:

```powershell
& ([scriptblock]::Create((irm https://github.com/FelipeWASD83/worldbox-2/releases/latest/download/instalar.ps1)))
```

Quem tem a pasta do projeto (com Rust e Python) dá dois cliques no `instalar.bat`: ele compila e instala o código atual.
Rodar de novo atualiza.

No jogo, em **Opções**, o botão de procurar atualização baixa a versão nova, confere e troca. Se ela não abrir, a anterior
volta sozinha. Os mundos salvos nunca são tocados.

Para remover (os mundos ficam):

```powershell
powershell -ExecutionPolicy Bypass -File tools\install.ps1 -Remove
```

---

## Como se joga

**A tela inteira é o mundo.** Em volta dele ficam poucas peças:

- **Embaixo, no centro, as oito gavetas de poderes** (terreno, biomas, natureza, vida, obras, destruição, reinos, saber),
  com 197 poderes. Abra uma, escolha um poder e use no mapa. Sem poder na mão, o clique serve para olhar.
- **Embaixo, à esquerda**, o minimapa (clique nele para ir até lá), o ano com as quatro estações, a velocidade (de meia a 16
  vezes) e o botão que **adianta 1, 10 ou 50 anos** de uma vez.
- **Com um poder na mão**, ao lado dele ficam o tamanho e o formato do pincel (redondo, quadrado ou solto) e o **desfazer**,
  que devolve o mundo inteiro para antes do último toque.
- **No alto, à esquerda**, quanta gente há, quantos reinos e quantas guerras.
- **No alto, no centro**, os avisos: guerra, revolta, feito raro. Clique num deles para ir até o lugar.
- **À direita, a ficha** do que você clicou: uma pessoa, um bicho, uma aldeia, um pedaço de chão. Na aldeia aparecem as
  **ordens**: foco do trabalho, imposto, fundar colônia, socorrer, diplomacia. A tecla `I` abre os números do mundo inteiro,
  os preços e a **crônica**, a história se escrevendo sozinha.

**O zoom troca o que a tela conta.** De longe é um mapa político: as fronteiras na cor de cada reino e o nome dos reinos.
De perto, os reinos dão lugar aos nomes das aldeias, e dá para ver as ruas, o telhado de cada casa e a arma de cada soldado.

### Controles

| O que fazer | Mouse e teclado | Controle |
|---|---|---|
| Mover o mapa | arrastar com o **botão direito**, ou `W A S D` e setas | alavanca esquerda |
| Aproximar e afastar | **roda do mouse**, `=` e `-` | gatilhos |
| Usar o poder, escolher | **botão esquerdo** (segure para pintar), `Enter` | A |
| Abrir os poderes | `Tab` | X |
| Números e crônica | `I` | Y |
| Parar o tempo | **espaço** | apertar a alavanca esquerda |
| Velocidade | `1` a `5`, `,` e `.` | direcional para os lados |
| Pincel menor e maior | `[` e `]`, ou `Shift` com a roda | direcional para cima e para baixo |
| Desfazer o último toque | `Z` | no botão da tela |
| Ferramenta anterior | `Q` | no botão da tela |
| Ir até o aviso | `F` | apertar a alavanca direita |
| Mostrar ou esconder os painéis | `F1` | Select |
| Largar o poder, voltar, pausar | `Esc` | B, Start |

Todas as teclas e botões mudam em **Opções**, junto do idioma, do tamanho da interface, do volume e do que aparece na tela.

---

## O que existe no mundo

### Bichos e gente

O mundo tem duas classes de ser vivo, e elas vivem de formas diferentes:

**Os irracionais**, vinte e cinco espécies, cada uma na terra dela: coelho, galinha,
ovelha, vaca, cavalo, veado, javali, raposa, lobo e urso nos campos e nas matas;
macaco, tigre, cobra e jacaré onde é quente e úmido; leão, elefante e camelo no
seco; pinguim e urso-polar no gelo; peixe, tubarão, baleia, tartaruga e
caranguejo no mar e na praia; e pássaro no céu. Têm um objetivo só: continuar
vivos e deixar filhotes. Comem fruta dos arbustos ou caçam, fogem de quem os come e
procuram par da própria espécie. Não constroem nada e não têm bandeira.

**Os inteligentes**, humanos, elfos, anões e orcs. Fazem tudo o que os bichos
fazem e mais: fundam aldeias, derrubam árvore, quebram pedra, cavam ferro e
ouro, constroem, fabricam equipamento, comerciam, guerreiam e fecham aliança.

**O céu tem tempo.** Nuvens atravessam o mundo levadas pelo vento. A maioria só
faz sombra; algumas trazem chuva, que **apaga incêndio** e faz o mato crescer
mais depressa, e, onde faz frio, a mesma nuvem vira neve. Um mundo pegando fogo
tem chance de se salvar sozinho quando a chuva chega.

**O mar tem gente nele.** Uma vila de beira-mar ergue um **porto** (só em praia
ou lago; rio é estreito demais) e a partir dele solta duas frotas:

- **pesqueiros**, que rodam o mar aberto juntando peixe e voltam quando o porão
  enche, é comida que não veio da lavoura;
- **navios de combate**, que patrulham a costa e, principalmente, **levam colonos
  para fundar vila do outro lado do mar**. Num arquipélago é isso que faz um
  povo sair da própria ilha.

**Os vulcões** não são enfeite: uma cratera em atividade cospe bombas de lava
para o alto, e onde elas caem o chão vira lava, a mata pega fogo e quem estava
perto se queima. No mar, a lava vira rocha nova e a ilha cresce.

**Os monstros**, dragão, aranha gigante e zumbi. Não nascem sozinhos: só
aparecem se você criar, ou, no caso do zumbi, se a praga se espalhar.

### O que tem no chão

**Água doce**, o mundo nasce com uma rede de drenagem inteira: nascentes no
alto, córregos de um tile que se juntam em afluentes, rios que engrossam rio
abaixo até desaguar no mar, e lagos onde a água encontra um vale sem saída.
Os rios largos vão dar em barcos mais para a frente. Quem mora na margem tem
terra mais fértil: o verde acompanha o curso mesmo no meio do seco.

**Mata**, árvore, árvore da selva, pinheiro, árvore do pântano e árvore seca,
cada uma no seu bioma e com o seu tamanho.
**Comida**, arbusto de frutas, palmeira e cacto.
**Pedra e metal**, pedregulho e veios de **ferro, carvão, cobre, estanho, ouro
e gemas**.

Só uma coisa por tile: onde tem árvore não tem minério, e vice-versa. A mata e
os arbustos voltam a crescer; minério não volta, quando acaba, acabou.

**Minério nasce no mundo inteiro**, e não só na serra: é mais farto onde a rocha
aflora (montanha, pico, terra rachada, vulcão) e cada metal tem os seus lugares
prediletos, cobre no deserto e na savana, carvão na taiga e no pântano, ouro
perto do rio e do vulcão. A única exceção é a neve: lá o chão está coberto e não
há o que garimpar.

Ferro e carvão só podem ser explorados por uma aldeia de nível 2, e ouro e gemas
só de nível 3. É o que faz uma civilização ter de crescer antes de virar
potência militar.

### A economia

Cada aldeia guarda comida, madeira, pedra, ferro, carvão e ouro, com um teto que
cresce conforme ela ergue celeiros. Os moradores saem para buscar exatamente o
que está faltando em casa.

Vinte tipos de construção, e todos fazem alguma coisa: casa (abriga e é onde
nascem os filhos), fogueira (a casa da era tribal), celeiro (guarda mais),
fazenda (produz comida), **moinho de vento** (rende mais comida e nasce cercado
de lavoura), **serraria** (rende mais madeira), **mina** (rende mais minério e é
a única obra que entra na montanha), **ferraria** (sem ela não se faz espada, e
é onde trabalham os ferreiros), **mercado** (compra e vende),
**templo** (mantém o ânimo), **biblioteca, prefeitura, templo e taverna**
(geram o conhecimento do reino), **porto** (barcos), muralha, torre, castelo e
ruína, que desmorona sozinha com o tempo.

- **Poço**: rega a lavoura da vila (cada um, até dois, rende mais comida), faz
  a seca do verão não pegar nela e apaga incêndio dentro do território várias
  vezes mais rápido. É a fila de baldes.
- **Banco**: guarda o ouro num cofre próprio (quatro vezes o celeiro), rende
  juros à vila e ao tesouro do reino, e a vila com banco compra mais barato.
- **Quartel**: treina os soldados da vila. Eles ganham experiência no pátio e
  batem mais forte quando a guerra chega.

As aldeias não espalham as obras ao acaso: cada construção vai para um lote de
uma malha ancorada na praça central, e a porta dela se liga à **rua** mais perto. É
o que faz a vila ter quarteirões e ruas em vez de telhados soltos no mato. A
vila rica se fecha numa **muralha** com portões e torres, e as vilas do mesmo
reino se ligam por estradas. A que perde gente encolhe, e os últimos moradores
mudam para a vizinha. Toda
obra precisa de uma faixa livre em volta, e nenhuma sobe na montanha, só a
mina, que existe justamente para isso.

**Casa é para entrar.** Cada uma tem lotação, e um casal só tem filho depois de
entrar numa. Quem está dentro some do mapa e não pode ser caçado nem atacado,
mas os seus poderes alcançam lá dentro do mesmo jeito.

**A vila tem tamanho máximo.** Cada nível domina até um tanto de chão; quando
enche, o reino só cresce de um jeito, mandando colonos fundar outra vila. É por
isso que um império aparece no mapa como um punhado de povoados ligados, e não
como uma mancha só que engorda para sempre.

Quem tem mercado escoa o excedente e compra o que falta, pagando em ouro, de
qualquer reino que conheça e com quem não esteja em guerra.

**O preço muda com a oferta e a procura.** Cada material tem um preço do mundo
inteiro: sobe quando muita vila precisa dele e pouca tem para vender, e desce
quando sobra. Cada negócio fechado encarece um pouco o que foi comprado, e cada
lote exportado barateia. Os números do mundo (tecla `I`) mostram o preço de cada coisa, com uma
seta quando ele está acima ou abaixo do normal.

### Gente com ofício

Todo adulto de uma vila tem um **ofício**, e a vila decide quantos de cada pelo
que está faltando no celeiro e pelo foco que você mandou:

- **lavrador, lenhador e mineiro** saem atrás do material deles. Quando o
  material do ofício sobra, ajudam no que falta.
- **construtor** faz a vila erguer obras mais depressa.
- **ferreiro** (só onde há ferraria) deixa o equipamento mais barato.
- **mercador** (só onde há mercado) vive do comércio.
- **estudioso** (onde há biblioteca, prefeitura ou templo) faz o reino
  descobrir mais rápido.

Cada um ganha **perícia** com o trabalho: o lenhador de vinte anos de mata traz
metade a mais de madeira que o aprendiz. Quem troca de ofício perde quase toda
a perícia, então a vila evita mexer em quem é bom. Se faltar comida, todo mundo
larga o ofício e vai buscar. Clique numa pessoa para ver o ofício dela.

### As estações

O ano tem **primavera, verão, outono e inverno**, e o relógio embaixo, à esquerda, mostra em
qual o mundo está.

- **Primavera**: o mato cresce rápido e os bichos têm filhote.
- **Verão**: chove menos, a lavoura rende menos (a não ser na vila com poço) e
  a savana seca pega fogo sozinha de vez em quando.
- **Outono**: a colheita. A lavoura rende muito mais.
- **Inverno**: a neve cobre o campo das terras mais frias, o mato para de
  crescer, a lavoura quase não rende e quase nenhum bicho tem filhote. A vila
  vive do que guardou no celeiro.

A neve vem e vai com o ano: o chão não muda de tipo, só fica branco por cima.

### O dia e a noite

A luz acompanha as horas: dourada no fim da tarde, azul à noite, com as janelas
das casas acesas. O dia é só luz, não muda a regra de nada, e dá para desligar
em Opções.

### O som e a música

Tudo o que se ouve é feito por código, sem arquivo de áudio nenhum. São oito
músicas: a do menu, uma para cada estação, a da noite e duas de guerra, que
entram quando uma guerra é declarada.

O mundo soa conforme o que está na tela: vento de longe, mar, chuva, fogo,
grilos à noite, martelos na vila. Perto o bastante, cada bicho tem a voz dele e
cada povo o seu jeito de falar. Os acontecimentos também soam, do lado em que
estão: o trovão, o assobio do meteoro antes do estrondo, o ronco do tornado, o
sino de vila fundada, a trompa da guerra. Geral, música, efeitos e ambiente têm
volumes separados em Opções.

### Os bichos andam de verdade

De perto, quem está indo a algum lugar dá passos: as pernas alternam, o
pássaro bate a asa, o peixe balança o rabo, a cobra ondula. Com o jogo
pausado, todo mundo congela no meio do passo.

E ninguém mais fica preso: quem tem para onde ir e bate num lago, num rio ou
numa enseada **procura o caminho** e contorna. O peixe faz o mesmo com a terra.

### Equipamento

Porrete, lança, espada, arco e machado de guerra; escudo de madeira e de ferro;
armadura de couro, cota de malha e armadura de placas.

A aldeia fabrica com o que tem e entrega ao soldado o melhor que a forja dela
alcança. Arma soma no golpe, escudo e armadura descontam do golpe recebido, o
arco atira de sete tiles de distância e ferro pesado atrasa quem o veste. Uma
aldeia farta de comida e pobre de ferro manda gente de porrete contra espadas,
e perde.

---

## Mandando no mundo

### Mandando nas civilizações

Clique numa aldeia e o painel de ordens aparece:

- **Foco do trabalho**, equilíbrio, lavoura, exército ou construção. Muda o que
  os moradores vão buscar, o que a aldeia constrói e quanta gente vira soldado.
- **Fundar colônia**, manda parte dos moradores abrir uma aldeia nova agora.
- **Socorrer**, envia metade do estoque para uma aldeia do reino que está
  passando fome.
- **Diplomacia**, declarar guerra, assinar a paz, firmar ou romper aliança com
  cada reino vizinho. Declarar guerra a alguém arrasta os aliados dele junto.

---

### O que um reino sabe

Nenhum reino começa sabendo que os outros existem. Para dois povos se
descobrirem, alguém de um tem de esbarrar no outro, ou pisar em terra que já
tem dono, e **voltar vivo** para a própria vila para contar. Quem morre no
caminho leva a notícia junto.

Enquanto dois reinos não se conhecem, não há relação, comércio nem guerra entre
eles, por mais que os territórios encostem. Abra o inspetor de uma vila para ver
quantos reinos o dela conhece, e o painel de ordens para ver a lista dos que
ainda estão na névoa.

Quando eles finalmente brigam, é por um motivo, e a crônica escreve qual:
fronteira disputada, ódio antigo entre os povos, vingança pelo sangue derramado,
fome, terra de sobra do lado de lá. Guerra acaba por cansaço, não por o motivo
passar, e depois de uma paz existe um período de trégua em que aquela guerra não
recomeça.

Se você quiser interferir: as ferramentas **Revelação**, **Semear ódio** e
**Trégua**, na gaveta *reinos*, agem em todos os reinos que tiverem gente ou terra
dentro do círculo. Para escolher a dedo os dois lados, use os botões *Revelar*,
*Ódio*, *Guerra*, *Paz* e *Aliar* no painel de ordens de uma vila.

Guerra muda o mapa. O exército marcha para a aldeia inimiga mais próxima e, se
segurar a praça com mais gente do que a aldeia tem para defendê-la, vai
quebrando a vontade dela até ela trocar de bandeira, com o povo, as casas e a
terra. Os moradores conquistados não esquecem na hora: ficam com a lealdade
baixa, e um dono ruim pode perdê-los numa revolta. Dois reinos que lutam contra
o mesmo inimigo se aproximam, e daí costuma sair aliança.

### Cada um é um

Duas pessoas do mesmo povo não são mais iguais. Cada uma pode nascer com
**traços**, forte, franzino, ágil, lento, gordo, magro, robusto, doentio,
sábio, tolo, ganancioso, generoso, destemido, covarde, belo, feio, fértil,
estéril, e eles não são enfeite de ficha: o forte bate mais e aguenta mais, o
gordo come mais e anda menos, o sábio faz o reino inteiro descobrir mais rápido,
o ganancioso junta ouro e é o primeiro a se revoltar contra um imposto, o belo
acha par antes de todo mundo.

Traço passa de pai para filho, e passa muito mais fácil quando os dois têm o
mesmo, é assim que uma família fica com cara própria. E de vez em quando nasce
alguém com um traço que ninguém na linhagem tinha.

Um deles é raro a ponto de virar notícia na crônica: o **imortal**. A velhice
não o alcança. Ele ainda morre de fome, de fogo ou de espada, mas, se ninguém o
matar, ele vai estar lá daqui a mil anos.

Clique numa pessoa para ver os traços dela; passe o mouse na linha para ver o
que cada um faz. A ferramenta **Mutação**, na gaveta *vida*, dá um traço sorteado a
quem estiver no círculo.

### Sangue misturado

Povos que não se detestam **têm filhos entre si**. Se um humano e uma elfa
moram na mesma vila, nasce um meio-elfo, com vida, porte e cor no meio dos
dois, e menos preconceito que qualquer um dos lados.

Isso depende inteiramente da política. Dois povos só passam a morar na mesma
vila quando os reinos deles se conhecem, não estão em guerra e se toleram; e o
que decide se eles se toleram é o mesmo ódio entre espécies que decide se vão à
guerra. Na prática: humano com elfo e humano com anão acontece sozinho; elfo com
anão e qualquer coisa com orc, não, a não ser que você passe séculos empurrando
esses povos para a paz, ou use a ferramenta **Revelação** e o comércio para
aproximá-los.

Meio-elfo, meio-anão, meio-orc e os outros três estão todos no jogo. Clique num
deles para ver de que dois povos ele veio.

### Do fogo ao aço

Uma civilização **não começa sabendo nada**. No primeiro minuto de mundo ela
sabe fazer fogo e lascar pedra, e mais nada: dorme em volta de fogueiras, come o
que acha e bate com porrete. Casa, lavoura, celeiro, moinho, forja, navegação,
moeda e aço são coisas que ela **descobre**, uma de cada vez, numa ordem que
depende do que já sabe.

O que faz um povo descobrir mais rápido é o que ele constrói. Biblioteca,
prefeitura, templo e taverna geram conhecimento, e a biblioteca sozinha vale
mais que cem habitantes. Um império que ergue biblioteca alcança o aço enquanto
o vizinho que só levantou muralha continua fervendo cerveja.

**Do que um povo constrói também depende do que ele sabe.** São quatro
materiais, do pior para o melhor: palha e barro, madeira, pedra e pedra lavrada.
Quem só descobriu a carpintaria constrói de madeira, e prédios de madeira
abrigam menos gente e caem mais fácil que os de pedra. Como o material fica
gravado em cada construção na hora em que ela é erguida, uma cidade velha mistura
as duas coisas: a choça da fundação continua de barro ao lado do castelo de
cantaria. Clique num prédio para ver de que ele é feito e por qual povo.

Se quiser empurrar: a ferramenta **Iluminar**, na gaveta *reinos*, entrega de graça
a próxima descoberta a todos os reinos do círculo. Para escolher um reino a
dedo, use *Revelar segredo* no painel de ordens de uma vila dele.

### Clãs, lealdade e revolta

Todo mundo pertence a um clã, e cada clã tem valores próprios: o quanto gosta de
guerra, o quanto gosta de dinheiro, o quanto aceita ser mandado e o quanto
estranha quem é de fora. Clique numa pessoa para ver os do clã dela.

Isso importa porque o governante de uma vila é sempre o morador mais rico,
e quando o mais rico é de outro clã, o resto da vila não gosta. A lealdade cai.
Imposto pesado derruba mais rápido ainda, e quem é de um clã cobiçoso e pouco
obediente sente cada moeda.

**Vila com a lealdade no chão se separa do reino.** Leva o território que
domina, arrasta as vizinhas que também estavam descontentes, funda um reino do
mesmo povo, com uma variação da cor antiga, para dar para ver no mapa quem
saiu de quem, e já nasce em guerra com quem ela deixou.

Você tem duas formas de provocar isso: a ferramenta **Incitar revolta**, na aba
*reinos*, que derruba a lealdade de todo mundo no círculo e faz as vilas dali
levantarem bandeira na hora; e, mais devagar e mais divertido, subir o imposto
de um reino para **brutal** no painel de ordens e esperar. Um império de onze
vilas se partiu em três desse jeito.

O inspetor de uma vila mostra a lealdade média dela. Abaixo de 26 é questão de
tempo.

### As oito gavetas de poderes

São 197 poderes. Passe por cima de qualquer botão para ver o que ele faz.

- **terreno**, levantar, afundar, nivelar, erodir, criar ilha ou abismo, mexer
  em umidade e temperatura, abrir e fechar estrada.
- **biomas**, um pincel para cada um dos 25 biomas do jogo. Ele não pinta só a
  cor: ajusta o relevo para o bioma poder existir ali.
- **natureza**, um plantio para cada árvore, arbusto e veio de minério, mais
  chuva, nevasca, nuvem, abrir o céu, virar o vento, apagar incêndio, desmatar,
  encher de capim, secar tudo e soltar cardume, revoada, matilha ou rebanho.
- **vida**, criar criatura, curar, saciar, esfomear, envelhecer, rejuvenescer,
  enfurecer, acalmar, fecundar, espantar, domesticar, converter, mutar, e um
  botão para **cada traço**, de forte a imortal.
- **obras**, uma ferramenta para cada construção. A vila mais próxima ergue
  aquilo onde você clicar, de graça, sem esperar a fila dela. Mais demolir e
  arruinar.
- **destruição**, raio, fogo, meteoro, chuva de meteoros, terremoto, maremoto,
  tornado, vulcão, abismo, era do gelo, desertificação, tempestade, granizo,
  chuva ácida, gafanhotos, bomba atômica, buraco negro, raio orbital, praga,
  pestilência, horda de zumbis, dizimar, esvaziar celeiros, arrasar uma vila e
  apagar um reino inteiro. Os desastres levam tempo: dá para ver chegando.
- **reinos**, fartura, inspirar, encher o cofre, confiscar, coroar, desanimar,
  revelar, semear ódio, trégua, incitar revolta, expandir e retrair fronteira,
  fundar clã, unir, romper alianças, guerra de todos e povoar.
- **saber**, iluminar, e uma revelação para **cada tecnologia**: ensinar o aço a
  uma tribo da idade da pedra ensina a metalurgia e a alvenaria pelo caminho.
  Mais esquecer, sabedoria e ignorância.

## Criando um mundo

Em **Criar mundo** você regula semente, tamanho do mapa, formato (continentes,
uma terra só, arquipélago, mar no meio ou duas terras), quanto do mapa é terra,
relevo, ilhas, rios, clima (de glacial a escaldante), umidade, riqueza mineral,
quantidade de bichos, quantos reinos começam no mapa, e se espécies raras recebem reforço de fora, desligue para ver
extinções definitivas.

São oito tamanhos, de **pequeno** (256×144) a **planeta** (2800×1600, quatro
milhões e meio de tiles). Cada um tem o seu **teto de criaturas vivas**, de 9
mil a 130 mil, e é ele que segura o jogo fluido num mapa gigante: quando o
mundo enche, param os nascimentos, não a taxa de quadros.

O controle de **minérios** regula quanto metal o chão tem, e o de **rios**, quanta
água desce das montanhas: com mais água, os rios engrossam e nascem afluentes
onde antes era encosta.

Por mais tempo que o mundo rode, ele **não lota**: cada família do que nasce do
chão (mata, fruta, pedra e metal) tem um teto de quanto pode ocupar, e perto de
dois terços do terreno continuam livres.

---

## Salvar

**O mundo em que você está se guarda sozinho**, a cada cinco minutos e ao sair: na próxima vez, "Continuar" leva direto para
ele. Para ter um mundo com nome, que não se perde ao criar outro, use **Salvar** na pausa. Se você criar outro mundo sem ter
dado nome ao anterior, ele vai para os mundos salvos com o nome e o ano dele.

Os arquivos ficam em `%APPDATA%\worldbox-2\mundos`. Mundo salvo nas versões 2.x e 3.x abre nesta.

---

## Para quem mexe no código

Rust, com egui e wgpu (Vulkan ou Direct3D 12). Nenhuma imagem no projeto: todo o pixel art, o som e a música são feitos por
código. A simulação mora em `crates/sim` e faz, a partir da mesma semente, sempre o mesmo mundo, tick a tick.

```powershell
cargo run -p worldbox2 --bin worldbox2
```

```powershell
cargo test -p sim --profile quick
```

Como o projeto é organizado e como conferir cada parte está no `CLAUDE.md`; o porquê das regras do mundo, em
`docs/simulacao.md`.

Licença MIT. A letra Galmuri é da Quiple, sob a SIL Open Font License (`assets/fonts/OFL-Galmuri.txt`).
