// Pagguho ng ulan sa heightmap. gcc -O3 -march=native -shared -fPIC erode.c -o /tmp/erode.so -lm
#include <math.h>
#include <stdlib.h>
static inline float hg(float *h,int n,float x,float y,float *gx,float *gy){int i=x,j=y;float u=x-i,v=y-j;float a=h[j*n+i],b=h[j*n+i+1],c=h[(j+1)*n+i],d=h[(j+1)*n+i+1];*gx=(b-a)*(1-v)+(d-c)*v;*gy=(c-a)*(1-u)+(d-b)*u;return a*(1-u)*(1-v)+b*u*(1-v)+c*(1-u)*v+d*u*v;}
void erode(float *h,float *mask,int n,int drops,float cell,unsigned seed){
  srand(seed);
  for(int d=0;d<drops;d++){
    float x=1+(n-3)*(rand()/(RAND_MAX+1.0)),y=1+(n-3)*(rand()/(RAND_MAX+1.0));float dx=0,dy=0,v=1,w=1,s=0;
    for(int t=0;t<70;t++){
      int i=x,j=y;float u=x-i,q=y-j,gx,gy;float h0=hg(h,n,x,y,&gx,&gy);if(h0<-1)break;
      dx=dx*.06f-gx/cell*.94f;dy=dy*.06f-gy/cell*.94f;float l=sqrtf(dx*dx+dy*dy);if(l<1e-6f)break;dx/=l;dy/=l;
      float nx=x+dx,ny=y+dy;if(nx<1||ny<1||nx>=n-2||ny>=n-2)break;
      float g2,g3;float h1=hg(h,n,nx,ny,&g2,&g3),dh=h1-h0;float cap=fmaxf(-dh/cell,.012f)*v*w*3.2f;
      float m=mask[j*n+i];
      if(s>cap||dh>0){float dep=dh>0?fminf(dh,s):(s-cap)*.25f;s-=dep;h[j*n+i]+=dep*(1-u)*(1-q);h[j*n+i+1]+=dep*u*(1-q);h[(j+1)*n+i]+=dep*(1-u)*q;h[(j+1)*n+i+1]+=dep*u*q;}
      else{float er=fminf((cap-s)*.28f,-dh)*m;s+=er;for(int a=-2;a<=2;a++)for(int b=-2;b<=2;b++){int p=i+a,r=j+b;if(p<0||r<0||p>=n||r>=n)continue;float k=2.6f-sqrtf(a*a+b*b);if(k>0)h[r*n+p]-=er*k/24.f;}}
      v=sqrtf(fmaxf(v*v-dh*4,.01f));w*=.985f;x=nx;y=ny;
    }}
}
