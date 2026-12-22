use crate::chip8_data::*;
pub struct BusError{
    pub addr : u16,
}
pub struct RomTooLarge{
    pub len : usize,
}

pub struct Bus{
    ram : [u8;RAM_LENGTH as usize],
    pub display : [[bool;DISPLAY_WITH];DISPLAY_HEIGHT],
    keys_pressed : [bool;16],
    pub last_key_pressed : Option<usize>,
    sound_is_playing : bool,
    start_sound_callback :fn(),
    stop_sound_callback :fn(),
    rng_callback : fn() -> u8,
}

impl Bus{
    pub fn new(rom: &[u8],start_sound :fn(),stop_sound : fn(),rng : fn() -> u8) -> Result<Self,RomTooLarge>{
        let mut bus=Self{
            ram : [0;_],
            display : [[false;_];_],
            keys_pressed : [false;_],
            last_key_pressed : None,
            start_sound_callback :start_sound,
            stop_sound_callback : stop_sound,
            sound_is_playing : false,
            rng_callback : rng,
        };
        bus.load_rom(rom)?;
        Ok(bus)
    }

    pub fn load_rom(&mut self,rom : &[u8]) -> Result<(),RomTooLarge> {
        if rom.len() > MAX_LENGTH_ROM as usize{
            return Err(RomTooLarge{len :rom.len()});
        }
        self.clear_screen();
        for i in 0..rom.len(){
            self.ram[(START_ROM as usize)+i]=rom[i];
        }
        for i_sprite in 0..16{
            let start_sprite=i_sprite*5;
            for i in 0..5{
                self.ram[start_sprite+i]=SPRITES[i_sprite][i];
            }
        }
        Ok(())
    }
    pub fn check_addr(addr:u16) -> Result<(),BusError>{
        if addr>=RAM_LENGTH{
            return Err(BusError { addr: addr});
        }
        Ok(())
    } 
    pub fn write(&mut self,addr:u16,data:u8) -> Result<(),BusError>{
        Self::check_addr(addr)?;
        self.ram[addr as usize]=data;
        Ok(())
       
    }

    pub fn read(&self,addr:u16) -> Result<u8,BusError>{
        return match Self::check_addr(addr){
            Err(err) => Err(err),
            Ok(_)=> Ok(self.ram[addr as usize]),
        };
       
    }
    pub fn place_sprite(&mut self,sprite_addr : u16,sprite_x : u8,sprite_y : u8,row : u8) -> Result<bool,BusError>{
        let start_x = (sprite_x as usize);
        let start_y = (sprite_y as usize);
        let mut collision =false;
        for row_i in 0..(row as usize){
            let y=(start_y+row_i)% DISPLAY_HEIGHT;
            let row_pixel =self.read(sprite_addr +(row_i as u16))?;
            for column_i in 0..8{
                let x = (start_x+column_i) % DISPLAY_WITH;
                
                let pixel : bool = (row_pixel &  1 << (7-column_i)) > 0;
                if pixel {
                    if self.display[y][x] {
                        collision=true;
                    }
                    self.display[y][x]= !self.display[y][x];
                }
                
            }
        }
        Ok(collision)
    }
    pub fn clear_screen(&mut self){
        for y in 0..DISPLAY_HEIGHT{
            for x in 0..DISPLAY_WITH{
                self.display[y][x]=false;
            }
        }
    }
    
    pub fn update_key(&mut self,key :usize,state : bool){
        let key=key.clamp(0,15);
        if !self.keys_pressed[key] && state{
            self.last_key_pressed=Some(key);
        }
        self.keys_pressed[key]=state;
    }
    pub fn is_pressed(&self,key:usize) -> bool{
        self.keys_pressed[key.clamp(0,15)]
    }
    pub fn rng(&mut self) -> u8{
        (self.rng_callback)()
    }

    pub fn stop_sound(&mut self){
        if self.sound_is_playing {
            (self.stop_sound_callback)();
            self.sound_is_playing=false;
        }
    }
    pub fn start_sound(&mut self){
        if !self.sound_is_playing {
            (self.start_sound_callback)();
            self.sound_is_playing=true;
        }
    }
    
}