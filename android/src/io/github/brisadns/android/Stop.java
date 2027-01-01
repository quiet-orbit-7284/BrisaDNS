package io.github.brisadns.android;

import android.content.*;

public final class Stop extends BroadcastReceiver {
    public void onReceive(Context c,Intent i) { State.stop(c); }
}
