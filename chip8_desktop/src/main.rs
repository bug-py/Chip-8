mod beep;
use beep::Beep;
use std::io;
use std::fs;
use std::process::exit;
use std::env;
use chip8_core::{Chip8};
use chip8_core::display::{DISPLAY_WITH,DISPLAY_HEIGHT};
use minifb::{Window,WindowOptions,Scale,ScaleMode,Key};

use rand;
const KEYS : [Key;16]= [Key::NumPad0,Key::NumPad1,Key::NumPad2,Key::NumPad3,Key::NumPad4,Key::NumPad5,Key::NumPad6,Key::NumPad7,Key::NumPad8,Key::NumPad9,Key::A,Key::B,Key::C,Key::D,Key::E,Key::F];

pub fn rng() -> u8{
   rand::random()
}

fn create_window(title : &str) -> Result<Window,()>{
   let mut option=WindowOptions::default();
   option.scale=Scale::X16;
   option.scale_mode=ScaleMode::Stretch;
   Window::new(title,DISPLAY_WITH,DISPLAY_HEIGHT,option).map_err(|_| ())
    
}
fn main() {
   let beep = match  Beep::new(440.0,0.2){
      Ok(beep) => beep,
      Err(_) =>{
         eprintln!("Error open default audio stream"); 
         return;
      },
   };
   let args: Vec<String> = env::args().collect();
   let rom =match fs::read(&args[1]) {
      Ok(rom) => rom,
      Err(io_err) => {
         let str_err=match io_err.kind() {
            io::ErrorKind::NotFound => "File not Found",
            io::ErrorKind::PermissionDenied => "Permission denied",
            _ => "I/O error",
         };
         eprintln!("{}",str_err);
         return;
      }
   };
   let mut  emulator=match Chip8::new(&rom,rng) {
      Ok(emu) => emu,
      Err(err) => {
         eprintln!("Rom too large {}",err.len);
         return;
      },
   };
   let mut window= match create_window(&args[1]){
      Ok(win) => win,
      Err(_) => {
         eprintln!("Failed create window");
         return;
      }
   };
   window.set_target_fps(60);

   let mut buffer :[u32;DISPLAY_WITH*DISPLAY_HEIGHT]= [0;_];
   while window.is_open() {
      for key in 0..16{
         emulator.keypad.update_key(key,window.is_key_down(KEYS[key]));
      }
      for i in 0..11{
      match emulator.execute(){
         Ok(continue_for_frame) => {
           if !continue_for_frame {
               break;
            }  
         },
         Err(err) => {
            println!("{}",err.get_str());
            exit(1);
         },
      }
      }
   
      if emulator.tick_timers(){
        beep.play();
      }else{
         beep.stop();
      }
      
      for y in 0..DISPLAY_HEIGHT{
         for x in 0..DISPLAY_WITH{
            let color:u32=if emulator.display.pixels[y][x]{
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
