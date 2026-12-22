// Doug: pixel-art characters and animations from text files (docs/sprites.md).
//
// Only the command line (`cli`) and `io`'s callers touch files; every other module computes.

mod adapt;
mod cli;
mod io;
mod model;
mod sprite;

fn main() {
    cli::run();
}
