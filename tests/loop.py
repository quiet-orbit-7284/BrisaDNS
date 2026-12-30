"""Integration tests. All connections stay on loopback, including HTTPS and DoT."""
import os, socket, ssl, struct, subprocess, tempfile, threading
from pathlib import Path
BINARY=Path(__file__).resolve().parents[1]/'build'/os.getenv('PROBE_BINARY','probe')
def dns(name='example.org',typ=1,tx=0x4321):
    return struct.pack('!6H',tx,256,1,0,0,0)+b''.join(bytes([len(s)])+s.encode() for s in name.split('.'))+b'\0'+struct.pack('!HH',typ,1)
def response(q,flags=0x8180,wrong=False,large=False):
    typ,=struct.unpack('!H',q[-4:-2])
    ip=socket.inet_pton(2,'192.0.2.17') if typ==1 else socket.inet_pton(socket.AF_INET6,'2001:db8::5')
    rr=struct.pack('!HHHIH',0xc00c,typ,1,60,len(ip))+ip
    cnt=0 if flags&512 else 34 if large else 1
    return (b'\0\1' if wrong else q[:2])+struct.pack('!5H',flags,1,cnt,0,0)+q[12:]+rr*cnt
providers={'cdnull':'dns.controld.com','cdnx':'dns.controld.com','cdrefused':'freedns.controld.com',
           'ndpage':'dns.nextdns.io','ndnull':'dns.nextdns.io','ndnx':'dns.nextdns.io','adnull':'dns.adguard-dns.com'}
def fixture(proto,q):
    if proto in ('cdnull','adnull','ndnull'):return fixture('null4' if q[-3]==1 else 'null6',q)
    if proto in ('cdnx','ndnx','cdrefused'):return fixture('refused' if proto=='cdrefused' else 'nxdomain',q)
    if proto=='ndpage':
        cname=dns('blockpage.nextdns.io')[12:-4]
        return (q[:2]+struct.pack('!5H',0x8180,1,2,0,0)+q[12:]+struct.pack('!HHHIH',0xc00c,5,1,300,len(cname))+cname
                +struct.pack('!HHHIH',0xc000+len(q)+12,1,1,300,4)+socket.inet_aton('192.0.2.94'))
    if proto in ('null4','null6'):
        size=4 if proto=='null4' else 16
        return response(q)[:-size]+bytes(size)
    if proto in ('nxdomain','ede','refused'):
        flags=0x8185 if proto=='refused' else 0x8183
        opt=struct.pack('!BHHIHHHH',0,41,1232,0,6,15,2,15) if proto=='ede' else b''
        return q[:2]+struct.pack('!5H',flags,1,0,0,int(bool(opt)))+q[12:]+opt
    return response(q,0x8380 if proto=='retry' else 0x8180,proto=='wrong',proto=='large')
def read(s,n):
    out=b''
    while len(out)<n:
        part=s.recv(n-len(out))
        assert part
        out+=part
    return out
def readpkt(s):return read(s,int.from_bytes(read(s,2),'big'))
def pkt(q):return len(q).to_bytes(2,'big')+q
def server(proto,ssock,ctx):
    with ssock:
        if proto in ('plain','retry','deny','wrong','large','backup','null4','null6','ede','nxdomain','refused'):
            if proto=='deny':return
            q,addr=ssock.recvfrom(4096)
            ssock.sendto(fixture(proto,q),addr)
            if proto!='retry':return
            ssock=tcp_extra
        with ssock.accept()[0] as stream:
            if proto=='retry':
                stream.sendall(pkt(response(readpkt(stream))))
                return
            try:
                with ctx.wrap_socket(stream,server_side=True) as tls:
                    if proto=='tls':
                        r=pkt(response(readpkt(tls)))
                    else:
                        head=b''
                        while not head.endswith(b'\r\n\r\n'):head+=read(tls,1)
                        if proto in providers:
                            assert head.startswith(('POST /dns-query HTTP/1.1\r\nHost: '+providers[proto]+':').encode())
                        elif proto=='device':
                            assert head.startswith(b'POST /demo32/M%C3%A1quina%20de%20Jo%C3%A3o%20%2B%201 HTTP/1.1\r\nHost: local.test:')
                            assert b'X-Device-' not in head
                        elif proto=='profile':
                            assert head.startswith(b'POST /c2ke6y/PC%20Casa HTTP/1.1\r\nHost: local.test:')
                        else:assert head.startswith(b'POST /dns-query HTTP/1.1\r\nHost: local.test:')
                        q=read(tls,int(head.split(b'Content-Length: ')[1].split(b'\r')[0]))
                        assert q[:2]==b'\0\0'
                        b=fixture(proto,q)
                        h=b'HTTP/1.1 200 OK\r\nContent-Type: application/dns-message\r\n'
                        if proto=='warm':h+=b'Age: 10\r\nCache-Control: max-age=42\r\n'
                        if proto=='nostore':h+=b'Cache-Control: no-store\r\n'
                        if proto=='chunked':
                            r=h+b'Transfer-Encoding: chunked\r\n\r\n'+b'%x\r\n'%len(b)+b+b'\r\n0\r\n\r\n'
                        elif proto=='badmime':r=h.replace(b'application/dns-message',b'text/html')+b'Content-Length: %d\r\n\r\n'%len(b)+b
                        else:r=h+b'Content-Length: %d\r\n\r\n'%len(b)+b
                    tls.sendall(r[:5]);tls.sendall(r[5:])
            except ssl.SSLError:
                if proto!='badcert':raise
