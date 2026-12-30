# Compilação e testes

Projeto em Rust e C para Windows x64. Use Linux x86-64 com rustc estável para x86_64-unknown-linux-gnu (edição 2021), GCC, GNU binutils, Make e Python 3. Instale o compilador cruzado MinGW-w64 para x86-64 e as ferramentas dlltool e windres. No Ubuntu 24.04, os pacotes correspondentes são gcc-mingw-w64-x86-64-posix e binutils-mingw-w64-x86-64. Prepare o alvo com `rustup target add x86_64-pc-windows-gnu`. Para os testes são necessários os headers e bibliotecas de desenvolvimento do OpenSSL e o comando openssl. Não são necessários downloads durante a compilação.

    make clean
    make pacote
    make sanitize

As saídas são build/BrisaDNS.exe e build/Instalar-BrisaDNS.exe. O Makefile seleciona a convenção de chamada da Microsoft e wchar_t de 16 bits. O arquivo src/win.h declara a parte necessária da ABI de 64 bits. tools/pe.py gera os recursos e a tabela de importações das DLLs do sistema. O executável usa ponto de entrada próprio, ASLR, DEP e proteção de pilha com aleatoriedade do Windows. Este build não inclui assinatura Authenticode. Não depende de .NET, OpenSSL ou Python no computador de destino.

## Versão 0.22 e núcleo em Rust

- O alvo `make pacote` executa os testes e monta o ZIP na pasta `build/`. `make test` roda as verificações sem gerar o ZIP. O arquivo `docs/testes-linux.log` é o relatório histórico da versão anterior.
- `rust/dns.rs` concentra a leitura da pergunta e do EDNS, as verificações da resposta e o cálculo de TTL para o cache positivo. `rust/lib.rs` limita o uso de ponteiros à interface com C. O chamador mantém a propriedade dos buffers. As posições ocupadas do cache são rastreadas e apagadas sob a mesma trava.
- O código de produção em Rust usa `no_std`, sem dependências de terceiros. A distribuição usa objetos COFF para x86_64-pc-windows-gnu e MinGW-w64. O núcleo expõe funções `extern "win64"` com os mesmos tipos e limites usados no C. Os testes em Linux geram uma segunda compilação no formato ELF com chamadas `ms_abi`. O Makefile rejeita símbolos externos no núcleo de ambas as plataformas. O instalador inclui o executável resultante.
- `tools/pack.rs` codifica literais de até 128 bytes e repetições de até 130 bytes a uma distância máxima de 65.535 bytes. Ele descompacta cada resultado com o mesmo decodificador do programa e exige igualdade com a imagem original. `tools/validate.py` compara os recursos incorporados ao PE com os arquivos verificados.
- `tools/pacote.py` exige que ambos os executáveis sejam menores que os da 0.21.0 beta, confere o ZIP e anexa às notas uma tabela de tamanhos. Para comparar uso de RAM, meça as mesmas condições no Windows com os mesmos perfis e o mesmo histórico, separando inicialização na bandeja, janela aberta e troca de tema.
- O fluxo no GitHub executa a compilação e os testes em Linux, depois extrai o ZIP e roda `BrisaDNS.exe --autoteste-ci` no Windows. Esse modo verifica os recursos e o proxy em loopback sem alterar os adaptadores e sem exigir confirmação em uma janela. O fluxo só cria a pré-versão a partir de `main` após essas etapas. É possível executá-lo manualmente pela página Actions quando estiver na ramificação principal.

## Mudanças na versão 0.21

