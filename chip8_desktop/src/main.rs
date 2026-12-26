mod beep;
mod cli;

use std::{fs,io,process};

use rand::random;
use minifb::{Window,WindowOptions,Scale,ScaleMode,Key};

use chip8_core::Chip8;
use chip8_core::display::{DISPLAY_WITH,DISPLAY_HEIGHT};
use cli::Chip8Args;
use beep::Beep;

const KEYS : [Key;16]= [Key::NumPad0,Key::NumPad1,Key::NumPad2,Key::NumPad3,Key::NumPad4,Key::NumPad5,Key::NumPad6,Key::NumPad7,Key::NumPad8,Key::NumPad9,Key::A,Key::B,Key::C,Key::D,Key::E,Key::F];


pub fn rng() -> u8{
   random()
}

fn create_window(title : &str) -> Result<Window,()>{
   let mut option=WindowOptions::default();
   option.scale=Scale::X16;
   option.scale_mode=ScaleMode::Stretch;
   Window::new(title,DISPLAY_WITH,DISPLAY_HEIGHT,option).map_err(|_| ())
    
}
fn main() {
  
   let args =Chip8Args::from_env().unwrap_or_else(|args_err|{
      eprintln!("{}",args_err);
      process::exit(1);
   });
   let beep = Beep::new(args.freq,(args.volume as f32) / 100.0).unwrap_or_else(|_|{
         eprintln!("Error open default audio stream"); 
         process::exit(1);
   });
   let rom =fs::read(&args.path).unwrap_or_else(|io_err| {
         let str_err=match io_err.kind() {
            io::ErrorKind::NotFound => "File not Found",
            io::ErrorKind::PermissionDenied => "Permission denied",
            _ => "I/O error",
         };
         eprintln!("{}",str_err);
         process::exit(1);
   });
  

   let mut  emulator=Chip8::new(&rom,rng).unwrap_or_else(|err|{
      eprintln!("Rom too large {}",err.len);
      process::exit(1);
   });
   let mut window= create_window(&args.path).unwrap_or_else(|_| {
      eprintln!("Failed create window");
      process::exit(1);
   });
   window.set_target_fps(60);

   let mut buffer :[u32;DISPLAY_WITH*DISPLAY_HEIGHT]= [0;_];
   while window.is_open() {
      for key in 0..16{
         emulator.keypad.update_key(key,window.is_key_down(KEYS[key]));
      }
      for _ in 0..args.cycle_per_frame{
         let continue_for_frame=emulator.execute().unwrap_or_else(|cpu_err|{
                  eprintln!("{}",cpu_err.get_str());
                  process::exit(1);
         });
         if !continue_for_frame {
               break;
         }  
         
      }
      let emit_sound=emulator.tick_timers();
      if !args.mute{
         if emit_sound {
            beep.play();
         }else{
            beep.stop();
         }
      }
   
     
      
      for y in 0..DISPLAY_HEIGHT{
         for x in 0..DISPLAY_WITH{
            let color:u32=if emulator.display.pixels[y][x]{
               args.foreground_color
            }else{
               args.background_color
            };
            buffer[y*DISPLAY_WITH+x]=color;
         }
      }
      window
      .update_with_buffer(&buffer,DISPLAY_WITH,DISPLAY_HEIGHT)
      .unwrap();
   }
   

   
   
}
