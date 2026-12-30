# Brisa DNS 0.22.0 beta

Cliente portátil ou instalável em português para Windows 10 x64, versão 2004 (build 19041) ou posterior, e Windows 11 x64. Usa a API SetInterfaceDnsSettings do Windows. Os dois executáveis estão sem assinatura digital. O autoteste local não cobre o uso com VPN ou a troca do DNS da placa. Leia o guia antes de alterar o DNS do seu adaptador.

## Marvel Rivals e X-VPN sem placa virtual

Se a X-VPN está conectada e o Windows só mostra Wi-Fi ou Ethernet, use Proteção → Jogos / X-VPN sem placa virtual. Conecte manualmente uma vez nessa rede. Se o Brisa estiver esperando a placa antiga, use Cancelar em Conexão antes de trocar o modo. O instalador preserva sua escolha anterior.

O Brisa usa o DNS escolhido por HTTPS ou TLS na placa selecionada. Mantém os filtros de DNS e de IPv6 público. A X-VPN decide quais aplicativos passam pelo túnel. A verificação do Brisa confirma o caminho DNS local e a rota até o provedor. Sem placa virtual, ela não confirma se a VPN está conectada nem identifica uma queda da VPN quando a rota local continua igual. Isso também vale na inicialização do Windows. O DNS pode ver o IP da operadora se a VPN ainda não estiver protegendo o Brisa. Se essa exposição for inaceitável, use apenas um modo com túnel verificado em uma VPN compatível.

Primeiro teste com Preparar jogo. Se o erro 2100 continuar, feche o jogo e o inicializador e tente Preferir IPv4 em Proteção. A opção vale para todos os aplicativos que consultam o Brisa durante essa conexão. Consulte JOGOS.txt para comparar os resultados. Não há uma causa única confirmada para o erro.

## Novo visual

- Em Conexão, veja o serviço, o estado do DNS e o protocolo no painel com a ilustração de montanhas. O tempo em milissegundos é o do teste do servidor. A marca no atalho identifica o serviço selecionado. Para confirmar se a conexão está funcionando, confira o estado no alto do painel.
- Use Troca rápida para escolher um dos quatro perfis visíveis. A seta à direita mostra a página seguinte. Meus DNS abre a lista completa.
- Abaixo dos atalhos, escolha a placa de rede. A seta circular atualiza a lista. Clique no modo de proteção para abrir os ajustes. Nos modos de duas placas, os adaptadores da X-VPN e da rede direta aparecem lado a lado.
- Os totais de consultas, bloqueios confirmados e prováveis, falhas e respostas do cache são da sessão. Consulte Atividade para ver as consultas registradas e Rankings para comparar empresas e países.
- O botão de tema e o ícone de tela cheia ficam no canto superior direito de todas as telas. F11 alterna a tela cheia. Esc volta à janela.
- Em Opções, os interruptores mostram o estado atual. Clique para mudar. O início automático, as notificações e o registro de consultas são independentes.
- A atualização usa os mesmos dados salvos da versão anterior. Desconecte, saia pelo ícone da bandeja e execute Instalar-BrisaDNS.exe. Escolha Sim para atualizar.

## Se apareceu “Há uma restauração pendente”

Desde a versão 0.19, o Brisa consegue retomar uma sessão interrompida ao entrar no Windows. Na 0.18, a presença do backup interrompia a tentativa antes do teste do servidor. O aviso sozinho não informa o que interrompeu a restauração anterior.

1. Se a internet parou e você ainda usa a versão antiga, reconecte a placa ou a X-VPN que usava, se possível. Clique em Restaurar DNS e confirme a permissão do Windows. Mantenha o backup até terminar.
2. Se o Brisa está desconectado, escolha Sair pelo ícone ao lado do relógio. Extraia o ZIP. Execute Instalar-BrisaDNS.exe e escolha Sim para atualizar. O instalador novo aceita um backup pendente e o preserva. A remoção continua bloqueada enquanto a recuperação estiver pendente.
3. Abra o Brisa pelo menu Iniciar. Com o início automático e Ao abrir · Conectar ativos, aguarde a tentativa com o último DNS salvo. Se preferiu Ao abrir · Aguardar, a tentativa automática ocorre ao entrar na conta. Se o botão Retomar estiver disponível, ele permite repetir a verificação sem sair da conta. O Windows pode pedir permissão para o assistente de rede.
4. Se o DNS ou uma placa mudou, o Brisa mantém a configuração encontrada. Use Restaurar DNS para devolver as configurações anteriores às interfaces que ainda apontam para o Brisa. Confira o servidor, o modo e as placas e clique em Conectar uma vez para guardar a escolha. Se o backup estiver ilegível, confira a seção Recuperação.

## Instalar, atualizar ou remover

1. Se já usava o Brisa, desconecte e escolha Sair no ícone ao lado do relógio. Se a versão antiga avisar que o proxy ainda está ativo, use Restaurar DNS antes de sair. Para preservar o perfil de início, mantenha a opção Iniciar com o Windows habilitada durante a atualização.
2. Extraia o ZIP e execute Autoteste.cmd. Instalar-BrisaDNS.exe instala para o usuário atual em %LOCALAPPDATA%\Programs\BrisaDNS e cria um atalho Brisa DNS no menu Iniciar. O instalador não altera DNS, filtros ou inicialização. Pode haver um alerta de editor desconhecido. Não desative as proteções do Windows.
3. Guarde o instalador. Execute-o de novo para atualizar ou reparar. Para remover, escolha Não na primeira pergunta e confirme a remoção. O instalador preserva as preferências do usuário. A versão portátil funciona abrindo BrisaDNS.exe na pasta extraída.
4. Se já houver uma instalação, responda Sim para atualizar. Abra o Brisa pelo menu Iniciar. Se você usa a versão portátil, mantenha a pasta definitiva e abra o BrisaDNS.exe dessa pasta.

## Depois da atualização

