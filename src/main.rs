//! sigmaos-tools-cut — video trim CLI: prints the ffmpeg command for a trim.

use sigmaos_tools_cut::{build_ffmpeg_args, parse_timecode, EncodeMode, TrimSegment, TrimSession};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // usage: sigmaos-tools-cut <input> <output> <start> <end> [--reencode]
    if args.len() < 4 {
        eprintln!("usage: sigmaos-tools-cut <input> <output> <start> <end> [--reencode]");
        std::process::exit(1);
    }
    let start = match parse_timecode(&args[2]) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let end = match parse_timecode(&args[3]) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let mode = if args.iter().any(|a| a == "--reencode") {
        EncodeMode::Reencode
    } else {
        EncodeMode::Copy
    };
    let session = TrimSession {
        input: args[0].clone(),
        output: args[1].clone(),
        keep: vec![TrimSegment { start, end }],
    };
    match build_ffmpeg_args(&session, mode) {
        Ok(cmd) => println!("{}\n\nrun: ffmpeg {}", cmd.summary, cmd.args.join(" ")),
        Err(e) => {
            eprintln!("sigmaos-tools-cut: {e}");
            std::process::exit(1);
        }
    }
}