- GAME_SINGLE é o modo 5. O perfil de início usa a versão 7, com GUID único e lanGuid vazio. Os formatos 5 e 6 continuam exigindo duas placas. Não há migração automática de modo. O auxiliar exige uma placa LAN IPv4, recusa um segundo identificador e usa um único Snapshot. Registra os filtros de sessão e restringe as saídas externas do Brisa à interface escolhida.
- Nesse modo, GetBestInterfaceEx e o LUID validam a rota IPv4 local para ao menos um IP do perfil. O campo systemRoute impede que o cliente force IP_UNICAST_IF na rede física. O controle por aplicativo depende da VPN. O monitor verifica a identidade local, a configuração DNS e a rota ao provedor. Não há sinal confiável de queda da VPN se a rota visível continuar a mesma. Duas consultas sintéticas conferem o caminho padrão e o da interface. Os modos antigos mantêm as verificações anteriores.
- src/game_ipv4.h aplica uma preferência opcional depois da resposta original, somente em VPN_SPLIT e GAME_SINGLE. Valida nome, classe, cadeia de aliases, tipos, intervalo e sinalização DNSSEC. Quando todos os AAAA pertencem à faixa restrita e o mesmo perfil entrega um A público elegível, o cliente recebe NOERROR sem dados para a pergunta AAAA. A solicitação de confirmação pode exigir outra viagem ao provedor. O cache do Brisa mantém os pacotes originais. A resposta modificada nunca entra nesse cache. O recurso fica desligado por padrão e não é gravado no arquivo de perfil.
- tests/game.c usa pacotes locais e uma rota simulada. tests/policy.c cobre perfil, caminho da consulta, identificação de placa e filtros. As simulações 84 a 87 tratam do auxiliar. As simulações 88 e 89 cobrem o início com a rota atrasada e o perfil de duas placas sem a interface virtual.
- Na validação manual, compare o acesso antes e depois do modo novo com jogo e inicializador fechados. Verifique a reconexão, a suspensão ao mudar de placa e a restauração do DNS. Confirme a saída pelo túnel com dados da própria VPN e do provedor de DNS. Nenhum teste do site do jogo comprova o acesso à conta.

## Mudanças na versão 0.20

A janela usa uma área lógica de 1080 × 722. As oito seções usam a mesma navegação, barra de avisos e ações de aparência. Os perfis, as chaves do Registro, as rotas de conexão e o assistente elevado são compatíveis com a versão 0.19.

- src/ui.h organiza os controles. src/interface.h desenha os componentes e src/skin.h cuida das cores de interação, da face das caixas de seleção e dos ícones. Os controles mantêm o comportamento de teclado do Windows. Os atalhos e o modo de proteção levam às telas correspondentes. A bandeja conserva símbolos de estado independentes da cor.
- Os recursos 201 e 202 são panoramas originais de 1624 × 432 com três bytes por pixel, em ordem BGR e linhas de cima para baixo. O recurso 203 guarda 31 máscaras de ícones de 64 × 64. tools/pe.py inclui os recursos no executável. Não há download de imagens em execução. Os arquivos binários em src já estão prontos para compilar. Para redesenhar os recursos após alterar a arte, use “node tools/art.cjs” com Node, Inkscape e ImageMagick instalados.
- As atualizações dos quatro totais da tela inicial invalidam apenas as áreas numéricas. A pintura usa o retângulo inválido do Windows e evita renderizar a paisagem nessa operação.
- O teste de navegação em tests/winmock.c percorre os oito destinos, confirma os controles globais e os dois novos atalhos. tools/validate.py verifica o tamanho dos três recursos e se os panoramas são distintos.
- Para revisar o visual em Linux, execute “sh tools/preview.sh” na raiz do projeto. Esse teste opcional usa GCC, GNU ld, libcairo.so.2 e a fonte Lato. Ele chama as funções de desenho do programa com dados fictícios, verifica limites e interseções de controles e gera prévias na pasta build. Os controles nativos, a tipografia e o antialiasing são aproximações. O programa no Windows usa Segoe UI e Consolas. O simulador não faz parte da versão instalada.

## Mudanças na versão 0.19