1. Se a conexão voltar ao abrir a cópia instalada e o perfil estiver correto, mantenha as opções existentes.
2. Em Opções, verifique Iniciar com o Windows. Se o interruptor mostrar Desativado, clique para ligar. Se mudou o local do executável ou o Windows deixou de iniciar o app, use Reparar início. Mantenha Ao abrir · Conectar para reconectar também pelo atalho. Abrir em segundo plano controla a janela ao entrar na conta.
3. Para um jogo excluído da VPN, use Jogos / X-VPN sem placa virtual se só houver Wi-Fi ou Ethernet. Havendo placa virtual, o modo Jogos / Compatibilidade usa o Brisa nas duas redes sem filtros globais. O modo Compatibilidade usa uma única placa. A atualização mantém a sua escolha. Consulte JOGOS.txt para comparar os modos.
4. Se ainda não há um perfil salvo ou se mudou de placa, selecione o DNS e o adaptador desejados e conecte manualmente uma vez. Somente proxy local mantém o DNS do Windows como estava.
5. Para conferir a reconexão, desconecte e use Opções > Testar agora. Depois encerre a sessão e entre na mesma conta para verificar se o Windows abriu o app sozinho.

## DNS próprio do Microsoft Edge

- A opção fica na parte superior de Proteção. Com o Brisa desconectado, um clique alterna entre Edge próprio e Edge restrito. O botão indica o estado escolhido. Reconecte para aplicar. A opção não edita configurações do Edge. Em Jogos / Compatibilidade o botão mostra Edge livre, pois esse modo não aplica filtros de saída a outros aplicativos.
- Edge próprio abre uma exceção nas restrições do Brisa para msedge.exe em Microsoft\Edge\Application dentro de Arquivos de Programas (x86) ou Arquivos de Programas. Vale para TCP e UDP na porta 443 nos endereços de DNS que o Brisa restringe. Inclui todo o tráfego do Edge para esses destinos, pois o Brisa não inspeciona HTTPS. Nenhum outro processo recebe essa exceção. As portas 53 e 853 continuam com as regras anteriores. Sem Edge significa que o executável esperado não foi encontrado.
- As consultas que o navegador enviar diretamente ao outro provedor ficam fora dos rankings, dos registros e das regras do Brisa. Um teste de DNS aberto no Edge pode mostrar um provedor diferente de propósito. Consultas do navegador que passem pelo Windows ainda podem aparecer no Brisa.
- Na X-VPN, mantenha Edge e Brisa no túnel mesmo se excluir um jogo. Nos modos X-VPN / Túnel completo e Jogos / X-VPN com túnel dividido, a exceção só se aplica aos destinos IPv4 da lista na interface da VPN. O bloqueio de IPv6 público continua ativo. No modo sem placa virtual, a exceção fica limitada à placa selecionada e aos IPs IPv4 da lista. A lista de DNS conhecidos é parcial. O Brisa não controla a rota de todos os acessos do Edge e não substitui a proteção da VPN.
- Se os sites ainda não abrirem, confira a URL HTTPS escolhida nas configurações de DNS seguro do Edge. Em Atividade, ative o registro, reabra o Edge e procure o nome do servidor de DNS do navegador. Se o nome estiver bloqueado, confira a regra responsável no perfil ou na VPN. A exceção não muda regras do provedor, do firewall ou da empresa. Não é necessário desativar a proteção do Windows. Se quiser testar o DNS do sistema separadamente, siga a seção Verificação no seu computador.

## Mostrar o dispositivo nos registros do NextDNS

1. Em Meus DNS, selecione seu perfil NextDNS. Se ainda não tiver um atalho para ele, clique em + NextDNS. O Brisa sugere o nome do atalho e os IPs do serviço.
2. Preencha o ID de seis caracteres disponível em https://my.nextdns.io/ ou cole o endereço DoH completo do perfil. Se esse endereço já incluir o nome do dispositivo, o Brisa exibirá o nome em um campo separado. Mantenha o ID em privado. Não informe senha nem chave de API.
3. Em Nome enviado ao NextDNS, clique em Usar nome do PC. O Brisa lê o nome curto do computador no Windows e mostra o texto antes de qualquer envio. Para usar um apelido, digite diretamente no campo, por exemplo “PC de jogos”. Acentos e espaços são codificados pelo aplicativo. Evite barras, caracteres de controle e espaços nas pontas. O nome do atalho é independente.
4. Clique em Salvar e depois em Usar agora. Se estiver desconectado, vá a Conexão, selecione o adaptador e clique em Conectar. Se já houver uma conexão ativa, aguarde o teste e a confirmação da troca. Uma falha mantém a configuração anterior. Apenas salvar o atalho não muda uma sessão em andamento.
5. Com os registros do perfil habilitados no NextDNS, abra um site e confira as novas consultas na aba Logs do perfil em https://my.nextdns.io/. As consultas de teste do Brisa também podem aparecer. A opção Registrar consultas do Brisa controla apenas o histórico local. O Brisa não altera a política de registro da sua conta.
6. Para parar de enviar o nome, clique em Limpar ao lado do campo, salve e aplique com Usar agora. Se estiver desconectado, conecte novamente para atualizar o início automático. A remoção vale para novas consultas. Os registros antigos no provedor permanecem sujeitos às configurações da conta.

O campo também está disponível em Servidores ao escolher o modelo NextDNS. A identificação é opcional e começa vazia em perfis novos. Usar nome do PC copia o nome no momento do clique. Se renomear a máquina, repita o procedimento. O Brisa guarda o nome escolhido naquele endereço DoH, inclusive para Troca rápida e para a última conexão automática bem-sucedida. O aplicativo não acrescenta o usuário do Windows, o domínio da rede, o modelo ou o IP da rede local a essa identificação.

O endereço usa HTTPS com o ID do perfil e o nome codificado no caminho. Os IPs sugeridos são 45.90.28.0 e 45.90.30.0. O modelo foi feito para https://dns.nextdns.io/ID. Para outros formatos, escolha Personalizado. Registros exportados em .brisa podem conter o nome e o ID legíveis na URL. Confira esses dados antes de compartilhar o arquivo.

