#include "game_ipv4.h"
// One shared lock per DNS question, never for a whole TCP connection.
// While switching, finish the old replies before admitting new questions.
#ifdef _WIN32
static H replyLock;
static int switchingGate;
static void begin_reply(void){
    for(;;){
        while(__atomic_load_n(&switchingGate,__ATOMIC_ACQUIRE))Sleep(3);
        AcquireSRWLockShared(&replyLock);
        if(!__atomic_load_n(&switchingGate,__ATOMIC_ACQUIRE))return;
        ReleaseSRWLockShared(&replyLock);
    }
}
static void end_reply(void){ReleaseSRWLockShared(&replyLock);}
#else
static void begin_reply(void){}
static void end_reply(void){}
#endif
typedef struct {Sock fd;Address addr;AddrLen size;int n,tcp;byte q[MAXQ];} Job;
static void handle(Job *job,const Plan *p,void (*log_result)(Result *)){
    byte ans[MAXMSG];Result r;
    if(!job->tcp){
        begin_reply();
        int m=client_resolve(p,job->q,job->n,ans,0,&r);
        if(m>0){
            sendto(job->fd,ans,m,0,(const void*)&job->addr,job->size);
            log_result(&r);
        }
        end_reply();return;
    }
    Sock s=job->fd;
    if(deadline(s,3000)){
        for(int i=0;i<32;i++){
            byte prefix[2];
            if(!receive(s,prefix,2))break;
            int n=word(prefix); if(n<17 || n>MAXQ || !receive(s,job->q,n))break;
            begin_reply();
            int m=client_resolve(p,job->q,n,ans,1,&r);
            if(!m){end_reply();break;}
            put(prefix,m);log_result(&r);
            int ok=sendall(s,prefix,2) && sendall(s,ans,m);
            end_reply();if(!ok)break;
        }
    }
    STOP(s);
}
static int next_job(Sock s,int tcp,Job *job){
    job->tcp=tcp;job->size=sizeof job->addr;
    if(tcp){
        job->fd=accept(s,(void*)&job->addr,&job->size);
        return job->fd!=BAD;
    }
    job->fd=s;job->n=recvfrom(s,job->q,MAXQ,0,(void*)&job->addr,&job->size);
    return job->n>0;
}
