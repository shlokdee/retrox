mod lretro;

use std::env;
use std::path::Path;
use std::path::PathBuf;
use std::fs;
use std::io;

#[derive(Debug)]
enum Console{
    Nes,
    Snes,
    N64,
    Gameboy,
    GameboyColor,
    GameboyAdvance,
    Ps1,
    Ps2,
    Psp,
    Nil,
}

struct Game {
    name: String,
    filepath: PathBuf,
    console: Console,
    size: u64,
}

impl Game {
    fn new(path: PathBuf) -> Self{
        let name=path.file_stem().expect("REASON").to_str().expect("REASON").to_string();
        let ext=path.extension().expect("REASON").to_str();
        let console = match ext {
            Some("sfc")=>Console::Snes,
            Some("n64") | Some("z64")=> Console::N64,
            Some("nes")=> Console::Nes,
            Some("gb")=> Console::Gameboy,
            Some("gbc")=> Console::GameboyColor,
            Some("gba")=> Console::GameboyAdvance,
            Some("cue") | Some("chd") | Some("pbp")=> Console::Ps1,
            None=>Console::Nil,
            Some(&_)=> Console::Nil
        };
        let size=6400;
        Self{
            name,
            filepath: path,
            console,
            size,

        }

    }
}

//let games:Vec<Game>=new();


fn main() -> io::Result<()>{
    lretro::test_load_core(Path::new(r"D:\coding\testcores\snes9x_libretro.dll"));

    let args:Vec<String>=env::args().collect();
    if args.len()<=1{
        println!("add rom path");
    }else{
        let rom_path=Path::new(&args[1]);
        if rom_path.is_dir(){
            let files: Vec<_> = fs::read_dir(rom_path)?
                .filter_map(|res| res.ok())
                .map(|entry| entry.path())
                .filter(|path| path.is_file())
                .collect();
            
            if files.len()<=0{
                println!("no files found");
            }else{

                for file in files{
                    let newgame=Game::new(file);
                    println!("Name: {}, Console: {:?}, File path: {:?}",newgame.name, newgame.console, newgame.filepath);
                }

                
            }
        }else{
            println!("invalid path");
        }
    }
    Ok(())
}
