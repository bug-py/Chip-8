pub const DISPLAY_WITH : usize = 64;
pub const DISPLAY_HEIGHT : usize = 32;

pub struct Display {
    pub pixels : [[bool;DISPLAY_WITH];DISPLAY_HEIGHT],
}
impl Display{
    pub fn new()-> Self{
        Self{
            pixels : [[false;_];_],
        }
    }
    pub fn clear_screen(&mut self){
        for y in 0..DISPLAY_HEIGHT{
            for x in 0..DISPLAY_WITH{
                self.pixels[y][x]=false;
            }
        }
    }
    pub fn xor_pixel(&mut self,x:usize,y:usize,pixel:bool) -> bool {
        if pixel{
            let collision=self.pixels[y][x];
            self.pixels[y][x]=!self.pixels[y][x];
            return collision;
        }
        return false;
       
    }
}