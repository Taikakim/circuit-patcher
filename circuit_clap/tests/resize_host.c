// A host that changes the size of the plugin's frame in ten different ways, and whether the plugin's window ends as large as the frame.
//   gcc -I<clap 1.2>/include -o rs resize_host.c -ldl -lX11 -lXtst && ./rs circuit_clap.clap in.state <mode> <folder for pictures>
// modes: 0 announced and done; 1 done without a word; 2 announced only; 3 our corner is dragged; 4 the same, the host refuses; 5 a click on 'List'; 6 as 3, the host answers late;
//        7 as 1, larger then smaller; 8 to full size in one jump, as by a double click on the title bar; 9 as 8, and back
// Opens the real window of a built CLAP three times under X11, resizes it as a host would, and prints the sizes: the plugin's window must
// always be as large as the size it told the host. The window tests feed egui directly and never see this layer.
//   gcc -I<clap 1.2>/include -o g window_test.c -ldl -lX11 && ./g circuit_clap.clap in.state out.state picture   (pictures need ImageMagick)
#include <clap/clap.h>
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <X11/extensions/XTest.h>
#include <dlfcn.h>
#include <poll.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
static volatile int cb; static Display*D; static Window W; static int fds[8],nfd; static clap_id tid[8]; static uint32_t tms[8]; static int nt;
static void rc(const clap_host_t*h){cb=1;} static void no(const clap_host_t*h){}
static int refuse;static int late,lw[400],lh[400],ln,ld,ask;static bool rs(const clap_host_t*h,uint32_t w,uint32_t t){ask++;if(late){lw[ln]=w;lh[ln++]=t;return true;}if(refuse){printf("  host refuses %u x %u\n",w,t);return false;}printf("  host: resize to %u x %u\n",w,t);XResizeWindow(D,W,w,t);XSync(D,0);return true;}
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

static void shot(const char*n){XWindowAttributes A;XGetWindowAttributes(D,W,&A);Window r,pa,*ch;unsigned nc;XQueryTree(D,W,&r,&pa,&ch,&nc);XWindowAttributes B={0};if(nc)XGetWindowAttributes(D,ch[0],&B);
 XImage*im=XGetImage(D,W,0,0,A.width,A.height,AllPlanes,ZPixmap);char f[300];snprintf(f,300,"%s.ppm",n);FILE*o=fopen(f,"wb");fprintf(o,"P6 %d %d 255\n",A.width,A.height);for(int y=0;y<A.height;y++)for(int x=0;x<A.width;x++){unsigned long c=XGetPixel(im,x,y);unsigned char b[3]={c>>16,c>>8,c};fwrite(b,1,3,o);}fclose(o);XDestroyImage(im);
 printf("%s: parent %d x %d, child %d x %d at %d,%d\n",strrchr(n,'/')+1,A.width,A.height,B.width,B.height,B.x,B.y);fflush(stdout);}
static void mouse(int type,int x,int y,int held){Window r,pa,*ch;unsigned nc;XQueryTree(D,W,&r,&pa,&ch,&nc);if(!nc)return;XEvent e={0};Window t=ch[0];
 if(type==MotionNotify){e.xmotion=(XMotionEvent){.type=type,.display=D,.window=t,.root=r,.x=x,.y=y,.x_root=x+20,.y_root=y+20,.state=held?Button1Mask:0,.same_screen=1};}
 else e.xbutton=(XButtonEvent){.type=type,.display=D,.window=t,.root=r,.x=x,.y=y,.x_root=x+20,.y_root=y+20,.button=1,.state=type==ButtonRelease?Button1Mask:0,.same_screen=1};
 XSendEvent(D,t,False,0,&e);XSync(D,0);XFree(ch);}
