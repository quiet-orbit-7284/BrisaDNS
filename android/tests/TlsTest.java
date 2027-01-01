package io.github.brisadns.android;
import java.io.*;
import java.net.*;
import java.util.concurrent.*;
import javax.net.ssl.*;

/** Certificado exclusivo do teste e servidor limitado ao loopback do executor. */
public final class TlsTest {
    public static void main(String[] args) throws Exception {
        InetAddress loop=InetAddress.getByName("127.0.0.1");
        try(SSLServerSocket srv=(SSLServerSocket) SSLServerSocketFactory.getDefault().createServerSocket(0,5,loop)){
            srv.setSoTimeout(10000);
            ExecutorService service=Executors.newSingleThreadExecutor();
            Future<?> result=service.submit(()->{
                try(SSLSocket ssl=(SSLSocket)srv.accept()){
                    ssl.setSoTimeout(4500);
                    DataInputStream input=new DataInputStream(ssl.getInputStream());
                    DataOutputStream output=new DataOutputStream(ssl.getOutputStream());
                    for(int k=0;k<3;k++){
                        byte[] query=new byte[input.readUnsignedShort()];input.readFully(query);
                        byte[] answer=Dns.error(query,false);
                        if(k==2) answer[1]^=1;
                        output.writeShort(answer.length);output.write(answer);output.flush();
                    }
                }
                try(SSLSocket ssl=(SSLSocket)srv.accept()){
                    ssl.setSoTimeout(4500);
                    try { ssl.startHandshake(); if(ssl.getInputStream().read()!=-1) throw new AssertionError(); }
                    catch (IOException expected) {}
                }
                return null;
            });
            service.shutdown();
            Dns.Dial dial=n->new Socket(loop,srv.getLocalPort());
            try(Dns.Channel channel=new Dns.Channel("dns.example",dial)){
                byte[] q=Dns.probe();
                for(int k=0;k<2;k++){
                    q[0]++;
                    if(!Dns.matches(q,channel.query(q))) throw new AssertionError();
                }
                try { channel.query(q);throw new AssertionError("ID inesperado aceito"); }
                catch (IOException expected) {}
            }
            try(Dns.Channel bad=new Dns.Channel("outra.example",dial)){
                try { bad.query(Dns.probe());throw new AssertionError("Hostname incorreto aceito"); }
                catch (SSLHandshakeException expected) {}
            }
            result.get(15,TimeUnit.SECONDS);
            System.out.println("TLS local aprovado com conexão reutilizada, rejeição de ID trocado e de nome inválido no certificado.");
        }
    }
}
