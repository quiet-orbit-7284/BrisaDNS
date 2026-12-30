#[repr(C)]
#[derive(Copy, Clone)]
struct Country {
    iso: [i8; 3],
    label: [i8; 26],
}
const _: () = assert!(core::mem::size_of::<Country>() == 29);

#[repr(C)]
#[derive(Copy, Clone)]
struct Owner {
    name: [i8; 36],
    country: i32,
    domains: [i8; 550],
}
const _: () = assert!(core::mem::size_of::<Owner>() == 592);

#[repr(C)]
#[derive(Copy, Clone)]
struct Ranking {
    company: [i32; 72],
    nation: [i32; 22],
    total: i32,
    possible: i32,
    unknown: i32,
}
const _: () = assert!(core::mem::size_of::<Ranking>() == 388);

const UNKNOWN: i32 = 0;
const US: i32 = 1;
const BR: i32 = 2;
const FR: i32 = 3;
const DE: i32 = 4;
const GB: i32 = 5;
const CN: i32 = 6;
const KR: i32 = 7;
const JP: i32 = 8;
const CA: i32 = 9;
const IL: i32 = 10;
const NL: i32 = 11;
const RU: i32 = 12;
const IN: i32 = 13;
const SE: i32 = 14;
const IE: i32 = 15;
const ES: i32 = 16;
const DK: i32 = 17;
const PL: i32 = 18;
const CH: i32 = 19;
const AU: i32 = 20;
const SG: i32 = 21;
const NATIONS: i32 = 22;

static mut g_countries: [Country; 22] = [Country { iso: utf8::<3>("--"), label: utf8::<26>("Sem dados") }, Country { iso: utf8::<3>("US"), label: utf8::<26>("Estados Unidos") }, Country { iso: utf8::<3>("BR"), label: utf8::<26>("Brasil") }, Country { iso: utf8::<3>("FR"), label: utf8::<26>("Franca") }, Country { iso: utf8::<3>("DE"), label: utf8::<26>("Alemanha") }, Country { iso: utf8::<3>("GB"), label: utf8::<26>("Reino Unido") }, Country { iso: utf8::<3>("CN"), label: utf8::<26>("China") }, Country { iso: utf8::<3>("KR"), label: utf8::<26>("Coreia do Sul") }, Country { iso: utf8::<3>("JP"), label: utf8::<26>("Japao") }, Country { iso: utf8::<3>("CA"), label: utf8::<26>("Canada") }, Country { iso: utf8::<3>("IL"), label: utf8::<26>("Israel") }, Country { iso: utf8::<3>("NL"), label: utf8::<26>("Paises Baixos") }, Country { iso: utf8::<3>("RU"), label: utf8::<26>("Russia") }, Country { iso: utf8::<3>("IN"), label: utf8::<26>("India") }, Country { iso: utf8::<3>("SE"), label: utf8::<26>("Suecia") }, Country { iso: utf8::<3>("IE"), label: utf8::<26>("Irlanda") }, Country { iso: utf8::<3>("ES"), label: utf8::<26>("Espanha") }, Country { iso: utf8::<3>("DK"), label: utf8::<26>("Dinamarca") }, Country { iso: utf8::<3>("PL"), label: utf8::<26>("Polonia") }, Country { iso: utf8::<3>("CH"), label: utf8::<26>("Suica") }, Country { iso: utf8::<3>("AU"), label: utf8::<26>("Australia") }, Country { iso: utf8::<3>("SG"), label: utf8::<26>("Singapura") }];

