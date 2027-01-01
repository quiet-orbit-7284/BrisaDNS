package io.github.brisadns.android;

import rikka.shizuku.ShizukuProvider;

/** A integração opcional usa apenas o Shizuku iniciado por depuração. */
public final class WirelessProvider extends ShizukuProvider {
    @Override public boolean onCreate() {
        ShizukuProvider.disableAutomaticSuiInitialization();
        return super.onCreate();
    }
}
