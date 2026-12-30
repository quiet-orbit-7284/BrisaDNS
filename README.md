# Brisa DNS

Cliente DNS para **Windows 10 e 11 x64**, em português do Brasil. Cadastre vários serviços, troque o provedor principal com um clique e acompanhe as consultas recebidas pelo Brisa.

**[Versões e downloads](../../releases)** · [Notas da 0.22.0 beta](NOTAS.md) · [Manual](docs/MANUAL.md) · [Jogos e VPN](JOGOS.txt) · [Compilação e testes](DESENVOLVIMENTO.md)

## Brisa DNS 0.22.0 beta

O núcleo que lê as consultas DNS, valida as respostas e calcula a validade do cache agora usa Rust. Os temas e ícones são compactados sem perda na compilação. A tela carrega uma imagem de fundo por vez e libera as imagens ao minimizar para a bandeja.

O ZIP da 0.22.0 beta é publicado em [Releases](../../releases) após a compilação e o autoteste no Windows. A pasta [distribuicao](distribuicao/) contém o [pacote anterior, 0.21.0 beta](distribuicao/BrisaDNS-Windows-x64.zip).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagens/tema-escuro.png">
  <img src="docs/imagens/tema-claro.png" alt="Painel de conexão do Brisa DNS com o servidor escolhido, os atalhos de troca, o adaptador e os totais de consultas" width="100%">
</picture>

*Prévia da interface com dados de demonstração. [Ver tema claro](docs/imagens/tema-claro.png) · [Ver tema escuro](docs/imagens/tema-escuro.png)*

## Primeira conexão

1. Baixe e extraia o pacote do Windows da versão desejada. Ele inclui o aplicativo, o instalador, o autoteste e os guias em português.
2. Com o Brisa fechado, execute `Autoteste.cmd` para testar o proxy local sem alterar o DNS da placa.
3. Para instalar, abra `Instalar-BrisaDNS.exe`. Para usar a versão portátil, abra `BrisaDNS.exe` na pasta extraída.
4. Em **Servidores**, escolha o provedor. Se usar um perfil particular, preencha o endereço do seu serviço. Clique em **Testar**.
5. Em **Conexão**, confira o adaptador e o modo de proteção. Clique em **Conectar**. O Windows pode pedir permissão de administrador para aplicar o DNS.

**Requisitos** — Windows 10 versão 2004, compilação 19041 ou posterior, ou Windows 11. A distribuição é de 64 bits. Os dois executáveis desta beta ainda não têm assinatura digital. Confira o SHA-256 publicado junto ao ZIP da versão escolhida antes de executar.

