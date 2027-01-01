"""Exercita controles somente no Android virtual e descartável do CI."""
import os
import re
import subprocess as sp
import time
import xml.etree.ElementTree as ET
from pathlib import Path

app = "io.github.brisadns.android"
def adb(*args, **kwargs):
    return sp.check_output(["adb", *map(str,args)], timeout=30, text=True, **kwargs).strip()
def shell(*args):
    return adb("shell",*args)
def launch():
    shell("am","start","-W","-n",app+"/.MainActivity")
    time.sleep(.8)
def ui():
    for _ in range(4):
        try:
            shell("uiautomator","dump","/sdcard/ui.xml")
            nodes=list(ET.fromstring(adb("exec-out","cat","/sdcard/ui.xml")).iter("node"))
            if any("Pixel Launcher isn't responding" in n.get("text","") for n in nodes):
                wait=next(n for n in nodes if n.get("resource-id")=="android:id/aerr_wait")
                l,t,r,b=map(int,re.findall(r"\d+",wait.get("bounds")))
                shell("input","tap",(l+r)//2,(t+b)//2)
                time.sleep(3)
                continue
            return nodes
        except (ET.ParseError, sp.CalledProcessError):
            time.sleep(.8)
    raise RuntimeError("Não foi possível abrir a árvore da interface")
def find(label,swipes=0):
    for attempt in range(swipes+2):
        nodes=ui()
        for n in nodes:
            if (" ".join(n.get("text","").split()).casefold()==" ".join(label.split()).casefold()
                    or n.get("resource-id")==label or
                    (label=="android:id/button1" and n.get("text","").lower() in ("ok","allow","accept"))):
                return n
        if attempt == 0:
            time.sleep(.7)
        elif attempt <= swipes:
            shell("input","swipe",520,1660,520,580,400)
            time.sleep(.35)
    raise AssertionError((label,[n.get("text") for n in nodes if n.get("text")]))
def tap(label,swipes=0):
    print("Acionando",label,flush=True)
    node=find(label,swipes)
    l,t,r,b=map(int,re.findall(r"\d+",node.get("bounds")))
    shell("input","tap",(l+r)//2,(t+b)//2)
    time.sleep(.5)
def active(component):
    return "isForeground=true" in shell("dumpsys","activity","services",app+"/."+component)
def frozen():
    for _ in range(10):
        if not active("LocalDns"):return
        time.sleep(.5)
    raise AssertionError("Serviço local ainda em primeiro plano")
def boot():
    adb("reboot")
    time.sleep(3)
    sp.run(["adb","wait-for-device"],check=True,timeout=90)
    for _ in range(80):
        if shell("getprop","sys.boot_completed")=="1":break
        time.sleep(2)
    shell("input","keyevent",82)
    shell("wm","dismiss-keyguard")
    for _ in range(30):
        if active("Monitor"): break
        time.sleep(1)
def run():
    assert shell("getprop","ro.kernel.qemu")=="1"
    launch()
    find("Configurar DNS privado")
    tap("Servidores")
    tap("Quad9")
    tap("Voltar")
    find("dns.quad9.net")
    tap("Configurar DNS privado")
    tap("Copiar e abrir")
    assert any("settings" in n.get("package","") for n in ui())
    shell("input","keyevent",4)
    launch()
    find("Quad9")
    print("Seleção, persistência e abertura das configurações aprovadas.",flush=True)
    tap("Monitorar em segundo plano",1)
    time.sleep(2)
    assert active("Monitor")
    frozen()
    tap("Ajustes")
    tap("Início automático")
    assert find("Início automático").get("checked")=="true"
    tap("Pedir uso irrestrito",1)
    time.sleep(1)
    assert any(n.get("package","") in ("com.android.settings","com.android.permissioncontroller","android","com.google.android.permissioncontroller") for n in ui())
    shell("input","keyevent",4)
    shell("input","keyevent",3)
    assert active("Monitor")
    print("Bateria e monitor em segundo plano aprovados.",flush=True)
    boot()
    assert active("Monitor")
    frozen()
    launch()
    find("Quad9")
    tap("Parar monitor",1)
    assert not active("Monitor")
    print("Reinício real do emulador com retomada do monitor aprovado.",flush=True)
def other_vpn():
    launch()
    if active("Monitor"):
        tap("Parar monitor",1)
    lab="io.github.brisadns.lab"
    shell("am","start","-W","-n",lab+"/.Lab")
    time.sleep(1)
    tap("android:id/button1")
    time.sleep(2)
    launch()
    find("VPN detectada   ·   Monitor parado")
    tap("Monitorar em segundo plano",1)
    tap("DNS local")
    find("Entendi")
    tap("Entendi")
    frozen()
    assert active("Monitor")
    assert "isForeground=true" in shell("dumpsys","activity","services",lab+"/.TestTunnel")
    assert "198.51.100.254" in shell("dumpsys","connectivity")
    print("Monitor junto a uma segunda VPN e recusa em substituir seu túnel aprovados.",flush=True)
    tap("Parar monitor",1)
    automatic(lab)

def dns_pair():
    return tuple(shell("settings","get","global",k) for k in ("private_dns_mode","private_dns_specifier"))

def verify_pair(expected,lab):
    for _ in range(20):
        if dns_pair()==expected: break
        time.sleep(.6)
    assert dns_pair()==expected, (dns_pair(),expected)
    assert any(n.get("package")==app for n in ui())
    assert "isForeground=true" in shell("dumpsys","activity","services",lab+"/.TestTunnel")
    assert "198.51.100.254" in shell("dumpsys","connectivity")
    frozen()
    print("DNS global e VPN de laboratório verificados",expected,flush=True)

def automatic(lab):
    assert shell("getprop","ro.kernel.qemu")=="1"
    permission="android.permission.WRITE_SECURE_SETTINGS"
    initial=dns_pair()
    print("DNS original do emulador",initial,flush=True)
    tap("Ajustes")
    tap("Troca automática")
    find("Autorizar pelo computador")
    tap("Fechar")
    assert find("Troca automática").get("checked")=="false"
    assert dns_pair()==initial
    shell("pm","grant",app,permission)
    shell("am","force-stop",app)
    launch()
    tap("Ajustes")
    assert find("Troca automática").get("checked")=="false"
    tap("Troca automática")
    tap("Ativar")
    assert find("Troca automática").get("checked")=="true"
    tap("Servidores")
    tap("Cloudflare")
    verify_pair(("hostname","one.one.one.one"),lab)
    tap("Servidores")
    tap("Quad9")
    verify_pair(("hostname","dns.quad9.net"),lab)
    print("Duas trocas pelo app, sem abrir as configurações e com outra VPN ativa, aprovadas.",flush=True)
    tap("Ajustes")
    tap("Restaurar DNS anterior",1)
    tap("Restaurar")
    verify_pair(initial,lab)
    shell("pm","revoke",app,permission)
    time.sleep(1)
    launch()
    tap("Ajustes")
    assert find("Troca automática").get("checked")=="false"
    assert dns_pair()==initial
    print("Restauração da configuração original e retorno ao modo manual após revogação aprovados.",flush=True)

def local():
    shell("am","force-stop","io.github.brisadns.lab")
    time.sleep(2)
    launch()
    if active("Monitor"):
        tap("Parar monitor",1)
    tap("DNS local")
    tap("Ligar DNS local",1)
    tap("Continuar")
    time.sleep(1)
    tap("android:id/button1")
    time.sleep(2)
    assert active("LocalDns")
    for _ in range(5):
        nodes=ui()
        result=[n.get("text","") for n in nodes if "Consultas respondidas" in n.get("text","")]
        if result and int(result[0].split()[-1])>0:
            print("DNS no túnel validado",result[0], [n.get("text") for n in nodes if "/" in n.get("text","")],flush=True)
            break
        time.sleep(2)
    else:
        raise AssertionError("Nenhuma resposta TLS ou HTTPS no túnel")
    assert "192.0.2.53" in shell("dumpsys","connectivity")
    print("Consentimento, serviço local e rota DNS verificados.",flush=True)
    tap("Desligar DNS local",1)
    time.sleep(1)
    frozen()
    assert not active("Monitor")
    find("DNS local parado")
    print("Parada do serviço local aprovada.",flush=True)
import traceback
failures=[]
assert shell("getprop","ro.kernel.qemu")=="1"
cases=(other_vpn,) if os.getenv("GITHUB_REF")=="refs/heads/android-0.2" else (run,other_vpn,local)
for case in cases:
    try:
        case()
    except Exception:
        failures.append(case.__name__)
        traceback.print_exc()
        print("Estado da tela",[(n.get("text"),n.get("resource-id")) for n in ui() if n.get("text")], flush=True)
        print(shell("dumpsys","activity","services",app)[:800],flush=True)
        shell("input","keyevent",3)
print(shell("logcat","-d","-s","AndroidRuntime:E","BrisaDNS:W")[-1100:])
if failures:
    raise AssertionError(failures)
