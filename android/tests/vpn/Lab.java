package io.github.brisadns.lab;
import android.app.Activity;
import android.content.Intent;
import android.net.VpnService;
import android.os.Bundle;
public class Lab extends Activity {
    public void onCreate(Bundle bundle) {
        super.onCreate(bundle);
        Intent i=VpnService.prepare(this);
        if(i==null) start();else startActivityForResult(i,1);
    }
    public void onActivityResult(int req,int result,Intent data) {
        super.onActivityResult(req,result,data);
        if(result==RESULT_OK) start(); else finish();
    }
    void start() {
        startForegroundService(new Intent(this,TestTunnel.class));
        finish();
    }
}
