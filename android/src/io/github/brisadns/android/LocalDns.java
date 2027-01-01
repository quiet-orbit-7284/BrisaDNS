package io.github.brisadns.android;

import android.app.*;
import android.content.Intent;
import android.net.*;
import android.os.*;
import android.system.OsConstants;
import java.io.*;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;

/** O único destino adicionado é o DNS sintético. Nunca há rota padrão neste túnel. */
public final class LocalDns extends VpnService {
    // O sistema mantém um vínculo com o VpnService enquanto existir o TUN.
    // A atividade e o receptor de parada são executados na mesma thread principal.
    private static LocalDns running;
    static void stopActive() {
        LocalDns service=running;
        if(service!=null) {
            service.finish();
            service.stopSelf();
        }
    }
    static volatile boolean alive;
    static volatile boolean failed,https;
    static final AtomicLong answered=new AtomicLong();
    private final Handler ui=new Handler(Looper.getMainLooper());
    private volatile Session current;

    public int onStartCommand(Intent intent,int flags,int startId) {
        if(!State.local(this)||!State.requested(this)) {finish();stopSelf();return START_NOT_STICKY;}
        String host=State.selected(this);
        if(current!=null && current.name.equals(host)) return START_STICKY;
        try {
            startForeground(State.TUNNEL,State.notice(this,"Iniciando DNS local…",true));
            if(current==null) {
                String why=State.blocked(this);
                if(!why.isEmpty()) {abort(why);return START_NOT_STICKY;}
            }
            if(prepare(this)!=null) { abort("Autorize o DNS local no Brisa.");return START_NOT_STICKY; }
            Builder builder=new Builder().setSession("Brisa DNS").setMtu(4096).setBlocking(true)
                .addAddress("192.0.2.1",32).addDnsServer(Dns.VIRTUAL).addRoute(Dns.VIRTUAL,32)
                .allowFamily(OsConstants.AF_INET6).addDisallowedApplication(getPackageName())
                .setConfigureIntent(PendingIntent.getActivity(this,2,new Intent(this,MainActivity.class),PendingIntent.FLAG_IMMUTABLE));
            if(Build.VERSION.SDK_INT>=29) builder.setMetered(false);
            ParcelFileDescriptor tun=builder.establish();
            if(tun==null) throw new IOException();
            Session old=current;
            Session fresh=new Session(host,tun);
            current=fresh;
            if(old!=null) old.close();
            https=false;failed=false;running=this;alive=true;answered.set(0);
            fresh.start();
            show("DNS local ativo · aguardando consultas");
            return START_STICKY;
        } catch(Exception e) {
            abort("Não foi possível iniciar o DNS local. Confira a autorização de VPN.");
            return START_NOT_STICKY;
        }
    }
    private void show(String info) {
        getSystemService(NotificationManager.class).notify(State.TUNNEL,State.notice(this,info,true));
    }
    private void abort(String info) {
        State.fail(this,info);
        finish();
        stopSelf();
    }
    private void finish() {
        Session old=current; current=null; alive=false;
        if(running==this)running=null;
        if(old!=null) old.close();
        stopForeground(STOP_FOREGROUND_REMOVE);
    }
    public void onRevoke() {
        ui.post(()->{if(current!=null) abort("O Android encerrou o DNS local. Use Com VPN para acompanhar outra VPN.");});
    }
    public void onDestroy(){finish();super.onDestroy();}

