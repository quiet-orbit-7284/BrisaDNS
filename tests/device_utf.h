// Local test substitutes for Windows UTF-8 conversion on little-endian Linux.
#include <iconv.h>
static int device_transcode(const char *from,const char *to,const void *in,size_t size,void *out,size_t room){
    iconv_t cd=iconv_open(to,from);
    assert(cd!=(iconv_t)-1);
    char *s=(char*)in,*dest=out;size_t left=room;
    int ok=iconv(cd,&s,&size,&dest,&left)!=(size_t)-1 && !size;
    iconv_close(cd);
    return ok?(int)(room-left):0;
}
static int mock_encode(const W *s,char *out,int room){
    size_t n=0;while(s[n])n++;
    return device_transcode("UTF-16LE","UTF-8",s,(n+1)*2,out,room);
}
static int mock_decode(const char *s,W *out,int room){
    return device_transcode("UTF-8","UTF-16LE",s,strlen(s)+1,out,room*2)/2;
}