Se o nome não aparecer, confira o ID, se a conexão foi aplicada e se os registros do provedor estão habilitados. O cache e as regras locais podem evitar consultas externas. https://test.nextdns.io/ mostra o caminho do navegador, que pode usar um DNS próprio. Para testar o formato local sem acessar o provedor, execute Autoteste.cmd na pasta extraída. O autoteste utiliza um nome fictício e não lê o nome do seu PC.

## Ícone e avisos na bandeja

O ícone ao lado do relógio mostra o estado da sessão do Brisa. Se estiver oculto, expanda os ícones da bandeja. Passe o mouse sobre o ícone para ler o estado. Clique para abrir a janela. O botão direito dá acesso aos serviços salvos, à conexão e à preferência de notificações.

- Marca de verificação verde indica DNS conectado no adaptador. Nos modos protegidos, aparece após a validação do caminho do Windows.
- X vermelho indica DNS desconectado.
- Três pontos amarelos indicam que o Brisa está aguardando, conectando ou encerrando uma sessão.
- Duas barras laranjas indicam suspensão. Confira sua VPN e abra Proteção para retestar a rota.
- L azul indica o proxy local de teste. O DNS do adaptador continua como estava.
- Exclamação vermelha indica restauração pendente. Confira o aviso e use Retomar ou Restaurar DNS conforme o caso.

O ícone acompanha a sessão. Ele não garante a disponibilidade de todos os sites nem a ausência de vazamentos em aplicativos com DNS próprio. Trocar o serviço principal mantém a sessão aberta.

Em Opções, use Notificações de conexão para ativar ou desativar os avisos do Windows. Essa preferência começa ativada e também vale para avisos de troca na bandeja. Desligá-la mantém o ícone e as mensagens dentro do aplicativo. Permissões do Windows e o modo Não incomodar podem silenciar as notificações. A confirmação de administrador do Windows continua separada.

## Meus DNS e troca rápida

1. Abra Meus DNS e clique em + Novo DNS. Digite um nome curto, escolha um modelo e confira endereço e IPs. Se usar um perfil privado, substitua SEU-ID. É possível cadastrar dois IDs diferentes do mesmo serviço.
2. Clique em Salvar. O novo atalho vai para o início da lista. Você pode cadastrar até 24 serviços. Na primeira abertura o Brisa oferece Cloudflare, AdGuard, Quad9, Google e Control D por HTTPS. Se havia um servidor personalizado válido salvo em Servidores, o app tenta acrescentá-lo com o nome Meu DNS.
3. Em Conexão, clique uma vez em um dos quatro botões de Troca rápida. A seta à direita avança pelas páginas e volta ao início. O nome destacado indica o serviço selecionado. Outra opção é clicar com o botão direito no ícone do Brisa ao lado do relógio e escolher o serviço pelo nome.
4. Em Meus DNS, também é possível selecionar o serviço e clicar em Usar agora ou dar dois cliques no nome salvo. Para editar ou renomear, selecione uma entrada, faça as mudanças e salve. Salvar uma edição coloca o serviço na primeira posição. Excluir remove só o atalho. A configuração em uso e a última conexão de login são independentes.
5. Se já digitou os dados em Servidores, use Salvar em Meus DNS. Dê um nome e confirme em Salvar. Para substituir o serviço principal, clique em Usar agora.

Com o Brisa conectado, o destino anterior continua atendendo durante o teste direto de example.com no novo serviço. Se o novo serviço não responder corretamente ou a rota for incompatível, a troca é cancelada. O app pode aguardar brevemente pelas respostas anteriores. Se a espera exceder o limite, tente novamente. Uma falha da própria VPN ainda pode suspender a sessão.

Uma troca bem-sucedida mantém os adaptadores, o modo de proteção e as regras. O Brisa inicia novos contadores, histórico e rankings para o serviço escolhido e limpa seu próprio cache. Em conexões de adaptador, solicita a limpeza do cache DNS do Windows. Navegadores e jogos podem manter caches e conexões próprias. Se necessário, reinicie o aplicativo que ainda estiver usando um resultado antigo. Se o início automático estiver ativo, a última troca bem-sucedida também atualiza o servidor usado no login.

Com o Brisa desconectado, escolher um atalho salva a seleção. Clique em Conectar para alterar a rede. O perfil usado no login só muda após conexão ou troca bem-sucedida. Nos modos protegidos só é possível usar DoH ou DoT. Em Compatibilidade, o Brisa pede confirmação antes de passar de um serviço criptografado para UDP durante o uso.

A lista fica protegida com DPAPI para o usuário atual do Windows em HKCU\Software\BrisaDNS, valor ServicosDNS1. Evite incluir IDs ou segredos no nome do atalho, pois ele aparece na tela inicial e na bandeja. A exportação .brisa continua contendo um serviço por vez. Para guardar um serviço importado na lista, clique em Em Meus DNS na tela Servidores.

## Para usar com a X-VPN

Para um jogo excluído da X-VPN, veja JOGOS.txt. Nos dois modos de jogo com adaptador virtual, mantenha o Brisa na VPN e selecione a placa física em Rede direta do jogo. O jogo excluído poderá ver o IP da operadora. Em ambos, o Brisa verifica o caminho do Windows e das duas placas antes de liberar as consultas. Os IPs do DNS precisam pertencer ao provedor escolhido. O Brisa descarta os que não tiverem rota pela interface virtual. É necessário ao menos um IP IPv4 acessível pelo túnel.

Em Proteção, Preparar jogo pode ser usado com uma sessão ativa no adaptador, inclusive no modo Compatibilidade comum. Feche o jogo e o inicializador. Ao confirmar, o app limpa o próprio cache, solicita a limpeza do cache DNS do Windows e testa se consultas sintéticas do Windows sob example.com chegam ao Brisa. Se o caminho for confirmado, tenta resolver www.marvelrivals.com por IPv4 com o provedor selecionado, respeitando bloqueios locais. Nos dois modos de jogo com filtros, consulta também IPv6. No modo Compatibilidade, uma regra de outro provedor para o nome faz o teste do site ser omitido. Sem filtros, a consulta sintética do Windows pode chegar a um resolvedor externo. O relatório separa caminho, domínio público e indícios de proxy. O botão Diagnóstico de jogos continua disponível para inspecionar os últimos dois minutos do histórico local autorizado.

