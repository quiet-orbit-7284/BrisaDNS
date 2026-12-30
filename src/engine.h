// One network thread per listener, bounded concurrent requests.
// Live changes replace only primary under the exclusive reply lock.
#define MAXWORKERS 48
#include "history.h"
static struct {
    Plan plan;
    struct Listener {Sock s;H thread;int tcp;} sockets[4];
    int stop,busy,broken;
} engine;
static U worker(void *arg){
    Job *j=arg;handle(j,&engine.plan,log_result);
    HeapFree(GetProcessHeap(),0,j);
    __atomic_sub_fetch(&engine.busy,1,__ATOMIC_SEQ_CST);
    return 0;
}
static U listener(void *arg){
    struct Listener *l=arg;
    while(!__atomic_load_n(&engine.stop,__ATOMIC_ACQUIRE)){
        Set rd={1,{l->s}};int tv[2]={0,150000};
        int rc=select(0,&rd,0,0,tv);
        if(rc<0){__atomic_store_n(&engine.broken,1,__ATOMIC_RELEASE);break;}
        if(!rc)continue;
        Job *j=HeapAlloc(GetProcessHeap(),8,sizeof(Job));
        if(!j){Sleep(50);continue;}
        if(next_job(l->s,l->tcp,j)){
            if(__atomic_add_fetch(&engine.busy,1,__ATOMIC_SEQ_CST)<=MAXWORKERS){
                H h=thread(worker,j);
                if(h){CloseHandle(h);continue;}
            }
            __atomic_sub_fetch(&engine.busy,1,__ATOMIC_SEQ_CST);
            if(j->tcp)STOP(j->fd);
        }
        HeapFree(GetProcessHeap(),0,j);
    }
    return 0;
}
static void stop_engine(void){__atomic_store_n(&engine.stop,1,__ATOMIC_RELEASE);}
static int drained(void){
    for(int i=0;i<4;i++){
        struct Listener *l=engine.sockets+i;
        if(l->thread && WaitForSingleObject(l->thread,0)!=0)return 0;
    }
    if(__atomic_load_n(&engine.busy,__ATOMIC_ACQUIRE))return 0;
    for(int i=0;i<4;i++){
        struct Listener *l=engine.sockets+i;
        if(l->thread)CloseHandle(l->thread);
        if(l->s!=BAD)STOP(l->s);
        l->s=BAD;l->thread=0;
    }
    flush_cache();return 1;
}
static int start_engine(int mask,int port){
    engine.stop=engine.broken=0;flush_cache();
    for(int i=0;i<4;i++)engine.sockets[i].s=BAD;
    for(int i=0;i<4;i++)if(mask&(1<<(i/2))){
        struct Listener *l=engine.sockets+i;
        l->tcp=i%2;l->s=local_socket(i/2,l->tcp,port);
        if(l->s==BAD)return 0;
    }
    for(int i=0;i<4;i++){
        struct Listener *l=engine.sockets+i;
        if(l->s!=BAD && !(l->thread=thread(listener,l)))return 0;
    }
    return 1;
}
// Check both ingress transports on every selected loopback address before
// the user is asked for UAC elevation. The probe never reaches the network.
static int loopcheck(int mask,int port){
    byte q[320],a[MAXMSG];Question f;
    int n=makequery(q,"probe.brisa.invalid",1,0xb215);
    if(!question(q,n,&f))return 0;
    for(int family=0;family<2;family++)if(mask&(1<<family)){
        Endpoint local={.proto=PLAIN,.port=port};
        COPY(local.ip[0],family?"::1":"127.0.0.1");
        for(int tcp=0;tcp<2;tcp++){
            int m=exchange(&local,0,q,n,a,tcp);
            if(!answer(q,&f,a,m) || (a[3]&15)!=3 || (a[2]&2))return 0;
        }
    }
    return 1;
}
