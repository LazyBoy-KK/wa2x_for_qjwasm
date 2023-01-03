use std::time::Instant;

use runtime::*;

fn main() {
    let file = std::env::args().nth(1).unwrap();
    let now = Instant::now();
    let file = std::fs::File::open(&file).unwrap();
    let reader = StdReader::new(file).unwrap();
    let mut pal = PAL::new(reader);

    let module = AOTModule::load_module(&mut pal).unwrap();
    let time = now.elapsed();
    println!("time: {:?}", time);
    println!("{:#?}", module);
}
