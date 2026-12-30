# Brisa DNS 0.22.0 beta para Windows x64

## O que mudou

- O Brisa agora interpreta as perguntas DNS, confere as respostas e calcula a validade das entradas de cache em Rust. Essas rotinas trabalham diretamente nos buffers recebidos, sem alocar memória por consulta.
- O aplicativo carrega as imagens compactadas quando precisa desenhá-las. O tema claro e o escuro compartilham um único espaço para a imagem de fundo. Ao minimizar para a bandeja, o Brisa libera os buffers de imagem e ícones, que juntos ocupam até 2.231.680 bytes. A compilação compara os pixels reconstruídos com os originais antes de gerar o executável.
- Ao limpar o cache, o Brisa apaga os dados das posições usadas. Antes, ele reescrevia as 512 posições mesmo quando o cache estava vazio.
- Respostas com endereços IPv4 ou IPv6 de tamanho incorreto ficam fora do cache. O limite continua em 120 segundos e respeita o menor tempo de validade informado pelo serviço.
- O aplicativo e o instalador agora são compilados para Windows x64 com MinGW-w64. A geração das tabelas de importação e dos recursos usa as ferramentas nativas desse conjunto.
- Há novos testes para mensagens DNS incompletas, nomes e ponteiros inválidos, limites do EDNS, validade do cache e imagens danificadas.

## Como atualizar

1. Exporte suas configurações pelo Brisa e guarde o arquivo em local privado.
2. Desconecte o Brisa, confirme que o DNS do adaptador foi restaurado e saia pelo ícone da bandeja.
3. Extraia o ZIP da versão 0.22.0 beta em uma pasta nova e execute `Autoteste.cmd`. O teste usa o endereço local, sem alterar o DNS da placa.
4. Se o teste passar, execute `Instalar-BrisaDNS.exe` ou abra `BrisaDNS.exe` para usar a versão portátil. Confira o servidor e o modo de proteção antes de conectar.

## Compatibilidade e limites

A interface, o instalador e a integração com o Windows continuam em C. O formato das configurações, os perfis de DNS, a identificação do NextDNS, os modos da X-VPN e a exceção do Edge permanecem iguais. Não é necessário instalar Rust no Windows.

O pacote é destinado ao Windows 10 x64 a partir da versão 2004 e ao Windows 11 x64. Os executáveis não têm assinatura digital. A redução do tamanho em disco não mede consumo de memória, velocidade da rede ou latência. O autoteste local não comprova o funcionamento de VPNs e jogos.
