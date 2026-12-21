mod bus;
mod cpu;
mod chip8_data;
use std::io;
use std::fs;

use bus::{Bus,BusError};
use cpu::Cpu;
use chip8_data::{DISPLAY_WITH,DISPLAY_HEIGHT};
use minifb::{Window,WindowOptions,Scale,ScaleMode};
use rand::Rng;

pub fn rng() -> u8{
   rand::random()
}
fn main() {
   let rom= match fs::read("roms/game/octojam7title.ch8"){
            Ok(rom) => rom,
            Err(io_err) => {
                let str_error=match io_err.kind() {
                    io::ErrorKind::NotFound => "File not Found",
                    io::ErrorKind::PermissionDenied => "Permission denied",
                    _ => "I/O error",
                };
                println!("{}",str_error);
                return;
            }
   };
   let mut cpu= Cpu::new(rng);
   let mut  bus=match Bus::new(&rom){
      Err(err) => {
         println!("Rom too large {}",err.len);
         return;
      },
      Ok(bus) => bus,
   };
   let mut option=WindowOptions::default();
   option.scale=Scale::X16;
   option.scale_mode=ScaleMode::Stretch;
   let mut window =Window::new("Chip-8 Emulator",DISPLAY_WITH,DISPLAY_HEIGHT,option).unwrap();
   let mut buffer :[u32;DISPLAY_WITH*DISPLAY_HEIGHT]= [0;_];
   window.set_target_fps(60);
  
   while window.is_open() {
      match cpu.cycle(&mut bus){
         Ok(_) => {},
         Err(err) => {
            println!("{}",err.get_str());
            return;
         },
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
   

   
   
}
