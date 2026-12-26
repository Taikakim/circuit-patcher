// Opens the real window of a built CLAP under X11 as a host with a menu of its own, clicks in it, and prints what the plugin asked for: the names of the
// parameters, whether they are announced again after loading, whether menu calls come on the main thread. One picture after each click.
//   gcc -I<clap 1.2>/include -o m host_menu.c -ldl -lX11 -lpthread && ./m circuit_clap.clap in.state out.state picture x,y,button ...   (3 = right)
#include <clap/clap.h>
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <pthread.h>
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
static pthread_t me; static bool mt(const clap_host_t*h){return pthread_equal(me,pthread_self());} static bool at_(const clap_host_t*h){return false;} static const clap_host_thread_check_t hc={mt,at_};
static const clap_plugin_t*P; static const clap_plugin_params_t*pa; static void names(const char*w){printf("%s:",w);for(int i=0;i<16;i++){clap_param_info_t q;pa->get_info(P,i,&q);char t[99]="";double x;pa->get_value(P,q.id,&x);pa->value_to_text(P,q.id,x,t,99);printf(" [%s = %s]",q.name,t);}puts("");}
static void rsc(const clap_host_t*h,clap_param_rescan_flags f){printf("rescan flags %u, main thread %d\n",f,mt(h));if(f&CLAP_PARAM_RESCAN_INFO)names("  names now");fflush(stdout);} static void cl(const clap_host_t*h,clap_id i,clap_param_clear_flags f){}
static const clap_host_params_t hp={rsc,cl,no};
static bool pop(const clap_host_t*h,const clap_context_menu_target_t*t,const clap_context_menu_builder_t*b){printf("menu asked: kind %u id %u, main thread %d\n",t->kind,t->id,mt(h));fflush(stdout);
 clap_context_menu_entry_t a={"Show automation",true,7},l={"Learn controller",true,9},x={"Not now",false,10},s1={"Knob 1",true,8}; clap_context_menu_submenu_t s={"Map to",true}; clap_context_menu_check_entry_t k={"Follow",true,true,11};
 b->add_item(b,CLAP_CONTEXT_MENU_ITEM_ENTRY,&a);b->add_item(b,CLAP_CONTEXT_MENU_ITEM_ENTRY,&x);b->add_item(b,CLAP_CONTEXT_MENU_ITEM_CHECK_ENTRY,&k);b->add_item(b,CLAP_CONTEXT_MENU_ITEM_SEPARATOR,0);b->add_item(b,CLAP_CONTEXT_MENU_ITEM_BEGIN_SUBMENU,&s);b->add_item(b,CLAP_CONTEXT_MENU_ITEM_ENTRY,&s1);b->add_item(b,CLAP_CONTEXT_MENU_ITEM_END_SUBMENU,0);return b->add_item(b,CLAP_CONTEXT_MENU_ITEM_ENTRY,&l);}
static bool per(const clap_host_t*h,const clap_context_menu_target_t*t,clap_id a){printf("menu chosen: %u for id %u, main thread %d\n",a,t->id,mt(h));fflush(stdout);return true;} static bool cp(const clap_host_t*h){return false;} static bool pu(const clap_host_t*h,const clap_context_menu_target_t*t,int32_t s,int32_t x,int32_t y){return false;}
static const clap_host_context_menu_t hm={pop,per,cp,pu};
static void mouse(int type,int x,int y,int b){Window r,pw,*ch=0;unsigned n=0;XQueryTree(D,W,&r,&pw,&ch,&n);if(!n){puts("no child");return;}XEvent e;memset(&e,0,sizeof e);Window t=ch[n-1];
 if(type==MotionNotify){e.xmotion=(XMotionEvent){.type=type,.display=D,.window=t,.root=r,.x=x,.y=y,.x_root=50+x,.y_root=20+y,.same_screen=1,.time=1};}else{e.xbutton=(XButtonEvent){.type=type,.display=D,.window=t,.root=r,.x=x,.y=y,.x_root=50+x,.y_root=20+y,.button=b,.same_screen=1,.time=1};}
 XSendEvent(D,t,False,0,&e);XSync(D,0);XFree(ch);}
