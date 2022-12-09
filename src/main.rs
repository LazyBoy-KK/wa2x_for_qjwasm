use std::{marker::PhantomData, time::Instant};

use runtime::*;

fn main() {
    let file = std::fs::read("/home/han/Project/coremark/coremark.aot").unwrap();
    let now = Instant::now();
    for _ in 0..1000 {
        let mut reader = SliceReader::new(&file);
        let mut pal = PAL::new(reader);
        let module = AOTModule::load_module(&mut pal).unwrap();
    }
    let time = now.elapsed();
    println!("time: {:?}", time);
}