static mut g_owners: [Owner; 72] = [Owner { name: utf8::<36>("Sem dados"), country: UNKNOWN, domains: utf8::<550>("") }, Owner { name: utf8::<36>("Google"), country: US, domains: utf8::<550>("google.com google.com.br googleapis.com gstatic.com doubleclick.net doubleclick.com googlesyndication.com googleadservices.com google-analytics.com googletagmanager.com googletagservices.com googleads.com googlevideo.com youtube.com youtu.be ytimg.com googleoptimize.com firebaseinstallations.googleapis.com app-measurement.com crashlytics.com admob.com 2mdn.net googleweblight.com googlesyndication-cn.com googlecommerce.com") }, Owner { name: utf8::<36>("Meta"), country: US, domains: utf8::<550>("facebook.com facebook.net fbcdn.net fb.com instagram.com cdninstagram.com whatsapp.com whatsapp.net messenger.com meta.com threads.net threads.com fbsbx.com") }, Owner { name: utf8::<36>("Microsoft"), country: US, domains: utf8::<550>("microsoft.com microsoft.net msn.com bing.com live.com windows.com windowsupdate.com microsoftonline.com clarity.ms linkedin.com licdn.com msftconnecttest.com msftncsi.com microsoftedge.com visualstudio.com xbox.com xboxlive.com skype.com office.com office.net outlook.com hotmail.com adsymptotic.com appcenter.ms microsoftapp.net") }, Owner { name: utf8::<36>("Amazon"), country: US, domains: utf8::<550>("amazon.com amazon.com.br amazon.de amazon.co.uk amazon-adsystem.com amazon-advertising.com media-amazon.com ssl-images-amazon.com amazonvideo.com primevideo.com twitch.tv twitchcdn.net a2z.com amazon.dev") }, Owner { name: utf8::<36>("Apple"), country: US, domains: utf8::<550>("apple.com icloud.com apple-dns.net mzstatic.com apple.news apple-cloudkit.com") }, Owner { name: utf8::<36>("Adobe"), country: US, domains: utf8::<550>("adobe.com adobedtm.com adobedc.net demdex.net omtrdc.net 2o7.net adobelogin.com everesttech.net adobe.io typekit.net") }, Owner { name: utf8::<36>("Netflix"), country: US, domains: utf8::<550>("netflix.com nflxvideo.net nflximg.net nflxext.com nflxso.net netflix.net") }, Owner { name: utf8::<36>("Snap"), country: US, domains: utf8::<550>("snapchat.com snap.com sc-cdn.net snapkit.com") }, Owner { name: utf8::<36>("Pinterest"), country: US, domains: utf8::<550>("pinterest.com pinimg.com pinterest.com.br") }, Owner { name: utf8::<36>("Reddit"), country: US, domains: utf8::<550>("reddit.com redditstatic.com redditmedia.com redd.it") }, Owner { name: utf8::<36>("X"), country: US, domains: utf8::<550>("x.com twitter.com twimg.com t.co ads-twitter.com") }, Owner { name: utf8::<36>("Cloudflare"), country: US, domains: utf8::<550>("cloudflare.com cloudflareinsights.com cloudflare-dns.com cloudflarestatus.com") }, Owner { name: utf8::<36>("Mozilla"), country: US, domains: utf8::<550>("mozilla.org mozilla.com firefox.com mozilla.net firefoxusercontent.com") }, Owner { name: utf8::<36>("Oracle"), country: US, domains: utf8::<550>("oracle.com bluekai.com addthis.com addthisedge.com moatads.com") }, Owner { name: utf8::<36>("Yahoo"), country: US, domains: utf8::<550>("yahoo.com yahoo.com.br yimg.com yahoo.net advertising.com") }, Owner { name: utf8::<36>("Salesforce"), country: US, domains: utf8::<550>("salesforce.com exacttarget.com pardot.com") }, Owner { name: utf8::<36>("The Trade Desk"), country: US, domains: utf8::<550>("thetradedesk.com adsrvr.org") }, Owner { name: utf8::<36>("PubMatic"), country: US, domains: utf8::<550>("pubmatic.com pubmatic.net") }, Owner { name: utf8::<36>("Magnite"), country: US, domains: utf8::<550>("magnite.com rubiconproject.com spotxchange.com spotx.tv") }, Owner { name: utf8::<36>("OpenX"), country: US, domains: utf8::<550>("openx.com openx.net") }, Owner { name: utf8::<36>("Quantcast"), country: US, domains: utf8::<550>("quantcast.com quantserve.com") }, Owner { name: utf8::<36>("DoubleVerify"), country: US, domains: utf8::<550>("doubleverify.com dvcdn.net") }, Owner { name: utf8::<36>("Integral Ad Science"), country: US, domains: utf8::<550>("adsafeprotected.com integralads.com") }, Owner { name: utf8::<36>("Comscore"), country: US, domains: utf8::<550>("comscore.com scorecardresearch.com") }, Owner { name: utf8::<36>("Nielsen"), country: US, domains: utf8::<550>("nielsen.com imrworldwide.com") }, Owner { name: utf8::<36>("AppLovin"), country: US, domains: utf8::<550>("applovin.com applvn.com applovin.net") }, Owner { name: utf8::<36>("Unity"), country: US, domains: utf8::<550>("unity.com unity3d.com unityads.com ironsrc.com supersonicads.com") }, Owner { name: utf8::<36>("Branch"), country: US, domains: utf8::<550>("branch.io") }, Owner { name: utf8::<36>("Amplitude"), country: US, domains: utf8::<550>("amplitude.com amplitude-cdn.com") }, Owner { name: utf8::<36>("Mixpanel"), country: US, domains: utf8::<550>("mixpanel.com mxpnl.com") }, Owner { name: utf8::<36>("Sentry"), country: US, domains: utf8::<550>("sentry.io sentry-cdn.com") }, Owner { name: utf8::<36>("Twilio"), country: US, domains: utf8::<550>("twilio.com segment.com segment.io sendgrid.net") }, Owner { name: utf8::<36>("OneSignal"), country: US, domains: utf8::<550>("onesignal.com onesignalcdn.com") }, Owner { name: utf8::<36>("HubSpot"), country: US, domains: utf8::<550>("hubspot.com hs-analytics.net hs-scripts.com hsforms.com hubspot.net hsadspixel.net") }, Owner { name: utf8::<36>("Datadog"), country: US, domains: utf8::<550>("datadoghq.com datadog-browser-agent.com datadoghq.eu browser-intake-datadoghq.com") }, Owner { name: utf8::<36>("New Relic"), country: US, domains: utf8::<550>("newrelic.com nr-data.net") }, Owner { name: utf8::<36>("Globo"), country: BR, domains: utf8::<550>("globo.com globoplay.com globo.com.br glbimg.com globo-cdn.com") }, Owner { name: utf8::<36>("UOL"), country: BR, domains: utf8::<550>("uol.com.br img.uol.com.br bol.com.br pagseguro.uol.com.br") }, Owner { name: utf8::<36>("Magalu"), country: BR, domains: utf8::<550>("magazineluiza.com.br magalu.com magalu.com.br kabum.com.br") }, Owner { name: utf8::<36>("RD Station"), country: BR, domains: utf8::<550>("rdstation.com rdstation.com.br") }, Owner { name: utf8::<36>("iFood"), country: BR, domains: utf8::<550>("ifood.com.br ifood.com ifood-static.com.br") }, Owner { name: utf8::<36>("VTEX"), country: BR, domains: utf8::<550>("vtex.com vtex.com.br vtexassets.com") }, Owner { name: utf8::<36>("Locaweb"), country: BR, domains: utf8::<550>("locaweb.com.br") }, Owner { name: utf8::<36>("Criteo"), country: FR, domains: utf8::<550>("criteo.com criteo.net criteo.fr") }, Owner { name: utf8::<36>("Contentsquare"), country: FR, domains: utf8::<550>("contentsquare.com contentsquare.net hotjar.com hotjar.io") }, Owner { name: utf8::<36>("Didomi"), country: FR, domains: utf8::<550>("didomi.io") }, Owner { name: utf8::<36>("Dailymotion"), country: FR, domains: utf8::<550>("dailymotion.com dmcdn.net") }, Owner { name: utf8::<36>("Adjust"), country: DE, domains: utf8::<550>("adjust.com adjust.net.in adjust.io adjust.world") }, Owner { name: utf8::<36>("Eyeo"), country: DE, domains: utf8::<550>("eyeo.com adblockplus.org") }, Owner { name: utf8::<36>("Awin"), country: DE, domains: utf8::<550>("awin.com awin1.com") }, Owner { name: utf8::<36>("Adform"), country: DK, domains: utf8::<550>("adform.com adform.net") }, Owner { name: utf8::<36>("StatCounter"), country: IE, domains: utf8::<550>("statcounter.com") }, Owner { name: utf8::<36>("AppsFlyer"), country: IL, domains: utf8::<550>("appsflyer.com appsflyersdk.com onelink.me") }, Owner { name: utf8::<36>("Wix"), country: IL, domains: utf8::<550>("wix.com wixstatic.com") }, Owner { name: utf8::<36>("ByteDance"), country: CN, domains: utf8::<550>("bytedance.com tiktok.com tiktokv.com tiktokcdn.com tiktokcdn-us.com byteoversea.com ibyteimg.com byteimg.com pangle.io bytedance.net byteoversea.net ttwebview.com musical.ly douyin.com snssdk.com") }, Owner { name: utf8::<36>("Tencent"), country: CN, domains: utf8::<550>("tencent.com tencent-cloud.net qq.com wechat.com weixin.qq.com gtimg.com tencentmusic.com") }, Owner { name: utf8::<36>("Baidu"), country: CN, domains: utf8::<550>("baidu.com bdstatic.com baidustatic.com baidubce.com") }, Owner { name: utf8::<36>("Alibaba"), country: CN, domains: utf8::<550>("alibaba.com aliexpress.com alicdn.com mmstat.com taobao.com umeng.com umengcloud.com aliyun.com") }, Owner { name: utf8::<36>("Xiaomi"), country: CN, domains: utf8::<550>("xiaomi.com xiaomi.net mi.com miui.com miui.net") }, Owner { name: utf8::<36>("Huawei"), country: CN, domains: utf8::<550>("huawei.com hicloud.com hispace.hicloud.com dbankcloud.com") }, Owner { name: utf8::<36>("Samsung"), country: KR, domains: utf8::<550>("samsung.com samsungads.com samsungosp.com samsungcloud.com samsungqbe.com") }, Owner { name: utf8::<36>("LG"), country: KR, domains: utf8::<550>("lge.com lg.com lgtvcommon.com") }, Owner { name: utf8::<36>("Kakao"), country: KR, domains: utf8::<550>("kakao.com kakaocdn.net") }, Owner { name: utf8::<36>("Sony"), country: JP, domains: utf8::<550>("sony.com sony.net playstation.com playstation.net") }, Owner { name: utf8::<36>("Rakuten"), country: JP, domains: utf8::<550>("rakuten.com rakuten.co.jp linksynergy.com") }, Owner { name: utf8::<36>("Yandex"), country: RU, domains: utf8::<550>("yandex.ru yandex.net yandex.com yastatic.net ya.ru appmetrica.com") }, Owner { name: utf8::<36>("VK"), country: RU, domains: utf8::<550>("vk.com vk.ru mail.ru mycdn.me mytarget.ru") }, Owner { name: utf8::<36>("Spotify"), country: SE, domains: utf8::<550>("spotify.com scdn.co spotifycdn.com spotifycdn.net") }, Owner { name: utf8::<36>("Shopify"), country: CA, domains: utf8::<550>("shopify.com shopifycdn.com shop.app") }, Owner { name: utf8::<36>("InMobi"), country: IN, domains: utf8::<550>("inmobi.com inmobi.net") }, Owner { name: utf8::<36>("Shopee"), country: SG, domains: utf8::<550>("shopee.sg shopee.com.br shopeemobile.com shp.ee") }];

