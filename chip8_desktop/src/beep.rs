use rodio::{DeviceSinkBuilder,MixerDeviceSink, Player};
use rodio::source::SineWave;

pub struct Beep{
   handle : MixerDeviceSink,
   player : Player,
}

impl Beep{
    pub fn new(hertz : f32,volume : f32) -> Result<Self,()>{
        let mut handle= match DeviceSinkBuilder::open_default_sink(){
            Ok(handle) => handle,
            Err(_) => return Err(()),
        };
        handle.log_on_drop(false);
        let source =SineWave::new(hertz);
        let player=rodio::Player::connect_new(&handle.mixer());
        player.append(source);
        player.set_volume(volume);
        Ok(Self{handle,player})
    }
    pub fn play(&self){
        self.player.play();
    }
    pub fn stop(&self){
        self.player.pause();
    }

}

   
 