Se quiser que tudo passe pelo túnel, consulte X-VPN.txt e use a opção X-VPN / Túnel completo. A compatibilidade depende do protocolo e das restrições da VPN.

## Modos de proteção

- Exclusivo é o padrão para conexões no adaptador. Aceita DoH ou DoT e usa o perfil selecionado, incluindo apenas os IPs configurados para esse nome TLS. As regras de bloqueio continuam funcionando. Direcionamentos a outros provedores ficam inativos.
- X-VPN / Túnel completo acrescenta restrições de rota e de IPv6 ao modo exclusivo. O Brisa recusa o teste e a conexão sem uma interface virtual e rotas IPv4 compatíveis. Por privacidade, as consultas opcionais ao serviço de país ficam desabilitadas em todos os modos que exigem túnel.
- Jogos / X-VPN sem placa virtual usa apenas o Wi-Fi ou Ethernet selecionado. Confere a identidade da placa e a rota IPv4 ao DNS escolhido. Dispensa uma placa virtual e deixa o encaminhamento por aplicativo a cargo da X-VPN. Não há confirmação do túnel. Os bloqueios de DNS e IPv6 público permanecem. O teste de país fica desabilitado.
- Jogos / Compatibilidade usa duas placas, envia consultas do Brisa por HTTPS ou TLS pelo túnel, respeita regras de bloqueio e ignora desvios a outros provedores. Não instala filtros globais de saída nem bloqueia IPv6. Outros apps podem usar seus próprios resolvedores. O modo não garante exclusividade de DNS no computador.
- Jogos / X-VPN com túnel dividido mantém o DNS pelo túnel e aceita rotas diferentes para outros destinos. Aplica as mesmas restrições de saída do modo X-VPN, incluindo o bloqueio de destinos IPv6 em 2000::/3. Aponta o DNS das duas interfaces escolhidas para o proxy e verifica ambas. O início no login exige o par salvo após a primeira conexão manual, com a verificação de identidade descrita abaixo. O arquivo .brisa permite transportar o modo e o perfil sem levar identidades de adaptadores.
- Compatibilidade permite UDP sem criptografia e provedores alternativos por regra. Não instala filtros. A opção Somente proxy local é um teste sem alterações de adaptador e sem filtros de saída. Os modos X-VPN e Jogos recusam o proxy local.
- Em Exclusivo, X-VPN / Túnel completo e nos dois modos Jogos / X-VPN, o Windows recebe filtros temporários de bloqueio para todo o PC. Restringem saídas TCP e UDP nas portas 53 e 853, com exceção do Brisa em TCP 853, além de 443 em IPs de DNS conhecidos para outros executáveis, respeitando a opção Edge próprio. O loopback continua disponível. Pode haver conflito com outros clientes ou resolução interna da rede.
- Nos modos com validação de rota, uma consulta sintética do Windows deve voltar pelo proxy para ativar a sessão. Se o DNS configurado mudar ou a rota monitorada deixar de corresponder, o Brisa suspende o encaminhamento até o novo teste. Em Proteção, use Retestar rota. A validação não cobre todos os programas.
- Em caso de filtros recusados pelo Windows, a configuração do adaptador é preservada. Os filtros não persistem quando o auxiliar encerra. Não há garantia global contra vazamentos, especialmente em falhas do sistema ou de processos.

## Aparência, desempenho e perfil

- No alto da janela, alterne o tema claro ou escuro. Para ocupar o monitor, use o ícone ao lado do tema ou F11. Esc sai da tela cheia.
- O cache opcional guarda até 512 respostas positivas A e AAAA elegíveis na memória por no máximo 120 segundos, respeitando o menor TTL, o cabeçalho Age e restrições HTTP. Erros, bloqueios identificados e pedidos de dados DNSSEC com DO não entram. O cache é zerado na troca de sessão, ao suspender a proteção ou pelo botão Limpar cache. Limpar o cache do Brisa não limpa o do navegador ou do Windows.
- Via cache conta respostas reaproveitadas. O tempo no painel foi medido na consulta inicial. Não indica a latência de todos os acessos. Com o registro desativado, o app só procura empresas para os bloqueios e mantém os totais sem gravar o histórico de domínios. A janela oculta deixa de atualizar tabelas e gráficos.
- Exportar cria um arquivo .brisa de texto simples com URL, IPs, regras, modo, cache, tema e limite de consultas. Ele pode conter um ID privado e o nome do dispositivo. Mantenha-o em local seguro. O arquivo não leva histórico, IPs marcados, exceção do Edge, registro automático, adaptador ou início no login.
- Desconecte antes de importar. Use apenas perfis confiáveis. Confira o servidor, os IPs, as regras e o modo antes de conectar. Importar não altera a rede. A inicialização usa a última conexão bem-sucedida e pode exigir uma nova conexão manual se o modo mudou.

## Como começar

1. Extraia o ZIP em uma pasta local. Para fazer o teste inicial, feche outras instâncias do Brisa e abra Autoteste.cmd. Ele executa BrisaDNS.exe com a opção --autoteste. O teste abre temporariamente 127.0.0.1 na porta 5354, consulta um domínio de teste interno por UDP e TCP e encerra. O teste não consulta a internet nem altera a rede.
2. Abra BrisaDNS.exe normalmente. Em Servidores, escolha um provedor. O padrão é Cloudflare por HTTPS. Para NextDNS, digite o ID ou a URL DoH. Para Control D com perfil, troque SEU-ID pelo identificador do painel. Mantenha os IPs sugeridos. O campo de endereço também aceita a URL HTTPS completa do perfil.
3. Clique em Testar. Procure OK, um endereço IP e o tempo em milissegundos. Salvar guarda servidor e regras para o seu usuário. Testar e Salvar não mudam o DNS do Windows.
4. Sem VPN, na tela Conexão, selecione o Wi-Fi ou Ethernet em uso e clique em Conectar. Confirme o adaptador. O app consulta example.com no servidor principal, abre o proxy e confere UDP e TCP locais antes de solicitar privilégio de administrador pelo Windows. Só aceite se reconhecer o executável. Não é preciso desativar proteções do Windows.
5. Minimize para manter o cliente na bandeja. Para encerrar, use Desconectar ou feche a janela. Se houver uma falha, veja Recuperação abaixo.

