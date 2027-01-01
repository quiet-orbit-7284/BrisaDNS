package io.github.brisadns.android;

import java.io.*;
import java.net.*;
import java.util.*;
import javax.net.ssl.*;

/** Protocolo independente do Android. Um canal TLS por trabalhador, sem fallback aberto. */
final class Dns {
    static final String[] NAMES = {"Cloudflare", "AdGuard DNS", "Quad9", "Google", "Control D", "NextDNS", "Personalizado"};
    static final String[] HOSTS = {"one.one.one.one", "dns.adguard-dns.com", "dns.quad9.net", "dns.google",
            "p2.freedns.controld.com", "", ""};
    static final int NEXT = 5, CUSTOM = 6;
    static final String VIRTUAL = "192.0.2.53";

    static String host(String input, boolean next) {
        String s = input.trim().toLowerCase(Locale.ROOT);
        if (s.endsWith(".")) s = s.substring(0,s.length()-1);
        if (next && s.matches("[a-z0-9]{6}")) s += ".dns.nextdns.io";
        if (s.length()>253 || !s.contains(".") || s.matches("[0-9.]+")) return "";
        for (String part : s.split("\\.",-1)) {
            if (part.length()<1 || part.length()>63 || part.startsWith("-") || part.endsWith("-")
                    || !part.matches("[a-z0-9-]+")) return "";
        }
        if (next && (!s.endsWith(".dns.nextdns.io") || s.equals("dns.nextdns.io"))) return "";
        return s;
    }

    static int get(byte[] b,int i) { return (b[i]&255)*256+(b[i+1]&255); }
    static void put(byte[] b,int i,int v) { b[i]=(byte)(v>>>8); b[i+1]=(byte)v; }
    static int question(byte[] b) {
        if (b.length<17 || get(b,4)!=1 || (b[2]&0x78)!=0) return -1;
        int p=12;
        while (p<b.length && p<267) {
            int len=b[p++]&255;
            if (len==0) return p+4<=b.length ? p+4 : -1;
            if (len>63) return -1;
            p+=len;
        }
        return -1;
    }
    static boolean matches(byte[] q,byte[] a) {
        int end=question(q);
        if (end<0 || question(a)!=end || get(q,0)!=get(a,0) || (a[2]&128)==0) return false;
        for (int i=12;i<end;i++) if (q[i]!=a[i]) return false;
        return true;
    }
    static byte[] probe() {
        return new byte[]{0x51,0x23,1,0,0,1,0,0,0,0,0,0,7,'e','x','a','m','p','l','e',3,'c','o','m',0,0,1,0,1};
    }
    static byte[] error(byte[] q,boolean truncated) {
        byte[] r=Arrays.copyOf(q,question(q));
        r[2]=(byte)(128 | (q[2]&1) | (truncated?2:0));
        r[3]=(byte)(128 | (truncated?0:2));
        Arrays.fill(r,6,12,(byte)0);
        return r;
    }

    // Apenas datagramas IPv4 para o endereço sintético do túnel DNS.
    static byte[] extract(byte[] ip,int size) {
        if(size<45 || size>ip.length || (ip[0]&255)!=0x45 || ip[9]!=17 || (get(ip,6)&0x3fff)!=0
            || get(ip,2)!=size || get(ip,16)!=0xc000 || get(ip,18)!=0x0235
            || get(ip,22)!=53 || get(ip,24)!=size-20 || get(ip,20)==0) return null;
        byte[] q=Arrays.copyOfRange(ip,28,size);
        return question(q)>0 && (q[2]&128)==0 ? q : null;
    }
    static int checksum(byte[] b,int start,int end,int sum) {
        for (int i=start;i<end;i+=2) sum+=((b[i]&255)<<8) + (i+1<end ? b[i+1]&255 : 0);
        while((sum>>>16)!=0) sum=(sum&65535)+(sum>>>16);
        return (~sum)&65535;
    }
    static byte[] packet(byte[] ip,byte[] answer) {
        byte[] out=new byte[28+answer.length];
        out[0]=0x45; out[8]=64; out[9]=17;
        put(out,2,out.length); put(out,4,get(ip,4));
        System.arraycopy(ip,16,out,12,4);
        System.arraycopy(ip,12,out,16,4);
        put(out,10,checksum(out,0,20,0));
        put(out,20,53); put(out,22,get(ip,20)); put(out,24,out.length-20);
        System.arraycopy(answer,0,out,28,answer.length);
        int udp=checksum(out,12,out.length,17+out.length-20);
        put(out,26,udp==0?65535:udp);
        return out;
    }

