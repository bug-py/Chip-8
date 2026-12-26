use arg::Args;
use std::env;
#[derive(Args, Debug)]
pub struct Chip8Args{
    #[arg(required, env_value)]
    pub path: String,
    #[arg(short="bg",long="background_color",default_value="0x0")]
    pub background_color:u32,
    #[arg(short="fg",long="foreground_color",default_value="0xFFFFFF")]
    pub foreground_color:u32,
    #[arg(short="m",long="mute",default_value="false")]
    pub mute:bool,
    #[arg(short="freq",long="frequence",default_value="500.0")]
    pub freq: f32,
    #[arg(short="vol",long="volume",default_value="20")]
    pub volume: u64,
    #[arg(short="cpf",long="cycle_per_frame",default_value="11")]
    pub cycle_per_frame :usize,
}
impl Chip8Args{
    pub fn from_env() -> Result<Self,String>{
        let raw_args :Vec<String>=env::args().skip(1).collect();
        Self::from_args(raw_args.iter().map(|s| s.as_str())).map_err(|err| err.to_string())
    }
}