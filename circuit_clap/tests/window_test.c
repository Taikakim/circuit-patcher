// Opens the real window of a built CLAP three times under X11, resizes it as a host would, and prints the sizes: the plugin's window must
// always be as large as the size it told the host. The window tests feed egui directly and never see this layer.
//   gcc -I<clap 1.2>/include -o g window_test.c -ldl -lX11 && ./g circuit_clap.clap in.state out.state picture   (pictures need ImageMagick)
#include <clap/clap.h>
#include <X11/Xlib.h>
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
 for(int n=0;n<3;n++){ uint32_t w=0,h=0; printf("open %d: create %d\n",n,g->create(p,CLAP_WINDOW_API_X11,false)); g->get_size(p,&w,&h); printf("  before: %u x %u resizable %d\n",w,h,g->can_resize(p));
  W=XCreateSimpleWindow(D,DefaultRootWindow(D),50,50,w,h,0,0,0);XStoreName(D,W,"plugin test, closes by itself");XSelectInput(D,W,StructureNotifyMask);XMapWindow(D,W);XSync(D,0);
  clap_window_t cw={CLAP_WINDOW_API_X11};cw.x11=W;printf("  parent %d",g->set_parent(p,&cw));printf(" show %d\n",g->show(p));
  for(int k=0;k<150;k++){ struct pollfd q[8];for(int j=0;j<nfd;j++)q[j]=(struct pollfd){fds[j],POLLIN,0};int m=nfd;poll(q,m,10);for(int j=0;j<m;j++)if(q[j].revents&&pf)pf->on_fd(p,q[j].fd,CLAP_POSIX_FD_READ);
   for(int j=0;j<nt;j++)if(tid[j]&&pt)pt->on_timer(p,tid[j]); if(cb){cb=0;p->on_main_thread(p);} while(XPending(D)){XEvent x;XNextEvent(D,&x);}
   if(n==1&&k==60){uint32_t a=1400,b=900;bool ok=g->adjust_size&&g->adjust_size(p,&a,&b);printf("  host drags to %u x %u: %d %d\n",a,b,ok,g->set_size(p,a,b));XResizeWindow(D,W,a,b);XSync(D,0);}
   if(k==140){char z[300];Window r,pa,*ch;unsigned nc;XQueryTree(D,W,&r,&pa,&ch,&nc);if(nc){XWindowAttributes A;XGetWindowAttributes(D,ch[0],&A);printf("  child window %d x %d\n",A.width,A.height);}snprintf(z,300,"import -window 0x%lx %s_%d.png",W,v[4],n);system(z);} }
  g->get_size(p,&w,&h);printf("  after: %u x %u\n",w,h);g->destroy(p);XDestroyWindow(D,W);XSync(D,0); }
 FILE*u=fopen(v[3],"wb");clap_ostream_t o={u,wr};st->save(p,&o);fclose(u);p->destroy(p);return 0;}
