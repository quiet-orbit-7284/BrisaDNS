// The existing DPAPI-protected URL remains the sole stored representation.
// A name is encoded once, on the exact NextDNS DoH endpoint, never on a
// provider-independent request header. Clearing the field removes the suffix.
#define DEVICE_CAP 512
#define PROFILE_END (COUNT(L"https://dns.nextdns.io/")-1+6)
static int device_input_ok(Str s){
    if(!*s)return 1;
    if(*s==' ' || weq(s,L".") || weq(s,L".."))return 0;
    int i=0;
    for(;s[i];i++){
        U c=s[i];
        if(c<32 || (c>=127 && c<160) || c=='/' || c=='\\' ||
           (c>=0x2028 && c<=0x202e) || (c>=0x2066 && c<=0x2069))return 0;
    }
    return s[i-1]!=' ';
}
static int with_device(W url[770],Str label){
    W tmp[770];char utf8[DEVICE_CAP];static const W digits[]=L"0123456789ABCDEF";
    wcopy(tmp,COUNT(tmp),url);
    if(!nextdns_url(tmp) || !device_input_ok(label))return 0;
    int n=PROFILE_END;
    if(*label){
        int len=WideCharToMultiByte(65001,0x80,label,-1,utf8,COUNT(utf8),0,0);
        if(len<=1)return 0;
        tmp[n++]='/';
        for(int i=0;i<len-1;i++){
            unsigned c=(byte)utf8[i];
            int plain=c<128 && (islabel((char)c) || c=='.' || c=='~');
            if(n+(plain?1:3)>=COUNT(tmp))return 0;
            if(plain)tmp[n++]=c;
            else{tmp[n++]='%';tmp[n++]=digits[c>>4];tmp[n++]=digits[c&15];}
        }
    }
    tmp[n]=0;
    if(!nextdns_url(tmp))return 0;
    wcopy(url,770,tmp);return 1;
}
// Accept an already encoded path without converting an existing %20 into %2520.
static int extract_device(Str url,W label[DEVICE_CAP]){
    W tmp[770];char utf8[DEVICE_CAP];
    label[0]=0;wcopy(tmp,770,url);
    if(!nextdns_url(tmp))return 0;
    Str p=tmp+PROFILE_END;
    if(!*p || !p[1])return 1;
    p++;int n=0;
    while(*p){
        if(n>=DEVICE_CAP-1)return 0;
        if(*p=='%'){
            int a=hex_digit(p[1]),b=hex_digit(p[2]);
            if(a<0 || b<0)return 0;
            utf8[n++]=(char)(a*16+b);p+=3;
        }else utf8[n++]=(char)*p++;
    }
    utf8[n]=0;
    if(!MultiByteToWideChar(65001,8,utf8,-1,label,DEVICE_CAP) || !device_input_ok(label)){
        label[0]=0;return 0;
    }
    return 1;
}
static int detected_device(W out[DEVICE_CAP]){
    U count=DEVICE_CAP;
    // ComputerNameDnsHostname, without domain or user name.
    if(!GetComputerNameExW(1,out,&count) || !count || count>=DEVICE_CAP)return 0;
    out[count]=0;
    for(U i=0;i<count;i++)if(out[i]=='.' || !out[i])return 0;
    return device_input_ok(out);
}
static int address_mode(int id){return current(id==SVURL?SVTEMPLATE:PROFILE)==NEXTDNS_PRESET;}
static int name_field(int id){return id==SVURL?SVDEVICE:DEVICE;}
static int editingAddress;
static struct DeviceDraft {
    W saved[770],base[770],name[DEVICE_CAP];
} drafts[2];
// Show the base URL and the decoded device name in separate fields.
// Retain the exact original URL for unmodified imports and older profiles.
static void fill_address(int id,Str url){
    struct DeviceDraft *d=drafts+(id==SVURL);
    zero(d,sizeof *d);
    // Older custom entries can already contain a fully qualified NextDNS URL.
    if(!address_mode(id) && url[0] && extract_device(url,d->name)){
        W canonical[770];wcopy(canonical,770,url);
        if(nextdns_url(canonical) && weq(url,canonical))
            sel(id==SVURL?SVTEMPLATE:PROFILE,NEXTDNS_PRESET);
        d->name[0]=0;
    }
    if(address_mode(id) && extract_device(url,d->name)){
        wcopy(d->saved,770,url);wcopy(d->base,770,url);
        if(*d->name){nextdns_url(d->base);d->base[PROFILE_END]=0;}
    }else wcopy(d->base,770,url);
    editingAddress=1;
    SetWindowTextW(ctrl[id],d->base);
    SetWindowTextW(ctrl[name_field(id)],d->name);
    editingAddress=0;
}
static void address_changed(int id){
    if(editingAddress || !address_mode(id))return;
    W url[770];GetWindowTextW(ctrl[id],url,770);
    struct DeviceDraft *d=drafts+(id==SVURL);
    // Do not attach a previous profile's label to a newly pasted ID.
    if(d->saved[0] && !weq(url,d->base)){
        zero(d,sizeof *d);SetWindowTextW(ctrl[name_field(id)],L"");
    }
}
// A pasted DoH URL may have a name. Split only after typing is done.
static void finish_paste(int id){
    if(editingAddress || !address_mode(id))return;
    W url[770],label[DEVICE_CAP];GetWindowTextW(ctrl[id],url,770);
    if(!extract_device(url,label))return;
    if(*label)fill_address(id,url);
    else{
        // Bind even unsaved edits to this ID. If it changes, clear the label.
        struct DeviceDraft *d=drafts+(id==SVURL);
        if(!d->saved[0]){
            wcopy(d->base,770,url);wcopy(d->saved,770,url);
        }
    }
}
static int read_address(int id,W url[770]){
    GetWindowTextW(ctrl[id],url,770);
    if(!address_mode(id))return 1;
    W name[DEVICE_CAP];GetWindowTextW(ctrl[name_field(id)],name,DEVICE_CAP);
    const struct DeviceDraft *d=drafts+(id==SVURL);
    if(d->saved[0] && weq(url,d->base) && weq(name,d->name)){
        wcopy(url,770,d->saved);return 1;
    }
    if(!*name){
        // An invalid UTF-8 suffix must not be silently sent as an invisible name.
        W canonical[770];wcopy(canonical,770,url);
        return !nextdns_url(canonical) || !canonical[PROFILE_END] || extract_device(canonical,name);
    }
    return with_device(url,name);
}
static void device_action(int id){
    int addr=(id==SVPCNAME || id==SVCLEARPC)?SVURL:URL;
    if(!address_mode(addr))return;
    finish_paste(addr);
    int clear=id==CLEARPC || id==SVCLEARPC;
    W name[DEVICE_CAP]={0};
    if(clear){
        W original[770];GetWindowTextW(ctrl[addr],original,770);
        if(nextdns_url(original) && original[PROFILE_END]){
            original[PROFILE_END]=0;fill_address(addr,original);
        }
    }
    if(!clear && !detected_device(name)){
        say(L"O Windows não informou o nome deste PC. Digite um apelido no campo do dispositivo.",1);return;
    }
    SetWindowTextW(ctrl[name_field(addr)],name);SetFocus(ctrl[name_field(addr)]);
    say(clear?L"Campo vazio. Salve e aplique o perfil para deixar de enviar o nome ao NextDNS.":
        L"Confira o nome que será enviado ao NextDNS. Você pode usar um apelido antes de salvar.",0);
}
static void device_error(int id){
    W url[770];GetWindowTextW(ctrl[id],url,770);
    if(!nextdns_url(url)){say(nextdns_help(),1);SetFocus(ctrl[id]);return;}
    say(L"Revise o nome. Use um apelido mais curto, sem barras nem espaços nas pontas.",1);
    SetFocus(ctrl[name_field(id)]);
}
