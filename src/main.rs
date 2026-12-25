use std::env;
use std::ffi::CString;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct BlockInfo {
    byte_class: u8,
    entropy: f32,
}

unsafe extern "C" {
    fn analyze_file(
        path: *const std::os::raw::c_char,
        out_blocks: *mut BlockInfo,
        out_len: usize,
    ) -> std::os::raw::c_int;
}

fn block_rgb(block: &BlockInfo) -> (u8, u8, u8) {
    // Normalize entropy (0.0..=8.0) into a 0.0..=1.0 brightness factor.
    // Starting at 0.25 ensures even 0-entropy blocks stay slightly visible.
    let t = (block.entropy / 8.0).clamp(0.0, 1.0);
    let brightness = 0.25 + 0.75 * t;

    // Pick a vibrant peak RGB color per byte class
    let (base_r, base_g, base_b) = match block.byte_class {
        0 => (120.0, 130.0, 145.0), // Cool slate gray (null bytes)
        1 => (40.0, 190.0, 255.0),  // Crisp cyan-blue (ASCII text)
        _ => (255.0, 130.0, 35.0),  // Warm amber-orange (binary / high)
    };

    (
        (base_r * brightness) as u8,
        (base_g * brightness) as u8,
        (base_b * brightness) as u8,
    )
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: byteprint <file>");
        std::process::exit(1);
    }

    let path = CString::new(args[1].as_str()).expect("Invalid file path");
    const GRID_WIDTH: usize = 8;
    const GRID_HEIGHT: usize = 8;
    const TOTAL_BLOCKS: usize = GRID_WIDTH * GRID_HEIGHT;

    let mut blocks = [BlockInfo { byte_class: 0, entropy: 0.0 }; TOTAL_BLOCKS];

    let status = unsafe { analyze_file(path.as_ptr(), blocks.as_mut_ptr(), TOTAL_BLOCKS) };
    if status != 0 {
        eprintln!("Error: could not read '{}'", args[1]);
        std::process::exit(1);
    }

    println!("byteprint: {}", args[1]);
    for y in (0..GRID_HEIGHT).step_by(2) {
        for x in 0..GRID_WIDTH {
            let top = &blocks[y * GRID_WIDTH + x];
            let bot = &blocks[(y + 1) * GRID_WIDTH + x];

            let (tr, tg, tb) = block_rgb(top);
            let (br, bg, bb) = block_rgb(bot);

            print!("\x1b[38;2;{tr};{tg};{tb}m\x1b[48;2;{br};{bg};{bb}m▀\x1b[0m");
        }
        println!();
    }
}