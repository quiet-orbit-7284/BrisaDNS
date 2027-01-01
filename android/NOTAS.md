# Brisa DNS para Android 0.1.0 beta

Primeira versão para celulares e tablets com Android 9 ou superior. O APK é universal e a interface está em português do Brasil.

## Novidades

- **Com VPN** mantém o túnel da VPN em uso. O Brisa ajuda a configurar o DNS privado do sistema e indica se o Android informa o servidor escolhido na rede ativa.
- **DNS local** cria uma VPN local exclusiva para consultas DNS do sistema e usa DNS sobre TLS na porta 853. Esse modo é destinado a quem está sem outra VPN.
- Seleção de Cloudflare, AdGuard DNS, Quad9, Google, Control D, NextDNS por ID ou nome completo e servidores TLS personalizados.
- Teste de acesso ao provedor, temas claro e escuro conforme o sistema e notificação com ação para parar o serviço.
- Opções para solicitar uso irrestrito de bateria e retomar o último serviço ativo depois de reiniciar e desbloquear o aparelho.

## Como usar com a X-VPN

1. Em **Servidores**, selecione o provedor e toque em **Copiar e abrir**.
2. Nas configurações do Android, procure **DNS privado**, escolha **Nome do host do provedor**, cole e salve.
3. Volte ao Brisa, mantenha **Com VPN** e ligue o monitor. Em **Ajustes**, ative **Início automático** se desejar.
4. Confira o indicador após conectar a VPN. Se o provedor ficar sem confirmação, verifique o DNS nas opções da própria VPN.

O Android permite uma VPN ativa por perfil. Cada VPN pode impor seu resolvedor ou bloquear a porta 853. O monitor não força o DNS de aplicativos com resolvedor próprio e não certifica ausência de vazamentos. Parar o monitor não desfaz a escolha de DNS privado do sistema. Para reverter, selecione **Automático** no Android.

## Instalação e limites da beta

Baixe o APK e confira o arquivo SHA256.txt. Se necessário, autorize a instalação somente para o aplicativo que abriu o arquivo e remova essa permissão ao concluir. A assinatura é específica desta beta. Uma versão assinada com outra chave exigirá desinstalar esta versão e configurar o app novamente.

O modo local atende DNS padrão por UDP sobre IPv4 no endereço interno do Android, inclusive perguntas AAAA. Ele não transporta o tráfego dos demais aplicativos e não oculta o IP público. Há limitações em respostas grandes que exigem TCP local. O teste de acesso envia uma consulta para example.com ao provedor. O Brisa não armazena um histórico de consultas.

## Se a rede bloquear a porta 853

No modo local, se a conexão por TLS não responder, o Brisa pode tentar DNS sobre HTTPS na porta 443 do mesmo provedor. Essa opção vale para os perfis públicos predefinidos e o ID simples do NextDNS. Nomes personalizados e perfis com identificação de dispositivo permanecem em TLS. O aplicativo não redireciona consultas a outro provedor quando a rede falha, nem aceita certificados inválidos. O botão **Testar porta 853** verifica apenas o acesso direto por TLS.