Para atualizar, desconecte o Brisa, saia pelo ícone da bandeja e execute o novo instalador. Se houver uma restauração pendente, consulte [Recuperação](docs/MANUAL.md#recuperação) antes de mudar a configuração da rede.

## O que dá para fazer

| Recurso | Onde encontrar |
| --- | --- |
| Guardar perfis de NextDNS, Control D, AdGuard DNS e outros provedores | **Meus DNS** |
| Trocar de serviço sem reconfigurar a placa a cada troca | **Conexão → Troca rápida** |
| Usar DNS sobre HTTPS (DoH) ou TLS (DoT) | **Servidores** |
| Bloquear domínios e validar regras locais | **Regras** |
| Consultar o histórico opcional em memória e ver motivos de bloqueio | **Atividade** |
| Comparar bloqueios por empresa e país de referência | **Rankings** |
| Escolher modos de rede, testar o DNS e importar ou exportar perfis | **Proteção** |
| Reconectar ao entrar no Windows e controlar notificações | **Opções** |

O aplicativo também oferece temas claro e escuro, tela cheia com **F11** e um indicador de conexão na bandeja do Windows.

## Jogos e X-VPN

Na versão **0.21.0 beta**, o modo **Jogos / X-VPN sem placa virtual** permite usar o Wi-Fi ou Ethernet quando a VPN não fornece uma interface separada. O Brisa verifica a configuração DNS da placa e a rota local até o provedor. A X-VPN decide quais aplicativos entram no túnel.

| Sua configuração | Modo do Brisa |
| --- | --- |
| O Windows mostra apenas Wi-Fi ou Ethernet e o jogo está fora do túnel | Jogos / X-VPN sem placa virtual |
| Há uma interface virtual e outra para a rede direta do jogo | Jogos / X-VPN com túnel dividido |
| Há duas interfaces e você precisa testar sem os filtros globais do Brisa | Jogos / Compatibilidade |
| Todo o tráfego deve passar pela VPN e existe uma interface virtual compatível | X-VPN / Túnel completo |

Se o jogo falhar ao entrar, feche também o inicializador e use **Preparar jogo**. Nos modos de jogo com filtros, a opção temporária **Preferir IPv4** vale para todos os aplicativos que usam o Brisa. Consulte o [guia para jogos](JOGOS.txt) e as [instruções para túnel completo](X-VPN.txt).

**Limites de privacidade** — Um jogo excluído da VPN pode ver o IP da operadora. Sem placa virtual, o Brisa não comprova que a VPN está ativa, inclusive durante a conexão automática. Outros aplicativos podem usar DNS próprio. Os testes de resolução não garantem ausência de vazamentos nem acesso aos servidores de um jogo.

## Histórico e privacidade

- O registro de nomes é opcional. Os rankings usam os eventos recebidos pelo Brisa e distinguem bloqueios confirmados de prováveis.
- O país de referência de uma empresa é uma estimativa. Ele pode ser diferente do país do servidor que respondeu.
- A exceção **Edge próprio** permite que o navegador use outro DNS nas condições descritas no [manual](docs/MANUAL.md#dns-próprio-do-microsoft-edge). Consultas feitas fora do Brisa ficam fora dos rankings.
- Um arquivo `.brisa` exportado pode conter identificadores de perfil e do dispositivo. Guarde-o em local privado.

## Código e testes

O projeto usa Rust e C com a API Win32. O ambiente de referência para compilar é Linux x86-64 com Rust estável (edição 2021), GCC, MinGW-w64, Make e Python 3. Instale o alvo do Rust para Windows com `rustup target add x86_64-pc-windows-gnu`. Os testes locais também usam OpenSSL e seus cabeçalhos de desenvolvimento.

```sh
git clone https://github.com/guilhermecursi/BrisaDNS.git
cd BrisaDNS
make pacote
```

O ZIP e os executáveis saem em `build/`. Veja o [guia técnico](DESENVOLVIMENTO.md) para revisar os testes, gerar prévias e validar o comportamento em uma máquina Windows.

A versão 0.21.0 passou em 30 cenários de rede local, 90 simulações de chamadas do Windows e 15 cenários do instalador. Os testes foram executados em Linux. A validação em Windows real, com a X-VPN e o login no Marvel Rivals, continua pendente.

| Pasta | Conteúdo |
| --- | --- |
| [rust](rust/) | Análise de pacotes DNS, tempos de cache e descompactação |
| [src](src/) | Cliente, interface, recursos gráficos e instalador |
| [tests](tests/) | Testes de transporte, proteção, inicialização e instalação |
| [tools](tools/) | Geração de recursos, verificação de executáveis e prévias |
| [docs](docs/) | Manual e imagens dos dois temas |
| [distribuicao](distribuicao/) | Pacote do Windows 0.21.0 beta e valores SHA-256 |

## Encontrou um problema?

[Abra um relato em português](https://github.com/guilhermecursi/BrisaDNS/issues/new/choose) com a versão do Windows, o modo de proteção e os passos para reproduzir a falha. Oculte o endereço IP, o ID do provedor, o nome do dispositivo e os domínios particulares. Não publique o histórico completo nem o arquivo de configuração.
