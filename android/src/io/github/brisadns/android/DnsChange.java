package io.github.brisadns.android;

import java.util.Objects;

/** Uma alteração explícita de DNS privado. Nenhum acesso à VPN ou a outras chaves. */
final class DnsChange {
    static final String STRICT = "hostname";
    final String mode, host;

    DnsChange(String mode, String host) {
        this.mode = mode;
        this.host = host;
    }
    boolean same(DnsChange other) {
        return other != null && Objects.equals(mode, other.mode) && Objects.equals(host, other.host);
    }
    boolean supported() {
        return mode == null || mode.isEmpty() || "off".equals(mode) || "opportunistic".equals(mode)
            || (STRICT.equals(mode) && host != null && !host.isEmpty());
    }
    interface Store {
        DnsChange read();
        void mode(String mode);
        void host(String host);
    }
    enum Result { OK, UNCHANGED, CONFLICT, PARTIAL }

    // Ao entrar no modo estrito, primeiro preparar o nome. Ao sair, restaurar
    // primeiro o modo. Trocar entre dois servidores não desliga o modo estrito.
    DnsChange firstStep(DnsChange to) {
        return STRICT.equals(to.mode) ? new DnsChange(mode, to.host) : new DnsChange(to.mode, host);
    }
    private void step(Store store, DnsChange to) {
        if (!same(store.read())) throw new IllegalStateException();
        if (!Objects.equals(mode, to.mode)) store.mode(to.mode);
        else if (!Objects.equals(host, to.host)) store.host(to.host);
        if (!to.same(store.read())) throw new IllegalStateException();
    }
    Result apply(Store store, DnsChange to) {
        DnsChange mid = firstStep(to);
        try {
            if (!same(store.read())) return Result.CONFLICT;
            if (!supported() || !to.supported()) return Result.UNCHANGED;
            step(store, mid);
            mid.step(store, to);
            return Result.OK;
        } catch (RuntimeException rejected) {
            try {
                DnsChange current = store.read();
                if (same(current)) return Result.UNCHANGED;
                if (to.same(current)) return Result.OK;
                if (!mid.same(current)) return Result.CONFLICT;
                mid.step(store, this);
                return Result.UNCHANGED;
            } catch (RuntimeException failed) {
                return Result.PARTIAL;
            }
        }
    }
}