Para experimentar sem alterar adaptadores, escolha “Somente proxy local” na lista de adaptadores e clique em Conectar. Esse modo ouve em 127.0.0.1 na porta 5354. A configuração normal do computador continua em uso. Para enviar uma consulta ao proxy local, use no Terminal do Windows

    nslookup -port=5354 example.com 127.0.0.1

## Iniciar com o Windows

O Brisa inicia quando você entra na sua conta do Windows. A proteção começa depois que ele estabelece a conexão. O app não é um serviço de pré-login. A permissão de administrador para alterar o adaptador continua valendo a cada conexão. Confirme apenas se reconhecer o aplicativo e o caminho. Se cancelar, o Brisa mostra a janela e aguarda sua ação.

Quando Iniciar com o Windows está ativo, o botão Ao abrir · Conectar também faz uma abertura comum pelo atalho carregar o último perfil. A configuração vem ativada. A janela aparece e permite cancelar nos primeiros dois segundos. Para deixar o atalho comum sem reconexão e continuar reconectando pela tarefa de login, alterne para Ao abrir · Aguardar. Abrir uma janela de uma instância que já está rodando não derruba nem reinicia a conexão.

1. Em Opções, ative Iniciar com o Windows. Mantenha Abrir em segundo plano ligado para iniciar na bandeja. Para acompanhar a próxima tentativa na janela, desligue somente Abrir em segundo plano.
2. Conecte ao DNS e ao adaptador desejados. A última conexão ou troca que funcionou define o perfil de início. Salvar o servidor ou usar Testar em Servidores não atualiza esse perfil. Somente proxy local também pode ser salvo e mantém o DNS do Windows como estava.
3. Para usar X-VPN ou Jogos, configure também a própria VPN para se conectar ao entrar na conta. O Brisa não abre a VPN. Sem placa virtual, espera a rede salva e a rota ao DNS, que podem estar disponíveis antes da VPN. Nos modos com placa virtual, espera o adaptador virtual salvo e a rota até o DNS. Nos modos de duas placas, também espera a placa da conexão direta. Em uma conexão sem backup pendente, se o identificador do túnel mudou, o Brisa admite um único adaptador virtual IPv4 com o mesmo nome salvo contendo X-VPN ou XVPN e ainda exige a validação da rota. Se o nome mudar, houver ambiguidade ou você trocar de placa física, reconecte manualmente uma vez.
4. Com o Brisa desconectado, abra Opções e clique em Testar agora. Isso carrega a última conexão salva e substitui edições pendentes. O teste usa a mesma sequência de reconexão do login. Para testar o disparo pelo Windows, saia da conta e entre de novo, sem abrir o Brisa manualmente.
5. Para cancelar somente a tentativa atual, use Cancelar em Conexão. Para remover o início automático, desligue o interruptor Iniciar com o Windows. Isso também apaga o perfil de reconexão, mantendo os serviços cadastrados.

## Se o Brisa não conectar ao entrar na conta

- Se houver backup, o Brisa confere o modo do último perfil, as placas salvas e o DNS de cada família IP. O DNS atual deve ser o do Brisa ou o anterior registrado. Um adaptador recriado com o mesmo nome e outro identificador não é aceito na retomada. Se o Windows ainda não liberou a placa, aguarde. Se a VPN mudou de adaptador, veja Recuperação.
- Sem ícone na bandeja, abra a cópia instalada pelo menu Iniciar. Em Opções, verifique o estado do início automático. Reparar início registra o caminho dessa cópia e recria a tarefa do Brisa vinculada à conta. Mantém o perfil salvo. Se a tarefa não puder ser criada e verificada, o Brisa tenta usar a inicialização padrão do usuário. Nesse caso, confira se o Brisa está habilitado em Configurações > Aplicativos > Inicialização no Windows.
- A tarefa tem o nome Brisa DNS - Login - seguido do identificador da conta. Usa privilégios normais e não armazena senha. O Brisa tenta iniciar sem atraso programado e solicita prioridade alta apenas durante a abertura. A prioridade volta ao normal antes da primeira consulta. O tempo de abertura também depende do Windows.
- Com três pontos amarelos, confira a mensagem na parte inferior da janela. O Brisa aguarda até 30 segundos se o Windows ainda não liberou o perfil protegido. Tenta novamente por até 10 minutos quando faltam placa, rota da VPN, resposta do DNS ou porta local. Não troca de placa física nem de provedor para concluir a reconexão. Após aplicar o DNS em um modo protegido, pode repetir a validação inicial da rota por até 30 segundos. Nesse intervalo as consultas normais permanecem suspensas.
- Com X vermelho, abra a janela e verifique o aviso. Confira o modo de proteção, o serviço e a placa em uso. Se o botão Testar agora estiver indisponível por falta de perfil, faça a primeira conexão manual com a opção de início ativada. Se houve cancelamento da permissão, use Testar agora quando estiver pronto.
- Com duas barras laranjas, confira a rota. Nos modos com túnel, o Brisa retesta automaticamente quando a rede cadastrada volta a ficar estável. Também é possível usar Proteção > Retestar rota. Se houver restauração pendente, confira a seção Recuperação. Confirme o perfil antes de retomar.

## Histórico de consultas