    private final class Session {
        final String name;
        final ParcelFileDescriptor tun;
        final FileOutputStream out;
        final ThreadPoolExecutor pool=new ThreadPoolExecutor(4,4,0,TimeUnit.SECONDS,
            new ArrayBlockingQueue<>(48),new ThreadPoolExecutor.AbortPolicy());
        final Set<Dns.Channel> channels=Collections.newSetFromMap(new ConcurrentHashMap<>());
        final ThreadLocal<Dns.Channel> worker=new ThreadLocal<>();
        volatile long useHttpsUntil;
        final AtomicLong lastNotice=new AtomicLong(-6000);
        volatile boolean closed;
        Session(String host,ParcelFileDescriptor fd) {
            name=host; tun=fd;
            out=new FileOutputStream(tun.getFileDescriptor());
        }
        void start(){new Thread(this::listen,"Brisa-TUN").start();}
        void listen() {
            FileInputStream in=new FileInputStream(tun.getFileDescriptor());
            byte[] buffer=new byte[65535];
            try {
                while(!closed) {
                    int n=in.read(buffer);
                    if(n<0) break;
                    byte[] q=Dns.extract(buffer,n);
                    if(q==null) continue;
                    byte[] header=Arrays.copyOf(buffer,28);
                    try {pool.execute(()->resolve(header,q));}
                    catch(RejectedExecutionException busy) {send(header,Dns.error(q,false));}
                }
            } catch(IOException ignored){}
            ui.post(()->{if(current==this) abort("O túnel DNS local foi encerrado pelo Android.");});
        }
        void send(byte[] ip,byte[] answer) {
            if(closed) return;
            try {synchronized(out){if(!closed) out.write(Dns.packet(ip,answer));}}
            catch(IOException ignored) {}
        }
        void resolve(byte[] ip,byte[] q) {
            if(closed) return;
            Dns.Channel c=worker.get();
            if(c==null) {
                // O UID do Brisa já está fora deste túnel por addDisallowedApplication.
                // O socket segue a rede do sistema, sem depender de um descritor ainda não aberto.
                c=new Dns.Channel(name,host->State.connect(null,host));
                worker.set(c);channels.add(c);
            }
            if(closed) {c.close();return;}
            try {
                String endpoint=Dns.doh(name);
                byte[] response=null;
                if(endpoint==null || SystemClock.elapsedRealtime()>=useHttpsUntil) {
                    try { response=c.query(q); }
                    catch(javax.net.ssl.SSLException | java.net.ProtocolException bad) {throw bad;}
                    catch(IOException unavailable) {
                        if(endpoint==null || closed)throw unavailable;
                        useHttpsUntil=SystemClock.elapsedRealtime()+120000;
                    }
                }
                boolean byHttps=response==null;
                if(byHttps) {
                    if(closed) return;
                    response=Dns.https(endpoint,q);
                }
                if(closed) return;
                send(ip,response.length<=4068 ? response : Dns.error(q,true));
                long count=answered.incrementAndGet();
                boolean changed=https!=byHttps;
                https=byHttps;
                if(count==1 || failed || changed) status(false);
            } catch(IOException|RuntimeException e) {
                if(closed) return;
                if(!failed) android.util.Log.w("BrisaDNS","Falha no transporte: "+e.getClass().getSimpleName());
                c.reset(); send(ip,Dns.error(q,false));
                if(!failed) status(true);
            }
        }
        void status(boolean bad) {
            long now=SystemClock.elapsedRealtime();
            long last=lastNotice.get();
            if(!lastNotice.compareAndSet(last,now)) return;
            ui.post(()->{
                if(current!=this) return;
                failed=bad;
                ui.removeCallbacks(report);
                ui.postDelayed(report,Math.max(0,Math.min(2500,2500-(now-last))));
            });
        }
        final Runnable report=()->{
            if(current==this) show(failed ? "Falha na consulta DNS · confira o provedor" : (https ? "DNS local · respondendo por HTTPS" : "DNS local · respondendo por TLS"));
        };
        void close() {
            closed=true;
            ui.removeCallbacks(report);
            try {tun.close();} catch(IOException ignored) {}
            pool.shutdownNow();
            // A finalização de um socket TLS pode bloquear e deve ocorrer fora da UI.
            new Thread(()->{for(Dns.Channel channel:channels) channel.close();},"Brisa-Encerrar").start();
        }
    }
}
