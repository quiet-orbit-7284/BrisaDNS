package io.github.brisadns.android;

import android.content.*;
import android.content.pm.PackageManager;
import android.os.*;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import rikka.shizuku.Shizuku;

/** A permissão da API do Shizuku e WRITE_SECURE_SETTINGS são independentes. */
final class PhoneGrant implements AutoCloseable {
    static final String MANAGER = "moe.shizuku.privileged.api";
    private static final String CERT = "268b5590e868fb08bae7e0ac413564cd1ff88f5ccff74af9dbd0dc918e30db30";
    private static final int REQUEST = 301;
    enum Status { UNSUPPORTED, MISSING, UNTRUSTED, STOPPED, WRONG_MODE, READY }
    interface Screen {
        void refresh();
        void completed(String detail);
    }
    private final Context context;
    private final Screen screen;
    private final PrivateDns dns;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private boolean closed, foreground, waiting, requestedGrant, approved;
    private Operation operation;
    private final Shizuku.OnBinderReceivedListener connected = this::refresh;
    private final Shizuku.OnBinderDeadListener disconnected = this::refresh;
    private final Shizuku.OnRequestPermissionResultListener permission = this::answer;
    private final Runnable expire = () -> finish("Tempo esgotado. Confira a autorização no Shizuku e tente novamente.");

    PhoneGrant(Context context, PrivateDns dns, Screen screen) {
        this.context = context.getApplicationContext();
        this.dns = dns;
        this.screen = screen;
        Shizuku.addBinderReceivedListener(connected);
        Shizuku.addBinderDeadListener(disconnected);
        Shizuku.addRequestPermissionResultListener(permission);
    }
    private void refresh() {
        if (!closed && foreground) screen.refresh();
    }
    static boolean supported(Context c) {
        return Build.VERSION.SDK_INT >= 30 && c.getSystemService(UserManager.class).isSystemUser();
    }
    Status status() {
        if (!supported(context) || dns.managed()) return Status.UNSUPPORTED;
        PackageManager pm = context.getPackageManager();
        try {
            pm.getApplicationInfo(MANAGER,0);
            byte[] digest = new byte[32];
            for(int i=0;i<32;i++) digest[i]=(byte)Integer.parseInt(CERT.substring(i*2,i*2+2),16);
            if (!pm.hasSigningCertificate(MANAGER,digest,PackageManager.CERT_INPUT_SHA256))
                return Status.UNTRUSTED;
            if (!Shizuku.pingBinder()) return Status.STOPPED;
            if (Shizuku.getVersion()<13 || Shizuku.getUid()!=2000) return Status.WRONG_MODE;
            return Status.READY;
        } catch (PackageManager.NameNotFoundException missing) { return Status.MISSING; }
        catch (RuntimeException unavailable) { return Status.STOPPED; }
    }
    void resume() {
        foreground = true;
        if (waiting && approved) bind();
    }
    void pause() { foreground=false; }
    boolean busy() { return waiting || operation!=null; }
    void request(boolean grant) {
        if (busy() || closed || !foreground) return;
        if (status()!=Status.READY || dns.granted()==grant) { refresh(); return; }
        waiting=true;
        requestedGrant=grant;
        main.postDelayed(expire,60000);
        try {
            if (Shizuku.checkSelfPermission()==PackageManager.PERMISSION_GRANTED) {
                approved=true; bind();
            } else if (Shizuku.shouldShowRequestPermissionRationale()) {
                finish("O acesso foi negado. Se desejar, autorize o Brisa em Aplicativos autorizados no Shizuku.");
            } else {
                Shizuku.requestPermission(REQUEST);
            }
        } catch (RuntimeException e) { finish("Não foi possível pedir acesso ao Shizuku."); }
        refresh();
    }
    private void answer(int code,int result) {
        if (closed || !waiting || code!=REQUEST) return;
        if (result!=PackageManager.PERMISSION_GRANTED) {
            finish("Acesso ao Shizuku não autorizado. A configuração manual continua disponível.");
            return;
        }
        approved=true;
        if (foreground) bind();
    }
    private void bind() {
        if(!waiting || !approved || closed || !foreground) return;
        waiting=false;
        approved=false;
        main.removeCallbacks(expire);
        try {
            if(status()!=Status.READY || dns.granted()==requestedGrant ||
                Shizuku.checkSelfPermission()!=PackageManager.PERMISSION_GRANTED) {
                finish("A autorização mudou. Confira o estado exibido e tente novamente.");
                return;
            }
            operation=new Operation(requestedGrant);
            main.postDelayed(expire,16000);
            Shizuku.bindUserService(operation.args,operation);
        } catch (RuntimeException e) { finish("Não foi possível iniciar a autorização pelo celular."); }
    }

    private final class Operation implements ServiceConnection {
        final boolean grant;
        boolean sent;
        final Shizuku.UserServiceArgs args=new Shizuku.UserServiceArgs(
            new ComponentName(context,DnsPermissionService.class))
            .daemon(false).processNameSuffix("dns_permission").version(3).debuggable(false);
        Operation(boolean grant){this.grant=grant;}
        @Override public void onServiceConnected(ComponentName name, IBinder remote) {
            if (operation!=this || sent || closed) return;
            if(!foreground || status()!=Status.READY || !remote.pingBinder()){
                finish("Operação cancelada. Mantenha a tela do Brisa aberta.");
                return;
            }
            sent=true;
            worker.execute(()->{
                int code=-1;
                try {
                    IDnsPermission svc=IDnsPermission.Stub.asInterface(remote);
                    code=grant ? svc.grantDnsSettings() : svc.revokeDnsSettings();
                } catch (RemoteException | RuntimeException ignored) {}
                final int result=code;
                main.postDelayed(()->{
                    if (closed || operation!=this) return;
                    if (dns.granted()==grant) {
                        finish(grant ?
                            "Permissão concedida. Desligue a depuração sem fio e retire o acesso do Brisa em Aplicativos autorizados no Shizuku. Para trocar o DNS, ative Troca automática em Ajustes." :
                            "Permissão revogada. Desligue a depuração sem fio e retire o acesso do Brisa no Shizuku.");
                    } else {
                        finish(result==0 ? "O Android não confirmou a alteração. Confira as permissões." :
                            "O aparelho não permitiu a alteração. Confira o Shizuku ou continue no modo manual.");
                    }
                },350);
            });
        }
        @Override public void onServiceDisconnected(ComponentName name) {
            if (operation==this && !sent) finish("O Shizuku desconectou antes de concluir.");
        }
    }
    private void detach() {
        main.removeCallbacks(expire);
        waiting=false; approved=false;
        Operation op=operation;
        operation=null;
        if (op!=null) {
            try {Shizuku.unbindUserService(op.args,op,true);}catch(RuntimeException ignored){}
        }
    }
    private void finish(String detail) {
        detach();
        if(!closed && foreground) screen.completed(detail);
    }
    @Override public void close() {
        closed=true;
        detach();
        Shizuku.removeBinderReceivedListener(connected);
        Shizuku.removeBinderDeadListener(disconnected);
        Shizuku.removeRequestPermissionResultListener(permission);
        worker.shutdownNow();
        main.removeCallbacksAndMessages(null);
    }
}
