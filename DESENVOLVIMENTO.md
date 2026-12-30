# Brisa DNS 0.23.0 beta · Compilação e testes

## Compilar no Windows x64

Use Rust estável com o alvo `x86_64-pc-windows-msvc`, o linker da Microsoft, o SDK do Windows e PowerShell 7. Na raiz do projeto, execute `pwsh -File tools/compilar.ps1`. O Cargo usa o arquivo de dependências travado e compila offline. O projeto usa a biblioteca padrão de Rust, o runtime estático do MSVC e as APIs do sistema. Não há dependências externas no Cargo.

1. A primeira compilação produz `build/BrisaDNS.exe`. O script `build.rs` gera recursos Win32 para o linker, incluindo manifesto, ícones e imagens compactadas.
2. A segunda usa a funcionalidade `instalador` e a variável `BRISA_CLIENTE` para incorporar esse executável em `build/Instalar-BrisaDNS.exe`.
3. O script roda os dois com `--autoteste-ci`. O cliente confere os recursos e consulta o proxy local em 127.0.0.1 na porta 5354. O instalador valida o recurso embutido sem instalar nem remover o aplicativo.

## Organização e compatibilidade

- `src/main.rs` inicializa a janela e os auxiliares de rede. `src/modulos.rs` reúne os componentes de `src/cliente/`. Eles compartilham os tipos de mensagem e os identificadores de controles da versão anterior.
- A migração usou uma tradução mecânica de parte do cliente e ajustes manuais. Os módulos Win32 mantêm blocos `unsafe`, ponteiros, globais sincronizadas, tipos `repr(C)` e verificações de tamanho para compatibilidade binária. Ao mudar uma assinatura, confira a convenção de chamada e as regras de propriedade e duração de cada buffer. A migração não elimina os riscos de acesso indevido à memória.
- `rust/dns.rs` lê perguntas e respostas e calcula a validade do cache. `src/cliente/cache.rs` mantém 512 posições protegidas por mutex. As entradas contêm cópias com o tamanho usado. A leitura restaura o identificador da consulta e desconta o tempo decorrido dos TTLs.
- `instalador/main.rs` grava o cliente por usuário e usa COM para o atalho. Ele conserva as verificações de instância em uso, recuperação pendente e inicialização antes de substituir ou remover o programa.
- Os arquivos C em `tests/` simulam serviços do sistema para testes Linux. Nenhum deles é compilado ou ligado ao cliente ou ao instalador do Windows. O código anterior e os testes que dependiam dos cabeçalhos C estão preservados na [versão 0.22](https://github.com/quiet-orbit-7284/BrisaDNS/tree/v0.22.0-beta).

## Testes no Linux x86-64

Com Rust estável, Python 3, GCC, binutils e Make, execute `make test`. O comando roda os testes Rust do núcleo e do cliente, confere a compilação e executa `tests/mocks.py`. As simulações cobrem 90 cenários do aplicativo e 15 do instalador. As consultas de teste usam endereços locais e dados sintéticos.

## Medição e pacote de distribuição

Em uma conta de testes limpa do Windows x64 sem perfil do Brisa, com Python 3 e os dois executáveis recém-compilados, rode cada comando abaixo e confira o código de saída antes de continuar.

```powershell
pwsh -File tools/medir.ps1
python tools/validate.py
python tools/pacote.py
```

- O script baixa o ZIP da 0.22.0 beta e confere o SHA-256 antes de usá-lo. O programa `tests/medir.rs` alterna a ordem das versões em duas rodadas. Após a abertura, mede a janela desconectada e o estado minimizado por dez segundos cada. Antes de minimizar, percorre as oito páginas e compara os controles visíveis e suas coordenadas relativas. Confere também a reabertura.
- Somente no executor descartável hospedado pelo GitHub, o teste de instalação verifica se a pasta e o atalho ainda não existem e responde às janelas do instalador que acabou de iniciar. Confere o binário gravado e o destino do atalho, repõe o binário 0.22 na pasta de teste, cancela a atualização, atualiza e remove o programa. O script pula essa etapa em uma execução local.
- A cada 200 ms, `K32GetProcessMemoryInfo` informa memória residente e privada. O pico é o máximo amostrado. A média de CPU usa a diferença dos tempos de usuário e kernel em `GetProcessTimes` dividida pelo tempo real, em unidades de um núcleo lógico. O contador pode ficar parado em intervalos de pouca atividade. `QueryProcessCycleTime` mede a atividade em ciclos de forma independente.
- O cenário adicional `--autoteste-carga` da 0.23 faz 6.000 pares de consultas locais UDP e TCP por rodada, com uma pausa de 20 ms a cada dez pares. A amostragem de dez segundos inclui o gerador de consultas e o proxy no mesmo processo. A versão 0.22 não tem este modo de carga. Não extrapole a comparação para navegação, serviços externos ou jogos.
- A validação compara temas, símbolos e ícones com a referência, inspeciona a estrutura PE, o manifesto, as importações e a identidade do aplicativo dentro do instalador. A etapa de distribuição confere novamente o conteúdo do ZIP e calcula o SHA-256.
- O fluxo em `.github/workflows/verificar.yml` publica a beta com notas, relatório e amostras somente na branch principal, depois das duas tarefas de teste. A publicação não substitui uma versão existente.

## Validação manual pendente em Windows

Confira os dois temas, o foco de teclado, a abertura das listas, os avisos em duas linhas e F11 em 100%, 125% e 150% de escala. Confira a volta à janela com Esc, o estado conectado e uma restauração pendente. Em Jogos, verifique o adaptador do túnel e o da rede direta. Teste a rolagem horizontal de Atividade e a atualização dos contadores durante consultas.

Em uma máquina virtual de teste com ponto de restauração, confirme a atualização sobre a 0.22, uma entrada normal e uma retomada com backup da sessão interrompida. Compare o provedor e os servidores IPv4 e IPv6 antes da conexão e após desconectar. Confira também um desligamento cancelado, recusa de permissão e alteração manual de DNS. Repita com a X-VPN, uma e duas interfaces, sem publicar identificadores privados do provedor. Verifique se um DNS externo diferente é preservado.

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