Em Atividade, use Registrar consultas. O limite padrão é de 5.000 registros. A lista permite escolher 200, 1.000, 5.000, 10.000 ou 50.000. Ao atingir o limite, a entrada mais antiga sai da lista. Os totais da sessão permanecem nos rankings. Aumentar o limite preserva as linhas existentes e não recupera entradas anteriores já removidas. Reduzir o limite pode descartar as mais antigas.

Para que o registro se inicie em todas as próximas aberturas, ative Registrar consultas ao abrir em Opções. Essa opção é independente do botão que controla a sessão atual. Apenas as preferências são salvas. A lista de consultas não é gravada em arquivo.

Use a rolagem horizontal para ver os campos. Selecione uma linha e clique em Detalhes ou dê dois cliques. Ir à última retoma o acompanhamento do fim da lista. Limpar e Parar registro apagam as linhas do histórico. Em Rankings, Zerar sessão apaga também os totais e IPs marcados. Os cartões da tela Conexão acompanham toda a sessão, inclusive com o registro desligado. Ao conectar com sucesso novamente, a lista, os rankings e os contadores recomeçam para o novo perfil.

## Países, empresas e privacidade

As consultas chegam do próprio PC por loopback. O protocolo DNS não informa qual país originou cada ação do usuário. O Brisa separa três informações.

- País de saída estima o país do seu IP público atual, visível ao serviço de consulta. A saída do DNS pode seguir outra rota, sobretudo com uma VPN. O resultado descreve o momento da verificação e não reconstrói o passado.
- País do IP estima o país do primeiro IP público retornado na linha selecionada. Pode ser um servidor de distribuição de conteúdo. A coluna IP país usa o código de duas letras. A estimativa se aplica às linhas já registradas com aquele IP. Para um domínio bloqueado ou sem IP público, a ação não está disponível. O Brisa não tenta contornar o bloqueio.
- Ref. indica o país de referência da empresa ou do serviço associado ao domínio. É uma estimativa de uma base local com 71 nomes de empresas ou serviços e 322 associações de domínio. Considera domínios e subdomínios conhecidos. A cobertura é parcial e pode mudar com aquisições, domínios compartilhados ou alterações de titularidade. A base não comprova a sede jurídica, o local do servidor ou a origem de uma consulta. Sem correspondência, aparece Sem dados.

Apenas os dois botões de localização consultam https://api.country.is/. Cada solicitação externa exige confirmação. O serviço recebe o IP de saída e, na opção País do IP, o IP selecionado. O Brisa não envia o domínio consultado nem a lista de consultas a esse serviço. Não há localização automática em massa. Se o provedor bloquear o serviço, os rankings locais continuam funcionando. O próprio acesso ao serviço pode gerar uma consulta a api.country.is no histórico.

## Rankings de bloqueios

Abra Rankings mesmo com o registro desligado. Os totais ficam na memória e independem do tamanho da lista de Atividade. São exibidos os sete maiores grupos identificados em cada categoria. Cada consulta conta uma vez. Pedidos de A e AAAA para o mesmo domínio são duas consultas. Os filtros disponíveis são Todas as fontes, DNS principal, Regras locais, DNS por regra, Só confirmados e Só prováveis. Para estudar o provedor do perfil em uso, selecione DNS principal. Com o Brisa desconectado, o painel conserva a última sessão até usar Zerar sessão, sair ou conectar de novo.

- Regra local indica uma regra de bloqueio do Brisa.
- Bloq. DNS inclui EDE 15, 16 ou 17 e redirecionamento CNAME para blockpage.nextdns.io em respostas do NextDNS. A classificação do Brisa é local. Não há acesso à conta do provedor.
- Provável inclui respostas com todos os IPv4 ou IPv6 nulos. O Brisa preserva essa leitura para AdGuard DNS, NextDNS e Control D com filtros. Para o Control D, também considera algumas respostas NXDOMAIN ou REFUSED sem resposta ou autoridade, para perguntas A, AAAA e HTTPS. Um erro legítimo pode parecer um bloqueio. O filtro Só confirmados exclui essas estimativas. No p0 sem filtros, o app ignora esses indícios.
- Para uma página personalizada do Control D ou NextDNS, confira no provedor o IP de destino. Ative o registro em Atividade, selecione a resposta A ou AAAA do DNS principal, clique em Marcar IP e confirme. Nas próximas consultas com o mesmo primeiro IP, o Brisa conta um bloqueio provável. É possível marcar um IPv4 e um IPv6. IPs compartilhados podem produzir erros. Esse ajuste não altera a resposta entregue ao programa. Zerar sessão, reconectar, trocar de provedor ou sair remove as marcações.
- Um NXDOMAIN comum, uma resposta sem dados e um tempo esgotado não confirmam bloqueio. Os filtros específicos usam o nome do servidor DoH ou DoT. DNS comum por IP utiliza somente os sinais genéricos. Cache, nomes sem associação, redirecionamentos e consultas externas ao Brisa podem gerar diferenças em relação ao painel do provedor.
- Os bloqueios sem identificação entram no total e aparecem em uma contagem separada. Nenhum país ou empresa é atribuído nesses casos.

Para uma verificação local, adicione temporariamente a regra “- teste.google.com” em Regras, conecte no modo Somente proxy local, ative o registro e rode “nslookup -port=5354 teste.google.com 127.0.0.1”. A consulta será bloqueada no próprio PC. Veja a linha em Atividade e o filtro Regras locais em Rankings. Desconecte e remova a regra após o teste. O botão Testar em Servidores não alimenta o ranking.

## Verificação no seu computador

- Para testar o caminho normal do Windows, depois de conectar o adaptador execute no PowerShell

    Get-DnsClientServerAddress | Format-Table InterfaceAlias, AddressFamily, ServerAddresses -AutoSize
    Resolve-DnsName www.iana.org -Type A -DnsOnly