unsafe fn owner_of(mut host: *mut i8) -> i32 {
    let mut n: i32 = len(host);
    let mut best: i32 = 0i32;
    let mut matched: i32 = 0i32;
    {
        let mut i: i32 = 1i32;
        while (i < ((42624u64 / 592u64) as i32)) {
            {
                let mut p: *mut i8 = (&raw mut g_owners[i as usize].domains as *mut i8);
                while ((*p) != 0) {
                    let mut local_start: *mut i8 = p;
                    while ((((*p) as i32) != 0) && (((*p) as i32) != 32i32)) {
                        p = p.wrapping_add(1);
                    }
                    let mut l: i32 = (((p).offset_from(local_start) as i64) as i32);
                    let mut off: i32 = (n - l);
                    if (((l > matched) && (off >= 0i32)) && (!((off != 0)) || (((*(host).wrapping_offset((off - 1i32) as isize)) as i32) == 46i32))) {
                        let mut j: i32 = 0i32;
                        while ((j < l) && (lower(((*(host).wrapping_offset((off + j) as isize)) as i32)) == ((*(local_start).wrapping_offset(j as isize)) as i32))) {
                            j += 1;
                        }
                        if (j == l) {
                            best = i;
                            matched = l;
                        }
                    }
                    if ((*p) != 0) {
                        p = p.wrapping_add(1);
                    }
                }
            }
            i += 1;
        }
    }
    return best;
}

