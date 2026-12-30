// Profile IDs are kept in the DoH path. Only the editor interprets a short ID.
// Import and live connections still take complete endpoints.
#define NEXTDNS_PRESET 9
static int hex_digit(W c){
    if(c>='0' && c<='9')return c-'0';
    c=lower(c);
    return c>='a' && c<='f'?c-'a'+10:-1;
}
static int nextdns_url(W *url){
    static const W prefix[]=L"https://dns.nextdns.io/";
    W result[770];
    Str p=url;
    while(*p==' ' || *p=='\t')++p;
    int isUrl=1;
    for(int i=0;i<COUNT(prefix)-1;i++){
        if(lower(p[i])!=prefix[i]){isUrl=0;break;}
    }
    if(isUrl)p+=COUNT(prefix)-1;
    wcopy(result,COUNT(result),prefix);
    int n=COUNT(prefix)-1;
    for(int i=0;i<6;i++){
        int ch=lower(*p++);
        if(!(ch>='0' && ch<='9') && !(ch>='a' && ch<='z'))return 0;
        result[n++]=ch;
    }
    // An optional device name in a complete URL may include percent escapes.
    if(isUrl && *p=='/'){
        result[n++]=*p++;
        int symbols=0,dots=0;
        while(*p && *p!=' ' && *p!='\t'){
            int c=*p,step=1;
            if(c=='%'){
                int hi=hex_digit(p[1]);if(hi<0)return 0;
                int lo=hex_digit(p[2]);if(lo<0)return 0;
                c=hi*16+lo;step=3;
                if(c<32 || c==127 || c=='/' || c=='\\')return 0;
            }else if(c>=128 || !(islabel((char)c) || c=='.' || c=='~'))return 0;
            if(n+step>=COUNT(result))return 0;
            symbols++;dots+=c=='.';
            while(step--)result[n++]=*p++;
        }
        if(symbols && dots==symbols && dots<=2)return 0;
    }
    while(*p==' ' || *p=='\t')p++;
    if(*p || n-(COUNT(prefix)-2)>=512)return 0;
    result[n]=0;
    wcopy(url,770,result);return 1;
}
static Str nextdns_help(void){
    return L"Use o ID de 6 letras ou números de my.nextdns.io ou a URL https://dns.nextdns.io/ID.";
}
