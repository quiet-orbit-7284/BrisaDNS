package io.github.brisadns.android;

import android.app.*;
import android.content.*;
import android.net.*;
import android.os.*;
import android.provider.Settings;
import java.io.*;
import java.net.*;

/** A escolha do usuário e as observações do sistema são informações distintas. */
final class State {
    static final int NOTICE=45, TUNNEL=46;
    static final String CH="conexao";
    static final String INDEX="index", LOCAL="local", BOOT="boot", RUN="run", INFO="info";
    static SharedPreferences prefs(Context c) { return c.getSharedPreferences("brisa",Context.MODE_PRIVATE); }
    static int index(Context c) {
        int i=prefs(c).getInt(INDEX,0);
        return i>=0 && i<Dns.HOSTS.length ? i : 0;
    }
    static String host(Context c,int i) {
        return i<Dns.NEXT ? Dns.HOSTS[i] : Dns.host(prefs(c).getString("host"+i,""),i==Dns.NEXT);
    }
    static String selected(Context c) { return host(c,index(c)); }
    static boolean local(Context c) { return prefs(c).getBoolean(LOCAL,false); }
    static boolean requested(Context c) { return prefs(c).getBoolean(RUN,false); }
    static ConnectivityManager cm(Context c) {return c.getSystemService(ConnectivityManager.class);}
    static boolean vpn(NetworkCapabilities nc) {
        return nc!=null && nc.hasTransport(NetworkCapabilities.TRANSPORT_VPN);
    }
    static boolean otherVpn(Context c) {
        ConnectivityManager m=cm(c);
        for(Network n:m.getAllNetworks()) if(vpn(m.getNetworkCapabilities(n))) return true;
        return vpn(m.getNetworkCapabilities(m.getActiveNetwork()));
    }
    static final class Snapshot {
        final boolean connected,vpn,verified,strict,encrypted,valid;
        final Network net;
        Snapshot(Context c) {
            ConnectivityManager m=cm(c);
            net=m.getActiveNetwork();
            LinkProperties lp=net==null ? null : m.getLinkProperties(net);
            NetworkCapabilities nc=net==null ? null : m.getNetworkCapabilities(net);
            connected=lp!=null;
            valid=nc!=null && nc.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED);
            vpn=State.vpn(nc);
            String host=lp==null ? null : lp.getPrivateDnsServerName();
            strict=host!=null && !host.isEmpty();
            encrypted=lp!=null && lp.isPrivateDnsActive();
            verified=strict && encrypted && host.equalsIgnoreCase(selected(c));
        }
        String title() {
            if(!connected) return "Aguardando rede";
            if(verified) return valid ? "DNS confirmado" : "DNS configurado";
            if(vpn) return "VPN em uso";
            if(strict) return "Outro DNS privado";
            return "Configurar DNS";
        }
        String detail() {
            if(!connected) return "A conexão será verificada quando a rede voltar.";
            if(verified) return valid ? "O Android informa o provedor escolhido na rede ativa."
                : "O provedor confere. A internet ainda não foi validada pelo Android.";
            if(vpn) return "A VPN pode definir o próprio DNS. O Android não confirma o provedor escolhido nesta rede.";
            return encrypted ? "O DNS privado ativo não confirma este servidor." : "Falta confirmar o provedor no DNS privado do Android.";
        }
    }
    static String blocked(Context c) {
        if (otherVpn(c)) return "Há outra VPN ativa. Use Com VPN para preservar a conexão.";
        if (new Snapshot(c).strict) return "Já há um DNS privado definido. Use Com VPN ou altere o DNS privado para Automático antes do modo local.";
        if(selected(c).isEmpty()) return "Escolha um servidor primeiro.";
        return "";
    }
    static void stop(Context c) {
        prefs(c).edit().putBoolean(RUN,false).remove(INFO).apply();
        c.stopService(new Intent(c,Monitor.class));
        c.stopService(new Intent(c,LocalDns.class));
    }
    static void fail(Context c,String msg) {
        prefs(c).edit().putBoolean(RUN,false).putString(INFO,msg).apply();
    }
    static boolean start(Context c) {
        try {
            boolean local=local(c);
            if(local && !LocalDns.alive) {
                String why=blocked(c);
                if(!why.isEmpty()) {fail(c,why);return false;}
                if(VpnService.prepare(c)!=null){fail(c,"Abra o Brisa e autorize o modo local.");return false;}
            }
            prefs(c).edit().putBoolean(RUN,true).remove(INFO).apply();
            if (c.startForegroundService(new Intent(c,local ? LocalDns.class : Monitor.class))!=null) return true;
        } catch (RuntimeException ignored) {}
        fail(c,"O Android impediu o início. Confira as permissões e abra o Brisa novamente.");
        return false;
    }

    static Notification notice(Context c,String label,boolean local) {
        NotificationManager m=c.getSystemService(NotificationManager.class);
        NotificationChannel ch=new NotificationChannel(CH,"Conexão DNS",NotificationManager.IMPORTANCE_LOW);
        ch.setShowBadge(false);
        m.createNotificationChannel(ch);
        int flags=PendingIntent.FLAG_IMMUTABLE|PendingIntent.FLAG_UPDATE_CURRENT;
        PendingIntent show=PendingIntent.getActivity(c,0,new Intent(c,MainActivity.class)
            .addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP|Intent.FLAG_ACTIVITY_SINGLE_TOP),flags);
        PendingIntent stop=PendingIntent.getBroadcast(c,1,new Intent(c,Stop.class),flags);
        return new Notification.Builder(c,CH).setSmallIcon(R.drawable.vento)
            .setContentTitle("Brisa DNS · "+Dns.NAMES[index(c)]).setContentText(label)
            .setVisibility(Notification.VISIBILITY_PRIVATE).setContentIntent(show)
            .setOngoing(true).setOnlyAlertOnce(true).setShowWhen(false)
            .addAction(new Notification.Action.Builder((android.graphics.drawable.Icon)null,
                local ? "Desligar DNS local":"Parar monitor",stop).build()).build();
    }
    static Socket connect(Network network,String name,VpnService vpn) throws IOException {
        // A sondagem usa a mesma rede que o app, inclusive a VPN do usuário.
        InetAddress[] ips=network==null ? InetAddress.getAllByName(name) : network.getAllByName(name);
        int count=0;
        for(InetAddress ip:ips) {
            if(++count>4) break;
            Socket s=new Socket();
            try {
                if(network!=null) network.bindSocket(s);
                if(vpn!=null && !vpn.protect(s)) throw new IOException();
                s.connect(new InetSocketAddress(ip,853),2600);
                s.setTcpNoDelay(true);
                return s;
            } catch(IOException e) {s.close();}
        }
        throw new IOException("DNS indisponível");
    }
}