const ALLOW: i32 = 0;
const LOCAL_BLOCK: i32 = 1;
const DNS_BLOCK: i32 = 2;
const LIKELY_BLOCK: i32 = 3;

unsafe fn ede_filter(mut a: *mut u8, mut n: i32, mut start_arg: i32) -> i32 {
    if ((((n < 12i32) || (start_arg < 12i32)) || (start_arg > n)) || ((((*(a).wrapping_offset(2isize)) as i32) & 2i32) != 0)) {
        return 0i32;
    }
    let mut k: i32 = start_arg;
    let mut regular: i32 = (word((a).wrapping_offset((6isize))) + word((a).wrapping_offset((8isize))));
    let mut total: i32 = (regular + word((a).wrapping_offset((10isize))));
    {
        let mut j: i32 = 0i32;
        while (j < total) {
            {
                let mut at: i32 = skipname(a, n, k);
                if ((at < 0i32) || ((at + 10i32) > n)) {
                    return 0i32;
                }
                let mut l: i32 = word(((a).wrapping_offset((at as isize))).wrapping_offset((8isize)));
                k = ((at + 10i32) + l);
                if (k > n) {
                    return 0i32;
                }
                if ((j >= regular) && (word((a).wrapping_offset((at as isize))) == 41i32)) {
                    {
                        let mut i: i32 = (at + 10i32);
                        while ((i + 4i32) <= k) {
                            {
                                let mut opt: i32 = word((a).wrapping_offset((i as isize)));
                                let mut sz: i32 = word(((a).wrapping_offset((i as isize))).wrapping_offset((2isize)));
                                i += 4i32;
                                if ((i + sz) > k) {
                                    return 0i32;
                                }
                                if ((opt == 15i32) && (sz >= 2i32)) {
                                    let mut code: i32 = word((a).wrapping_offset((i as isize)));
                                    if ((code >= 15i32) && (code <= 17i32)) {
                                        return code;
                                    }
                                }
                                i += sz;
                            }
                        }
                    }
                }
            }
            j += 1;
        }
    }
    return 0i32;
}

