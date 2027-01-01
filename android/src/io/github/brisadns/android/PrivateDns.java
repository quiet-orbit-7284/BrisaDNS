package io.github.brisadns.android;

import android.content.*;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.UserManager;
import android.provider.Settings;

/** Só é chamado da interface, durante uma ação do usuário. Não regrava ao iniciar. */
final class PrivateDns implements DnsChange.Store {
    static final String PERMISSION = "android.permission.WRITE_SECURE_SETTINGS";
    static final String ENABLED = "dns_switch_enabled";
    private static final String MODE = "private_dns_mode";
    private static final String HOST = "private_dns_specifier";
    private static final String SAVED = "hasOriginal";
    private final Context context;
    private final SharedPreferences history;

    PrivateDns(Context context) {
        this.context = context;
        history = context.getSharedPreferences("previous_dns", Context.MODE_PRIVATE);
    }
    boolean granted() {
        return context.checkSelfPermission(PERMISSION) == PackageManager.PERMISSION_GRANTED;
    }
    boolean managed() {
        UserManager users = context.getSystemService(UserManager.class);
        return users == null || (Build.VERSION.SDK_INT >= 30 ? users.isManagedProfile() : !users.isSystemUser()) ||
            (Build.VERSION.SDK_INT >= 29 && users.hasUserRestriction(UserManager.DISALLOW_CONFIG_PRIVATE_DNS));
    }
    boolean enabled() {
        return State.prefs(context).getBoolean(ENABLED, false) && granted() && !managed();
    }
    boolean ready() {
        return enabled() && !State.local(context) && !LocalDns.alive;
    }
    boolean saved() { return history.getBoolean(SAVED, false); }

    public DnsChange read() {
        ContentResolver resolver = context.getContentResolver();
        return new DnsChange(Settings.Global.getString(resolver, MODE), Settings.Global.getString(resolver, HOST));
    }
    // Os nomes das duas chaves são fixos. Nenhum intent externo escolhe o valor.
    public void mode(String value) {
        checkAccess();
        if (!Settings.Global.putString(context.getContentResolver(), MODE, value)) throw new SecurityException();
    }
    public void host(String value) {
        checkAccess();
        if (!Settings.Global.putString(context.getContentResolver(), HOST, value)) throw new SecurityException();
    }
    private void checkAccess() {
        if (!granted() || managed() || State.local(context) || LocalDns.alive) throw new SecurityException();
    }
    boolean configured(String host) {
        try {return !host.isEmpty() && ready() && new DnsChange(DnsChange.STRICT, host).same(read());}
        catch (RuntimeException denied) {return false;}
    }

    private DnsChange original() {
        return new DnsChange(history.getString("mode", null), history.getString("host", null));
    }
    private boolean owned(DnsChange now) {
        if (!saved()) return false;
        String last = history.getString("last", null);
        String pending = history.getString("pending", null);
        if (last != null && new DnsChange(DnsChange.STRICT, last).same(now)) return true;
        if (pending == null) return false;
        DnsChange candidate = new DnsChange(DnsChange.STRICT, pending);
        return candidate.same(now) || original().firstStep(candidate).same(now);
    }

    DnsChange.Result select(DnsChange before, String host) {
        if (!ready() || host.isEmpty() || !host.equals(Dns.host(host, false)))
            return DnsChange.Result.UNCHANGED;
        DnsChange next = new DnsChange(DnsChange.STRICT, host);
        if (!before.same(read())) return DnsChange.Result.CONFLICT;
        if (before.same(next)) return DnsChange.Result.OK;
        if (!before.supported()) return DnsChange.Result.UNCHANGED;
        boolean continuing = owned(before);
        SharedPreferences.Editor edit = history.edit();
        if (!continuing) edit.clear().putBoolean(SAVED,true)
            .putString("mode",before.mode).putString("host",before.host);
        // A cópia anterior precisa estar em disco antes da primeira escrita global.
        if (!edit.putString("pending",host).commit()) return DnsChange.Result.UNCHANGED;
        DnsChange.Result result = before.apply(this,next);
        if (result == DnsChange.Result.OK) {
            history.edit().remove("pending").putString("last",host).apply();
        } else if (result != DnsChange.Result.PARTIAL) {
            if (continuing) history.edit().remove("pending").apply();
            else history.edit().clear().apply();
        }
        return result;
    }
    DnsChange.Result restore() {
        checkAccess();
        DnsChange before = read();
        if (!owned(before)) return DnsChange.Result.CONFLICT;
        DnsChange.Result result = before.apply(this, original());
        if (result == DnsChange.Result.OK) history.edit().clear().apply();
        return result;
    }
}
