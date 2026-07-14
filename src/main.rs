use clap::Parser;
use std::fs;

mod cli;
mod cpu_state;
mod decoder;

use cli::Args;
use cpu_state::CpuState;

fn main() {
    let args = Args::parse();
    println!("Selected file: {}", args.asm_bin_path);

    let file_buffer = fs::read(&args.asm_bin_path).expect("Unable to open file");

    let mut cpu_state = CpuState::new();
    let assembled_file_str = decoder::decode(&file_buffer, args.sim, &mut cpu_state);

    println!("{assembled_file_str}");

    if args.sim {
        println!("Final state:");
        cpu_state.print_register_state();
    }

    println!("File processed!");

    if let Some(path) = args.output_file {
        fs::write(&path, assembled_file_str).expect("Unable to write file");
        println!("File written to {path}");
    }
}
