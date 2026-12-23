mod bus;
mod cpu;
mod chip8_data;
use std::io;
use std::fs;
use std::process::exit;
use bus::Bus;
use cpu::{Cpu,CpuState};
use chip8_data::{DISPLAY_WITH,DISPLAY_HEIGHT};
use minifb::{Window,WindowOptions,Scale,ScaleMode,Key};
use rodio::{MixerDeviceSink, Player};
use rodio::source::{SineWave, Source};
use rand;
const KEYS : [Key;16]= [Key::NumPad0,Key::NumPad1,Key::NumPad2,Key::NumPad3,Key::NumPad4,Key::NumPad5,Key::NumPad6,Key::NumPad7,Key::NumPad8,Key::NumPad9,Key::A,Key::B,Key::C,Key::D,Key::E,Key::F];
pub fn start_sound(){
   println!("START SOUND");
}
pub fn stop_sound(){
   println!("STOP SOUND");
}
pub fn rng() -> u8{
   rand::random()
}
fn read_file(path : &'static str) -> Vec<u8>{
   match fs::read(path){
      Ok(rom) => rom,
      Err(io_err) => {
         let str_error=match io_err.kind() {
            io::ErrorKind::NotFound => "File not Found",
            io::ErrorKind::PermissionDenied => "Permission denied",
            _ => "I/O error",
         };
         println!("{}",str_error);
         exit(1);
      }
   }
}
fn main() {
   let handle = rodio::DeviceSinkBuilder::open_default_sink()
        .expect("open default audio stream");
   let player = rodio::Player::connect_new(&handle.mixer());
   let source = SineWave::new(400.0);
   player.append(source);
   player.play();
   player.set_volume(0.0);
   let rom=read_file("roms/game/Animal Race [Brian Astle].ch8");
   let mut cpu= Cpu::new();
   let mut  bus=match Bus::new(&rom,rng){
      Err(err) => {
         println!("Rom too large {}",err.len);
         exit(1);
      },
      Ok(bus) => bus,
   };
   let mut option=WindowOptions::default();
   option.scale=Scale::X16;
   option.scale_mode=ScaleMode::Stretch;
   let mut window =Window::new("Chip-8 Emulator",DISPLAY_WITH,DISPLAY_HEIGHT,option).unwrap();
   window.set_target_fps(60);

   let mut buffer :[u32;DISPLAY_WITH*DISPLAY_HEIGHT]= [0;_];
   while window.is_open() {
      for key in 0..16{
         bus.update_key(key,window.is_key_down(KEYS[key]));
      }
      for i in 0..11{
      match cpu.cycle(&mut bus){
         Ok(state) => {
            match state  {
               CpuState::WaitKey | CpuState::SpriteRender => break,
               _ => {},
            }
         },
         Err(err) => {
            println!("{}",err.get_str());
            exit(1);
         },
      }
      }
   
      if cpu.tick(&mut bus){
        player.set_volume(0.2);
      }else{
         player.set_volume(0.0);
      }
      for y in 0..DISPLAY_HEIGHT{
         for x in 0..DISPLAY_WITH{
            let color:u32=if bus.display[y][x]{
               0xFFFFFF
            }else{
               0x0
            };
            buffer[y*DISPLAY_WITH+x]=color;
         }
      }
      window
      .update_with_buffer(&buffer,DISPLAY_WITH,DISPLAY_HEIGHT)
      .unwrap();
   }
   player.stop();
   

   
   
}