unsafe fn block_reason(mut a: *mut u8, mut n: i32, mut start_arg: i32, mut ede: i32) -> i32 {
    if ((ede >= 15i32) && (ede <= 17i32)) {
        return DNS_BLOCK;
    }
    if ((((n < 12i32) || (start_arg < 12i32)) || ((((*(a).wrapping_offset(2isize)) as i32) & 2i32) != 0)) || ((((*(a).wrapping_offset(3isize)) as i32) & 15i32) != 0)) {
        return ALLOW;
    }
    let mut nulls: i32 = 0i32;
    {
        let mut i: i32 = 0i32;
        while (i < word((a).wrapping_offset((6isize)))) {
            {
                let mut at: i32 = skipname(a, n, start_arg);
                if ((at < 0i32) || ((at + 10i32) > n)) {
                    return ALLOW;
                }
                let mut type_: i32 = word((a).wrapping_offset((at as isize)));
                let mut l: i32 = word(((a).wrapping_offset((at as isize))).wrapping_offset((8isize)));
                start_arg = ((at + 10i32) + l);
                if (start_arg > n) {
                    return ALLOW;
                }
                if ((word(((a).wrapping_offset((at as isize))).wrapping_offset((2isize))) == 1i32) && (((type_ == 1i32) && (l == 4i32)) || ((type_ == 28i32) && (l == 16i32)))) {
                    {
                        let mut x: i32 = 0i32;
                        while (x < l) {
                            if ((*(a).wrapping_offset(((at + 10i32) + x) as isize)) != 0) {
                                return ALLOW;
                            }
                            x += 1;
                        }
                    }
                    nulls += 1;
                }
            }
            i += 1;
        }
    }
    return (if (nulls != 0) { LIKELY_BLOCK } else { ALLOW });
}

