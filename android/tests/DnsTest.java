package io.github.brisadns.android;
import java.util.*;
import java.net.*;
import java.io.*;
public class DnsTest {
    static void check(boolean ok) { if(!ok) throw new AssertionError(); }
    public static void main(String[] args) throws Exception {
        for(String name:Dns.HOSTS) check(Dns.host(name,false).equals(name));
        for(String bad:new String[]{"-a.io","x-.com","abc..com","1.1.1.1","[::1]","x a.y","https://dns.google","tls://dns.google","a.b:53","example.com/path","."})
            check(Dns.host(bad,false).isEmpty());
        check(Dns.host("  A2b456 ",true).equals("a2b456.dns.nextdns.io"));
        check(Dns.host("dns.nextdns.io.bad",true).isEmpty());
        check(Dns.host("android-a2b456.dns.nextdns.io",true).equals("android-a2b456.dns.nextdns.io"));
        check(Dns.doh("dns.quad9.net").equals("https://dns.quad9.net/dns-query"));
        check(Dns.doh("dns.quad9.net.outro.test")==null);
        check(Dns.doh("a2b456.dns.nextdns.io").equals("https://dns.nextdns.io/a2b456"));
        check(Dns.doh("device-a2b456.dns.nextdns.io")==null);
        byte[] query=Dns.probe();
        byte[] err=Dns.error(query,false);
        check(Dns.matches(query,err) && (err[3]&15)==2);
        check(Dns.matches(query,Dns.error(query,true)));
        check(!Dns.matches(query,query));
        err[0]++;check(!Dns.matches(query,err));
        err[0]--;err[13]++;check(!Dns.matches(query,err));
        byte[] template=new byte[28];
        Dns.put(template,12,0xc000);Dns.put(template,14,0x0235);
        Dns.put(template,16,0xc000);Dns.put(template,18,0x0201);
        Dns.put(template,20,53);
        byte[] packet=Dns.packet(template,query);
        Dns.put(packet,20,53123);
        check(Arrays.equals(Dns.extract(packet,packet.length),query));
        for(int n=0;n<packet.length;n++) check(Dns.extract(packet,n)==null);
        byte[] answer=Dns.packet(packet,Dns.error(query,false));
        check(Dns.get(answer,22)==53123 && Dns.get(answer,20)==53);
        check(Dns.checksum(answer,0,20,0)==0);
        check(Dns.checksum(answer,12,answer.length,17+answer.length-20)==0);
        for(int i:new int[]{0,3,6,9,16,19,23,24,30}) {
            byte[] bad=packet.clone();bad[i]^=(byte)(i==30?128:1);
            check(Dns.extract(bad,bad.length)==null);
        }
        Random r=new Random(123);
        for(int i=0;i<20000;i++) {
            byte[] data=new byte[r.nextInt(1024)];r.nextBytes(data);
            Dns.extract(data,data.length); Dns.question(data); Dns.matches(query,data);
        }
        try (Dns.Channel c=new Dns.Channel("dns.google",name->{throw new IOException("teste");})) {
            try { c.query(query);throw new AssertionError(); } catch(IOException esperado) {}
        }
        System.out.println("Seleção, NextDNS, pacotes, checksums, 20 mil entradas aleatórias e falha do transporte aprovados.");
    }
}