- No adaptador escolhido, espere 127.0.0.1 para IPv4 e ::1 para IPv6, conforme os protocolos habilitados. Procure o nome na tela Atividade. O Windows pode responder do cache. Experimente outro domínio se a consulta não aparecer.
- Verifique a lista de servidores antes e depois de Desconectar. Em redes com DNS automático, os endereços recebidos do roteador podem mudar.
- Para conferir o NextDNS, visite https://test.nextdns.io/ depois de configurar o perfil. O teste no navegador reflete o caminho usado pelo navegador, que pode usar DNS próprio.

## Servidores

A lista inclui Cloudflare, AdGuard DNS, Google, Quad9, Control D e NextDNS. Há também a opção Personalizado.

- DoH usa HTTPS, porta padrão 443. Exemplo de endereço — https://dns.google/dns-query. Preencha os IPs com 8.8.8.8 8.8.4.4.
- DoT usa TLS, porta padrão 853. Exemplo de endereço — tls://dns.quad9.net. Preencha os IPs com 9.9.9.9 149.112.112.112.
- DNS comum usa UDP e repete a consulta em TCP se receber uma resposta truncada. Exemplo de endereço — udp://192.168.1.1. Deixe o campo de IPs vazio. Essa opção não criptografa consultas.
- Os endereços aceitam porta explícita. Em DNS comum com IPv6 use colchetes, por exemplo udp://[2606:4700:4700::1111]. A porta 5354 fica reservada ao teste local.
- Para DoH e DoT, use o nome real do servidor no endereço e um ou dois IPs numéricos desse provedor, separados por espaço. O cliente se conecta por IP e usa o nome para o TLS. Assim evita depender do DNS do sistema para encontrar o servidor. Se o primeiro IP falhar ou retornar SERVFAIL, o cliente tenta o segundo. Não troca automaticamente para DNS sem criptografia.
- As predefinições usam IPs de acesso IPv4. Para acesso à internet exclusivamente por IPv6, informe IPs IPv6 do provedor. O tipo de consulta A ou AAAA pode ser usado com qualquer transporte.
- Para editar os campos da tela Servidores, desconecte primeiro. A tela Meus DNS permite cadastrar e trocar serviços durante a conexão. A seleção do provedor preenche os campos de endereço e IPs. Os valores dos campos são os usados para a conexão. A edição pode ser usada na sessão sem salvar. A opção Salvar persiste os campos e as regras juntos.

## Regras por domínio

Em Regras, escreva uma instrução por linha. A primeira correspondência vence. Na ausência de correspondência, o servidor principal é usado. Exemplo para copiar

    + loja.exemplo.com
    - exemplo.com
    quad9 *.empresa.com
    adguard imagens.exemplo.net

O sinal + usa o servidor principal, inclusive os filtros dele. O sinal - devolve NXDOMAIN localmente. Um nome simples inclui o próprio domínio e seus subdomínios. O prefixo *. inclui só subdomínios. No modo Compatibilidade deste exemplo, a loja e seus subdomínios usam o principal, o restante de exemplo.com é bloqueado e apenas os subdomínios de empresa.com vão para Quad9.

Os atalhos por HTTPS são cloudflare, google, adguard, quad9 e controld. O atalho controld usa o servidor público sem filtro p0. O atalho controld-p2 usa o filtro público de anúncios e rastreadores. Para TLS use cf-tls, google-tls, adguard-tls ou quad9-tls. No modo Compatibilidade, uma regra de direcionamento envia aquele domínio para o provedor indicado, mesmo se o principal for privado.

Use ASCII e Punycode. Comentários começam com #. Limites de 1.024 regras e 30 mil caracteres. A ação Validar regras confere a sintaxe. Em Servidores, Testar considera as regras atuais. O teste inicial de conexão confere o servidor principal diretamente, sem as regras. Para confirmar um bloqueio sem ativar o adaptador, experimente a regra “- teste.invalid” e teste esse domínio.

## Recuperação

- O programa registra os servidores DNS estáticos e o estado automático por família IP antes da primeira mudança. O backup fica em HKLM\Software\BrisaDNS, valor OriginalDNS1. Um processo auxiliar elevado aguarda a saída do aplicativo ou o pedido de desconexão e tenta restaurar o adaptador. A lógica preserva um DNS diferente que outro programa ou o usuário tenha definido durante a sessão.
- Uma interrupção pode deixar a placa apontando para o proxy. Com perfil compatível e início automático ativo, o Brisa testa o serviço escolhido e o proxy local. O assistente confirma a rede novamente e reutiliza o backup existente. Até a confirmação, o proxy em retomada não encaminha consultas dos aplicativos. Uma autorização cancelada não é solicitada em sequência.
- Se aparecer Retomar, use esse botão para tentar com o perfil salvo. Se a verificação indicar outra configuração, use Restaurar DNS. Se a placa estiver ausente, reconecte-a primeiro. Uma sessão de duas placas com backup restante de apenas uma exige restauração manual. O mesmo vale para perfis antigos sem modo salvo.
- Não apague o backup nem desative as proteções do Windows. Um backup ilegível ou um adaptador removido pode exigir a conferência manual das configurações anteriores. Se precisar recuperar a rede antes da atualização, use Restaurar DNS na versão anterior.
- Se não conseguir abrir o app, use as propriedades de rede do Windows. Em Configurações > Rede e Internet, abra as propriedades do adaptador e edite a atribuição do servidor DNS. Se usava automático, volte para Automático (DHCP). Se usava DNS manual, reinsira os endereços anteriores de IPv4 e IPv6. Em redes administradas, peça os valores ao responsável pela rede. Não mude o endereço IP da máquina.
- Se o teste inicial falhar, verifique internet, data e hora, nomes de servidor, IPs e portas. Se a porta 53 já estiver em uso, verifique outros proxies ou clientes DNS. Redes com portal de autenticação podem exigir login antes da conexão.
- Para remover o programa, desative Iniciar com o Windows em Opções, desconecte, confira a restauração, feche o app e remova pelo instalador ou apague a pasta da versão portátil. O tema, o modo e a opção de cache ficam em Protecao3. As preferências salvas ficam protegidas com DPAPI para seu usuário no valor Preferencias1 de HKCU\Software\BrisaDNS. A opção de início automático usa o mesmo mecanismo de proteção para UltimaConexao2. Os valores de limite e registro ao abrir ficam em Painel2. A preferência do navegador fica em EdgeDoH1 e a abertura por atalho em ReconectarAoAbrir1. O início prioritário usa TarefaLogin1 e o Agendador de Tarefas. A opção de início padrão usa a entrada Brisa DNS em HKCU\Software\Microsoft\Windows\CurrentVersion\Run.