const OTHER_DNS: i32 = 0;
const CONTROLD_DNS: i32 = 1;
const NEXT_DNS: i32 = 2;
const CD_OPEN: i32 = 3;

const NO_SIGN: i32 = 0;
const NULL_IP: i32 = 1;
const NEXT_PAGE: i32 = 2;
const EMPTY_NEGATIVE: i32 = 3;
const KNOWN_PAGE: i32 = 4;

unsafe fn within_name(mut name_arg: *mut i8, mut base: *mut i8) -> i32 {
    let mut off: i32 = (len(name_arg) - len(base));
    return ((((off >= 0i32) && (!((off != 0)) || (((*(name_arg).wrapping_offset((off - 1i32) as isize)) as i32) == 46i32))) && (same((name_arg).wrapping_offset((off as isize)), base) != 0)) as i32);
}

unsafe fn provider_id(mut e: *mut Endpoint) -> i32 {
    if ((*e).proto == PLAIN) {
        return OTHER_DNS;
    }
    if (((same((&raw mut (*e).host as *mut i8), cstr!("freedns.controld.com")) != 0) && ((same((&raw mut (*e).path as *mut i8), cstr!("/p0")) != 0) || (same((&raw mut (*e).path as *mut i8), cstr!("/p0/")) != 0))) || (same((&raw mut (*e).host as *mut i8), cstr!("p0.freedns.controld.com")) != 0)) {
        return CD_OPEN;
    }
    if (within_name((&raw mut (*e).host as *mut i8), cstr!("dns.nextdns.io")) != 0) {
        return NEXT_DNS;
    }
    if (((within_name((&raw mut (*e).host as *mut i8), cstr!("dns.controld.com")) != 0) || (within_name((&raw mut (*e).host as *mut i8), cstr!("freedns.controld.com")) != 0)) || (within_name((&raw mut (*e).host as *mut i8), cstr!("controld.net")) != 0)) {
        return CONTROLD_DNS;
    }
    return OTHER_DNS;
}