- A interface admite a retomada com um perfil de conexão salvo por DPAPI, inicialização vinculada à cópia em uso, modo compatível e correspondência dos identificadores do backup. Compara o valor do Registro durante as tentativas. Confere o DNS atual antes e depois do teste do provedor. Um novo adaptador com o mesmo nome não substitui uma placa do backup.
- O comando interno --resume segue a elevação normal de --apply. Sob o mutex global, exige o conjunto completo de interfaces, combinações de IPv4 e IPv6, GUIDs, endereços anteriores válidos e valores atuais coerentes com uma sessão interrompida. Reaplica os filtros que o modo exige. Revalida o backup, mantém os endereços locais já configurados e só redireciona as famílias que voltaram ao valor salvo. O código de saída 20 sinaliza recusa antes de aplicar DNS. --apply continua recusando qualquer backup pendente. --restore é a ação manual de recuperação.
- A retomada não substitui o backup pela configuração de loopback. Durante a autorização, as consultas comuns ao proxy local recebem SERVFAIL. O teste local e a verificação interna de rota permanecem disponíveis. Em modo protegido o encaminhamento aguarda também a confirmação da rota. Não há serviço pré-login ou tarefa elevada.
- WM_QUERYENDSESSION confirma a consulta do sistema. Em WM_ENDSESSION com encerramento confirmado, a janela sinaliza o auxiliar e aguarda até três segundos. Se o Windows encerrar os processos antes da conclusão, a próxima entrada pode aproveitar o backup. Referência da Microsoft em https://learn.microsoft.com/windows/win32/shutdown/wm-queryendsession e https://learn.microsoft.com/windows/win32/shutdown/wm-endsession
- O instalador usa os dois mutexes do Brisa, preserva o backup em uma atualização e recusa remover o aplicativo enquanto a restauração está pendente. O nome da opção de início e o caminho instalado permanecem iguais.
- Em tests/winmock.c, os casos 57 a 69 exercitam o auxiliar com backup, incluindo reaplicação parcial por família, valores inválidos, conflito de adaptador e alteração externa. Os casos 70 a 79 cobrem o login, a espera por DPAPI, o cancelamento, o tempo limite, o servidor UDP local antes e depois da autorização e a porta ocupada. Os casos 80 a 83 verificam filtros, exceção do Edge, falha de filtro e nova leitura do backup. As APIs de sistema e o diálogo de permissão são simulados separadamente do auxiliar.

## Mudanças na versão 0.18

- O processo iniciado sem argumentos verifica a inscrição do executável atual e ReconectarAoAbrir1. O padrão para uma inscrição válida é reconectar após 2 segundos, com Cancelar acessível. O caminho --login permanece imediato. Uma abertura sem inscrição ou com escolha negativa não aplica o perfil. O perfil salvo não é regravado se permanecer idêntico. A falta da preferência Protecao3 permite usar o modo da última sessão válida. Uma escolha atual conflitante permanece protegida.
- O modo 4, GAME_PAIR, reutiliza a captura e restauração transacional das duas placas. O auxiliar não cria sessão WFP nesse modo. O nome TLS e os IPs vêm do mesmo perfil. Cada socket exige a interface VPN selecionada antes do envio e confere o caminho após o recebimento. Nos modos de jogo, evita-se usar um IP sem rota pelo túnel quando o outro IP do mesmo perfil está disponível. O modo 2 preserva os critérios de túnel completo.
- Os formatos 1 a 5 de UltimaConexao2 continuam legíveis. A versão 6 usa a mesma estrutura de duas placas da versão 5. Na ausência do GUID virtual, um único túnel IPv4 de mesmo nome explicitamente X-VPN pode passar à verificação de rota. A placa direta sempre usa o GUID salvo. O monitor reavalia a rota após duas verificações válidas. Depois de uma falha de reteste, aguarda ao menos 15 segundos até uma nova tentativa automática, sem alterar adaptadores. A liberação depende do retorno das consultas sintéticas ao Brisa.
- Preparar jogo usa o thread de diagnóstico após confirmação. Testa a rota de DNS do Windows, a resolução do site público e a presença de proxy. O resultado não mede conectividade ao servidor de login do jogo. Diagnóstico de jogos continua somente leitura.
- A simulação 46 executa a abertura sem argumento, o consentimento, um teste UDP local que chega ao proxy, um teste com desvio e o encerramento. Os casos 47 a 50 exercitam o auxiliar para duas placas sem filtros, incluindo falhas e restauração. Os casos 51 a 56 verificam o perfil privado, a troca do identificador virtual, a ausência da placa física, a inscrição no login, cancelamento e a falta da preferência de modo. O teste 51 para antes da consulta externa. Rotas, API de DNS, sessão do Windows, proxy e elevação são simulados. Os testes não acessam o serviço do jogo nem a VPN.

## Mudanças na versão 0.17

