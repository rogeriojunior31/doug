// Doug: pixel-art characters and animations from text files (docs/sprites.md).
//
// Only the command line (`cli`) and `io`'s callers touch files; every other module computes.

mod adapt;
mod board;
mod cli;
mod io;
mod live;
mod look;
mod make;
mod mcp;
mod model;
mod par;
mod review;
mod scene;
mod setup;
mod spec;
mod sprite;

fn main() {
    cli::run();
}
