# Brisa DNS para Android 0.2.0 beta

## Troca automática com VPN

No modo **Com VPN**, agora é possível mudar o DNS privado pelo Brisa sem abrir as configurações do Android a cada escolha. A opção é desligada por padrão. Requer uma autorização pelo computador em aparelhos compatíveis. Quem preferir pode continuar usando **Copiar e abrir**.

- Toque em um servidor ou perfil salvo para testar a conexão por TLS na rede atual. Se o teste e a gravação forem bem-sucedidos, o Brisa salva a seleção. O modo Com VPN não cria nem substitui o túnel.
- Os perfis NextDNS e Personalizado salvos podem ser escolhidos diretamente. Use **Editar perfil** para mudar o endereço.
- **Restaurar DNS anterior** recupera a configuração que o Android usava antes da primeira troca. O Brisa interrompe a restauração se detectar outra alteração.
- O indicador distingue o servidor salvo no Android do servidor informado pela rede. Não há alteração automática por inicialização, troca de rede ou reconexão da VPN.

## Antes de instalar

O APK desta beta tem uma assinatura diferente da versão 0.1. Anote seus perfis, pare o serviço anterior e desinstale a versão 0.1 antes de instalar a 0.2. Os dados locais do aplicativo serão apagados. A configuração de DNS privado pertence ao sistema e pode permanecer após a desinstalação.

## Ativação opcional

A permissão **WRITE_SECURE_SETTINGS** é ampla e permite alterar configurações sensíveis do aparelho. O Brisa usa a permissão para escrever apenas o modo e o host do DNS privado. Confira o SHA-256 do APK antes de autorizar. Não conceda a permissão se não confiar no arquivo.

1. Instale o APK e abra o Brisa. Em um computador de confiança, use as [Platform-Tools oficiais do Android](https://developer.android.com/tools/releases/platform-tools?hl=pt-br).
2. Ative temporariamente a depuração USB no aparelho, conecte-o e autorize esse computador. Execute o comando abaixo na pasta das ferramentas.

```powershell
.\adb.exe shell pm grant io.github.brisadns.android android.permission.WRITE_SECURE_SETTINGS
```

3. Desative a depuração USB. No Brisa, abra **Ajustes → Troca automática**, confirme a opção, mantenha o modo **Com VPN** e escolha um provedor em **Servidores**. Não é preciso deixar o computador conectado.

Se o fabricante ou administrador impedir a autorização, use a troca manual. Em macOS e Linux, troque `.\adb.exe` por `./adb` na pasta das ferramentas.

## Como desfazer

Ainda no modo **Com VPN**, use **Ajustes → Restaurar DNS anterior** antes de remover o aplicativo ou revogar a autorização. Desligar a troca impede novas alterações e mantém a seleção do sistema. Para retirar a permissão, reconecte ao computador com a depuração USB e execute o comando abaixo. Desative a depuração ao terminar.

```powershell
.\adb.exe shell pm revoke io.github.brisadns.android android.permission.WRITE_SECURE_SETTINGS
```

Se necessário, use **DNS privado → Automático** no Android para recuperar a conexão ou restaure manualmente o nome usado antes.

## Compatibilidade

Os testes no Android 15 usam uma segunda VPN de laboratório. A X-VPN comercial não foi testada. Uma VPN pode impor o próprio DNS, restringir a porta 853 ou não informar o servidor ao Android. Salvar o DNS privado não comprova qual resolvedor atendeu todas as consultas. Se o teste TLS falhar, o Brisa preserva a configuração anterior.