unsafe fn dns_label_text(mut a: *mut u8, mut off: i32, mut end: i32, mut out: *mut i8) -> i32 {
    let mut used: i32 = 0i32;
    let mut jumps: i32 = 0i32;
    let mut bound: i32 = off;
    while (off < end) {
        let mut c: i32 = ((*(a).wrapping_offset(({ let __at = &raw mut off; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) as i32);
        if !((c != 0)) {
            (*(out).wrapping_offset(used as isize)) = 0i8;
            return (((used != 0) && ((jumps != 0) || (off == end))) as i32);
        }
        if ((c & 192i32) == 192i32) {
            if (((off >= end) || (!((jumps != 0)) && ((off + 1i32) != end))) || (({ let __at = &raw mut jumps; let __old = *__at; *__at = __old.wrapping_add(1); *__at }) > 24i32)) {
                return 0i32;
            }
            let mut dst: i32 = (((c & 63i32) << 8i32) | ((*(a).wrapping_offset(off as isize)) as i32));
            if ((dst < 12i32) || (dst >= bound)) {
                return 0i32;
            }
            end = bound;
            ({ let __slot = &raw mut bound; *__slot = ({ let __slot = &raw mut off; *__slot = dst; *__slot }); *__slot });
            continue;
        }
        if (((c > 63i32) || ((off + c) > end)) || (((used + c) + ((used != 0i32) as i32)) > 253i32)) {
            return 0i32;
        }
        if (used != 0) {
            (*(out).wrapping_offset(({ let __at = &raw mut used; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = 46i8;
        }
        {
            let mut i: i32 = 0i32;
            while (i < c) {
                {
                    if !((islabel(((*(a).wrapping_offset(off as isize)) as i8)) != 0)) {
                        return 0i32;
                    }
                    (*(out).wrapping_offset(({ let __at = &raw mut used; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = (lower(((*(a).wrapping_offset(({ let __at = &raw mut off; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) as i32)) as i8);
                }
                i += 1;
            }
        }
    }
    return 0i32;
}

unsafe fn next_page(mut a: *mut u8, mut n: i32, mut q: *mut Question) -> i32 {
    let mut page: *mut i8 = cstr!("blockpage.nextdns.io");
    if (same((&raw mut (*q).name as *mut i8), page) != 0) {
        return 0i32;
    }
    let mut local_current: [i8; 256] = unsafe { core::mem::zeroed::<[i8; 256]>() };
    let mut owner: [i8; 256] = unsafe { core::mem::zeroed::<[i8; 256]>() };
    let mut target: [i8; 256] = unsafe { core::mem::zeroed::<[i8; 256]>() };
    slice((&raw mut local_current as *mut i8), ((256u64 / 1u64) as i32), (&raw mut (*q).name as *mut i8), len((&raw mut (*q).name as *mut i8)));
    let mut k: i32 = (*q).end;
    {
        let mut i: i32 = 0i32;
        while ((i < word((a).wrapping_offset((6isize)))) && (i < 64i32)) {
            {
                let mut at: i32 = skipname(a, n, k);
                if ((at < 0i32) || ((at + 10i32) > n)) {
                    return 0i32;
                }
                let mut end: i32 = ((at + 10i32) + word(((a).wrapping_offset((at as isize))).wrapping_offset((8isize))));
                if (end > n) {
                    return 0i32;
                }
                if ((((word((a).wrapping_offset((at as isize))) == 5i32) && (word(((a).wrapping_offset((at as isize))).wrapping_offset((2isize))) == 1i32)) && (dns_label_text(a, k, at, (&raw mut owner as *mut i8)) != 0)) && (same((&raw mut owner as *mut i8), (&raw mut local_current as *mut i8)) != 0)) {
                    if !((dns_label_text(a, (at + 10i32), end, (&raw mut target as *mut i8)) != 0)) {
                        return 0i32;
                    }
                    if (same((&raw mut target as *mut i8), page) != 0) {
                        return 1i32;
                    }
                    slice((&raw mut local_current as *mut i8), ((256u64 / 1u64) as i32), (&raw mut target as *mut i8), len((&raw mut target as *mut i8)));
                }
                k = end;
            }
            i += 1;
        }
    }
    return 0i32;
}

unsafe fn plain_negative(mut a: *mut u8, mut n: i32, mut k: i32) -> i32 {
    if !((word((a).wrapping_offset((10isize))) != 0)) {
        return ((n == k) as i32);
    }
    if ((((((word((a).wrapping_offset((10isize))) != 1i32) || ((k + 11i32) > n)) || (((*(a).wrapping_offset(k as isize)) as i32) != 0)) || (word(((a).wrapping_offset((k as isize))).wrapping_offset((1isize))) != 41i32)) || (word(((a).wrapping_offset((k as isize))).wrapping_offset((5isize))) != 0)) || (((k + 11i32) + word(((a).wrapping_offset((k as isize))).wrapping_offset((9isize)))) != n)) {
        return 0i32;
    }
    k += 11i32;
    while (k < n) {
        if (((k + 4i32) > n) || (word((a).wrapping_offset((k as isize))) == 15i32)) {
            return 0i32;
        }
        k += (4i32 + word(((a).wrapping_offset((k as isize))).wrapping_offset((2isize))));
    }
    return ((k == n) as i32);
}

unsafe fn classify_answer(mut a: *mut u8, mut n: i32, mut q: *mut Question, mut provider: i32, mut ede: i32, mut sign: *mut i32) -> i32 {
    (*sign) = NO_SIGN;
    if ((((n < 12i32) || ((*q).end < 17i32)) || (n < (*q).end)) || ((((*(a).wrapping_offset(2isize)) as i32) & 2i32) != 0)) {
        return ALLOW;
    }
    let mut reason: i32 = block_reason(a, n, (*q).end, ede);
    if (reason == DNS_BLOCK) {
        return reason;
    }
    if (provider == CD_OPEN) {
        return ALLOW;
    }
    let mut code: i32 = (((*(a).wrapping_offset(3isize)) as i32) & 15i32);
    if (((provider == NEXT_DNS) && !((code != 0))) && (next_page(a, n, q) != 0)) {
        (*sign) = NEXT_PAGE;
        return DNS_BLOCK;
    }
    if (reason == LIKELY_BLOCK) {
        (*sign) = NULL_IP;
    }
    if ((((((((provider == CONTROLD_DNS) && ((code == 3i32) || (code == 5i32))) && !(((((*(a).wrapping_offset(2isize)) as i32) & 4i32) != 0))) && !(((((*(a).wrapping_offset(3isize)) as i32) & 32i32) != 0))) && !((word((a).wrapping_offset((6isize))) != 0))) && !((word((a).wrapping_offset((8isize))) != 0))) && (plain_negative(a, n, (*q).end) != 0)) && ((((*q).type_ == 1i32) || ((*q).type_ == 28i32)) || ((*q).type_ == 65i32))) {
        let mut s: *mut i8 = (&raw mut (*q).name as *mut i8);
        while ((((*s) as i32) != 0) && (((*s) as i32) != 46i32)) {
            s = s.wrapping_add(1);
        }
        let mut reserved: [*mut i8; 9] = [cstr!("arpa"), cstr!("local"), cstr!("localhost"), cstr!("invalid"), cstr!("test"), cstr!("lan"), cstr!("internal"), cstr!("home"), cstr!("example")];
        if !(((*s) != 0)) {
            return ALLOW;
        }
        {
            let mut i: i32 = 0i32;
            while (i < ((72u64 / 8u64) as i32)) {
                if (within_name((&raw mut (*q).name as *mut i8), reserved[i as usize]) != 0) {
                    return ALLOW;
                }
                i += 1;
            }
        }
        (*sign) = EMPTY_NEGATIVE;
        return LIKELY_BLOCK;
    }
    return reason;
}

const ALL_BLOCKS: i32 = 0;
const PRIMARY_FILTER: i32 = 1;
const LOCAL_FILTER: i32 = 2;
const OTHER_FILTER: i32 = 3;
const CONFIRMED_FILTER: i32 = 4;
const LIKELY_FILTER: i32 = 5;
const FILTERS: i32 = 6;

unsafe fn rank_event(mut rank: *mut Ranking, mut dest: i32, mut reason: i32, mut company: i32, mut delta: i32) {
    if (reason == ALLOW) {
        return ;
    }
    {
        let mut t: i32 = 0i32;
        while (t < FILTERS) {
            {
                if ((((((t == PRIMARY_FILTER) && (dest != 0i32)) || ((t == LOCAL_FILTER) && (dest >= 0i32))) || ((t == OTHER_FILTER) && (dest <= 0i32))) || ((t == CONFIRMED_FILTER) && (reason == LIKELY_BLOCK))) || ((t == LIKELY_FILTER) && (reason != LIKELY_BLOCK))) {
                    t += 1;
                    continue;
                }
                let mut r: *mut Ranking = (rank).wrapping_offset((t as isize));
                (*r).total += delta;
                if (reason == LIKELY_BLOCK) {
                    (*r).possible += delta;
                }
                if !((company != 0)) {
                    (*r).unknown += delta;
                }
                (*r).company[company as usize] += delta;
                (*r).nation[g_owners[company as usize].country as usize] += delta;
            }
            t += 1;
        }
    }
}

unsafe fn top_items(mut counts: *mut i32, mut size_arg: i32, mut out: *mut i32, mut limit: i32) -> i32 {
    let mut n: i32 = 0i32;
    {
        let mut i: i32 = 1i32;
        while (i < size_arg) {
            if ((*(counts).wrapping_offset(i as isize)) > 0i32) {
                let mut j: i32 = n;
                while ((j > 0i32) && ((*(counts).wrapping_offset(i as isize)) > (*(counts).wrapping_offset((*(out).wrapping_offset((j - 1i32) as isize)) as isize)))) {
                    if (j < limit) {
                        (*(out).wrapping_offset(j as isize)) = (*(out).wrapping_offset((j - 1i32) as isize));
                    }
                    j -= 1;
                }
                if (j < limit) {
                    (*(out).wrapping_offset(j as isize)) = i;
                    if (n < limit) {
                        n += 1;
                    }
                }
            }
            i += 1;
        }
    }
    return n;
}