- Opções verifica a tarefa da conta por ITaskFolder::GetTask e IRegisteredTask. Confere o estado habilitado e procura o gatilho de entrada, o caminho e o argumento no XML. A verificação é limitada a esses campos e não garante a execução. A ação explícita de reparo registra primeiro o comando normal de login. A tarefa criada precisa passar pela verificação antes de remover esse comando.
- O fluxo de reconexão aguarda a leitura de UltimaConexao2 em caso de erro temporário e respeita o modo salvo. Reutiliza o perfil no teste manual. Um segundo processo iniciado com --login avisa a janela existente uma vez, se o usuário não tiver iniciado nem cancelado a tentativa. Nenhum destino nem credencial é enviado nessa mensagem.
- A espera por rede e portas passou de 2 para 10 minutos, com intervalo máximo de 10 segundos entre verificações de adaptador. A validação inicial com o DNS aplicado pode ser repetida por até 30 segundos, mantendo a suspensão de tráfego. O app inicializa COM antes de solicitar a elevação com ShellExecuteExW. A recusa encerra a tentativa e não repete o pedido.
- tests/winmock.c cobre a tarefa e o reparo no caso 10, o atraso da VPN no 35, o teste manual e a duplicidade no 36–39, a porta ocupada no 40, falhas de abertura do perfil no 41–42, a divergência de modo no 43 e a decisão de permissão no 44–45. O teste 35 intercepta a criação do primeiro teste de rede. Os casos 44–45 usam UDP e TCP em loopback, com o auxiliar e o UAC simulados. Nenhum deles muda o adaptador do computador.

## Mudanças na versão 0.16

- Em src/analytics.h o classificador combina o resolvedor selecionado, a pergunta e os registros de resposta. A leitura de CNAME valida limites e compressão. O p0 gratuito é identificado separadamente. Os índices dos modelos antigos continuam estáveis, inclusive Personalizado em 12. O p2 ocupa 13.
- O histórico em src/history.h guarda as últimas consultas quando autorizado. Os rankings acumulam contagens por sessão mesmo sem histórico. A chave da sessão é redefinida na conexão ou troca bem-sucedida e no comando Zerar sessão. A comparação opcional com o primeiro IP marcado ocorre no registro da resposta. Não reescreve o pacote DNS.
- Em src/firewall.h, a opção EdgeDoH1 produz um argumento fixo --edge para o auxiliar. O auxiliar identifica o aplicativo nas pastas de sistema e não recebe caminhos da interface. Filtros de permissão temporários usam peso na faixa 1, sem limpar o direito de ação de outras subcamadas. Exigem a identidade do executável, endereço exato, TCP ou UDP e porta 443. Em modos de VPN, também exigem o LUID da interface virtual e se restringem a IPv4. São 104 filtros em Exclusivo ou 77 nos modos VPN com exceção. Sem a exceção ficam 40 ou 33. A transação é única. A inspeção periódica cobre todos os IDs.
- src/logon_task.h usa ITaskService e ITaskFolder no contexto interativo do SID atual. A tarefa executa somente o caminho retornado por GetModuleFileNameW com --login. A migração tenta instalar a tarefa antes de remover Run. O login imediato usa a primeira leitura de adaptadores. O intervalo do temporizador passa para 50 ms no começo da reconexão e retorna a 200 ms. A prioridade alta é solicitada temporariamente no login e devolvida à normal antes da sondagem de rede.
- tests/logon_mock.h executa as chamadas COM simuladas com ABI Microsoft x64. As simulações 14 e 19 incluem a exceção na linha de comando. tests/policy.c confere o filtro por processo e o escopo por rede. tests/loop.py gera certificados efêmeros e endereça exclusivamente 127.0.0.1 em todas as novas verificações DoH. Não instala certificados nem consulta contas reais. Rode make sanitize para verificar a parte portátil.

## Componentes

