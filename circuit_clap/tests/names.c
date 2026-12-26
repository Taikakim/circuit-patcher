// A host that, like some, reads the parameters' names once and again only when told that everything is outdated. Loads states while the plugin runs and
// prints which names it then knows. Fails if it knows wrong ones, or if it is told so while the plugin is active, where that is forbidden.
//   gcc -I<clap 1.2>/include -o n names.c -ldl && ./n circuit_clap.clap plugin-number a.state b.state ...
#include <clap/clap.h>
#include <dlfcn.h>
#include <stdio.h>
#include <string.h>
static int cb,restart,active,all,bad; static const clap_plugin_t*P; static const clap_plugin_params_t*pa; static char known[512][256];
static void rc(const clap_host_t*h){cb=1;} static void rr(const clap_host_t*h){restart=1;} static void no(const clap_host_t*h){}
static void look(void){for(uint32_t i=0;i<pa->count(P)&&i<512;i++){clap_param_info_t q;pa->get_info(P,i,&q);strcpy(known[i],q.name);}}
static void rsc(const clap_host_t*h,clap_param_rescan_flags f){if(f&CLAP_PARAM_RESCAN_ALL){all++;if(active){puts("FORBIDDEN: everything outdated while active");bad=1;}look();}} static void cl(const clap_host_t*h,clap_id i,clap_param_clear_flags f){}
static const clap_host_params_t hp={rsc,cl,no}; static const void*gx(const clap_host_t*h,const char*i){return strcmp(i,CLAP_EXT_PARAMS)?0:&hp;}
static const clap_host_t host={CLAP_VERSION_INIT,0,"n","n","","1",gx,rr,no,rc};
static int64_t rd(const clap_istream_t*s,void*b,uint64_t n){return fread(b,1,n,(FILE*)s->ctx);}
static void on(void){P->activate(P,48000,1,256);active=1;} static void off(void){P->deactivate(P);active=0;}
static void settle(void){for(int k=0;k<5;k++){if(cb){cb=0;P->on_main_thread(P);}if(restart){restart=0;puts("  restarted");off();on();}}}
int main(int c,char**v){int n;sscanf(v[2],"%d",&n);void*d=dlopen(v[1],RTLD_NOW);const clap_plugin_entry_t*e=dlsym(d,"clap_entry");e->init(v[1]);const clap_plugin_factory_t*f=e->get_factory(CLAP_PLUGIN_FACTORY_ID);
 P=f->create_plugin(f,&host,f->get_plugin_descriptor(f,n)->id);P->init(P);pa=P->get_extension(P,CLAP_EXT_PARAMS);look();on();settle();const clap_plugin_state_t*st=P->get_extension(P,CLAP_EXT_STATE);
 for(int a=2;a<c;a++){if(a>2){FILE*i=fopen(v[a],"rb");clap_istream_t s={i,rd};st->load(P,&s);fclose(i);}settle();int wrong=0;for(uint32_t i=0;i<pa->count(P)&&i<512;i++){clap_param_info_t q;pa->get_info(P,i,&q);wrong+=strcmp(known[i],q.name)!=0;}
  printf("%s: the host knows [%s] [%s] [%s], %d wrong\n",a>2?v[a]:"fresh",known[0],known[1],known[2],wrong);bad|=wrong>0;}
 printf("told %d times that everything is outdated\n%s\n",all,bad?"FAILED":"ok");off();P->destroy(P);return bad;}