    // Somente endpoints conhecidos, com o mesmo perfil do provedor selecionado.
    static String doh(String name) {
        if(name.equals(HOSTS[0]))return "https://cloudflare-dns.com/dns-query";
        if(name.equals(HOSTS[1]) || name.equals(HOSTS[2]) || name.equals(HOSTS[3]))
            return "https://"+name+"/dns-query";
        if(name.equals(HOSTS[4]))return "https://freedns.controld.com/p2";
        if(name.matches("[a-z0-9]{6}[.]dns[.]nextdns[.]io"))return "https://dns.nextdns.io/"+name.substring(0,6);
        return null;
    }
    static byte[] https(String endpoint,byte[] q) throws IOException {
        HttpsURLConnection con=(HttpsURLConnection)new URL(endpoint).openConnection();
        try {
            con.setConnectTimeout(3100);con.setReadTimeout(4100);
            con.setUseCaches(false);con.setInstanceFollowRedirects(false);
            con.setRequestMethod("POST");con.setDoOutput(true);
            con.setRequestProperty("Content-Type","application/dns-message");
            con.setRequestProperty("Accept","application/dns-message");
            con.setRequestProperty("Accept-Encoding","identity");
            con.setFixedLengthStreamingMode(q.length);
            byte[] message=q.clone();put(message,0,0);
            try(OutputStream out=con.getOutputStream()){out.write(message);}
            if(con.getResponseCode()!=200)throw new ProtocolException();
            String type=con.getContentType();
            if(type==null || !type.split(";",2)[0].trim().equalsIgnoreCase("application/dns-message")
                    || con.getContentLength()>65535)throw new ProtocolException();
            ByteArrayOutputStream bytes=new ByteArrayOutputStream(512);
            try(InputStream input=con.getInputStream()){
                byte[] part=new byte[2048];
                for(int n;(n=input.read(part))!=-1;){
                    if(bytes.size()+n>65535)throw new ProtocolException();
                    bytes.write(part,0,n);
                }
            }
            byte[] a=bytes.toByteArray();
            if(!matches(message,a)) throw new ProtocolException();
            put(a,0,get(q,0));
            return a;
        } finally { con.disconnect(); }
    }

    interface Dial { Socket open(String host) throws IOException; }
    static final class Channel implements Closeable {
        final String name;
        final Dial dial;
        volatile Socket active;
        volatile boolean closed;
        SSLSocket tls;
        Channel(String host, Dial connector) { name=host; dial=connector; }
        private void connect() throws IOException {
            if (closed) throw new IOException();
            Socket tcp=dial.open(name);
            active=tcp;
            if (closed) { tcp.close(); throw new IOException(); }
            tcp.setSoTimeout(4200);
            SSLSocketFactory factory=(SSLSocketFactory) SSLSocketFactory.getDefault();
            SSLSocket ssl=(SSLSocket)factory.createSocket(tcp,name,853,true);
            active=ssl;
            SSLParameters params=ssl.getSSLParameters();
            params.setEndpointIdentificationAlgorithm("HTTPS");
            params.setServerNames(Collections.singletonList(new SNIHostName(name)));
            ssl.setSSLParameters(params);
            ssl.setSoTimeout(4200);
            ssl.startHandshake();
            tls=ssl;
        }
        // Nunca compartilhar o canal entre dois trabalhadores.
        byte[] query(byte[] q) throws IOException {
            if (question(q)<0 || q.length>65535 || closed) throw new IOException();
            for (int tries=0;;tries++) {
                boolean cached=tls!=null;
                try {
                    if (!cached) connect();
                    DataOutputStream out=new DataOutputStream(tls.getOutputStream());
                    out.writeShort(q.length); out.write(q); out.flush();
                    DataInputStream in=new DataInputStream(tls.getInputStream());
                    int n=in.readUnsignedShort();
                    if(n<17) throw new ProtocolException();
                    byte[] answer=new byte[n];
                    in.readFully(answer);
                    if (!matches(q,answer)) throw new ProtocolException("Pergunta diferente");
                    return answer;
                } catch (IOException e) {
                    reset();
                    if (!cached || tries>0 || closed || e instanceof ProtocolException) throw e;
                }
            }
        }
        void reset() {
            Socket s=active;
            if(s!=null) try { s.close(); } catch(IOException ignored) {}
            active=null; tls=null;
        }
        public void close() {
            closed=true;
            Socket s=active;
            if(s!=null) try { s.close(); } catch(IOException ignored) {}
        }
    }
}
