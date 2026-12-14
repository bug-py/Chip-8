mod bus;
mod cpu;
mod sprite;
use bus::Bus;
fn main() {
   let mut bus = Bus::new();
   bus.load_rom(&vec![4,5,8,6,5]).unwrap();
   bus.write(0x200,16).unwrap();
   let data = bus.read(0x200).unwrap();
   println!("{}",data);
}
