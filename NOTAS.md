# Brisa DNS 0.23.0 beta

**Windows 10 (2004 ou posterior) e Windows 11, x64**

## O que mudou

- O aplicativo inteiro e o instalador passaram para Rust. A versão anterior já usava Rust para analisar pacotes DNS. Esta versão também inclui a interface Win32, o proxy, a integração de rede, a bandeja, as notificações e o início automático.
- O cache reserva espaço conforme o tamanho das consultas e respostas salvas. Ao limpar o cache, o Brisa libera essas alocações. Ele mantém o limite de 512 entradas e recalcula o tempo restante de cada resposta.
- O instalador continua a oferecer instalação, atualização, reparo e remoção por usuário. O pacote inclui a versão portátil.
- O visual foi preservado. A verificação compara as posições dos controles de oito páginas, os dois fundos, os 31 símbolos e os ícones da bandeja com a versão 0.22.
- O pacote inclui o relatório de RAM e CPU e as amostras em CSV. Veja as medições e a variação do tamanho dos executáveis abaixo.

## Compatibilidade

Os perfis, a troca rápida, as regras, os rankings, a identificação no NextDNS, a exceção do Edge e os modos de jogos e VPN mantêm o mesmo formato e as mesmas opções. Se a X-VPN não criar uma placa virtual, escolha **Jogos / X-VPN sem placa virtual**. A atualização preserva o modo salvo.

## Como atualizar

1. Exporte as configurações e guarde o arquivo em local privado.
2. Desconecte o Brisa e saia pelo ícone da bandeja. Resolva qualquer restauração pendente antes de instalar.
3. Confira o SHA-256 do ZIP, extraia tudo em uma pasta nova e rode `Autoteste.cmd`.
4. Execute `Instalar-BrisaDNS.exe` e confirme a atualização ou abra `BrisaDNS.exe` para uso portátil. Confira o perfil selecionado e o início automático em **Opções**.

## O que foi testado

A compilação inclui testes de pacotes DNS, cache, empresas e países, filtros de jogo, 90 cenários de simulação do cliente e 15 do instalador. No Windows Server 2022 x64, o processo de publicação abre as duas versões, confere o layout, instala o aplicativo, verifica o atalho, testa cancelamento, atualização e remoção, executa os autotestes e compara os recursos. O instalador contém uma cópia idêntica do aplicativo portátil.

Esta beta ainda não tem assinatura digital. O login real no Windows, a aplicação de filtros de rede com privilégios, a X-VPN, o Edge e o Marvel Rivals precisam de validação em um PC de uso real. Os testes locais não demonstram que o erro 2100 foi resolvido.
