package io.github.brisadns.android;

import android.content.Context;
import android.os.Binder;
import android.os.Process;
import java.io.IOException;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;

/**
 * Auxiliar de uso único do Shizuku. Sem serviço Android exportado.
 * Só aceita o UID desta instalação no perfil principal e exige o UID de depuração.
 */
public final class DnsPermissionService extends IDnsPermission.Stub {
    private static final String APP = "io.github.brisadns.android";
    private final AtomicBoolean used = new AtomicBoolean();
    private final int clientUid;

    public DnsPermissionService(Context app) {
        clientUid = app.getApplicationInfo().uid;
        if (!APP.equals(app.getPackageName()) || Process.myUid() != 2000 ||
                clientUid < 10000 || clientUid >= 100000) {
            throw new SecurityException("Contexto não permitido");
        }
    }
    @Override public int grantDnsSettings() { return change(true); }
    @Override public int revokeDnsSettings() { return change(false); }
    @Override public void destroy() { System.exit(0); }

    private int change(boolean grant) {
        if (Binder.getCallingUid() != clientUid || !used.compareAndSet(false,true))
            throw new SecurityException("Solicitação recusada");
        java.lang.Process task = null;
        try {
            // Chamada com argumentos fixos. Nunca abre um shell interativo.
            task = new ProcessBuilder("/system/bin/pm", grant ? "grant" : "revoke",
                "--user", "0", APP, "android.permission.WRITE_SECURE_SETTINGS")
                .redirectErrorStream(true).start();
            if (!task.waitFor(7,TimeUnit.SECONDS)) return -1;
            return task.exitValue();
        } catch (InterruptedException interrupted) {
            Thread.currentThread().interrupt();
            return -1;
        } catch (IOException | SecurityException failure) {
            return -1;
        } finally {
            if (task != null && task.isAlive()) task.destroyForcibly();
        }
    }
}