- src/device.h atende aos dois editores de NextDNS. O clique em Usar nome do PC chama GetComputerNameExW com ComputerNameDnsHostname. O valor fica editável. Ao gravar, o app usa UTF-8 e codificação percentual de um segmento do caminho, depois de validar o host exato em src/nextdns.h. O nome não entra em cabeçalhos comuns. O arquivo .brisa pode incluir o segmento na URL.
- Em uma URL antiga, o editor decodifica o segmento uma vez e preserva os bytes originais ao reaplicar sem mudanças. O campo fica vazio ao trocar de perfil sem nome configurado. A limpeza só altera a sessão ativa após aplicar a mudança. O envio para o NextDNS acontece nas consultas DoH desse perfil, inclusive na sondagem inicial. O Brisa não gerencia os logs da conta.

- src/nextdns.h normaliza o ID no editor e restringe a URL do modelo ao host dns.nextdns.io. O ID faz parte do caminho HTTPS. Um teste funcional de DoH local confere o caminho com o nome de dispositivo codificado.
- src/tray.h mantém a preferência Bandeja1, separada de Painel2, do perfil .brisa e da inscrição no login. A máquina de estados evita avisos repetidos em tentativas e em TaskbarCreated. O estado ativo no adaptador depende da confirmação de aplicação e, em modos protegidos, da verificação da rota. Um proxy local tem um símbolo próprio. O menu mostra nomes de atalhos definidos pelo usuário. Os avisos de estado e a dica usam apenas nomes públicos dos servidores conhecidos ou o protocolo.
- tools/pe.py monta os grupos de ícones. O grupo 1 identifica o programa. Os grupos 2 a 7 indicam desconexão, conexão, transição, suspensão, proxy local e restauração pendente. tools/validate.py confere as dimensões e a distinção dos símbolos de 16 px. O autoteste do Windows também tenta carregar todos os grupos.

- src/brisa.c e src/ui.h implementam a janela Win32, bandeja e transições de conexão.
- src/windows_dns.h aplica a mudança com SetInterfaceDnsSettings e preserva os dados anteriores no registro. O auxiliar elevado aponta o DNS para loopback em uma interface ou em duas nos modos VPN_SPLIT e GAME_PAIR. A entrada OriginalDNS1 mantém a estrutura unitária da versão 0.11 ou o par de estruturas marcadas com versão 2. O auxiliar grava e relê o bloco completo antes de efetuar alterações. Na restauração, preserva modificações externas e tenta reduzir o backup aos itens pendentes.
- src/games.h obtém o estado de proxy com as APIs de consulta do WinHTTP. As estatísticas vêm da janela móvel de 120 segundos do registro optativo. A configuração padrão do WinHTTP é um valor do sistema e pode diferir da sessão de um aplicativo. O código não tenta identificar processos por consultas compartilhadas.
- No modo Jogos, DnsQueryEx com InterfaceIndex diferente de zero verifica o caminho local do Windows para cada placa, além da consulta geral. VPN_SPLIT e GAME_PAIR vinculam o socket à interface virtual. GAME_SINGLE confere a rota local. Os filtros de saída se aplicam a VPN_SPLIT e GAME_SINGLE. Só o teste de quatro rotas IPv4 adicionais fica restrito ao modo de túnel completo. A rota de cada aplicativo continua sob o controle da VPN.
- src/dns.h contém o parser e as regras. src/net.h trata os transportes. src/schannel.h implementa o TLS do Windows. O backend Linux de testes usa OpenSSL.
- src/engine.h e src/server.h recebem consultas, limitam a concorrência e acompanham os resultados.
- src/check.h contém os testes offline executados no início e pelo modo --autoteste.

- src/login.h guarda separadamente a configuração da última conexão bem-sucedida com DPAPI e gerencia a entrada de login opcional. O registro no Windows é por usuário e o auxiliar de rede conserva a elevação normal.
- src/analytics.h contém a tabela de associações por sufixo e a classificação de respostas DNS. Os nomes são aproximações por marca ou empresa e a tabela foi selecionada manualmente. Não é uma lista de bloqueio. O primeiro endereço retornado é independente dessa classificação.
- src/history.h mantém o buffer circular dinâmico e as contagens por filtro. src/activity.h e src/dashboard.h apresentam a lista virtual e os rankings. src/geo.h usa WinHTTP após confirmação, com validação HTTPS padrão e redirecionamentos desativados.

