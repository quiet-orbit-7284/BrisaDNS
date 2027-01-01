package io.github.brisadns.lab;
import android.app.*;
import android.content.Intent;
import android.net.VpnService;
import android.os.ParcelFileDescriptor;
import android.system.OsConstants;

/** Somente no emulador. Sem encaminhamento ou leitura de pacotes. */
public final class TestTunnel extends VpnService {
    private ParcelFileDescriptor tun;
    public int onStartCommand(Intent intent,int flags,int id) {
        getSystemService(NotificationManager.class).createNotificationChannel(
            new NotificationChannel("lab","Teste",NotificationManager.IMPORTANCE_LOW));
        startForeground(77,new Notification.Builder(this,"lab").setContentTitle("VPN de teste")
            .setSmallIcon(android.R.drawable.ic_dialog_info).build());
        tun=new Builder().setSession("Laboratório").addAddress("198.51.100.1",32)
            .addRoute("198.51.100.254",32).allowFamily(OsConstants.AF_INET6).establish();
        return START_NOT_STICKY;
    }
    public void onDestroy(){
        try{if(tun!=null)tun.close();}catch(Exception ignored){}
        super.onDestroy();
    }
}
