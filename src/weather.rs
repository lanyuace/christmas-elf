use super::*;
use surface::Surface;
use image::{RgbaImage,Rgba};
use std::collections::HashMap;
type Stamp=Vec<(i32,i32,u32)>;
struct Flake{x:f32,y:f32,v:f32,depth:usize,size:i32,shape:i32,phase:f32,rate:f32,amp:f32,alpha:f32,hit:f32}
fn rand(lo:f32,hi:f32)->f32{lo+fastrand::f32()*(hi-lo)}
impl Flake{
 fn new(w:f32,h:f32,first:bool,i:usize)->Self{
    let depth=match i%20{0..=9=>0,10..=16=>1,_=>2};
    let (a,b,v,u,l,r)=[(1,3,12.,26.,0.25,0.5),(3,6,25.,48.,0.5,0.8),(6,11,42.,78.,0.65,0.95)][depth];
    Self{x:rand(0.,w),y:if first{rand(0.,h)}else{-12.},v:rand(v,u),depth,size:fastrand::i32(a..=b),shape:depth as i32*2+fastrand::i32(0..2),phase:rand(0.,6.28),rate:6.283185/rand(2.,6.),amp:rand(2.,12.),alpha:rand(l,r),hit:0.}
 }
}
fn stamp(d:i32,kind:i32,rotation:i32,alpha:i32)->Stamp{
 let mut pts=vec![];
 let r=d as f32/2.;
 for y in -d..=d{for x in -d..=d{
    let dist=((x*x+y*y) as f32).sqrt();
    let a=(y as f32).atan2(x as f32)+rotation as f32*0.13;
    let edge=match kind{
        0=>r,1=>r*(1.+0.12*(2.*a).cos()),2=>r*(0.9+0.13*(3.*a).cos()),
        3=>r*(0.86+0.14*(5.*a).cos()),4=>r*(0.85+0.14*(4.*a).cos()),
        _=>r*(0.25+0.75*(3.*a).cos().abs().powi(6))
    };
    let core=((edge+0.6-dist)/if kind<2{r+0.55}else{1.2}).clamp(0.,1.);
    let shade=(edge+1.5-dist).clamp(0.,1.)*0.18;
    let k=(core.max(shade)*alpha as f32) as u32;
    if k>0{let rgb=if core>shade{k}else{k/2};pts.push((x,y,k<<24|rgb*0x10101))}
 }}
 pts
}
// Reuse a top-down DIB. Only clear spans touched in the preceding frame.
pub struct Canvas{
 pub w:HWND,dc:HDC,bmp:HBITMAP,old:HGDIOBJ,ptr:*mut u32,
 width:i32,height:i32,dirty:Vec<(usize,usize)>,pub scale:f32,
}
impl Canvas{
 pub unsafe fn new(rect:RECT,scale:f32)->Option<Self>{
    let width=rect.right-rect.left;let height=rect.bottom-rect.top;
    if width<=0||height<=0{return None}
    let dc=CreateCompatibleDC(null_mut());
    let mut info:BITMAPINFO=zeroed();
    let h=&mut info.bmiHeader;
    h.biSize=size_of::<BITMAPINFOHEADER>() as u32;h.biWidth=width;h.biHeight=-height;h.biPlanes=1;h.biBitCount=32;
    let mut ptr=null_mut();
    let bmp=CreateDIBSection(dc,&info,DIB_RGB_COLORS,&mut ptr,null_mut(),0);
    if bmp.is_null(){DeleteDC(dc);return None}
    let old=SelectObject(dc,bmp);
    let w=layer(true);
    Some(Self{w,dc,bmp,old,ptr:ptr.cast(),width,height,dirty:vec![],scale})
 }
 fn clear(&mut self){for (i,n) in self.dirty.drain(..){unsafe{self.ptr.add(i).write_bytes(0,n)}}}
 fn mark(&mut self,x:i32,y:i32,len:i32){
    if y<0||y>=self.height{return}
    let end=(x+len).min(self.width);let start=x.max(0);
    if end>start{self.dirty.push(((y*self.width+start) as usize,(end-start) as usize))}
 }
 fn pixel(&mut self,x:i32,y:i32,argb:u32){
    if x>=0&&y>=0&&x<self.width&&y<self.height{unsafe{*self.ptr.add((y*self.width+x) as usize)=argb}}
 }
 pub fn image(&mut self,x:f32,y:f32,im:&RgbaImage,opacity:f32){
    let left=(x*self.scale).round() as i32-im.width() as i32/2;
    let top=(y*self.scale).round() as i32-im.height() as i32;
    for (j,row) in im.rows().enumerate(){
        let y=top+j as i32;
        self.mark(left,y,im.width() as i32);
        for (i,&Rgba([r,g,b,a])) in row.enumerate(){
            if a==0{continue}
            let k=(a as f32*opacity) as u32;
            let mul=|c:u8|c as u32*k/255;
            self.pixel(left+i as i32,y,k<<24|mul(r)<<16|mul(g)<<8|mul(b))
        }
    }
 }
 fn bank(&mut self,left:i32,end:i32,y:i32,depth:impl Fn(i32)->f32){
    let rows=((20.*self.scale).ceil() as i32).min(y);
    for j in 0..rows{self.mark(left,y-1-j,end-left)}
    for x in left..end{
        let d=depth(x)*self.scale;
        for j in 0..(d.ceil() as i32).min(rows){
            let a=((d-j as f32).min(1.)*248.) as u32;
            let g=if j==0&&d>2.{199}else{255};
            self.pixel(x,y-1-j,a<<24|(a*g/255)*0x10101)
        }
    }
 }
 unsafe fn flush(&self,r:RECT){
    let blend=BLENDFUNCTION{BlendOp:0,BlendFlags:0,SourceConstantAlpha:255,AlphaFormat:1};
    if UpdateLayeredWindow(self.w,null_mut(),&POINT{x:r.left,y:r.top},&SIZE{cx:self.width,cy:self.height},self.dc,&POINT{x:0,y:0},0,&blend,ULW_ALPHA)!=0 && IsWindowVisible(self.w)==0{ShowWindow(self.w,SW_SHOWNOACTIVATE);}
 }
}
impl Drop for Canvas{
 fn drop(&mut self){unsafe{SelectObject(self.dc,self.old);DeleteObject(self.bmp);DeleteDC(self.dc);DestroyWindow(self.w);}}
}
#[derive(Default)]
pub struct Weather{
 flakes:Vec<Flake>,canvas:Option<Canvas>,wind:f32,from:f32,to:f32,elapsed:f32,period:f32,
 cache:HashMap<(i32,i32,i32,i32),Stamp>,pub slow:bool,late:i32,
}
impl Weather{
 pub fn hide(&mut self){self.canvas=None;self.flakes.clear()}
 pub fn empty(&self)->bool{self.flakes.is_empty()}
 pub unsafe fn draw(&mut self,r:RECT,scale:f32,dt:f32,density:i32,s:&mut Surface,ground:bool,paint_scene:impl FnOnce(&mut Canvas)){
    let start=Instant::now();
    let (pw,ph)=(r.right-r.left,r.bottom-r.top);
    let (w,h)=(pw as f32/scale,ph as f32/scale);
    if self.canvas.as_ref().is_none_or(|v|v.width!=pw||v.height!=ph||v.scale!=scale){
        self.canvas=Canvas::new(r,scale);self.cache.clear();self.flakes.clear()
    }
    let Some(canvas)=&mut self.canvas else{return};
    canvas.clear();
    let count=if density==0{0}else{((pw as f32*ph as f32/2073600.)*density as f32*5.).round().clamp(20.,240.) as usize};
    self.flakes.truncate(count);
    while self.flakes.len()<count{self.flakes.push(Flake::new(w,h,true,self.flakes.len()))}
    self.elapsed+=dt;
    if self.elapsed>=self.period{self.elapsed=0.;self.period=rand(6.,14.);self.from=self.wind;self.to=rand(-16.,16.)}
    let u=self.elapsed/self.period;
    self.wind=self.from+(self.to-self.from)*u*u*(3.-2.*u);
    for (i,f) in self.flakes.iter_mut().enumerate(){
        if self.late>5 && f.depth==0&&i%2==0{continue}
        let mut remain=dt;
        while remain>0.{
            let step=remain.min(0.05);remain-=step;
            if f.hit>0.{f.hit+=step;continue}
            let old=f.y;
            f.x+=self.wind*step;f.phase+=step*f.rate;f.y+=step*f.v;
            let x=f.x+f.amp*f.phase.sin();
            if ground{
                let mut limit=h-s.height(x);
                if s.caps>0.{
                    for &[a,b,y] in &s.ledges{
                        let roof=y as f32-s.caps;
                        if x>=a as f32&&x<=b as f32&&old<=roof&&f.y>=roof{limit=roof;break}
                    }
                }
                if f.y>=limit && limit<h{f.hit=0.001;f.y=limit;if limit>=h-20.{s.impact(x)}}
            }
        }
        if f.y>h||f.x< -24.||f.x>w+24.||f.hit>0.18{*f=Flake::new(w,h,false,i);continue}
        let x=((f.x+f.amp*f.phase.sin())*scale).round() as i32;
        let y=(f.y*scale).round() as i32;
        let d=(f.size as f32*scale).round().clamp(1.,48.) as i32;
        let rot=if f.depth==2{(f.phase*3.) as i32%8}else{0};
        let a=((f.alpha*16.*(1.-f.hit/0.18)*(h-f.y).clamp(0.,1.)).round() as i32*16).min(255);
        let pts=self.cache.entry((d,f.shape,rot,a)).or_insert_with(||stamp(d,f.shape,rot,a));
        for j in -d..=d{canvas.mark(x-d,y+j,2*d+1)}
        for &(u,v,c) in pts.iter(){canvas.pixel(x+u,y+v,c)}
    }
    if ground{
        canvas.bank(0,pw,ph,|x|s.height(x as f32/scale));
        for &[a,b,y] in &s.ledges{
            canvas.bank((a as f32*scale) as i32,(b as f32*scale) as i32,(y as f32*scale) as i32,|x|{
                let t=(x as f32/scale-a as f32)/(b-a).max(1) as f32;
                s.caps*(4.*t*(1.-t)).max(0.).sqrt()
            })
        }
    }
    paint_scene(canvas);
    canvas.flush(r);
    self.late=(self.late+if start.elapsed().as_millis()>26{2}else{-1}).clamp(0,30);
    self.slow=self.late>15;
 }
}
#[test]
fn white(){for i in 0..6{let p=stamp(9,i,1,220);assert!(p.len()>5);for (_,_,c) in p{assert_eq!(c&255,c>>8&255);assert_eq!(c&255,c>>16&255)}}}
