use super::*;
use surface::Surface;
use props::{Kind::*,Props};
use weather::Canvas;
use bubble::Bubble;
pub const DECOR:usize=100;
pub const RIDE:usize=101;
pub const SWEEP:usize=102;
pub const ROLL:usize=103;
pub const BUILD:usize=104;
pub const VISIT:usize=105;
fn smooth(t:f32)->f32{let t=t.clamp(0.,1.);t*t*(3.-2.*t)}
#[derive(Clone)]
pub struct Scene{
 pub snow:Surface,pub bubble:Bubble,pub tree:Option<f32>,pub stage:u8,pub gift:f32,pub cooldown:f32,
 pub ball:Option<(f32,f32)>,pub man:Option<(f32,f32)>,pub job:usize,pub time:f32,
 target:f32, elapsed:f32,auto:f32,rest:f32,played:Vec<usize>,fed:bool,sent:bool,call:bool,
 pub center:[f32;2],pub size:[f32;2],pub unit:f32,
 pub preview:Option<Box<(Scene,Pet)>>,demo:f32,
}
impl Default for Scene{
 fn default()->Self{Self{snow:Surface::default(),bubble:Bubble::default(),tree:None,stage:0,gift:0.,cooldown:0.,ball:None,man:None,job:0,time:0.,target:0.,elapsed:0.,auto:100.,rest:0.,played:vec![],fed:false,sent:false,call:false,center:[0.;2],size:[0.;2],unit:1.,preview:None,demo:0.}}
}
impl Scene{
 pub fn layout(&mut self,c:&Config,width:f32,height:f32,unit:f32,home:[f32;2]){
    if self.size!=[width,height]||self.unit!=unit{
        self.tree=None;
        let ratio=width/self.size[0].max(1.);
        self.target*=ratio;
        for obj in [&mut self.ball,&mut self.man].into_iter().flatten(){obj.0*=ratio}
        self.size=[width,height];self.unit=unit;self.snow.resize(width.ceil() as i32)
    }
    if self.job==0{self.center=home}
    if !c.tree&&self.preview.is_none(){self.tree=None}
    else if self.tree.is_none(){
        let pad=self.tree_size()*0.44+12.;
        let d=pad+78.*unit;
        self.tree=[home[0]-d,home[0]+d,pad,width-pad].into_iter().find(|&x|
           x>=pad&&x<=width-pad&&(home[0]-x).abs()>=d-1.&&self.man.is_none_or(|m|(m.0-x).abs()>pad+55.)
           &&self.snow.ledges.iter().all(|&[a,b,y]|(y as f32)<height-self.tree_size()||x+pad<a as f32||x-pad>b as f32));
    }
 }
 fn tree_size(&self)->f32{(125.*self.unit).clamp(80.,180.)}
 pub fn need(&self,k:usize)->f32{match k{SWEEP=>3.,ROLL=>7.,BUILD if self.ball.is_some()=>8.,BUILD=>12.,_=>0.}}
 pub fn reason(&self,k:usize,c:&Config)->String{
    match k{
        DECOR if !c.tree=>"请先打开圣诞树".into(),
        RIDE if !c.sleigh=>"送礼已关闭".into(),
        RIDE if self.gift>0.=>"双击我拆礼物".into(),
        RIDE if self.cooldown>0.||self.job==RIDE=>format!("{} 秒",self.cooldown.ceil().max(1.)),
        ROLL if self.ball.is_some()=>"已有雪球".into(),
        SWEEP..=BUILD if c.accumulation==0=>"积雪已关闭".into(),
        SWEEP..=BUILD if self.snow.best()<self.need(k)=>format!("还差 {:.1} 像素雪",self.need(k)-self.snow.best()),
        _=>String::new()
    }
 }
 pub fn clear(&mut self,p:&mut Pet){self.restore(p);self.snow.clear();self.ball=None;self.man=None;if self.job>=SWEEP{self.stop(p)}}
 pub fn stop(&mut self,p:&mut Pet){
    if self.job!=0{p.start(Idle)}
    self.job=0;self.time=0.;
 }
 pub fn restore(&mut self,p:&mut Pet){
    if let Some(old)=self.preview.take(){(*self,*p)=*old}
 }
 pub fn demo(&mut self,p:&mut Pet,c:&Config){
    if self.preview.is_some(){self.restore(p);return}
    let old=Box::new((self.clone(),p.clone()));
    self.preview=Some(old);self.demo=0.;self.snow.h.fill(16.);self.snow.caps=5.;
    self.man=None;self.ball=None;self.gift=0.;self.stage=3;self.cooldown=0.;self.call=false;self.bubble=Bubble::default();
    self.start(BUILD,p,c,true);
 }
 fn decorate(&mut self,c:&Config){
    if !c.tree{return}
    self.stage=(self.stage+1).min(3);
    if self.stage==3&&!self.sent&&c.sleigh{self.call=true}
    self.bubble.say(Some(if self.stage==3{13}else{12}),c)
 }
 pub fn interaction(&mut self,a:pet::Action,p:&mut Pet,c:&Config){
    self.restore(p);self.stop(p);
    match a{
        pet::Action::Gift=>{self.gift=0.;self.decorate(c);self.bubble.say(None,c)}
        Feed(_)=>self.fed=fastrand::f32()<0.3,
        Wake if self.snow.best()>=12.=>self.bubble.say(Some(16),c),
        _=>()
    }
 }
 pub fn start(&mut self,k:usize,p:&mut Pet,c:&Config,manual:bool){
    if self.preview.is_none()&&!self.reason(k,c).is_empty(){return}
    self.stop(p);
    let x=self.center[0];
    self.target=match k{
        DECOR=>self.tree.unwrap_or(x),
        RIDE=>{self.sent=true;self.call=false;self.cooldown=30.;self.bubble.say(Some(14),c);self.tree.unwrap_or(x)},
        VISIT=>self.man.map_or(x,|m|m.0),
        _=>{
            let near=if k==BUILD{self.ball.map_or(x,|b|b.0)}else{x};
            let Some(pos)=self.snow.nearest(near as i32,self.need(k)) else{p.start(Catch);return};
            pos as f32
        }
    };
    self.job=k;self.time=0.;if manual{p.quiet=0.}
    p.start(pet::Action::Scene(6,false));
 }
 fn duration(&self)->f32{match self.job{DECOR=>4.,RIDE=>6.6,SWEEP=>4.,ROLL=>5.,BUILD=>8.,_=>3.}}
 fn dir(&self)->f32{if self.target>self.size[0]/2.{1.}else{-1.}}
 pub fn advance(&mut self,c:&Config,p:&mut Pet,home:[f32;2],dt:f32,desktop:bool){
    let preview=self.preview.is_some();
    if preview{
        let was=self.demo;self.demo+=dt;
        if self.demo>=15.{self.restore(p);return}
        if was<8.&&self.demo>=8.{self.start(RIDE,p,c,true)}
    }else{
        self.snow.tick(c,dt);
        if c.accumulation==0{self.clear(p)}
        if !c.sleigh{self.call=false;if self.job==RIDE{self.stop(p)}}
        if !c.tree&&self.job==DECOR{self.stop(p)}
    }
    self.elapsed+=dt;
    let idle=p.act==Idle;
    if matches!(p.act,Sleep|Drag|Doze){self.bubble.dismiss()}else{self.bubble.tick(c,dt,idle)}
    self.gift=(self.gift-dt).max(0.);self.cooldown-=dt;
    for obj in [&mut self.ball,&mut self.man]{
        if let Some((_,life))=obj{*life-=dt;if !c.snow&&!preview{*life=life.min(self.snow.caps*60.)}if *life<=0.{*obj=None}}
    }
    self.auto-=dt;self.rest-=dt;
    if idle&&desktop&&!preview{
        if self.call&&self.cooldown<=0.&&self.gift<=0.{self.start(RIDE,p,c,false)}
        else if self.fed&&c.tree{self.fed=false;self.start(DECOR,p,c,false)}
        else if c.play&&p.quiet>=15.&&self.auto<=0.&&self.rest<=0.{
            self.auto=fastrand::i32(90..=150) as f32;
            let mut choices=vec![BUILD,ROLL,SWEEP];
            if self.man.is_some(){choices[0]=VISIT}
            choices.retain(|&k|self.reason(k,c).is_empty());
            choices.sort_by_key(|k|self.played.contains(k));
            if let Some(&k)=choices.first(){self.played.push(k);self.rest=180.;self.start(k,p,c,false)}
        }
    }
    if self.job==0{self.center=home;return}
    if !desktop&&!preview&&self.job!=RIDE{self.stop(p);self.center=home;return}
    let before=self.time;
    self.time+=dt*if preview{1.}else{c.speed as f32/100.};
    let t=self.time;let d=self.dir();let x=self.target;let u=self.unit;
    let cross=|v:f32|before<v&&t>=v;
    let end=self.duration();
    let approach=smooth(t/0.65).min(smooth((end-t)/0.65));
    let hand=x-d*if self.job==DECOR{(62.*u+self.tree_size()*0.32).max(80.)}else{64.*u};
    let floor=self.size[1]-self.snow.height(hand)*0.65;
    let mut dest=hand;
    let mut pose=match self.job{
        DECOR=>{if cross(2.3){self.decorate(c)}if t<1.4{6}else if t<2.5{45}else{9}}
        RIDE=>{if cross(4.6){self.gift=30.;self.bubble.say(Some(15),c)}if t<0.6{42}else if t<4.4{6}else if t<5.4{18}else{9}}
        SWEEP=>{for v in [1.4,2.6]{if cross(v){self.snow.sweep(x as i32);self.bubble.say(Some(18),c)}}if t<1.{6}else if t<3.2{21}else{13}}
        ROLL=>{
            let step=|a:f32|((a-0.9)/3.2*20.).clamp(0.,20.) as usize;
            for i in step(before)..step(t){self.snow.take(x as i32-80+if d>0.{i}else{19-i} as i32*8,1,4.)}
            dest+=d*(step(t) as f32*8.-80.);
            if cross(4.1){self.ball=Some((x+d*80.,90.));self.bubble.say(Some(17),c)}
            if t<1.{21}else if t<4.1{4}else{1}
        }
        BUILD=>{
            if cross(2.){let used=self.ball.take().is_some();self.snow.take(x as i32-80,20,if used{5.}else{8.});self.man=Some((x,600.))}
            if cross(6.){self.bubble.say(Some(16),c)}
            if t<2.{21}else if t<4.{15}else if t<6.{6}else{9}
        }
        _=>if t<1.6{15}else{1}
    };
    if self.job==RIDE{self.center=home}
    else{
        let margin=(96.*u).min(self.size[0]/2.);
        dest=dest.clamp(margin,self.size[0]-margin);
        self.center=[home[0]+(dest-home[0])*approach,home[1]+(floor-home[1])*approach-24.*(approach*3.14159).sin()];
        if approach<0.99{pose=if (t*10.) as i32%2==0{4}else{8}}
    }
    p.act=pet::Action::Scene(pose,if self.job==RIDE{x<home[0]}else{d<0.});
    if t>=end{self.stop(p);self.center=home}
 }
 pub fn draw(&self,v:&mut Canvas,props:&mut Props,ground:bool){
    let [w,h]=self.size;let t=self.time;let d=self.dir();let x=self.target;
    let mut draw=|k,x:f32,y:f32,height:f32,flip,alpha:f32|{
        let tile=props.get(k,(height*v.scale).round() as i32,flip);
        v.image(x,y,tile,alpha)
    };
    if ground{
        if let Some(a)=self.tree{draw(Tree(self.stage),a,h-self.snow.height(a)*0.5,self.tree_size(),false,1.)}
        if let Some((a,life))=self.man{
            let stage=if self.job==BUILD&&t<6.{if t<3.7{0}else if t<5.{1}else{2}}else if self.job==VISIT&&(t*5.) as i32%3==1{4}else{3};
            draw(Man(stage),a,h-self.snow.height(a)*0.5,104.*(life/20.).min(1.),false,1.)
        }
        if let Some((a,life))=self.ball{draw(Ball(1),a,h-self.snow.height(a),32.,false,(life/3.).min(1.))}
        match self.job{
            SWEEP if (0.7..3.3).contains(&t)=>draw(Broom((((t-0.7)*5.24).cos()*-3.+3.) as u8),x,h,80.*self.unit,d<0.,1.),
            ROLL if (0.65..4.1).contains(&t)=>{
                let k=((t-0.9)/3.2).clamp(0.,1.);let a=x+d*(k*160.-80.);
                draw(Ball((k*38.) as u8%8),a,h-self.snow.height(a),10.+22.*k,d<0.,1.)
            }
            BUILD if (0.7..2.).contains(&t)=>draw(Ball((t*9.) as u8%8),x-d*25.*(2.-t),h,35.+(t-0.7)*20.,false,1.),
            BUILD if (2.1..3.7).contains(&t)=>draw(Ball(0),x-d*20.*(3.7-t),h-47.*smooth((t-2.1)/1.6),45.,false,1.),
            _=>()
        }
    }
    let drop=self.tree.map_or(self.center[0],|a|a+if a>w/2.{-48.}else{48.});
    let floor=if ground{h-6.}else{self.center[1]};
    if self.job==RIDE&&t>=0.6{
        let short=w<640.*self.unit;
        let flip=drop<w/2.;
        let entry=if flip{w+140.}else{-140.};
        let exit=if flip{-140.}else{w+140.};
        let stop=drop.clamp(0.2*w,0.8*w);
        let k=smooth((t-0.6)/3.);
        let out=smooth((t-4.6)/2.);
        let a=entry+(stop-entry)*k+(exit-stop)*out;
        let y=(floor-140.-60.*(k*3.14159).sin()-100.*out).max(110.);
        draw(Sled((t*12.) as u8%8,short),a,y,105.,flip,1.);
        if (3.6..4.6).contains(&t){let q=(t-3.6).powi(2);draw(props::Kind::Gift,stop+(drop-stop)*q,y+(floor-y)*q,44.,false,1.)}
    }
    if self.gift>0.{draw(props::Kind::Gift,drop,floor,44.,false,self.gift.min(1.))}
 }
}
#[test]
fn contacts_and_preview(){
 let mut p=Pet::new();let mut s=Scene::default();let c=Config::default();let home=[460.,400.];
 s.layout(&c,960.,540.,1.,home);s.snow.h.fill(16.);
 s.start(SWEEP,&mut p,&c,true);s.advance(&c,&mut p,home,1.,true);
 assert!(s.snow.depth(464)>=16.);
 s.advance(&c,&mut p,home,0.5,true);assert!(s.snow.depth(464)<14.);
 s.stop(&mut p);let saved=s.snow.h.clone();
 s.demo(&mut p,&c);for _ in 0..151{s.advance(&c,&mut p,home,0.1,true);if s.preview.is_none(){break}}
 assert!(s.preview.is_none());assert_eq!(s.snow.h,saved);assert_eq!(s.gift,0.);
}