static const void*gx(const clap_host_t*h,const char*i){return !strcmp(i,CLAP_EXT_GUI)?(void*)&hg:!strcmp(i,CLAP_EXT_POSIX_FD_SUPPORT)?(void*)&hf:!strcmp(i,CLAP_EXT_TIMER_SUPPORT)?(void*)&ht:!strcmp(i,CLAP_EXT_PARAMS)?(void*)&hp:!strcmp(i,CLAP_EXT_CONTEXT_MENU)?(void*)&hm:!strcmp(i,CLAP_EXT_THREAD_CHECK)?(void*)&hc:0;}
static const clap_host_t host={CLAP_VERSION_INIT,0,"g","g","","1",gx,no,no,rc};
static int64_t wr(const clap_ostream_t*s,const void*b,uint64_t n){return fwrite(b,1,n,(FILE*)s->ctx);} static int64_t rd(const clap_istream_t*s,void*b,uint64_t n){return fread(b,1,n,(FILE*)s->ctx);}
int main(int c,char**v){
 me=pthread_self();
 D=XOpenDisplay(0); void*d=dlopen(v[1],RTLD_NOW);const clap_plugin_entry_t*e=dlsym(d,"clap_entry");e->init(v[1]);
 const clap_plugin_factory_t*f=e->get_factory(CLAP_PLUGIN_FACTORY_ID);const clap_plugin_t*p=f->create_plugin(f,&host,f->get_plugin_descriptor(f,0)->id);p->init(p); P=p;pa=p->get_extension(p,CLAP_EXT_PARAMS); names("fresh");
 const clap_plugin_state_t*st=p->get_extension(p,CLAP_EXT_STATE);FILE*i=fopen(v[2],"rb");clap_istream_t s={i,rd};st->load(p,&s);
 const clap_plugin_gui_t*g=p->get_extension(p,CLAP_EXT_GUI);const clap_plugin_posix_fd_support_t*pf=p->get_extension(p,CLAP_EXT_POSIX_FD_SUPPORT);const clap_plugin_timer_support_t*pt=p->get_extension(p,CLAP_EXT_TIMER_SUPPORT);

 P=p;pa=p->get_extension(p,CLAP_EXT_PARAMS); names("before opening");
 uint32_t w=0,h=0; g->create(p,CLAP_WINDOW_API_X11,false); g->get_size(p,&w,&h); printf("window %u x %u\n",w,h);
 XSetWindowAttributes sa={.override_redirect=1,.event_mask=StructureNotifyMask}; W=XCreateWindow(D,DefaultRootWindow(D),50,20,w,h,0,CopyFromParent,InputOutput,CopyFromParent,CWOverrideRedirect|CWEventMask,&sa);
 clap_window_t cw={CLAP_WINDOW_API_X11};cw.x11=W; XMapRaised(D,W);XSync(D,0); g->set_parent(p,&cw); g->show(p);
 int shot=0; for(int a=5;a<=c;a++){ if(a<c){int x,y,bt;if(sscanf(v[a],"%d,%d,%d",&x,&y,&bt)==3){mouse(MotionNotify,x,y,0);}}
  for(int k=0;k<60;k++){ if(k==25&&a<c){int x,y,bt;if(sscanf(v[a],"%d,%d,%d",&x,&y,&bt)==3&&bt){mouse(ButtonPress,x,y,bt);usleep(60000);mouse(ButtonRelease,x,y,bt);}}
   struct pollfd q[8];for(int j=0;j<nfd;j++)q[j]=(struct pollfd){fds[j],POLLIN,0};int m=nfd;poll(q,m,10);if(!m)usleep(10000);for(int j=0;j<m;j++)if(q[j].revents&&pf)pf->on_fd(p,q[j].fd,CLAP_POSIX_FD_READ);
   for(int j=0;j<nt;j++)if(tid[j]&&pt)pt->on_timer(p,tid[j]); if(cb){cb=0;p->on_main_thread(p);} while(XPending(D)){XEvent x;XNextEvent(D,&x);}}
  XImage*im=XGetImage(D,W,0,0,w,h,AllPlanes,ZPixmap);char n[300];snprintf(n,300,"%s_%d.ppm",v[4],shot++);if(im){FILE*o=fopen(n,"wb");fprintf(o,"P6 %u %u 255\n",w,h);for(int y=0;y<(int)h;y++)for(int x=0;x<(int)w;x++){unsigned long c=XGetPixel(im,x,y);unsigned char b[3]={c>>16,c>>8,c};fwrite(b,1,3,o);}fclose(o);XDestroyImage(im);} }
 g->destroy(p);XDestroyWindow(D,W);XSync(D,0);
 FILE*u=fopen(v[3],"wb");clap_ostream_t o={u,wr};st->save(p,&o);fclose(u);p->destroy(p);return 0;}