- src/setup.c instala o recurso RCDATA 101 no diretório do usuário. Cria o atalho com IShellLinkW. O modo de manutenção inclui remoção. tests/install.c simula quinze cenários de arquivos, atalhos e registro.
- src/firewall.h implementa uma sessão dinâmica WFP com regras de bloqueio. A lista de IPs de DoH é parcial, estática e requer revisão periódica. src/protection.h consulta a tabela de rotas, controla a suspensão, verifica uma consulta aleatória do Windows e testa sinais de DNSSEC no resolvedor. tests/policy.c usa substitutos controlados para os componentes do Windows.
- src/cache.h usa uma tabela de tamanho fixo com comparação da pergunta completa exceto o ID. O cache pressupõe uma sessão com plano imutável e é descartado ao encerrar ou suspender. src/appearance.h gerencia a tela cheia e o tema. src/profile.h valida o formato de intercâmbio antes de permitir a importação.

- src/services.h e src/service_panel.h gerenciam até 24 entradas de provedor, nome, URL e IPs. O registro do usuário recebe uma cópia protegida pelo DPAPI. A troca de serviço não importa regras nem altera o modo. Configurações antigas continuam válidas.
- src/switch.h testa o servidor candidato em uma thread separada com cache e regras desativados, usando o mesmo vínculo de interface na VPN. A alteração do destino usa um bloqueio exclusivo entre perguntas DNS. src/server.h protege cada resposta com um bloqueio compartilhado, inclusive em sessões TCP persistentes. O tempo de leitura da próxima pergunta fica fora do bloqueio. O temporizador da interface tenta adquirir o bloqueio sem esperar e cancela a troca se as respostas demorarem demais. O cache e as estatísticas são zerados antes de liberar as novas consultas.
- tests/policy.c testa limites da lista, IDs, duplicidade e compatibilidade de rota. A simulação 13 em tests/winmock.c conserva uma conexão TCP local ao alternar entre três destinos de laboratório. tests/mocks.py confirma as consultas que realmente chegaram a cada servidor. Nesse exercício o teste de login e o armazenamento do Windows usam substitutos e as travas usam pthreads.

## Verificações

- tools/validate.py confere o PE, os recursos, a tabela de importações e os limites das seções. Não substitui carregar as DLLs no Windows.
- tests/loop.py e tests/probe.c exercitam 30 cenários reais de sockets em loopback no Linux. Incluem UDP, repetição TCP, IPv4, IPv6, DoH, DoT, HTTP em blocos, falha de certificado, MIME inválido, ID incorreto, bloqueio, troca de IP, cache, no-store, respostas grandes, EDE, respostas nulas IPv4 e IPv6 e distinção entre NXDOMAIN e REFUSED. Os servidores e certificados são temporários.
- tests/mocks.py e tests/winmock.c executam uma compilação dos mesmos fontes com a convenção x64 Microsoft em um programa de teste Linux. Oitenta e quatro simulações cobrem autoteste local, aplicação e restauração, falha parcial de IPv6, mudança externa, recusa de backup, falha de restauração, IPv4 isolado, falha de leitura, DNS automático, navegação entre controles simulados, preferências de início, adaptador ausente, perfil inválido, reconexão em modo local no login, tema, tela cheia, transações de filtros, perda de filtros, perfil VPN, par de adaptadores, falha parcial, recuperação, máscaras IP diferentes e preservação de uma mudança de terceiros. As simulações 32 a 34 verificam identificação opcional, troca de provedor, Unicode, falha de leitura, inicialização, isolamento e remoção. tests/device_utf.h usa iconv para simular as conversões UTF-8 do Windows. As simulações 27 a 31 exercitam preferências, perda da bandeja, modo silencioso, formulário NextDNS e abertura de uma instância existente. Esses testes usam substitutos para as APIs e não executam o arquivo PE no Windows.
- tests/analytics.c cobre as associações de domínio, os filtros, classificação de pacotes, os limites de 200 a 50.000 registros em 100.123 inserções, as transições de capacidade e a leitura de respostas HTTP simuladas. O teste de consistência da base não verifica titularidade no mundo real.
- Para testar memória e comportamento indefinido na parte portátil, rode “make sanitize”. O alvo desliga apenas LeakSanitizer porque a instrumentação de processos do ambiente de referência é incompatível com essa ferramenta.

