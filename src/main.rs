// Doug: pixel-art characters and animations from text files (docs/sprites.md).
//
// Only the command line (`cli`, and `mcp`, the same commands for an AI agent) and `io`'s callers
// touch files; every other module computes.

mod adapt;
mod cli;
mod io;
mod mcp;
mod sprite;

fn main() {
    cli::run();
}
