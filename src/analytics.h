// Offline attribution: approximate service/operator and reference jurisdiction.
// Shared hosting (e.g. arbitrary cloudfront.net tenants) is deliberately omitted.
// A domain match does NOT imply a server location or the source of a DNS query.
enum { UNKNOWN,US,BR,FR,DE,GB,CN,KR,JP,CA,IL,NL,RU,IN,SE,IE,ES,DK,PL,CH,AU,SG,NATIONS };
typedef struct {char iso[3],label[26];} Country;
static const Country countries[NATIONS]={
    {"--","Sem dados"},{"US","Estados Unidos"},{"BR","Brasil"},{"FR","Franca"},
    {"DE","Alemanha"},{"GB","Reino Unido"},{"CN","China"},{"KR","Coreia do Sul"},
    {"JP","Japao"},{"CA","Canada"},{"IL","Israel"},{"NL","Paises Baixos"},
    {"RU","Russia"},{"IN","India"},{"SE","Suecia"},{"IE","Irlanda"},
    {"ES","Espanha"},{"DK","Dinamarca"},{"PL","Polonia"},{"CH","Suica"},
    {"AU","Australia"},{"SG","Singapura"}
};
typedef struct {char name[36];int country;char domains[550];} Owner;
static const Owner owners[]={
    {"Sem dados",UNKNOWN,""},
    {"Google",US,"google.com google.com.br googleapis.com gstatic.com doubleclick.net doubleclick.com googlesyndication.com googleadservices.com google-analytics.com googletagmanager.com googletagservices.com googleads.com googlevideo.com youtube.com youtu.be ytimg.com googleoptimize.com firebaseinstallations.googleapis.com app-measurement.com crashlytics.com admob.com 2mdn.net googleweblight.com googlesyndication-cn.com googlecommerce.com"},
    {"Meta",US,"facebook.com facebook.net fbcdn.net fb.com instagram.com cdninstagram.com whatsapp.com whatsapp.net messenger.com meta.com threads.net threads.com fbsbx.com"},
    {"Microsoft",US,"microsoft.com microsoft.net msn.com bing.com live.com windows.com windowsupdate.com microsoftonline.com clarity.ms linkedin.com licdn.com msftconnecttest.com msftncsi.com microsoftedge.com visualstudio.com xbox.com xboxlive.com skype.com office.com office.net outlook.com hotmail.com adsymptotic.com appcenter.ms microsoftapp.net"},
    {"Amazon",US,"amazon.com amazon.com.br amazon.de amazon.co.uk amazon-adsystem.com amazon-advertising.com media-amazon.com ssl-images-amazon.com amazonvideo.com primevideo.com twitch.tv twitchcdn.net a2z.com amazon.dev"},
    {"Apple",US,"apple.com icloud.com apple-dns.net mzstatic.com apple.news apple-cloudkit.com"},
    {"Adobe",US,"adobe.com adobedtm.com adobedc.net demdex.net omtrdc.net 2o7.net adobelogin.com everesttech.net adobe.io typekit.net"},
    {"Netflix",US,"netflix.com nflxvideo.net nflximg.net nflxext.com nflxso.net netflix.net"},
    {"Snap",US,"snapchat.com snap.com sc-cdn.net snapkit.com"},
    {"Pinterest",US,"pinterest.com pinimg.com pinterest.com.br"},
    {"Reddit",US,"reddit.com redditstatic.com redditmedia.com redd.it"},
    {"X",US,"x.com twitter.com twimg.com t.co ads-twitter.com"},
    {"Cloudflare",US,"cloudflare.com cloudflareinsights.com cloudflare-dns.com cloudflarestatus.com"},
    {"Mozilla",US,"mozilla.org mozilla.com firefox.com mozilla.net firefoxusercontent.com"},
    {"Oracle",US,"oracle.com bluekai.com addthis.com addthisedge.com moatads.com"},
    {"Yahoo",US,"yahoo.com yahoo.com.br yimg.com yahoo.net advertising.com"},
    {"Salesforce",US,"salesforce.com exacttarget.com pardot.com"},
    {"The Trade Desk",US,"thetradedesk.com adsrvr.org"},
    {"PubMatic",US,"pubmatic.com pubmatic.net"},
    {"Magnite",US,"magnite.com rubiconproject.com spotxchange.com spotx.tv"},
    {"OpenX",US,"openx.com openx.net"},
    {"Quantcast",US,"quantcast.com quantserve.com"},
    {"DoubleVerify",US,"doubleverify.com dvcdn.net"},
    {"Integral Ad Science",US,"adsafeprotected.com integralads.com"},
    {"Comscore",US,"comscore.com scorecardresearch.com"},
    {"Nielsen",US,"nielsen.com imrworldwide.com"},
    {"AppLovin",US,"applovin.com applvn.com applovin.net"},
    {"Unity",US,"unity.com unity3d.com unityads.com ironsrc.com supersonicads.com"},
    {"Branch",US,"branch.io"},
    {"Amplitude",US,"amplitude.com amplitude-cdn.com"},
    {"Mixpanel",US,"mixpanel.com mxpnl.com"},
    {"Sentry",US,"sentry.io sentry-cdn.com"},
    {"Twilio",US,"twilio.com segment.com segment.io sendgrid.net"},
    {"OneSignal",US,"onesignal.com onesignalcdn.com"},
    {"HubSpot",US,"hubspot.com hs-analytics.net hs-scripts.com hsforms.com hubspot.net hsadspixel.net"},
    {"Datadog",US,"datadoghq.com datadog-browser-agent.com datadoghq.eu browser-intake-datadoghq.com"},
    {"New Relic",US,"newrelic.com nr-data.net"},
    {"Globo",BR,"globo.com globoplay.com globo.com.br glbimg.com globo-cdn.com"},
    {"UOL",BR,"uol.com.br img.uol.com.br bol.com.br pagseguro.uol.com.br"},
    {"Magalu",BR,"magazineluiza.com.br magalu.com magalu.com.br kabum.com.br"},
    {"RD Station",BR,"rdstation.com rdstation.com.br"},
    {"iFood",BR,"ifood.com.br ifood.com ifood-static.com.br"},
    {"VTEX",BR,"vtex.com vtex.com.br vtexassets.com"},
    {"Locaweb",BR,"locaweb.com.br"},
    {"Criteo",FR,"criteo.com criteo.net criteo.fr"},
    {"Contentsquare",FR,"contentsquare.com contentsquare.net hotjar.com hotjar.io"},
    {"Didomi",FR,"didomi.io"},
    {"Dailymotion",FR,"dailymotion.com dmcdn.net"},
    {"Adjust",DE,"adjust.com adjust.net.in adjust.io adjust.world"},
    {"Eyeo",DE,"eyeo.com adblockplus.org"},
    {"Awin",DE,"awin.com awin1.com"},
    {"Adform",DK,"adform.com adform.net"},
    {"StatCounter",IE,"statcounter.com"},
    {"AppsFlyer",IL,"appsflyer.com appsflyersdk.com onelink.me"},
    {"Wix",IL,"wix.com wixstatic.com"},
    {"ByteDance",CN,"bytedance.com tiktok.com tiktokv.com tiktokcdn.com tiktokcdn-us.com byteoversea.com ibyteimg.com byteimg.com pangle.io bytedance.net byteoversea.net ttwebview.com musical.ly douyin.com snssdk.com"},
    {"Tencent",CN,"tencent.com tencent-cloud.net qq.com wechat.com weixin.qq.com gtimg.com tencentmusic.com"},
    {"Baidu",CN,"baidu.com bdstatic.com baidustatic.com baidubce.com"},
    {"Alibaba",CN,"alibaba.com aliexpress.com alicdn.com mmstat.com taobao.com umeng.com umengcloud.com aliyun.com"},
    {"Xiaomi",CN,"xiaomi.com xiaomi.net mi.com miui.com miui.net"},
    {"Huawei",CN,"huawei.com hicloud.com hispace.hicloud.com dbankcloud.com"},
    {"Samsung",KR,"samsung.com samsungads.com samsungosp.com samsungcloud.com samsungqbe.com"},
    {"LG",KR,"lge.com lg.com lgtvcommon.com"},
    {"Kakao",KR,"kakao.com kakaocdn.net"},
    {"Sony",JP,"sony.com sony.net playstation.com playstation.net"},
    {"Rakuten",JP,"rakuten.com rakuten.co.jp linksynergy.com"},
    {"Yandex",RU,"yandex.ru yandex.net yandex.com yastatic.net ya.ru appmetrica.com"},
    {"VK",RU,"vk.com vk.ru mail.ru mycdn.me mytarget.ru"},
    {"Spotify",SE,"spotify.com scdn.co spotifycdn.com spotifycdn.net"},
    {"Shopify",CA,"shopify.com shopifycdn.com shop.app"},
    {"InMobi",IN,"inmobi.com inmobi.net"},
    {"Shopee",SG,"shopee.sg shopee.com.br shopeemobile.com shp.ee"}
};
static int owner_of(const char *host){
    int n=len(host),best=0,matched=0;
    for(int i=1;i<COUNT(owners);i++){
        const char *p=owners[i].domains;
        while(*p){
            const char *start=p;
            while(*p && *p!=' ')p++;
            int l=(int)(p-start),off=n-l;
            if(l>matched && off>=0 && (!off || host[off-1]=='.')){
                int j=0;
                while(j<l && lower(host[off+j])==start[j])j++;
                if(j==l){best=i;matched=l;}
            }
            if(*p)p++;
        }
    }
    return best;
}
enum {ALLOW,LOCAL_BLOCK,DNS_BLOCK,LIKELY_BLOCK};
// Inspect the OPT RR's EDE option. Code 18 is about client authorization,
// not necessarily a prohibited domain. Never confirm from RCODE alone.
static int ede_filter(const byte *a,int n,int start){
    if(n<12 || start<12 || start>n || (a[2]&2))return 0;
    int k=start,regular=word(a+6)+word(a+8),total=regular+word(a+10);
    for(int j=0;j<total;j++){
        int at=skipname(a,n,k);
        if(at<0 || at+10>n)return 0;
        int l=word(a+at+8); k=at+10+l;
        if(k>n)return 0;
        if(j>=regular && word(a+at)==41){
            for(int i=at+10;i+4<=k;){
                int opt=word(a+i),sz=word(a+i+2);i+=4;
                if(i+sz>k)return 0;
                if(opt==15 && sz>=2){
                    int code=word(a+i);if(code>=15 && code<=17)return code;
                }
                i+=sz;
            }
        }
    }
    return 0;
}
static int block_reason(const byte *a,int n,int start,int ede){
    if(ede>=15 && ede<=17)return DNS_BLOCK;
    if(n<12 || start<12 || (a[2]&2) || (a[3]&15))return ALLOW;
    int nulls=0;
    for(int i=0;i<word(a+6);i++){
        int at=skipname(a,n,start);
        if(at<0 || at+10>n)return ALLOW;
        int type=word(a+at),l=word(a+at+8);start=at+10+l;
        if(start>n)return ALLOW;
        if(word(a+at+2)==1 && ((type==1&&l==4)||(type==28&&l==16))){
            for(int x=0;x<l;x++)if(a[at+10+x])return ALLOW;
            nulls++;
        }
    }
    return nulls?LIKELY_BLOCK:ALLOW;
}
// Extra evidence applies only to the resolver actually used, never to a
// substring in the request URL, the profile ID, or the name being queried.
enum {OTHER_DNS,CONTROLD_DNS,NEXT_DNS,CD_OPEN};
enum {NO_SIGN,NULL_IP,NEXT_PAGE,EMPTY_NEGATIVE,KNOWN_PAGE};
static int within_name(const char *name,const char *base){
    int off=len(name)-len(base);
    return off>=0 && (!off || name[off-1]=='.') && same(name+off,base);
}
static int provider_id(const Endpoint *e){
    if(e->proto==PLAIN)return OTHER_DNS;
    if((same(e->host,"freedns.controld.com") && (same(e->path,"/p0") || same(e->path,"/p0/"))) ||
        same(e->host,"p0.freedns.controld.com"))return CD_OPEN;
    if(within_name(e->host,"dns.nextdns.io"))return NEXT_DNS;
    if(within_name(e->host,"dns.controld.com") || within_name(e->host,"freedns.controld.com")
       || within_name(e->host,"controld.net"))return CONTROLD_DNS;
    return OTHER_DNS;
}
// Decode a compressed IN name for comparison only. Every jump narrows the
// readable range, including when RDLENGTH ends at a compression pointer.
static int dns_label_text(const byte *a,int off,int end,char out[256]){
    int used=0,jumps=0,bound=off;
    while(off<end){
        int c=a[off++];
        if(!c){out[used]=0;return used && (jumps || off==end);}
        if((c&192)==192){
            if(off>=end || (!jumps && off+1!=end) || ++jumps>24)return 0;
            int dst=((c&63)<<8)|a[off];
            if(dst<12 || dst>=bound)return 0;
            end=bound;bound=off=dst;continue;
        }
        if(c>63 || off+c>end || used+c+(used!=0)>253)return 0;
        if(used)out[used++]='.';
        for(int i=0;i<c;i++){
            if(!islabel(a[off]))return 0;
            out[used++]=lower(a[off++]);
        }
    }
    return 0;
}
static int next_page(const byte *a,int n,const Question *q){
    const char *page="blockpage.nextdns.io";
    if(same(q->name,page))return 0;
    char current[256],owner[256],target[256];COPY(current,q->name);
    int k=q->end;
    for(int i=0;i<word(a+6) && i<64;i++){
        int at=skipname(a,n,k);
        if(at<0 || at+10>n)return 0;
        int end=at+10+word(a+at+8);
        if(end>n)return 0;
        if(word(a+at)==5 && word(a+at+2)==1 &&
           dns_label_text(a,k,at,owner) && same(owner,current)){
            if(!dns_label_text(a,at+10,end,target))return 0;
            if(same(target,page))return 1;
            COPY(current,target);
        }
        k=end;
    }
    return 0;
}
// Do not reinterpret authorization, network or resolver errors as filtering.
// Only an ordinary OPT record with no EDE is eligible for a bare negative.
static int plain_negative(const byte *a,int n,int k){
    if(!word(a+10))return n==k;
    if(word(a+10)!=1 || k+11>n || a[k] || word(a+k+1)!=41 || word(a+k+5) ||
       k+11+word(a+k+9)!=n)return 0;
    k+=11;
    while(k<n){
        if(k+4>n || word(a+k)==15)return 0;
        k+=4+word(a+k+2);
    }
    return k==n;
}
static int classify_answer(const byte *a,int n,const Question *q,int provider,int ede,int *sign){
    *sign=NO_SIGN;
    if(n<12 || q->end<17 || n<q->end || (a[2]&2))return ALLOW;
    int reason=block_reason(a,n,q->end,ede);
    if(reason==DNS_BLOCK)return reason;
    if(provider==CD_OPEN)return ALLOW;
    int code=a[3]&15;
    if(provider==NEXT_DNS && !code && next_page(a,n,q)){
        *sign=NEXT_PAGE;return DNS_BLOCK;
    }
    if(reason==LIKELY_BLOCK)*sign=NULL_IP;
    // Bare synthetic replies can also occur for real errors. Never call these
    // confirmed. Exclude authoritative negatives, AD, SOA, aliases and local names.
    if(provider==CONTROLD_DNS && (code==3 || code==5) && !(a[2]&4) && !(a[3]&32)
       && !word(a+6) && !word(a+8) && plain_negative(a,n,q->end) && (q->type==1 || q->type==28 || q->type==65)){
        const char *s=q->name;while(*s && *s!='.')s++;
        const char *reserved[]={"arpa","local","localhost","invalid","test","lan","internal","home","example"};
        if(!*s)return ALLOW;
        for(int i=0;i<COUNT(reserved);i++)if(within_name(q->name,reserved[i]))return ALLOW;
        *sign=EMPTY_NEGATIVE;return LIKELY_BLOCK;
    }
    return reason;
}
enum {ALL_BLOCKS,PRIMARY_FILTER,LOCAL_FILTER,OTHER_FILTER,CONFIRMED_FILTER,LIKELY_FILTER,FILTERS};
typedef struct {int company[COUNT(owners)],nation[NATIONS],total,possible,unknown;} Ranking;
static void rank_event(Ranking rank[FILTERS],int dest,int reason,int company,int delta){
    if(reason==ALLOW)return;
    for(int t=0;t<FILTERS;t++){
        if((t==PRIMARY_FILTER && dest!=0)||(t==LOCAL_FILTER && dest>=0)
            ||(t==OTHER_FILTER && dest<=0)||(t==CONFIRMED_FILTER && reason==LIKELY_BLOCK)
            ||(t==LIKELY_FILTER && reason!=LIKELY_BLOCK))continue;
        Ranking *r=rank+t;r->total+=delta;
        if(reason==LIKELY_BLOCK)r->possible+=delta;
        if(!company)r->unknown+=delta;
        r->company[company]+=delta;r->nation[owners[company].country]+=delta;
    }
}
static int top_items(const int *counts,int size,int *out,int limit){
    int n=0;
    for(int i=1;i<size;i++)if(counts[i]>0){
        int j=n;
        while(j>0 && counts[i]>counts[out[j-1]]){
            if(j<limit)out[j]=out[j-1];
            j--;
        }
        if(j<limit){out[j]=i;if(n<limit)n++;}
    }
    return n;
}
