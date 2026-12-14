#[allow(non_snake_case)]
struct Cpu{
    V : [u8;16],
    I : u16,
    PC : u16,
    SP : u8,
    stack : [u16;16],

    DT : u16,
    ST : u16,
}