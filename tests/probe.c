#include <stdio.h>
#include <stdlib.h>
#include <signal.h>
#include "../src/dns.h"
#include "../src/net.h"
#include "../src/server.h"
#include "../src/check.h"
static void log_result(Result *r){printf("%s %d %d %d %s block=%d\n",r->name,r->code,r->backup,r->type,r->ip,r->block);fflush(stdout);}
int main(int argc,char **argv){
    signal(SIGPIPE,SIG_IGN);
    int line=selftest(); if(line){fprintf(stderr,"selftest failed line %d\n",line);return 1;}
    if(argc==1){puts("offline: OK");return 0;}
    if(argc==4){
        static Plan policy;byte q[400],a[MAXMSG];Result result;
        policy.mode=1;policy.cache=1;
        if(!endpoint(&policy.primary,argv[1],"127.0.0.1"))return 6;
        // The only destination allowed in this mode is a local test fixture.
        // Use an alternate rule in an offline test with forwarding suspended.
        if(rules(&policy,"google example.org"))return 7;
        int n=makequery(q,"example.org",1,0);
        trafficPaused=1;
        if(resolve(&policy,q,n,a,1,&result)!=n || result.code!=-2 || result.dest!=0)return 8;
        if(rules(&policy,""))return 9;
        trafficPaused=0;
        u64 start=now();int hits=0;
        for(int i=0;i<atoi(argv[2]);i++){
            put(q,i);
            int m=resolve(&policy,q,n,a,1,&result);
            if(m!=n+16 || word(a)!=i || result.code || result.dest || !same(result.ip,"192.0.2.17"))return 10;
            if(readttl(a+n+6)>(u32)atoi(argv[3]))return 11;
            hits+=result.cached;
        }
        policy.mode=2;
        if(resolve(&policy,q,n,a,1,&result)!=n || result.code!=-2 || result.cached)return 12;
        printf("requests=%d hits=%d elapsed_ms=%llu\n",atoi(argv[2]),hits,(unsigned long long)(now()-start));
        return 0;
    }
    if(argc!=6)return 2;
    static Plan plan; if(!endpoint(&plan.primary,argv[1],argv[2])||rules(&plan,"- denied.example"))return 3;
    int port=atoi(argv[3]),tcp=atoi(argv[4]);
    Sock s=local_socket(atoi(argv[5]),tcp,port);
    if(s==BAD)return 4;
    puts("ready");fflush(stdout);
    Job job;
    if(!next_job(s,tcp,&job))return 5;
    handle(&job,&plan,log_result);
    STOP(s);
    return 0;
}