def sock(tcp,port=0):
    s=socket.socket(2,1 if tcp else 2);s.settimeout(6);s.bind(('127.0.0.1',port))
    if tcp:s.listen(2)
    return s
def case(proto,tcp=False,v6=False,typ=1):
    global tcp_extra
    udp=proto in ('plain','retry','deny','wrong','large','backup','null4','null6','ede','nxdomain','refused')
    ssock=sock(not udp)
    port=ssock.getsockname()[1]
    if proto=='retry':tcp_extra=sock(True,port)
    with sock(tcp) as temp: local=temp.getsockname()[1]
    host='wrong.test' if proto=='badcert' else providers.get(proto,'local.test')
    url=f'udp://127.0.0.1:{port}' if udp else f'tls://local.test:{port}' if proto=='tls' else f'https://{host}:{port}/dns-query'
    if proto=='device':url=f'https://{host}:{port}/demo32/M%C3%A1quina%20de%20Jo%C3%A3o%20%2B%201'
    if proto=='profile':url=f'https://{host}:{port}/c2ke6y/PC%20Casa'
    ips='' if udp else '127.0.0.1'
    if proto=='fallback':ips='127.0.0.2 127.0.0.1'
    proc=subprocess.Popen([BINARY,url,ips,str(local),str(int(tcp)),str(int(v6))],stdout=subprocess.PIPE,text=True)
    assert proc.stdout.readline().strip()=='ready'
    errors=[]
    def run():
        try:server(proto,ssock,context)
        except Exception as e:errors.append(e)
    thread=threading.Thread(target=run,daemon=True);thread.start()
    q=dns('denied.example' if proto=='deny' else 'example.org',typ)
    with socket.socket(socket.AF_INET6 if v6 else 2,1 if tcp else 2) as s:
        s.settimeout(9);s.connect(('::1' if v6 else '127.0.0.1',local))
        if tcp:s.sendall(pkt(q));a=readpkt(s)
        else:s.send(q);a=s.recv(9999)
    thread.join(7);assert not thread.is_alive() and not errors,errors
    if proto=='retry':tcp_extra.close()
    log=proc.communicate(timeout=4)[0].strip()
    assert proc.returncode==0
    if proto in ('deny','wrong','badcert','badmime'):assert a[:2]==q[:2] and a[3]&15==(3 if proto=='deny' else 2), a
    elif proto in providers:
        assert a==fixture(proto,q) and log.endswith('block='+str({'ndpage':2,'ndnx':0}.get(proto,3))), (a,log)
    elif proto in ('null4','null6','ede','nxdomain','refused'):
        assert a==fixture(proto,q)
        assert log.endswith('block='+str({'ede':2,'null4':3,'null6':3}.get(proto,0))),log
    elif proto=='large' and not tcp:assert len(a)<=512 and a[2]&2
    else:assert a==response(q,large=proto=='large'), (proto,a,log)
    if proto=='deny':assert log.endswith('block=1')
    if proto=='fallback':assert ' 0 1 1 ' in log
    print('OK',proto,'TCP' if tcp else 'UDP','IPv6' if v6 else 'IPv4',log)
def cache_run(kind,count,expected):
    listener=sock(True)
    addr=listener.getsockname()
    proc=subprocess.Popen([BINARY,'https://local.test:%d/dns-query'%addr[1],str(count),'32' if kind=='warm' else '0'],stdout=subprocess.PIPE,text=True)
    with listener:
        for _ in range(expected):server(kind,listener.dup(),context)
        out=proc.communicate(timeout=8)[0].strip()
        assert proc.returncode==0 and f'hits={count-expected} ' in out,(out,proc.returncode)
        listener.settimeout(.05)
        try:
            extra=listener.accept()[0];extra.close();raise AssertionError("unexpected extra connection")
        except socket.timeout:pass
        print("OK DoH loopback",kind,out,f'upstream={expected}')
if __name__=='__main__':
    subprocess.run([BINARY],check=True)
    with tempfile.TemporaryDirectory() as td:
        cert=Path(td)/'cert.pem';key=Path(td)/'key.pem'
        subprocess.run(['openssl','req','-new','-x509','-newkey','rsa:2048','-nodes','-days','1','-subj','/CN=local.test','-addext','subjectAltName=DNS:local.test'+''.join(',DNS:'+h for h in sorted(set(providers.values()))),'-keyout',key,'-out',cert],check=True,stderr=subprocess.DEVNULL)
        context=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER);context.load_cert_chain(cert,key)
        os.environ['SSL_CERT_FILE']=str(cert)
        for p in ['plain','retry','deny','wrong','tls','https','chunked','badcert','badmime','fallback','large']:case(p)
        case('profile');case('device');case('null4');case('null6',True,True,28);case('ede');case('nxdomain');case('refused')
        for p in providers:case(p,p=='ndpage',p=='ndnull',28 if p=='ndnull' else 1)
        case('https',True,True,28);case('tls',False,True,28);case('large',True)
        cache_run('warm',100,1);cache_run('nostore',3,3)
