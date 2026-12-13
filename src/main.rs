mod memory;
mod sprite;
use memory::Memory;
fn main() {
    let memory=match Memory::load_rom_file("2-ibm-logo.ch8"){
        Ok(memory) => memory,
        Err(err) => {
            println!("{}",err);
            return;
        },
    };
    println!("{} {}",memory.ram[0x200],memory.ram[0x201]);
}