## Validação manual pendente em Windows

Confira os dois temas, o foco de teclado, a abertura das listas, os avisos em duas linhas e F11 em 100%, 125% e 150% de escala. Confira a volta à janela com Esc, o estado conectado e uma restauração pendente. Em Jogos, verifique o adaptador do túnel e o da rede direta. Teste a rolagem horizontal de Atividade e a atualização dos contadores durante consultas.

Em uma máquina virtual de teste com ponto de restauração, confirme a atualização sobre a 0.18, uma entrada normal e uma retomada com backup da sessão interrompida. Compare o provedor e os servidores IPv4 e IPv6 antes da conexão e após desconectar. Confira também um desligamento cancelado, recusa de permissão e alteração manual de DNS. Repita com a X-VPN, uma e duas interfaces, sem publicar identificadores privados do provedor. Verifique se um DNS externo diferente é preservado.

Teste a abertura sem argumentos com um perfil previamente conectado em Compatibilidade. Verifique o cancelamento, a opção Ao abrir · Aguardar, o comando --login e a recusa do UAC. Compare os modos 3 e 4 em uma máquina de teste com X-VPN. Confira as rotas, a restauração das placas, o estado dos filtros, as consultas IPv4 e IPv6 e o comportamento do Edge. Repita com a rede direta ausente e a VPN tardia. Teste o inicializador e o login real do Marvel Rivals, incluindo o erro 2100.

Atualize a instalação de teste com o início automático ligado. Em Opções, repare a tarefa e valide o perfil com Testar agora. Encerre a sessão, entre de novo sem abrir o app e confira a inicialização pelo Windows. Repita com a rede desligada por mais de dois minutos, depois com a VPN iniciada mais tarde e com a permissão recusada. A recusa deve mostrar a janela e encerrar a tentativa. Compare o DNS de todas as placas antes e depois de desconectar. Verifique a recuperação com a tarefa de teste desabilitada, removida ou apontando para outra pasta. Teste o início padrão em uma conta sem permissão de criar a tarefa.

Com perfis de teste, compare o NextDNS com e sem página de bloqueio e o Control D p0, p2 e personalizado. Teste a contagem com histórico desligado, com limite atingido e após mudar de perfil. Use a sessão nova para comparar o mesmo período. Ative e desative a exceção do Edge com o mesmo DNS seguro e confirme que um segundo navegador não recebe a exceção. No modo Jogos, deixe somente o jogo fora da VPN. Verifique o Agendador após Priorizar e após Desativar. Meça desde a entrada na conta até a primeira consulta confirmada com e sem VPN. O tempo de uma simulação não indica o ganho no computador do usuário.

Em uma máquina Windows 10 2004 ou superior ou 11 x64 de teste, rode o autoteste. Confira a abertura da janela e as oito telas. Teste um domínio A e AAAA por HTTPS e TLS. Verifique que recusar a elevação mantém o DNS original. Depois compare os servidores do adaptador antes, durante e depois de conectar. Repita com DNS automático, DNS manual, IPv4 e IPv6. Teste a minimização e o retorno pela bandeja. Ative o início automático em modo local, saia da conta e entre de novo. Confirme a reconexão e a presença na bandeja. Repita com o adaptador, incluindo cancelamento do pedido de administrador. Verifique a lista virtual, o filtro DNS principal, os dois botões de país e a remoção da inicialização. Em caso de falha, siga Recuperação no guia. Não use alterações de rede em ambientes críticos para validar uma versão beta.

Para validar a bandeja, ative as notificações e o início em segundo plano. Confira a marca verde só depois do teste protegido e o X após a restauração. Simule perda de rota em uma rede de teste, confira a pausa e depois reteste. Verifique o ícone de proxy local azul. Repita com notificações desativadas e após reiniciar o Explorer. Valide o retorno da janela pelo menu Iniciar durante uma sessão oculta. Repita o login com e sem a opção de segundo plano.

