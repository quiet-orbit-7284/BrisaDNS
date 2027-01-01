package io.github.brisadns.android;

import android.app.*;
import android.content.Intent;
import android.net.*;
import android.os.*;

public final class Monitor extends Service {
    static volatile boolean alive;
    private final Handler main=new Handler(Looper.getMainLooper());
    private final Runnable publish=()->{
        if(alive) getSystemService(NotificationManager.class).notify(State.NOTICE,notification());
    };
    private void schedule() { main.removeCallbacks(publish); main.postDelayed(publish,350); }
    private final ConnectivityManager.NetworkCallback callback=new ConnectivityManager.NetworkCallback(){
        public void onAvailable(Network n) {schedule();}
        public void onLost(Network n) {schedule();}
        public void onLinkPropertiesChanged(Network n,LinkProperties l) {schedule();}
        public void onCapabilitiesChanged(Network n,NetworkCapabilities c) {schedule();}
    };
    private Notification notification() {
        State.Snapshot s=new State.Snapshot(this);
        return State.notice(this,s.title()+(s.vpn && !s.verified ? " · DNS não confirmado":""),false);
    }
    public int onStartCommand(Intent intent,int flags,int id) {
        if(State.local(this)||!State.requested(this)) {stopSelf();return START_NOT_STICKY;}
        try {
            startForeground(State.NOTICE,notification());
            if(!alive) State.cm(this).registerDefaultNetworkCallback(callback,main);
            alive=true;
        } catch(RuntimeException e) {
            State.fail(this,"Não foi possível iniciar o monitor.");
            stopSelf();return START_NOT_STICKY;
        }
        return START_STICKY;
    }
    public void onDestroy() {
        alive=false;main.removeCallbacks(publish);
        try {State.cm(this).unregisterNetworkCallback(callback);}catch(RuntimeException ignored){}
        stopForeground(STOP_FOREGROUND_REMOVE);
        super.onDestroy();
    }
    public IBinder onBind(Intent intent){return null;}
}
