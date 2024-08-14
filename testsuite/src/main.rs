use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

use color_eyre::Result;

mod interpreter;

fn run_test(interpreter: &mut interpreter::WastInterpreter, file: &Path) -> Result<()> {
    let (err_info, filename, pass, total) = interpreter.run(file)?;
    let pass_info = if pass == total { "pass" } else { "" };
    println!("{filename}: {pass}/{total} {pass_info}");
    println!("{err_info}");
    //     println!(
    //         "## {filename}\n
    // **test pass: {pass}/{total}**");
    Ok(())
}

fn main() -> Result<()> {
    let path = std::env::args()
        .nth(1)
        .expect("first arg: path to testfile/testsuite directory");
    let path = PathBuf::from(path).canonicalize()?;
    let mut interpreter = interpreter::WastInterpreter::new()?;
    if path.is_file() {
        run_test(&mut interpreter, &path)?;
    } else if path.is_dir() {
        println!("# WebAssembly core spec test report\n");
        let mut tests = vec![];
        for entry in path.read_dir()? {
            let entry = entry?;
            let file_path = entry.path();
            if file_path.is_file() && file_path.extension() == Some(OsStr::new("wast")) {
                tests.push(file_path)
            }
        }
        tests.sort();
        for test in tests {
            run_test(&mut interpreter, &test)?;
        }
    }
    Ok(())
}
