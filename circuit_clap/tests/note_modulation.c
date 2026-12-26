// Plays a built CLAP as a host that modulates single notes: is every macro marked for it, how many voices are reported, does the modulation of one note
// reach that note only, and does the plugin say when a note is over?
//   gcc -I<clap 1.2>/include -o n note_modulation.c -ldl -lm && ./n circuit_clap.clap four_voices.state <macro, from 0>
#include <clap/clap.h>
#include <dlfcn.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static void no(const clap_host_t*h){} static const void*gx(const clap_host_t*h,const char*i){return 0;}
static const clap_host_t host={CLAP_VERSION_INIT,0,"n","n","","1",gx,no,no,no};
static int64_t rd(const clap_istream_t*s,void*b,uint64_t n){return fread(b,1,n,(FILE*)s->ctx);}
typedef union{clap_event_header_t h;clap_event_note_t n;clap_event_param_mod_t m;} ev; static ev in[8]; static uint32_t nin;
static uint32_t sz(const clap_input_events_t*l){return nin;} static const clap_event_header_t*gt(const clap_input_events_t*l,uint32_t i){return &in[i].h;}
static int ended[8],nend; static bool push(const clap_output_events_t*l,const clap_event_header_t*h){if(h->type==CLAP_EVENT_NOTE_END&&nend<8)ended[nend++]=((const clap_event_note_t*)h)->note_id;return true;}
static void note(int type,int id,int key){in[nin++].n=(clap_event_note_t){{sizeof(clap_event_note_t),0,CLAP_CORE_EVENT_SPACE_ID,type,0},id,0,0,key,0.5};}
static void mod(clap_id p,int id,double by){in[nin++].m=(clap_event_param_mod_t){{sizeof(clap_event_param_mod_t),0,CLAP_CORE_EVENT_SPACE_ID,CLAP_EVENT_PARAM_MOD,0},p,0,id,-1,-1,-1,by};}
#define N 256
int main(int c,char**v){
 void*d=dlopen(v[1],RTLD_NOW);if(!d){puts(dlerror());return 2;}const clap_plugin_entry_t*e=dlsym(d,"clap_entry");e->init(v[1]);const clap_plugin_factory_t*f=e->get_factory(CLAP_PLUGIN_FACTORY_ID);
 static float y[6][200*N];int bad=0;double apart=0;clap_id id=0;
 // 0: note A; 1: A moved; 2: note B; 3: both, A moved; 4: nothing; 5: A, moved for all notes instead
 for(int run=0;run<6;run++){
  const clap_plugin_t*p=f->create_plugin(f,&host,f->get_plugin_descriptor(f,0)->id);p->init(p);
  FILE*i=fopen(v[2],"rb");clap_istream_t s={i,rd};if(!((const clap_plugin_state_t*)p->get_extension(p,CLAP_EXT_STATE))->load(p,&s)){puts("state not loaded");return 2;}fclose(i);
  p->activate(p,48000,1,N);p->start_processing(p);
  if(!run){const clap_plugin_params_t*pa=p->get_extension(p,CLAP_EXT_PARAMS);int per=0,m=0,want=atoi(v[3]);for(uint32_t k=0;k<pa->count(p);k++){clap_param_info_t q;pa->get_info(p,k,&q);if(q.flags&CLAP_PARAM_IS_MODULATABLE_PER_NOTE_ID){per++;if(m++==want){id=q.id;printf("moving [%s]\n",q.name);}}}
   clap_voice_info_t vi={0};const clap_plugin_voice_info_t*x=p->get_extension(p,CLAP_EXT_VOICE_INFO);if(x)x->get(p,&vi);printf("%d parameters per note, %u of %u voices\n",per,vi.voice_count,vi.voice_capacity);bad|=per!=64||vi.voice_count!=4;}
  float r[N];float*ch[2]={0,r};int b;nend=0;
  for(b=0;b<200+2000;b++){
   nin=0;if(b==1){if(run!=2&&run!=4)note(CLAP_EVENT_NOTE_ON,100,40);if(run==2||run==3)note(CLAP_EVENT_NOTE_ON,101,47);if(run==1||run==3)mod(id,100,0.4);if(run==5)mod(id,-1,0.4);}
   if(b==150){if(run!=2&&run!=4)note(CLAP_EVENT_NOTE_OFF,100,40);if(run==2||run==3)note(CLAP_EVENT_NOTE_OFF,101,47);}
   ch[0]=b<200?y[run]+b*N:r;float r2[N];ch[1]=r2;clap_audio_buffer_t o={ch,0,2,0,0};clap_input_events_t ie={0,sz,gt};clap_output_events_t oe={0,push};clap_process_t q={b*N,N,0,0,&o,0,1,&ie,&oe};p->process(p,&q);if(b<200)for(int i=0;i<N;i++)apart=fmax(apart,fabs(ch[0][i]-r2[i]));
   if(b==199&&nend){printf("run %d: a note ended while it could be heard\n",run);bad=1;} if(b>=200&&(run!=3||nend==2))break;}
  if(run==3){printf("ended after %.1f s: %d notes (%d, %d)\n",b*N/48000.0,nend,ended[0],ended[1]);bad|=nend!=2||ended[0]+ended[1]!=201;}
  p->stop_processing(p);p->deactivate(p);p->destroy(p);}
 printf("left and right differ by up to %.3f\n",apart); // 0 without stereo copies
 double off[3]={0},all=0;for(int i=0;i<200*N;i++){double A=y[1][i],s=A+y[2][i]-y[4][i];all+=A*A;off[0]+=pow(A-y[0][i],2);off[1]+=pow(y[3][i]-s,2);off[2]+=pow(A-y[5][i],2);}
 for(int k=0;k<3;k++)off[k]=sqrt(off[k]/all);
 printf("moved note differs from the plain one by %.3f; two notes with one moved from the two alone by %.1e; one note moved from all moved by %.1e\n",off[0],off[1],off[2]);
 bad|=!(off[0]>0.1)||!(off[1]<0.01)||!(off[2]<0.01);puts(bad?"WRONG":"right");return bad;}
