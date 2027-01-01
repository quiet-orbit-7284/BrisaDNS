# Brisa DNS para Android

**[Baixar APK](https://github.com/quiet-orbit-7284/BrisaDNS/releases/download/android-v0.2.0-beta/BrisaDNS-Android-0.2.0-beta.apk)** · [Versão, assinatura e SHA-256](https://github.com/quiet-orbit-7284/BrisaDNS/releases/tag/android-v0.2.0-beta) · [Notas da beta](NOTAS.md)

Android 9 a 15 e posteriores compatíveis com aplicativos de nível 35. Interface nativa em português, escrita em Java com o SDK do Android. O instalador é o gerenciador de pacotes do próprio Android. O projeto Windows continua em Rust na raiz do repositório.

## Qual modo escolher

| Cenário | Opção | Funcionamento |
| --- | --- | --- |
| X-VPN ou outro túnel já ativo | Com VPN | Usa a escolha de DNS privado do Android e acompanha as informações da rede sem pedir a função de VPN. |
| Sem VPN e com troca de DNS dentro do Brisa | DNS local | Usa a autorização de VPN do Android para encaminhar as consultas recebidas pelo túnel DNS a um único provedor por TLS. |
| A VPN exige DNS próprio | Com VPN | Se a VPN não expuser o nome escolhido, o Brisa avisa que não conseguiu confirmar o provedor. |

### Com VPN e troca automática

Na beta 0.2, **Ajustes → Troca automática** aplica o servidor escolhido no DNS privado do Android. O recurso vem desligado. [Confira as instruções para habilitar, restaurar e revogar](NOTAS.md). A função usa uma permissão ampla de desenvolvimento, concedida uma vez por instalação compatível em um computador de confiança. A versão 0.1 tem outra assinatura e precisa ser desinstalada primeiro. Anote seus perfis antes de removê-la.

A troca só ocorre quando você toca em um servidor ou pede para aplicar a seleção atual. O Brisa testa uma consulta TLS em `example.com` pela rede atual, confere a conexão, guarda a configuração original e verifica a gravação das chaves `private_dns_specifier` e `private_dns_mode`. Uma segunda troca entre servidores estritos preserva o modo. Se a rede mudar, a gravação falhar ou o aparelho recusar a permissão, confira o aviso do app. Uma gravação parcial aciona uma tentativa de reversão. O app não abre seu túnel local por causa de uma troca, nem escreve essas chaves no início automático.

**Restaurar DNS anterior** fica em Ajustes enquanto houver uma cópia salva. Ele recupera a configuração original do sistema se o valor atual ainda corresponder ao aplicado pelo Brisa. Desativar a troca não restaura o DNS nem revoga a autorização. O modo do sistema vale em todas as redes e pode afetar outros usuários do aparelho. Mesmo com o nome correto no Android, as consultas da VPN e as de aplicativos com resolvedor próprio podem usar outro serviço.

### Com VPN e configuração manual

1. Abra **Servidores** e escolha um perfil. O NextDNS aceita o ID de seis caracteres ou o nome completo fornecido pelo serviço. Para um perfil pessoal do Control D ou do AdGuard, informe o nome de DNS sobre TLS em **Personalizado**.
2. Toque em **Copiar e abrir**. Nas configurações do Android, procure **DNS privado** em Rede e internet, ou em Conexões e Mais configurações de conexão, dependendo do fabricante. Escolha a opção de nome do host, cole o valor e salve. O Android pede essa confirmação para uma aplicação comum. O endereço copiado pode conter o identificador do seu perfil.
3. Ao voltar, confira o estado da rede. Selecione **Monitorar em segundo plano** para atualizar a notificação em mudanças de Wi-Fi, rede móvel ou VPN. O monitor não precisa ficar ativo para o Android conservar a configuração.
4. Para retirar a configuração, volte a **DNS privado** no Android e escolha **Automático** ou restaure o nome anterior. Isso também ajuda a recuperar a internet se uma rede bloquear o provedor escolhido.

O sinal de confirmação compara o nome informado em `LinkProperties` e o estado do DNS privado. Não é uma auditoria de todas as consultas. Alguns navegadores, VPNs, apps com DNS próprio e redes corporativas podem adotar outras regras. O teste de acesso abre uma conexão TLS com o servidor escolhido e consulta `example.com`. Um resultado positivo mede acesso ao servidor pela rede do app, sem provar a rota de outros apps.

### DNS local

Pare outra VPN antes de escolher esse modo. Com um nome de DNS privado já configurado, mantenha **Com VPN** ou mude o DNS privado do Android para **Automático**. O Brisa verifica as VPNs visíveis e pede autorização para criar seu próprio túnel. O Android permite um túnel por perfil. Se o próprio Brisa estiver excluído da VPN, o sistema pode limitar o que ele enxerga.

O único destino roteado é `192.0.2.53/32`. O Brisa lê consultas UDP na porta 53, identifica a pergunta e encaminha por TLS com validação de certificado, nome e resposta. O nome do provedor é resolvido inicialmente pela rede do sistema. Em uma falha de transporte, o proxy devolve erro e não consulta outro provedor por conta própria. Quatro trabalhadores reutilizam canais TLS com uma fila limitada. IPv6 permanece disponível fora do túnel. Consultas AAAA são suportadas. DNS TCP do lado local, respostas acima de 4.068 bytes, tráfego de outros aplicativos com DNS embutido e roteamento de IP pela VPN de terceiros ficam fora do escopo desse modo. O modo local não mascara o IP público.

## Segundo plano e privacidade

- **Ajustes → Início automático** retoma o serviço que estava ligado após a inicialização e o desbloqueio. Parar o monitor ou o DNS local cancela a retomada da sessão. A autorização de VPN precisa continuar válida. A opção não liga nem desliga a X-VPN.
- **Pedir uso irrestrito** mostra o pedido de exceção de otimização de bateria do sistema. A decisão é sua. O fabricante pode exigir também uma opção própria de início automático. A exceção não garante execução contínua.
- Permita notificações para ver o status e a ação de parada. Forçar parada pelas configurações impede a inicialização em segundo plano até a próxima abertura manual.
- Não há anúncios, telemetria, histórico de consultas nem registro de conteúdo dos pacotes. O Android guarda as preferências locais do app sem backup em nuvem. O provedor selecionado recebe os nomes consultados.

## Compilação

Use Linux com JDK 17, Android SDK Platform 35, Build Tools 35.0.0, Python 3, OpenSSL e zip. Com `ANDROID_HOME` definido, rode na pasta `android` os seguintes comandos.

```bash
bash build.sh
bash sign.sh --beta-temporaria
```

O primeiro comando roda os testes de pacotes e de TLS local, depois produz `build/unsigned.apk`. O segundo cria uma chave de teste temporária, assina, verifica o alinhamento e produz o APK e seus identificadores em `build/`. A versão pública 0.2 é uma beta com assinatura própria dessa compilação. Uma assinatura diferente requer desinstalar a versão anterior. Para assinar suas próprias atualizações com a mesma chave, guarde um arquivo PKCS12 privado com alias `brisa` e defina `BRISA_KEYSTORE` e `BRISA_STORE_PASS` antes de chamar `bash sign.sh`. Nunca coloque a chave ou a senha no Git.

## Testes

O fluxo [Android](../.github/workflows/android.yml) instala o pacote em emulador Android 15. Os testes em `tests/` usam um segundo aplicativo de laboratório com uma VPN de destino reservado, sem leitura nem envio de pacotes. Esse auxiliar não faz parte do APK distribuído. Os testes de troca verificam a permissão ausente, a autorização pelo ADB, o modo estrito e o nome salvo depois de duas seleções, a permanência do segundo túnel, a restauração e a revogação. O teste de bateria abre o pedido e volta sem exigir a autorização. O teste de início automático reinicia o emulador. Use o roteiro apenas em uma máquina de testes descartável.

A validação em emulador não cobre as restrições de fabricantes, o comportamento de uma versão específica da X-VPN, o consumo de bateria em aparelho físico nem a ausência de vazamentos.

## Referências

- [Ferramentas de plataforma para ADB](https://developer.android.com/tools/releases/platform-tools?hl=pt-br)
- [Autorização de desenvolvimento WRITE_SECURE_SETTINGS](https://developer.android.com/reference/android/Manifest.permission#WRITE_SECURE_SETTINGS)

- [VPN no Android](https://developer.android.com/develop/connectivity/vpn)
- [DNS privado do Android](https://support.google.com/android/answer/9654714?hl=pt-BR)
- [Informações da rede ativa](https://developer.android.com/reference/android/net/LinkProperties)
- [Economia de bateria e exceções](https://developer.android.com/training/monitoring-device-state/doze-standby)

## Se a rede bloquear a porta 853

No modo local, se a conexão por TLS não responder, o Brisa pode tentar DNS sobre HTTPS na porta 443 do mesmo provedor. Essa opção vale para os perfis públicos predefinidos e o ID simples do NextDNS. Nomes personalizados e perfis com identificação de dispositivo permanecem em TLS. O aplicativo não redireciona consultas a outro provedor quando a rede falha, nem aceita certificados inválidos. O botão **Testar porta 853** verifica apenas o acesso direto por TLS.