int main(int c,char**v){ setvbuf(stdout,0,_IOLBF,0);
 D=XOpenDisplay(0);void*d=dlopen(v[1],RTLD_NOW);const clap_plugin_entry_t*e=dlsym(d,"clap_entry");e->init(v[1]);
 const clap_plugin_factory_t*f=e->get_factory(CLAP_PLUGIN_FACTORY_ID);const clap_plugin_t*p=f->create_plugin(f,&host,f->get_plugin_descriptor(f,0)->id);p->init(p);
 const clap_plugin_state_t*st=p->get_extension(p,CLAP_EXT_STATE);FILE*i=fopen(v[2],"rb");clap_istream_t s={i,rd};st->load(p,&s);
 const clap_plugin_gui_t*g=p->get_extension(p,CLAP_EXT_GUI);const clap_plugin_posix_fd_support_t*pf=p->get_extension(p,CLAP_EXT_POSIX_FD_SUPPORT);const clap_plugin_timer_support_t*pt=p->get_extension(p,CLAP_EXT_TIMER_SUPPORT);
 int mode=atoi(v[3]);uint32_t w=0,h=0;g->create(p,CLAP_WINDOW_API_X11,false);g->get_size(p,&w,&h);printf("mode %d, asked for %u x %u\n",mode,w,h);
 W=XCreateSimpleWindow(D,DefaultRootWindow(D),20,20,w,h,0,0,0);XSetWindowAttributes at={.override_redirect=1};XChangeWindowAttributes(D,W,CWOverrideRedirect,&at);XSelectInput(D,W,StructureNotifyMask);XMapWindow(D,W);XSync(D,0);
 clap_window_t cw={CLAP_WINDOW_API_X11};cw.x11=W;g->set_parent(p,&cw);g->show(p);char n[300];
 for(int k=0;k<330;k++){struct pollfd q[8];for(int j=0;j<nfd;j++)q[j]=(struct pollfd){fds[j],POLLIN,0};int m=nfd;poll(q,m,10);for(int j=0;j<m;j++)if(q[j].revents&&pf)pf->on_fd(p,q[j].fd,CLAP_POSIX_FD_READ);
  for(int j=0;j<nt;j++)if(tid[j]&&pt)pt->on_timer(p,tid[j]);if(cb){cb=0;p->on_main_thread(p);}while(XPending(D)){XEvent x;XNextEvent(D,&x);}
  if(k==90){snprintf(n,300,"%s/rs%d_a",v[4],mode);shot(n);}
  int z=k-100;static int due[400],seen;while(seen<ln)due[seen++]=k+8;while(late&&ld<ln&&due[ld]<=k){XResizeWindow(D,W,lw[ld],lh[ld]);ld++;XSync(D,0);}
  if(z>=0&&z<40){uint32_t a=w+10*(z+1),b=h+6*(z+1);
   if(mode==0||mode==2){g->adjust_size(p,&a,&b);g->set_size(p,a,b);} // the host drags its frame
   if(mode==0||mode==1||mode==7){if(mode==7&&z>19){a=w+10*(40-z)-150;b=h+6*(40-z)-150;}XResizeWindow(D,W,a,b);XSync(D,0);}
   if(mode==3||mode==4||mode==6){refuse=mode==4;late=mode==6;int x=w-6,y=h-6,q=z<5?0:z-4;mouse(MotionNotify,x+10*q,y+6*q,z>3);if(z==3)mouse(ButtonPress,x,y,1);if(z==39)mouse(ButtonRelease,x+10*q,y+6*q,1);}
   if((mode==8||mode==9)&&z==0){XResizeWindow(D,W,1560,940);XSync(D,0);}
   if(mode==9&&z==39){XResizeWindow(D,W,w,h);XSync(D,0);}
   if(mode==5){mouse(MotionNotify,450,17,0);if(z==9)mouse(ButtonPress,450,17,0);if(z==13)mouse(ButtonRelease,450,17,1);}
  }
  if(k==310){snprintf(n,300,"%s/rs%d_b",v[4],mode);shot(n);}
  usleep(3000);}
 g->get_size(p,&w,&h);printf("  plugin says %u x %u, asked the host %d times\n",w,h,ask);g->destroy(p);p->destroy(p);return 0;}