## Alcance e privacidade

O Brisa configura os dois adaptadores em Jogos / Compatibilidade e Jogos / X-VPN com túnel dividido. Nos demais modos de adaptador, usa apenas um. A verificação de rota pela interface virtual exige um modo configurado com essa interface. Nos outros modos a saída segue as rotas do Windows. Outros adaptadores, VPNs, políticas de empresa, tráfego multicast, navegadores com DNS seguro próprio e apps com resolvers embutidos podem seguir outro caminho. Não há garantia de captura global ou ausência de vazamentos. Um DNS público pode não conhecer nomes internos de uma rede corporativa e pode receber consultas por eles. O provedor escolhido recebe as consultas encaminhadas. Não há envio de telemetria pelo Brisa.

Esta versão implementa TLS 1.2 via Schannel, HTTPS com HTTP/1.1 e DNS comum. Cada consulta externa abre uma conexão. O cache do sistema continua em uso. Não há validação DNSSEC local, DNSCrypt, DoQ, HTTP/3, identificação por processo, driver de interceptação ou serviço permanente. O proxy atende perguntas DNS comuns de classe IN, com uma pergunta por mensagem e EDNS opcional. O limite de entrada é 4.096 bytes e há no máximo 48 atendimentos simultâneos. Não é um servidor para a LAN.

## Validação desta versão

Os testes em Linux cobriram 30 cenários de integração com sockets locais, 90 simulações do objeto x64 com chamadas do Windows substituídas, 15 situações simuladas do instalador e verificações adicionais de filtros, rotas, perfis, histórico e geolocalização. O teste de troca usa serviços locais, uma conexão TCP persistente e configurações simuladas de registro e login. Verifica falha do candidato, espera excessiva, sucesso, invalidação do cache e preservação das regras. O teste de 100 consultas DoH idênticas retornou 99 do cache e enviou uma ao servidor local. Com no-store houve três encaminhamentos para três pedidos. Esse resultado não prevê a latência de sua rede.

A simulação de login com backup da sessão anterior reproduziu o bloqueio na 0.18. Com a 0.19, a mesma configuração passou pela autorização simulada e pelo proxy local. Outros testes verificaram a recusa da permissão, a mudança de DNS, a porta ocupada e o encerramento do Windows confirmado ou cancelado. Os testes cobrem o retorno do túnel, a rejeição de redes ambíguas, o endereço secundário do mesmo provedor e a restauração após falha parcial. A preparação do jogo usa um servidor local simulado para o domínio e uma consulta UDP ao proxy.

Os testes também conferem os símbolos da bandeja, a montagem da URL NextDNS, o caminho DoH com nome do dispositivo em um servidor local, avisos de conexão, silenciamento, abertura oculta, indisponibilidade da bandeja e reinício do Explorer. O teste local usa dados sintéticos. Sete testes DoH com destino exclusivo a servidores de laboratório simulam respostas de Control D, NextDNS e AdGuard. Os testes de início simulam tarefa ausente, desativada ou modificada, mudança de pasta, leitura tardia do perfil, abertura duplicada, chegada tardia da VPN, rota incorreta e aceitação ou recusa da permissão do Windows. O teste de porta ocupada usa um servidor local e força a falha da primeira abertura da porta. A montagem das condições para o Edge foi testada com a exceção ligada e desligada. Nenhum perfil real foi consultado.

Foram verificadas a estrutura dos arquivos PE, a tabela de importação e a identidade do aplicativo dentro do instalador. Testes com AddressSanitizer e UndefinedBehaviorSanitizer cobriram as partes portáteis de rede, análise e testes de política de conexão. Faltam validação do instalador, interface, login, Schannel, elevação, filtros reais, Edge, Agendador, X-VPN, login no Marvel Rivals e IP público no Windows. Não houve instalação ou alteração de rede no seu PC.

Os testes novos verificam o modo de uma placa, a restauração com e sem a exceção do Edge, a recusa de adaptador virtual nesse modo, falha dos filtros, rota atrasada e a preservação de um perfil antigo de duas placas. As consultas IPv4 e IPv6 também foram simuladas com pacotes de teste, incluindo respostas bloqueadas, mistas, assinadas e em cache.

## Referências

- https://learn.microsoft.com/en-us/windows/win32/api/taskschd/nf-taskschd-itaskfolder-gettask
- https://learn.microsoft.com/en-us/windows/win32/api/taskschd/nf-taskschd-iregisteredtask-get_enabled
- https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shellexecuteexw
- https://learn.microsoft.com/en-us/windows/security/application-security/application-control/user-account-control/how-it-works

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

- https://www.marvelrivals.com/guide/20250616/41348_1240761.html
- https://xvpn.io/pt/help-center/what-is-split-tunneling-and-how-to-divide-my-traffic

- https://xvpn.io/pt/help-center/how-to-secure-dns-settings-for-enhanced-vpn-protection
- https://xvpn.io/pt/features/kill-switch
- https://xvpn.io/help-center/how-to-disable-ipv6-on-windows
- https://learn.microsoft.com/windows/security/operating-system-security/network-security/vpn/vpn-routing
- https://learn.microsoft.com/windows/win32/winsock/ipproto-ip-socket-options
- https://learn.microsoft.com/windows/win32/api/fwpmtypes/ns-fwpmtypes-fwpm_session0
- https://learn.microsoft.com/windows/win32/dns/dns-constants
- https://www.rfc-editor.org/rfc/rfc8484#section-5.1
- https://www.ietf.org/archive/id/draft-westerbaan-dnssec-mldsa-00.html
