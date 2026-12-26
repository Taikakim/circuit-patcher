// Opens a built CLAP under X11 as hosts do it and says how often the window stayed empty. Only the first opening in a process ever failed, so
// run it many times with rounds = 1. order: 0 parent shown first, 1 parent shown after the plugin, 2 shown, hidden, shown; delay in ms between them.
//   gcc -I<clap 1.2>/include -o blank window_first_open.c -ldl -lX11 && ./blank circuit_clap.clap in.state /dev/null x order delay rounds
#include <clap/clap.h>
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <dlfcn.h>
#include <poll.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
static volatile int cb; static Display*D; static Window W; static int fds[8],nfd; static clap_id tid[8]; static uint32_t tms[8]; static int nt;
static void rc(const clap_host_t*h){cb=1;} static void no(const clap_host_t*h){}
static bool rs(const clap_host_t*h,uint32_t w,uint32_t t){printf("  host: resize to %u x %u\n",w,t);XResizeWindow(D,W,w,t);XSync(D,0);return true;}
static void gc(const clap_host_t*h,bool b){} static bool yes(const clap_host_t*h){return true;}
static const clap_host_gui_t hg={no,rs,yes,yes,gc};
static bool fr(const clap_host_t*h,int f,clap_posix_fd_flags_t g){fds[nfd++]=f;return true;} static bool fm(const clap_host_t*h,int f,clap_posix_fd_flags_t g){return true;}
static bool fu(const clap_host_t*h,int f){for(int i=0;i<nfd;i++)if(fds[i]==f){fds[i]=fds[--nfd];return true;}return false;}
static const clap_host_posix_fd_support_t hf={fr,fm,fu};
static bool tr(const clap_host_t*h,uint32_t ms,clap_id*i){tms[nt]=ms;tid[nt]=nt+1;*i=++nt;return true;} static bool tu(const clap_host_t*h,clap_id i){for(int k=0;k<nt;k++)if(tid[k]==i)tid[k]=0;return true;}
static const clap_host_timer_support_t ht={tr,tu};
static const void*gx(const clap_host_t*h,const char*i){return !strcmp(i,CLAP_EXT_GUI)?(void*)&hg:!strcmp(i,CLAP_EXT_POSIX_FD_SUPPORT)?(void*)&hf:!strcmp(i,CLAP_EXT_TIMER_SUPPORT)?(void*)&ht:0;}
static const clap_host_t host={CLAP_VERSION_INIT,0,"g","g","","1",gx,no,no,rc};
static int64_t wr(const clap_ostream_t*s,const void*b,uint64_t n){return fwrite(b,1,n,(FILE*)s->ctx);} static int64_t rd(const clap_istream_t*s,void*b,uint64_t n){return fread(b,1,n,(FILE*)s->ctx);}
int main(int c,char**v){
 D=XOpenDisplay(0); void*d=dlopen(v[1],RTLD_NOW);const clap_plugin_entry_t*e=dlsym(d,"clap_entry");e->init(v[1]);
 const clap_plugin_factory_t*f=e->get_factory(CLAP_PLUGIN_FACTORY_ID);const clap_plugin_t*p=f->create_plugin(f,&host,f->get_plugin_descriptor(f,0)->id);p->init(p);
 const clap_plugin_state_t*st=p->get_extension(p,CLAP_EXT_STATE);FILE*i=fopen(v[2],"rb");clap_istream_t s={i,rd};st->load(p,&s);
 const clap_plugin_gui_t*g=p->get_extension(p,CLAP_EXT_GUI);const clap_plugin_posix_fd_support_t*pf=p->get_extension(p,CLAP_EXT_POSIX_FD_SUPPORT);const clap_plugin_timer_support_t*pt=p->get_extension(p,CLAP_EXT_TIMER_SUPPORT);

 int order=atoi(v[5]), delay=atoi(v[6]), rounds=atoi(v[7]), blank=0;
 for(int n=0;n<rounds;n++){ uint32_t w=0,h=0; g->create(p,CLAP_WINDOW_API_X11,false); g->get_size(p,&w,&h);
  W=XCreateSimpleWindow(D,DefaultRootWindow(D),50,50,w,h,0,0,0xff00ff);XStoreName(D,W,"plugin test, closes by itself");XSelectInput(D,W,StructureNotifyMask);
  clap_window_t cw={CLAP_WINDOW_API_X11};cw.x11=W;
  if(order==0){XMapWindow(D,W);XSync(D,0);usleep(delay*1000);}
  XSync(D,0); g->set_parent(p,&cw); g->show(p);
  if(order==1){usleep(delay*1000);XMapWindow(D,W);XSync(D,0);}
  if(order==2){XMapWindow(D,W);XSync(D,0);usleep(delay*1000);XUnmapWindow(D,W);XSync(D,0);usleep(delay*1000);XMapWindow(D,W);XSync(D,0);}
  for(int k=0;k<120;k++){ struct pollfd q[8];for(int j=0;j<nfd;j++)q[j]=(struct pollfd){fds[j],POLLIN,0};int m=nfd;poll(q,m,10);if(!m)usleep(10000);for(int j=0;j<m;j++)if(q[j].revents&&pf)pf->on_fd(p,q[j].fd,CLAP_POSIX_FD_READ);
   for(int j=0;j<nt;j++)if(tid[j]&&pt)pt->on_timer(p,tid[j]); if(cb){cb=0;p->on_main_thread(p);} while(XPending(D)){XEvent x;XNextEvent(D,&x);}}
  {XImage*im=XGetImage(D,W,0,0,w,h,AllPlanes,ZPixmap);int seen=0,first=1;unsigned long c0=0;if(im){for(int y=2;y<(int)h;y+=7)for(int x=2;x<(int)w;x+=7){unsigned long c=XGetPixel(im,x,y)&0xffffff;if(first){c0=c;first=0;}else if(c!=c0)seen++;}XDestroyImage(im);}
   if(!seen){blank++;} printf("%s%06lx ",seen?"ok ":"BLANK ",c0);fflush(stdout);}
  g->destroy(p);XDestroyWindow(D,W);XSync(D,0); }
 printf("\norder %d delay %d: %d of %d blank\n",order,delay,blank,rounds);
 FILE*u=fopen(v[3],"wb");clap_ostream_t o={u,wr};st->save(p,&o);fclose(u);p->destroy(p);return 0;}
