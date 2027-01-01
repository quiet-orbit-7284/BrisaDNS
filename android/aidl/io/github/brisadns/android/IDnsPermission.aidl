package io.github.brisadns.android;

// Não aceita argumentos, nomes de pacotes, permissões ou comandos externos.
interface IDnsPermission {
    void destroy() = 16777114;
    int grantDnsSettings() = 1;
    int revokeDnsSettings() = 2;
}