Para validar as trocas no Windows, configure dois serviços DoH com perfis de teste distintos, salve e reabra. Confira o realce de Troca rápida, a ordem e o menu da bandeja. Alterne durante o uso e confirme os resultados no painel de cada provedor. Repita com um candidato indisponível e confira a manutenção do anterior. Teste as opções de login e proteção, incluindo Jogos, sem alterar o túnel por fora. Verifique o comportamento do DPAPI, da limpeza do cache do Windows e das notificações de bandeja.

Repita separadamente os passos de JOGOS.txt e de X-VPN.txt em uma máquina de teste. Confira se o filtro atinge os dois protocolos nas portas 53 e 853 com um servidor de laboratório, usando somente nomes sintéticos. Teste a rejeição de IPs conhecidos e o acesso HTTPS normal. Valide a restauração após queda do processo, mudança da VPN e negação do UAC. Não execute consultas intencionalmente dirigidas a outros servidores com domínios privados. Confira a instalação, os atalhos, o login, o arquivo .brisa, os dois temas, F11 e Esc em escalas diferentes. Os substitutos de teste não validam como o Windows interpreta as declarações de ABI.

## Documentação de referência

- https://learn.microsoft.com/windows/win32/api/netioapi/nf-netioapi-setinterfacednssettings
- https://learn.microsoft.com/windows/win32/api/netioapi/ns-netioapi-dns_interface_settings
- https://learn.microsoft.com/windows/win32/secauthn/initializesecuritycontext--schannel
- https://www.rfc-editor.org/rfc/rfc8484
- https://www.rfc-editor.org/rfc/rfc7858
- https://developers.cloudflare.com/1.1.1.1/infrastructure/network-operators/
- https://adguard-dns.io/pt_br/public-dns.html
- https://docs.controld.com/docs/control-d-ip-ranges
- https://github.com/nextdns/nextdns/blob/master/run.go


- https://learn.microsoft.com/windows/win32/setupapi/run-and-runonce-registry-keys
- https://www.rfc-editor.org/rfc/rfc8914.html
- https://country.is/
- https://learn.microsoft.com/windows/win32/api/winhttp/nf-winhttp-winhttpopenrequest

- https://learn.microsoft.com/en-us/windows/win32/api/windns/ns-windns-dns_query_request
- https://learn.microsoft.com/en-us/windows/win32/api/winhttp/nf-winhttp-winhttpgetieproxyconfigforcurrentuser
- https://learn.microsoft.com/en-us/windows/win32/api/winhttp/nf-winhttp-winhttpgetdefaultproxyconfiguration

- https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-tryacquiresrwlockexclusive
- https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata


## Referências da versão 0.15

- https://help.nextdns.io/t/x2h76ay/device-information-log-enrichment
- https://learn.microsoft.com/pt-br/windows/win32/api/sysinfoapi/nf-sysinfoapi-getcomputernameexw
- https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-widechartomultibyte
- https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-multibytetowidechar
- https://github.com/nextdns/nextdns/wiki/Configuration
- https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ns-shellapi-notifyicondataw
- https://learn.microsoft.com/en-us/windows/win32/shell/taskbar

## Referências da versão 0.17

- https://learn.microsoft.com/en-us/windows/win32/api/taskschd/nf-taskschd-itaskfolder-gettask
- https://learn.microsoft.com/en-us/windows/win32/api/taskschd/nf-taskschd-iregisteredtask-get_enabled
- https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shellexecuteexw
- https://learn.microsoft.com/en-us/windows/security/application-security/application-control/user-account-control/how-it-works

## Referências da versão 0.16

- https://docs.controld.com/docs/blocked-query-response
- https://docs.controld.com/docs/free-dns
- https://docs.controld.com/docs/control-d-ip-ranges
- https://help.nextdns.io/t/q6h91kc/nic-amazon-blocked-by-ai-driven-threat-detection
- https://learn.microsoft.com/pt-br/deployedge/microsoft-edge-policies/DnsOverHttpsMode
- https://learn.microsoft.com/windows/win32/fwp/filter-arbitration
- https://learn.microsoft.com/windows/win32/fwp/filter-weight-assignment
- https://learn.microsoft.com/windows/win32/taskschd/taskfolder-registertask
- https://learn.microsoft.com/windows/win32/procthread/scheduling-priorities
- https://learn.microsoft.com/windows/win32/setupapi/run-and-runonce-registry-keys
