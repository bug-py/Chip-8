enum KeyReleasedState{
    NotWait,
    WaitKeyDown,
    WaitKeyRealeased(usize),
    KeyReleased(usize),
}
pub struct Keypad{
    keys_down : [bool;16],
    key_realesed : KeyReleasedState,
}
impl Keypad{
    pub fn new() -> Self{
        Self{
            keys_down : [false;_],
            key_realesed : KeyReleasedState::NotWait,
        }
    }
    pub fn reset_key_released(&mut self){
        self.key_realesed=KeyReleasedState::WaitKeyDown;
    }
    pub fn get_key_released(&self) -> Option<u8>{
        if let KeyReleasedState::KeyReleased(key) = self.key_realesed{
            return Some(key as u8);
        }
        None
    }
    pub fn update_key(&mut self,key :usize,state : bool){
        let key=key.clamp(0,15);
        if !self.keys_down[key] && state {
            if let KeyReleasedState::WaitKeyDown = self.key_realesed{
                self.key_realesed=KeyReleasedState::WaitKeyRealeased(key);
            }
        }
        if self.keys_down[key] && !state{
           if let KeyReleasedState::WaitKeyRealeased(wait_key) = self.key_realesed{
                if key==wait_key {
                    self.key_realesed=KeyReleasedState::KeyReleased(wait_key);
            }
           }
        }
        self.keys_down[key]=state;
    }
    pub fn is_down(&self,key:u8) -> bool{
        self.keys_down[key.clamp(0,15) as usize]
    }
}