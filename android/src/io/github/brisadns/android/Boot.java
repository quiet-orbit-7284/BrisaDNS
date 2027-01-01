package io.github.brisadns.android;

import android.content.*;

public final class Boot extends BroadcastReceiver {
    public void onReceive(Context c,Intent i) {
        if(!Intent.ACTION_BOOT_COMPLETED.equals(i.getAction()) &&
            !Intent.ACTION_MY_PACKAGE_REPLACED.equals(i.getAction())) return;
        if(State.prefs(c).getBoolean(State.BOOT,false) && State.requested(c)) State.start(c);
    }
}
