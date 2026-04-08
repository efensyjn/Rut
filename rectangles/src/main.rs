use std::io::{self, Write};

fn read_input(prompt: &str) -> String {
    print!("{} ", prompt.trim());
    io::stdout().flush().unwrap();
    let mut buf = String::new();
    io::stdin()
        .read_line(&mut buf)
        .expect("Failed to read line!");
    buf
}

fn read_u32_inp(prompt: &str) -> u32 {
    loop {
        match read_input(prompt).trim().parse::<u32>() {
            Ok(n) => return n,
            Err(_) => {
                eprintln!("Please enter a valid number (u32)!");
                continue;
            }
        }
    }
}

#[derive(Debug)]
struct Quad {
    width: u32,
    height: u32,
}

impl Quad {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn rect(width: u32, height: u32) -> Quad {
        Quad { width, height }
    }

    // fn square(size: u32) -> Quad {
    //     Quad {
    //         width: size,
    //         height: size,
    //     }
    // }
}

fn main() {
    let w: u32 = read_u32_inp("Width:");
    let h: u32 = read_u32_inp("Height:");

    let rect: Quad = Quad::rect(w, h);

    println!(
        "The {:?} rectangle has an area of {} units.",
        rect,
        rect.area()
    )
}
