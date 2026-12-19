//! Safe replacement for the upstream standalone BLIST_DEBUG exercise program.
use std::io::{self, BufRead, Write};
use xnu_blist::OwnedBlist;
fn main() {
    let blocks = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("decimal block count"))
        .unwrap_or(1024);
    let mut list = OwnedBlist::try_new(blocks).expect("create list");
    list.free(0, blocks).expect("make initial blocks available");
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    loop {
        print!(
            "{}/{}/{}> ",
            list.free_blocks(),
            list.blocks(),
            list.layout().radix()
        );
        io::stdout().flush().unwrap();
        let Some(Ok(line)) = lines.next() else {
            break;
        };
        let mut words = line.split_whitespace();
        let command = words.next().unwrap_or("");
        let first = words.next();
        let second = words.next();
        match command {
            "q" => break,
            "p" => {
                let mut out = String::new();
                list.write_tree(&mut out).unwrap();
                print!("{out}");
            }
            "a" => match first.and_then(|s| s.parse().ok()) {
                Some(count) => println!("    R={:?}", list.allocate(count)),
                None => println!("?"),
            },
            "f" => match (
                first.and_then(|s| u32::from_str_radix(s, 16).ok()),
                second.and_then(|s| s.parse().ok()),
            ) {
                (Some(start), Some(count)) => println!("{:?}", list.free(start, count)),
                _ => println!("?"),
            },
            "r" => match first.and_then(|s| s.parse().ok()) {
                Some(count) => println!("{:?}", list.try_resize(count, true)),
                None => println!("?"),
            },
            _ => println!(
                "p: print; a COUNT: allocate; f HEX_START COUNT: free; r COUNT: resize; q: quit"
            ),
        }
    }
}
